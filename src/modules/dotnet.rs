use quick_xml::Reader;
use quick_xml::events::Event;
use semver::Version;
use std::cmp::Ordering;
use std::ffi::OsStr;
use std::iter::Iterator;
use std::path::{Path, PathBuf};
use std::str;

use super::{Context, Module, ModuleConfig};
use crate::configs::dotnet::DotnetConfig;
use crate::formatter::StringFormatter;
use crate::utils;

type JValue = serde_json::Value;
use crate::formatter::VersionFormatter;

const GLOBAL_JSON_FILE: &str = "global.json";
const PROJECT_JSON_FILE: &str = "project.json";

/// A module which shows the latest (or pinned) version of the dotnet SDK
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("dotnet");
    let config = DotnetConfig::try_load(module.config);

    // First check if this is a DotNet Project before doing the O(n)
    // check for the version using the JSON files
    let is_dotnet_project = context
        .try_begin_scan()?
        .set_files(&config.detect_files)
        .set_extensions(&config.detect_extensions)
        .set_folders(&config.detect_folders)
        .is_match();

    if !is_dotnet_project {
        return None;
    }

    let dotnet_files = get_local_dotnet_files(context).ok()?;

    if !config.heuristic {
        log::warn!(
            "`heuristic` in [dotnet] is deprecated and has no effect. The built-in heuristic is always used."
        );
    }

    let parsed = StringFormatter::new(config.format).and_then(|formatter| {
        formatter
            .map_style(|variable| match variable {
                "style" => Some(Ok(config.style)),
                _ => None,
            })
            .map(|variable| match variable {
                "symbol" => Some(Ok(config.symbol)),
                _ => None,
            })
            .map(|variable| match variable {
                "version" => {
                    let repo_root = context
                        .get_git_repo()
                        .ok()
                        .and_then(|r| r.workdir.as_deref());
                    let version = estimate_dotnet_version(
                        context,
                        &dotnet_files,
                        &context.current_dir,
                        repo_root,
                    );
                    VersionFormatter::format_module_version(
                        module.get_name(),
                        &version?,
                        config.version_format,
                    )
                    .map(Ok)
                }
                "tfm" => find_current_tfm(&dotnet_files).map(Ok),
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `dotnet`:\n{error}");
            return None;
        }
    });

    Some(module)
}

fn find_current_tfm(files: &[DotNetFile]) -> Option<String> {
    let get_file_of_type = |t: FileType| files.iter().find(|f| f.file_type == t);

    let relevant_file = get_file_of_type(FileType::ProjectFile)?;

    get_tfm_from_project_file(relevant_file.path.as_path())
}

fn get_tfm_from_project_file(path: &Path) -> Option<String> {
    let project_file = utils::read_file(path).ok()?;
    let mut reader = Reader::from_str(&project_file);
    reader.config_mut().trim_text(true);

    let mut in_tfm = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            // for triggering namespaced events, use this instead:
            // match reader.read_namespaced_event(&mut buf) {
            Ok(Event::Start(ref e)) => {
                // for namespaced:
                // Ok((ref namespace_value, Event::Start(ref e)))
                match e.name().as_ref() {
                    "TargetFrameworks" => in_tfm = true,
                    "TargetFramework" => in_tfm = true,
                    _ => in_tfm = false,
                }
            }
            // unescape and decode the text event using the reader encoding
            Ok(Event::Text(e)) if in_tfm => {
                return Some(e.as_ref().to_string());
            }
            Ok(Event::Eof) => break, // exits the loop when reaching end of file
            Err(e) => {
                log::error!(
                    "Error parsing project file {path:?} at position {pos}: {e:?}",
                    pos = reader.buffer_position()
                );
                return None;
            }
            _ => (), // There are several other `Event`s we do not consider here
        }

        // if we don't keep a borrow elsewhere, we can clear the buffer to keep memory usage low
        buf.clear();
    }
    None
}

fn estimate_dotnet_version(
    context: &Context,
    files: &[DotNetFile],
    current_dir: &Path,
    repo_root: Option<&Path>,
) -> Option<String> {
    let get_file_of_type = |t: FileType| files.iter().find(|f| f.file_type == t);

    // It's important to check for a global.json or a solution file first,
    // but otherwise we can take any relevant file. We'll take whichever is first.
    let relevant_file = get_file_of_type(FileType::GlobalJson)
        .or_else(|| get_file_of_type(FileType::SolutionFile))
        .or_else(|| files.iter().next());

    match relevant_file {
        Some(file) if file.file_type == FileType::GlobalJson => {
            get_sdk_from_global_json_file(file.path.as_path()).map_or_else(
                || get_latest_sdk_from_cli(context),
                |sdk| resolve_sdk_from_global_json(context, &sdk),
            )
        }
        Some(file) if file.file_type == FileType::SolutionFile => {
            // With this heuristic, we'll assume that a "global.json" won't
            // be found in any directory above the solution file.
            get_latest_sdk_from_cli(context)
        }
        _ => {
            // If we see a dotnet project, we'll check a small number of neighboring
            // directories to see if we can find a global.json. Otherwise, assume the
            // latest SDK is in use.
            try_find_nearby_global_json(current_dir, repo_root).map_or_else(
                || get_latest_sdk_from_cli(context),
                |sdk| resolve_sdk_from_global_json(context, &sdk),
            )
        }
    }
}

/// Looks for a `global.json` which may exist in one of the parent directories of the current path.
/// If there is one present, and it contains valid SDK configuration, then return it.
///
/// The following places are scanned:
///     - The parent of the current directory
///       (Unless there is a git repository, and the parent is above the root of that repository)
///     - The root of the git repository
///       (If there is one)
fn try_find_nearby_global_json(
    current_dir: &Path,
    repo_root: Option<&Path>,
) -> Option<GlobalJsonSdk> {
    let current_dir_is_repo_root = repo_root == Some(current_dir);
    let parent_dir = if current_dir_is_repo_root {
        // Don't scan the parent directory if it's above the root of a git repository
        None
    } else {
        current_dir.parent()
    };

    // Check the parent directory, or otherwise the repository root, for a global.json
    let mut check_dirs = parent_dir
        .iter()
        .chain(&repo_root)
        .copied() // Copies the reference, not the Path itself
        .collect::<Vec<&Path>>();

    // The parent directory and repository root may be the same directory,
    // so avoid checking it twice.
    check_dirs.dedup();

    check_dirs
        .iter()
        // repo_root may be the same as the current directory. We don't need to scan it again.
        .filter(|&&d| d != current_dir)
        .find_map(|d| check_directory_for_global_json(d))
}

fn check_directory_for_global_json(path: &Path) -> Option<GlobalJsonSdk> {
    let global_json_path = path.join(GLOBAL_JSON_FILE);
    log::debug!(
        "Checking if global.json exists at: {}",
        global_json_path.display()
    );
    if global_json_path.exists() {
        get_sdk_from_global_json_file(&global_json_path)
    } else {
        None
    }
}

fn get_sdk_from_global_json_file(path: &Path) -> Option<GlobalJsonSdk> {
    let json_text = crate::utils::read_file(path).ok()?;
    log::debug!(
        "Checking if .NET SDK version is pinned in: {}",
        path.display()
    );
    parse_global_json_sdk(&json_text)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RollForwardPolicy {
    Disable,
    Patch,
    Feature,
    Minor,
    Major,
    LatestPatch,
    LatestFeature,
    LatestMinor,
    LatestMajor,
}

impl RollForwardPolicy {
    fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "disable" => Some(Self::Disable),
            "patch" => Some(Self::Patch),
            "feature" => Some(Self::Feature),
            "minor" => Some(Self::Minor),
            "major" => Some(Self::Major),
            "latestpatch" => Some(Self::LatestPatch),
            "latestfeature" => Some(Self::LatestFeature),
            "latestminor" => Some(Self::LatestMinor),
            "latestmajor" => Some(Self::LatestMajor),
            _ => None,
        }
    }

    fn is_use_latest(self) -> bool {
        matches!(
            self,
            Self::LatestPatch | Self::LatestFeature | Self::LatestMinor | Self::LatestMajor
        )
    }

    fn prefers_exact_match(self) -> bool {
        matches!(self, Self::Disable | Self::Patch)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct GlobalJsonSdk {
    version: Option<String>,
    roll_forward: Option<RollForwardPolicy>,
    allow_prerelease: bool,
}

fn parse_global_json_sdk(json: &str) -> Option<GlobalJsonSdk> {
    let JValue::Object(root) = serde_json::from_str(json).ok()? else {
        return None;
    };
    let JValue::Object(sdk) = root.get("sdk")? else {
        return None;
    };

    let version = match sdk.get("version") {
        None | Some(JValue::Null) => None,
        Some(JValue::String(version_string)) if !version_string.is_empty() => {
            Some(version_string.clone())
        }
        Some(JValue::String(_)) => None,
        Some(_) => return None,
    };

    let roll_forward = match sdk.get("rollForward") {
        None | Some(JValue::Null) => Some(if version.is_some() {
            RollForwardPolicy::Patch
        } else {
            RollForwardPolicy::LatestMajor
        }),
        Some(JValue::String(policy_str)) => match RollForwardPolicy::parse(policy_str) {
            Some(policy) => {
                if version.is_none() && policy != RollForwardPolicy::LatestMajor {
                    log::debug!(
                        "Ignoring global.json `sdk.rollForward` (`{policy_str}`) because `sdk.version` is missing."
                    );
                    return None;
                }
                Some(policy)
            }
            None => {
                log::warn!("Unsupported `sdk.rollForward` policy in global.json: `{policy_str}`");
                None
            }
        },
        Some(_) => return None,
    };

    let allow_prerelease = match sdk.get("allowPrerelease") {
        None | Some(JValue::Null) => true,
        Some(JValue::Bool(allow)) => *allow,
        Some(_) => return None,
    };

    Some(GlobalJsonSdk {
        version,
        roll_forward,
        allow_prerelease,
    })
}

fn resolve_sdk_from_global_json(context: &Context, sdk: &GlobalJsonSdk) -> Option<String> {
    let Some(roll_forward) = sdk.roll_forward else {
        return sdk
            .version
            .clone()
            .or_else(|| get_latest_sdk_from_cli(context));
    };

    let requested = match sdk.version.as_deref() {
        Some(version_str) => match Version::parse(version_str) {
            Ok(parsed) => Some(parsed),
            Err(err) => {
                log::warn!("Unable to parse pinned .NET SDK version `{version_str}`: {err}");
                return sdk.version.clone();
            }
        },
        None => None,
    };

    // Per dotnet's sdk_resolver.cpp, specifying a prerelease version implicitly allows prereleases.
    let allow_prerelease =
        sdk.allow_prerelease || requested.as_ref().is_some_and(|v| !v.pre.is_empty());

    resolve_installed_sdk(
        context,
        requested.as_ref(),
        roll_forward,
        allow_prerelease,
        sdk.version.as_deref(),
    )
}

fn get_local_dotnet_files<'a>(context: &'a Context) -> Result<Vec<DotNetFile>, &'a std::io::Error> {
    Ok(context
        .dir_contents()?
        .files()
        .filter_map(|p| {
            get_dotnet_file_type(p).map(|t| DotNetFile {
                path: context.current_dir.join(p),
                file_type: t,
            })
        })
        .collect())
}

fn get_dotnet_file_type(path: &Path) -> Option<FileType> {
    let file_name_lower = map_str_to_lower(path.file_name());

    match file_name_lower.as_ref().map(AsRef::as_ref) {
        Some(GLOBAL_JSON_FILE) => return Some(FileType::GlobalJson),
        Some(PROJECT_JSON_FILE) => return Some(FileType::ProjectJson),
        _ => (),
    }

    let extension_lower = map_str_to_lower(path.extension());

    match extension_lower.as_ref().map(AsRef::as_ref) {
        Some("sln") => return Some(FileType::SolutionFile),
        Some("csproj" | "fsproj" | "xproj") => return Some(FileType::ProjectFile),
        Some("props" | "targets") => return Some(FileType::MsBuildFile),
        _ => (),
    }

    None
}

fn map_str_to_lower(value: Option<&OsStr>) -> Option<String> {
    Some(value?.to_str()?.to_ascii_lowercase())
}

fn get_latest_sdk_from_cli(context: &Context) -> Option<String> {
    resolve_installed_sdk(context, None, RollForwardPolicy::LatestMajor, true, None)
}

fn resolve_installed_sdk(
    context: &Context,
    requested: Option<&Version>,
    policy: RollForwardPolicy,
    allow_prerelease: bool,
    fallback_version: Option<&str>,
) -> Option<String> {
    if policy == RollForwardPolicy::Disable {
        return fallback_version.map(str::to_string);
    }

    if let Ok(sdks_output) = context
        .command("dotnet")
        .arg("--list-sdks")
        .in_empty_dir()
        .run()
    {
        let installed = parse_installed_sdks(&sdks_output.stdout);
        if installed.is_empty() {
            if !sdks_output.stdout.trim().is_empty() {
                log::warn!("Unable to parse the output from `dotnet --list-sdks`.");
            }
            return fallback_version.map(str::to_string);
        }

        select_sdk_version(&installed, requested, policy, allow_prerelease)
            .or_else(|| fallback_version.map(str::to_string))
    } else {
        log::debug!("Received a non-success exit code from `dotnet --list-sdks`.");
        fallback_version.map(str::to_string)
    }
}

fn parse_installed_sdks(stdout: &str) -> Vec<(Version, &str)> {
    stdout
        .lines()
        .filter_map(|line| {
            let (version_part, _) = line.trim().split_once('[')?;
            let version_str = version_part.trim();
            let version = Version::parse(version_str).ok()?;
            Some((version, version_str))
        })
        .collect()
}

fn feature_band(version: &Version) -> u64 {
    version.patch / 100
}

fn select_sdk_version(
    installed: &[(Version, &str)],
    requested: Option<&Version>,
    policy: RollForwardPolicy,
    allow_prerelease: bool,
) -> Option<String> {
    if let Some(req) = requested
        && policy.prefers_exact_match()
        && let Some((_, raw)) = installed
            .iter()
            .find(|(ver, _)| ver.cmp_precedence(req) == Ordering::Equal)
    {
        return Some((*raw).to_string());
    }

    if policy == RollForwardPolicy::Disable {
        return None;
    }

    installed
        .iter()
        .filter(|(ver, _)| matches_policy(ver, requested, policy, allow_prerelease))
        .fold(
            None,
            |best: Option<&(Version, &str)>, candidate| match best {
                None => Some(candidate),
                Some(prev) => {
                    if is_better_match(&candidate.0, &prev.0, requested.is_some(), policy) {
                        Some(candidate)
                    } else {
                        Some(prev)
                    }
                }
            },
        )
        .map(|(_, raw)| (*raw).to_string())
}

fn matches_policy(
    current: &Version,
    requested: Option<&Version>,
    policy: RollForwardPolicy,
    allow_prerelease: bool,
) -> bool {
    if !allow_prerelease && !current.pre.is_empty() {
        return false;
    }

    let Some(req) = requested else {
        return true;
    };

    let same_major_minor = current.major == req.major && current.minor == req.minor;
    let same_feature = feature_band(current) == feature_band(req);

    match policy {
        RollForwardPolicy::Disable => false,
        RollForwardPolicy::Patch | RollForwardPolicy::LatestPatch => {
            same_major_minor && same_feature && current.cmp_precedence(req) != Ordering::Less
        }
        RollForwardPolicy::Feature | RollForwardPolicy::LatestFeature => {
            same_major_minor && current.cmp_precedence(req) != Ordering::Less
        }
        RollForwardPolicy::Minor | RollForwardPolicy::LatestMinor => {
            current.major == req.major && current.cmp_precedence(req) != Ordering::Less
        }
        RollForwardPolicy::Major | RollForwardPolicy::LatestMajor => {
            current.cmp_precedence(req) != Ordering::Less
        }
    }
}

fn is_better_match(
    current: &Version,
    previous: &Version,
    has_requested: bool,
    policy: RollForwardPolicy,
) -> bool {
    if !has_requested
        || policy.is_use_latest()
        || (current.major == previous.major
            && current.minor == previous.minor
            && feature_band(current) == feature_band(previous))
    {
        current.cmp_precedence(previous) == Ordering::Greater
    } else {
        current.cmp_precedence(previous) == Ordering::Less
    }
}

struct DotNetFile {
    path: PathBuf,
    file_type: FileType,
}

#[derive(PartialEq)]
enum FileType {
    ProjectJson,
    ProjectFile,
    GlobalJson,
    SolutionFile,
    MsBuildFile,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test::ModuleRenderer;
    use crate::utils::create_command;
    use nu_ansi_term::Color;
    use std::fs::{self, OpenOptions};
    use std::io::{self, Write};
    use tempfile::{self, TempDir};
    use utils::{CommandOutput, write_file};

    #[test]
    fn shows_nothing_in_directory_with_zero_relevant_files() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        expect_output(workspace.path(), None);
        workspace.close()
    }

    #[test]
    fn shows_latest_in_directory_with_directory_build_props_file() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        touch_path(&workspace, "Directory.Build.props", None)?;
        expect_output(
            workspace.path(),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v3.1.103 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_latest_in_directory_with_directory_build_targets_file() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        touch_path(&workspace, "Directory.Build.targets", None)?;
        expect_output(
            workspace.path(),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v3.1.103 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_latest_in_directory_with_packages_props_file() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        touch_path(&workspace, "Packages.props", None)?;
        expect_output(
            workspace.path(),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v3.1.103 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_latest_in_directory_with_solution() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        touch_path(&workspace, "solution.sln", None)?;
        expect_output(workspace.path(), None);
        workspace.close()
    }

    #[test]
    fn shows_latest_in_directory_with_csproj() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        let csproj = make_csproj_with_tfm("TargetFramework", "netstandard2.0");
        touch_path(&workspace, "project.csproj", Some(&csproj))?;
        expect_output(
            workspace.path(),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v3.1.103 🎯 netstandard2.0 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_latest_in_directory_with_fsproj() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        touch_path(&workspace, "project.fsproj", None)?;
        expect_output(
            workspace.path(),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v3.1.103 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_latest_in_directory_with_xproj() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        touch_path(&workspace, "project.xproj", None)?;
        expect_output(
            workspace.path(),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v3.1.103 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_latest_in_directory_with_project_json() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        touch_path(&workspace, "project.json", None)?;
        expect_output(
            workspace.path(),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v3.1.103 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_pinned_in_directory_with_global_json() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        let global_json = make_pinned_sdk_json("1.2.3");
        touch_path(&workspace, "global.json", Some(&global_json))?;
        expect_output(
            workspace.path(),
            Some(format!("via {}", Color::Blue.bold().paint(".NET v1.2.3 "))),
        );
        workspace.close()
    }

    #[test]
    fn shows_pinned_in_project_below_root_with_global_json() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        let global_json = make_pinned_sdk_json("1.2.3");
        let csproj = make_csproj_with_tfm("TargetFramework", "netstandard2.0");
        touch_path(&workspace, "global.json", Some(&global_json))?;
        touch_path(&workspace, "project/project.csproj", Some(&csproj))?;
        expect_output(
            &workspace.path().join("project"),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v1.2.3 🎯 netstandard2.0 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_pinned_in_deeply_nested_project_within_repository() -> io::Result<()> {
        let workspace = create_workspace(true)?;
        let global_json = make_pinned_sdk_json("1.2.3");
        let csproj = make_csproj_with_tfm("TargetFramework", "netstandard2.0");
        touch_path(&workspace, "global.json", Some(&global_json))?;
        touch_path(
            &workspace,
            "deep/path/to/project/project.csproj",
            Some(&csproj),
        )?;
        expect_output(
            &workspace.path().join("deep/path/to/project"),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v1.2.3 🎯 netstandard2.0 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_single_tfm() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        let csproj = make_csproj_with_tfm("TargetFramework", "netstandard2.0");
        touch_path(&workspace, "project.csproj", Some(&csproj))?;
        expect_output(
            workspace.path(),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v3.1.103 🎯 netstandard2.0 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn shows_multiple_tfms() -> io::Result<()> {
        let workspace = create_workspace(false)?;
        let csproj = make_csproj_with_tfm("TargetFrameworks", "netstandard2.0;net461");
        touch_path(&workspace, "project.csproj", Some(&csproj))?;
        expect_output(
            workspace.path(),
            Some(format!(
                "via {}",
                Color::Blue
                    .bold()
                    .paint(".NET v3.1.103 🎯 netstandard2.0;net461 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn heuristic_false_is_deprecated_and_uses_heuristic() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_file(dir.path().join("main.cs"), "")?;

        let expected = Some(format!(
            "via {}",
            Color::Blue.bold().paint(".NET v3.1.103 ")
        ));
        let actual = ModuleRenderer::new("dotnet")
            .path(dir.path())
            .cmd(
                "dotnet --version",
                Some(CommandOutput {
                    stdout: "8.0.301\n".to_string(),
                    stderr: String::new(),
                }),
            )
            .config(toml::toml! {
                [dotnet]
                heuristic = false
                detect_extensions = ["cs"]
            })
            .collect();

        assert_eq!(expected, actual);

        dir.close()
    }

    #[test]
    fn does_not_fall_back_to_dotnet_version_when_list_sdks_fails() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_file(dir.path().join("main.cs"), "")?;

        let expected = Some(format!("via {}", Color::Blue.bold().paint(".NET ")));
        let actual = ModuleRenderer::new("dotnet")
            .path(dir.path())
            .cmd("dotnet --list-sdks", None)
            .cmd(
                "dotnet --version",
                Some(CommandOutput {
                    stdout: "8.0.301\n".to_string(),
                    stderr: String::new(),
                }),
            )
            .config(toml::toml! {
                [dotnet]
                detect_extensions = ["cs"]
            })
            .collect();

        assert_eq!(expected, actual);

        dir.close()
    }

    fn create_workspace(is_repo: bool) -> io::Result<TempDir> {
        let repo_dir = tempfile::tempdir()?;

        if is_repo {
            create_command("git")?
                .args(["init", "--quiet"])
                .current_dir(repo_dir.path())
                .output()?;
        }

        Ok(repo_dir)
    }

    fn touch_path(
        workspace: &TempDir,
        relative_path: &str,
        contents: Option<&str>,
    ) -> io::Result<()> {
        let path = workspace.path().join(relative_path);

        fs::create_dir_all(
            path.parent()
                .expect("Expected relative_path to be a file in a directory"),
        )?;

        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)?;
        write!(file, "{}", contents.unwrap_or(""))?;
        file.sync_data()
    }

    fn make_pinned_sdk_json(version: &str) -> String {
        let json_text = r#"
        {
            "sdk": {
                "version": "INSERT_VERSION"
            }
        }
    "#;
        json_text.replace("INSERT_VERSION", version)
    }

    fn make_csproj_with_tfm(tfm_element: &str, tfm: &str) -> String {
        let json_text = r"
        <Project>
            <PropertyGroup>
                <TFM_ELEMENT>TFM_VALUE</TFM_ELEMENT>
            </PropertyGroup>
        </Project>
    ";
        json_text
            .replace("TFM_ELEMENT", tfm_element)
            .replace("TFM_VALUE", tfm)
    }

    fn expect_output(dir: &Path, expected: Option<String>) {
        let actual = ModuleRenderer::new("dotnet").path(dir).collect();

        assert_eq!(actual, expected);
    }

    fn expect_output_with_sdks(
        dir: &Path,
        sdks_cmd: Option<CommandOutput>,
        expected: Option<String>,
    ) {
        let actual = ModuleRenderer::new("dotnet")
            .path(dir)
            .cmd("dotnet --list-sdks", sdks_cmd)
            .collect();

        assert_eq!(actual, expected);
    }

    fn sdks_output(versions: &[&str]) -> Option<CommandOutput> {
        let stdout = versions
            .iter()
            .map(|v| format!("{v} [/usr/share/dotnet/sdk]"))
            .collect::<Vec<_>>()
            .join("\n");
        Some(CommandOutput {
            stdout,
            stderr: String::new(),
        })
    }

    fn expect_global_json_version(
        global_json: &str,
        installed_sdks: Option<&[&str]>,
        expected_version: &str,
    ) -> io::Result<()> {
        let workspace = create_workspace(false)?;
        touch_path(&workspace, "global.json", Some(global_json))?;
        expect_output_with_sdks(
            workspace.path(),
            installed_sdks.and_then(sdks_output),
            Some(format!(
                "via {}",
                Color::Blue
                    .bold()
                    .paint(format!(".NET v{expected_version} "))
            )),
        );
        workspace.close()
    }

    #[test]
    fn should_parse_version_from_global_json() {
        let json_text = r#"
        {
            "sdk": {
                "version": "1.2.3"
            }
        }
    "#;

        let sdk = parse_global_json_sdk(json_text).unwrap();
        assert_eq!(Some("1.2.3"), sdk.version.as_deref());
        assert_eq!(Some(RollForwardPolicy::Patch), sdk.roll_forward);
        assert!(sdk.allow_prerelease);
    }

    #[test]
    fn should_ignore_empty_global_json() {
        let json_text = "{}";

        let sdk = parse_global_json_sdk(json_text);
        assert!(sdk.is_none());
    }

    #[test]
    fn roll_forward_default_patch_prefers_exact_match() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100" } }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.0.100", "8.0.101", "8.0.200"]),
            "8.0.100",
        )
    }

    #[test]
    fn roll_forward_default_patch_picks_latest_patch_in_feature_band() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100" } }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.0.101", "8.0.103", "8.0.200"]),
            "8.0.103",
        )
    }

    #[test]
    fn roll_forward_default_patch_falls_back_when_feature_band_missing() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100" } }"#;
        expect_global_json_version(global_json, Some(&["8.0.200", "9.0.100"]), "8.0.100")
    }

    #[test]
    fn roll_forward_patch_falls_back_when_only_older_patch_installed() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.105", "rollForward": "patch" } }"#;
        expect_global_json_version(global_json, Some(&["8.0.100", "8.0.104"]), "8.0.105")
    }

    #[test]
    fn roll_forward_disable_requires_exact_match() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "disable" } }"#;
        expect_global_json_version(global_json, Some(&["8.0.100", "8.0.101"]), "8.0.100")?;
        expect_global_json_version(global_json, Some(&["8.0.101", "8.0.200"]), "8.0.100")?;
        expect_global_json_version(global_json, None, "8.0.100")
    }

    #[test]
    fn roll_forward_ignores_build_metadata_in_precedence() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100+build.1", "rollForward": "patch" } }"#;
        expect_global_json_version(global_json, Some(&["8.0.100", "8.0.101"]), "8.0.100")
    }

    #[test]
    fn roll_forward_feature_picks_latest_patch_in_lowest_matching_band() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "feature" } }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.0.100", "8.0.102", "8.0.200"]),
            "8.0.102",
        )?;
        expect_global_json_version(
            global_json,
            Some(&["8.0.200", "8.0.204", "8.0.301", "8.1.100"]),
            "8.0.204",
        )?;
        expect_global_json_version(global_json, Some(&["8.1.100", "9.0.100"]), "8.0.100")
    }

    #[test]
    fn roll_forward_minor_picks_latest_patch_in_lowest_matching_minor_and_band() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "minor" } }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.1.100", "8.1.102", "8.1.200", "8.2.100", "9.0.100"]),
            "8.1.102",
        )?;
        expect_global_json_version(global_json, Some(&["9.0.100"]), "8.0.100")
    }

    #[test]
    fn roll_forward_major_picks_latest_patch_in_lowest_matching_major_minor_band() -> io::Result<()>
    {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "major" } }"#;
        expect_global_json_version(
            global_json,
            Some(&["7.0.400", "9.0.100", "9.0.105", "9.0.200", "10.0.100"]),
            "9.0.105",
        )?;
        expect_global_json_version(global_json, Some(&["7.0.400"]), "8.0.100")
    }

    #[test]
    fn roll_forward_latest_patch_ignores_exact_preference() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "latestPatch" } }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.0.100", "8.0.101", "8.0.105", "8.0.200"]),
            "8.0.105",
        )
    }

    #[test]
    fn roll_forward_latest_feature_picks_highest_feature_band() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "latestFeature" } }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.0.100", "8.0.302", "8.0.404", "8.1.100", "9.0.100"]),
            "8.0.404",
        )
    }

    #[test]
    fn roll_forward_latest_minor_picks_highest_minor_in_major() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "latestMinor" } }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.0.404", "8.1.100", "8.2.301", "9.0.100"]),
            "8.2.301",
        )
    }

    #[test]
    fn roll_forward_latest_major_picks_highest_sdk() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "latestMajor" } }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.0.404", "9.0.201", "10.0.100"]),
            "10.0.100",
        )
    }

    #[test]
    fn roll_forward_policy_is_case_insensitive() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "LatestFeature" } }"#;
        expect_global_json_version(global_json, Some(&["8.0.100", "8.0.404"]), "8.0.404")
    }

    #[test]
    fn allow_prerelease_defaults_to_true_and_can_be_disabled() -> io::Result<()> {
        let default_prerelease =
            r#"{ "sdk": { "version": "8.0.100", "rollForward": "latestMajor" } }"#;
        expect_global_json_version(
            default_prerelease,
            Some(&["8.0.404", "9.0.100-preview.7.24407.12"]),
            "9.0.100-preview.7.24407.12",
        )?;

        let disallow_prerelease = r#"{
            "sdk": {
                "version": "8.0.100",
                "rollForward": "latestMajor",
                "allowPrerelease": false
            }
        }"#;
        expect_global_json_version(
            disallow_prerelease,
            Some(&["8.0.404", "9.0.100-preview.7.24407.12"]),
            "8.0.404",
        )
    }

    #[test]
    fn allow_prerelease_false_is_overridden_when_pinned_version_is_prerelease() -> io::Result<()> {
        let global_json = r#"{
            "sdk": {
                "version": "9.0.100-preview.1",
                "rollForward": "patch",
                "allowPrerelease": false
            }
        }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.0.404", "9.0.100-preview.2"]),
            "9.0.100-preview.2",
        )
    }

    #[test]
    fn global_json_without_version_respects_allow_prerelease_false() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "allowPrerelease": false } }"#;
        expect_global_json_version(
            global_json,
            Some(&["8.0.404", "9.0.100-rc.1.24452.12"]),
            "8.0.404",
        )
    }

    #[test]
    fn roll_forward_falls_back_to_pinned_when_list_sdks_unavailable_or_empty() -> io::Result<()> {
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "latestFeature" } }"#;
        expect_global_json_version(global_json, None, "8.0.100")?;

        let workspace = create_workspace(false)?;
        touch_path(&workspace, "global.json", Some(global_json))?;
        expect_output_with_sdks(
            workspace.path(),
            Some(CommandOutput {
                stdout: String::new(),
                stderr: String::new(),
            }),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v8.0.100 ")
            )),
        );
        expect_output_with_sdks(
            workspace.path(),
            Some(CommandOutput {
                stdout: "invalid output without bracket".to_string(),
                stderr: String::new(),
            }),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v8.0.100 ")
            )),
        );
        workspace.close()
    }

    #[test]
    fn roll_forward_falls_back_for_unparsable_version_or_unknown_policy() -> io::Result<()> {
        let non_semver = r#"{ "sdk": { "version": "8.0" } }"#;
        expect_global_json_version(non_semver, Some(&["8.0.404"]), "8.0")?;

        let unknown_policy =
            r#"{ "sdk": { "version": "8.0.100", "rollForward": "futurePolicy" } }"#;
        expect_global_json_version(unknown_policy, Some(&["8.0.404"]), "8.0.100")?;

        let unknown_policy_without_version = r#"{ "sdk": { "rollForward": "futurePolicy" } }"#;
        expect_global_json_version(
            unknown_policy_without_version,
            Some(&["8.0.404"]),
            "8.0.404",
        )
    }

    #[test]
    fn roll_forward_applies_to_nearby_parent_global_json() -> io::Result<()> {
        let workspace = create_workspace(true)?;
        let global_json = r#"{ "sdk": { "version": "8.0.100", "rollForward": "latestFeature" } }"#;
        let csproj = make_csproj_with_tfm("TargetFramework", "net8.0");
        touch_path(&workspace, "global.json", Some(global_json))?;
        touch_path(&workspace, "src/app/app.csproj", Some(&csproj))?;
        expect_output_with_sdks(
            &workspace.path().join("src/app"),
            sdks_output(&["8.0.100", "8.0.404", "9.0.100"]),
            Some(format!(
                "via {}",
                Color::Blue.bold().paint(".NET v8.0.404 🎯 net8.0 ")
            )),
        );
        workspace.close()
    }
}
