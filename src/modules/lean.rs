use std::env::consts::EXE_SUFFIX;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::{Context, Module, ModuleConfig};

use crate::configs::lean::LeanConfig;
use crate::formatter::StringFormatter;
use crate::formatter::VersionFormatter;

/// Shown in place of the version if the selected toolchain is not installed or can't be determined
const NOT_INSTALLED: &str = "?";

/// Creates a module with the current Lean version
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("lean");
    let config = LeanConfig::try_load(module.config);

    let is_lean_config = context
        .try_begin_scan()?
        .set_files(&config.detect_files)
        .set_extensions(&config.detect_extensions)
        .set_folders(&config.detect_folders)
        .is_match();

    if !is_lean_config {
        return None;
    }

    // A stray `.lean` file is not a Lean project: without a lakefile or a `lean-toolchain`
    // there is no toolchain to report a version for, so require one of those markers in the
    // current directory or one of its ancestors.
    context
        .begin_ancestor_scan()
        .set_files(&config.detect_files)
        .scan()?;

    let parsed = StringFormatter::new(config.format).and_then(|formatter| {
        formatter
            .map_meta(|var, _| match var {
                "symbol" => Some(config.symbol),
                _ => None,
            })
            .map_style(|variable| match variable {
                "style" => Some(Ok(config.style)),
                _ => None,
            })
            .map(|variable| match variable {
                "version" => {
                    let lean = match find_lean(context) {
                        Lean::Command(lean) => lean,
                        Lean::NotInstalled => return Some(Ok(NOT_INSTALLED.to_string())),
                    };
                    let lean_version =
                        parse_lean_version(&context.exec_cmd(lean, &["--version"])?.stdout)?;
                    VersionFormatter::format_module_version(
                        module.get_name(),
                        &lean_version,
                        config.version_format,
                    )
                    .map(Ok)
                }
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `lean`:\n{error}");
            return None;
        }
    });

    Some(module)
}

#[derive(Debug, PartialEq, Eq)]
enum Lean {
    /// The command to query for its version
    Command(PathBuf),
    /// `elan` selects a toolchain that is not installed, or can't report its state
    NotInstalled,
}

/// The relevant parts of the output of `elan dump-state`
#[derive(Deserialize)]
struct ElanState {
    toolchains: ElanToolchains,
}

#[derive(Deserialize)]
struct ElanToolchains {
    installed: Vec<ElanToolchain>,
    resolved_active: Option<ElanResolvedToolchain>,
}

#[derive(Deserialize)]
struct ElanToolchain {
    resolved_name: String,
    path: PathBuf,
}

#[derive(Deserialize)]
struct ElanResolvedToolchain {
    /// For a channel like `stable`, the release it last resolved to
    cached: Option<String>,
}

/// Finds the `lean` binary to query without triggering a toolchain installation.
///
/// If `lean` is an `elan` proxy, running it downloads the selected toolchain if it is missing,
/// which blocks the prompt until the command times out. Ask `elan` for the selected toolchain
/// instead and run that toolchain's binary directly.
fn find_lean(context: &Context) -> Lean {
    let Some(elan) = find_elan(context) else {
        return Lean::Command(PathBuf::from("lean"));
    };

    context
        .exec_cmd(elan, &["dump-state", "--no-net"])
        .and_then(|output| parse_elan_state(&output.stdout))
        // Never fall back to `lean` here: it is a proxy and could start a download
        .unwrap_or(Lean::NotInstalled)
}

/// Returns the path to `elan` if the `lean` in `PATH` is one of its proxies.
///
/// Proxies are installed next to `elan` as hard links or symlinks to it. A `lean` that is a
/// different file is a standalone installation, even if there is an `elan` in the same directory.
fn find_elan(context: &Context) -> Option<PathBuf> {
    let lean = which::which_in("lean", context.get_env_os("PATH"), &context.current_dir).ok()?;
    let elan = lean.with_file_name(format!("elan{EXE_SUFFIX}"));
    same_file::is_same_file(&lean, &elan)
        .unwrap_or(false)
        .then_some(elan)
}

fn parse_elan_state(state: &str) -> Option<Lean> {
    let toolchains = serde_json::from_str::<ElanState>(state)
        .inspect_err(|error| log::debug!("Failed to parse elan state: {error}"))
        .ok()?
        .toolchains;

    let active = toolchains.resolved_active.and_then(|active| active.cached);
    let installed = toolchains
        .installed
        .iter()
        .find(|toolchain| Some(&toolchain.resolved_name) == active.as_ref());

    Some(match installed {
        Some(toolchain) => Lean::Command(lean_in_toolchain(&toolchain.path)),
        None => Lean::NotInstalled,
    })
}

fn lean_in_toolchain(toolchain: &Path) -> PathBuf {
    toolchain.join("bin").join(format!("lean{EXE_SUFFIX}"))
}

fn parse_lean_version(version: &str) -> Option<String> {
    // Index of first literal "version " + jump to after space
    let idx_start_version = version.find("version ")? + 8;
    let idx_after_version = idx_start_version + version[idx_start_version..].find(",")?;

    let test = &version[idx_start_version..idx_after_version];
    Some(String::from(test))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test::ModuleRenderer;
    use crate::utils::CommandOutput;
    use nu_ansi_term::Color;
    use std::fs::File;
    use std::io;

    #[test]
    fn test_folder_without_lean_file() -> io::Result<()> {
        let dir = tempfile::tempdir()?;

        let actual = ModuleRenderer::new("lean").path(dir.path()).collect();

        let expected = None;

        assert_eq!(actual, expected);
        dir.close()
    }

    #[test]
    fn test_folder_with_lean_file_outside_project() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("hello.lean"))?.sync_all()?;

        let actual = ModuleRenderer::new("lean").path(dir.path()).collect();

        let expected = None;

        assert_eq!(actual, expected);
        dir.close()
    }

    #[test]
    fn test_folder_with_lean_file_inside_project() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("lean-toolchain"))?.sync_all()?;
        let src = dir.path().join("Hello");
        std::fs::create_dir(&src)?;
        File::create(src.join("Basic.lean"))?.sync_all()?;

        let actual = ModuleRenderer::new("lean").path(&src).collect();

        let expected = Some(format!(
            "via {}",
            Color::Rgb(53, 145, 253).bold().paint("∀ v4.29.1 ")
        ));

        assert_eq!(actual, expected);
        dir.close()
    }

    #[test]
    fn test_folder_with_lean_toml() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("lakefile.toml"))?.sync_all()?;

        let actual = ModuleRenderer::new("lean").path(dir.path()).collect();

        let expected = Some(format!(
            "via {}",
            Color::Rgb(53, 145, 253).bold().paint("∀ v4.29.1 ")
        ));

        assert_eq!(actual, expected);
        dir.close()
    }

    #[test]
    fn test_folder_with_lean_toolchain() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("lean-toolchain"))?.sync_all()?;

        let actual = ModuleRenderer::new("lean").path(dir.path()).collect();

        let expected = Some(format!(
            "via {}",
            Color::Rgb(53, 145, 253).bold().paint("∀ v4.29.1 ")
        ));

        assert_eq!(actual, expected);
        dir.close()
    }

    /// Renders the module in a project with `elan` proxies in `PATH`, where `elan` reports `active`
    /// as the selected toolchain and only `leanprover/lean4:v4.31.0` is installed.
    fn render_with_elan(active: &str) -> io::Result<Option<String>> {
        render_with_elan_state(link_proxy, |toolchain| {
            let state = serde_json::json!({
                "toolchains": {
                    "installed": [
                        { "resolved_name": "leanprover/lean4:v4.31.0", "path": toolchain }
                    ],
                    "resolved_active": { "live": { "Ok": active }, "cached": active }
                }
            });
            Some(state.to_string())
        })
    }

    fn create_executable(path: &Path) -> io::Result<()> {
        File::create(path)?.sync_all()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;
        }
        Ok(())
    }

    /// Installs `lean` as a proxy like `elan` does
    fn link_proxy(elan: &Path, lean: &Path) -> io::Result<()> {
        std::fs::hard_link(elan, lean)
    }

    /// Renders the module in a project with `elan` in `PATH`. `install_lean` receives the paths of
    /// `elan` and of the `lean` to create next to it. `state` receives the path of a toolchain and
    /// returns the output of `elan dump-state`, or `None` if the command fails.
    fn render_with_elan_state(
        install_lean: impl FnOnce(&Path, &Path) -> io::Result<()>,
        state: impl FnOnce(&Path) -> Option<String>,
    ) -> io::Result<Option<String>> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("lean-toolchain"))?.sync_all()?;

        let bin = dir.path().join("elan-bin");
        std::fs::create_dir(&bin)?;
        let elan = bin.join(format!("elan{EXE_SUFFIX}"));
        create_executable(&elan)?;
        install_lean(&elan, &bin.join(format!("lean{EXE_SUFFIX}")))?;

        let toolchain = dir.path().join("v4.31.0");
        let elan_command: &'static str =
            Box::leak(format!("{} dump-state --no-net", elan.display()).into_boxed_str());
        let lean_command: &'static str = Box::leak(
            format!("{} --version", lean_in_toolchain(&toolchain).display()).into_boxed_str(),
        );

        let actual = ModuleRenderer::new("lean")
            .path(dir.path())
            .env("PATH", bin.to_str().unwrap())
            .cmd(
                elan_command,
                state(&toolchain).map(|stdout| CommandOutput {
                    stdout,
                    stderr: String::new(),
                }),
            )
            .cmd(
                lean_command,
                Some(CommandOutput {
                    stdout: "Lean (version 4.31.0, x86_64-unknown-linux-gnu, Release)".to_string(),
                    stderr: String::new(),
                }),
            )
            .collect();

        dir.close()?;
        Ok(actual)
    }

    #[test]
    fn test_elan_toolchain_installed() -> io::Result<()> {
        let expected = Some(format!(
            "via {}",
            Color::Rgb(53, 145, 253).bold().paint("∀ v4.31.0 ")
        ));

        assert_eq!(render_with_elan("leanprover/lean4:v4.31.0")?, expected);
        Ok(())
    }

    #[test]
    fn test_elan_toolchain_not_installed() -> io::Result<()> {
        let expected = Some(format!(
            "via {}",
            Color::Rgb(53, 145, 253).bold().paint("∀ ? ")
        ));

        assert_eq!(render_with_elan("leanprover/lean4:v4.20.0")?, expected);
        Ok(())
    }

    // The mocked `lean --version` succeeds, so these would render a version if the proxy was run

    #[test]
    fn test_elan_dump_state_fails() -> io::Result<()> {
        let expected = Some(format!(
            "via {}",
            Color::Rgb(53, 145, 253).bold().paint("∀ ? ")
        ));

        assert_eq!(render_with_elan_state(link_proxy, |_| None)?, expected);
        Ok(())
    }

    #[test]
    fn test_elan_dump_state_invalid() -> io::Result<()> {
        let expected = Some(format!(
            "via {}",
            Color::Rgb(53, 145, 253).bold().paint("∀ ? ")
        ));

        assert_eq!(
            render_with_elan_state(link_proxy, |_| Some("not json".to_string()))?,
            expected
        );
        Ok(())
    }

    /// `elan` falls back to symlinks on file systems without hard links
    #[test]
    #[cfg(unix)]
    fn test_elan_symlinked_proxy() -> io::Result<()> {
        let expected = Some(format!(
            "via {}",
            Color::Rgb(53, 145, 253).bold().paint("∀ ? ")
        ));

        let actual = render_with_elan_state(
            |elan, lean| std::os::unix::fs::symlink(elan, lean),
            |_| None,
        )?;
        assert_eq!(actual, expected);
        Ok(())
    }

    #[test]
    fn test_standalone_lean_next_to_elan() -> io::Result<()> {
        let expected = Some(format!(
            "via {}",
            Color::Rgb(53, 145, 253).bold().paint("∀ v4.29.1 ")
        ));

        let actual = render_with_elan_state(|_, lean| create_executable(lean), |_| None)?;
        assert_eq!(actual, expected);
        Ok(())
    }

    #[test]
    fn test_parse_elan_state_unresolved_channel() {
        let state = r#"{"toolchains": {"installed": [], "resolved_active": {"live": {"Err": "no net"}, "cached": null}}}"#;
        assert_eq!(parse_elan_state(state), Some(Lean::NotInstalled));
    }

    #[test]
    fn test_parse_elan_state_invalid() {
        assert_eq!(parse_elan_state("error: unknown subcommand"), None);
    }

    #[test]
    fn test_parse_lean_version() {
        let version = "Lean (version 4.29.1, x86_64-unknown-linux-gnu, commit f72c35b3f637c8c6571d353742168ab66cc22c00, Release)";
        assert_eq!(parse_lean_version(version), Some("4.29.1".to_string()));
    }

    #[test]
    fn test_parse_lean_rc_version() {
        let version = "Lean (version 4.32.0-rc1, x86_64-unknown-linux-gnu, commit b4812ae53eea93439ad5dce5a5c26591c31cb697, Release)";
        assert_eq!(parse_lean_version(version), Some("4.32.0-rc1".to_string()));
    }

    #[test]
    fn test_parse_lean_nightly_version() {
        let version = "Lean (version 4.33.0-nightly-2026-06-29, x86_64-unknown-linux-gnu, commit bf755648d817af332909637a9ab0573dadef542f, Release)";
        assert_eq!(
            parse_lean_version(version),
            Some("4.33.0-nightly-2026-06-29".to_string())
        );
    }
}
