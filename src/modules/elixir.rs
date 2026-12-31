use super::{Context, Module, ModuleConfig};

use crate::configs::elixir::ElixirConfig;
use crate::formatter::StringFormatter;

use crate::formatter::VersionFormatter;
use std::sync::LazyLock;

/// Create a module with the current Elixir version
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("elixir");
    let config = ElixirConfig::try_load(module.config);

    let is_elixir_project = context
        .try_begin_scan()?
        .set_files(&config.detect_files)
        .set_extensions(&config.detect_extensions)
        .set_folders(&config.detect_folders)
        .is_match();

    if !is_elixir_project {
        return None;
    }

    let full_versions = LazyLock::new(|| get_elixir_version(context));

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
            .map_pair(
                ("version", || {
                    let elixir_version = get_elixir_short_version(context).or_else(|| {
                        full_versions
                            .as_ref()
                            .map(|(_, elixir_version)| elixir_version.clone())
                    })?;
                    VersionFormatter::format_module_version(
                        module.get_name(),
                        &elixir_version,
                        config.version_format,
                    )
                }),
                ("otp_version", || {
                    full_versions
                        .as_ref()
                        .map(|(otp_version, _)| otp_version.clone())
                }),
            )
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `elixir`:\n{error}");
            return None;
        }
    });

    Some(module)
}

fn get_elixir_short_version(context: &Context) -> Option<String> {
    let output = context
        .command("elixir")
        .arg("--short-version")
        .in_empty_dir()
        .run()
        .ok()?
        .stdout;
    let version = output.trim();
    if version.is_empty() || version.contains(char::is_whitespace) {
        return None;
    }

    Some(version.to_string())
}

fn get_elixir_version(context: &Context) -> Option<(String, String)> {
    let output = context
        .command("elixir")
        .arg("--version")
        .in_empty_dir()
        .run()
        .ok()?
        .stdout;

    parse_elixir_version(&output)
}

fn parse_elixir_version(version: &str) -> Option<(String, String)> {
    let mut lines = version.lines();
    // split line into ["Erlang/OTP", "22", "[erts-10.5]", ...], take "22"
    let otp_version = lines.next()?.split_whitespace().nth(1)?;
    // skip empty line
    let _ = lines.next()?;
    // split line into ["Elixir", "1.10", "(compiled", ...], take "1.10"
    let elixir_version = lines.next()?.split_whitespace().nth(1)?;

    Some((otp_version.to_string(), elixir_version.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test::ModuleRenderer;
    use nu_ansi_term::Color;
    use std::fs::File;
    use std::io;

    #[test]
    fn test_parse_elixir_version() {
        let stable_input = "\
Erlang/OTP 23 [erts-11.1.7] [source] [64-bit] [smp:4:4] [ds:4:4:10] [async-threads:1]

Elixir 1.11.3 (compiled with Erlang/OTP 21)
";
        let rc_input = "\
Erlang/OTP 23 [erts-11.1.7] [source] [64-bit] [smp:4:4] [ds:4:4:10] [async-threads:1]

Elixir 1.12.0-rc.0 (31d2b99) (compiled with Erlang/OTP 21)
";
        let dev_input = "\
Erlang/OTP 23 [erts-11.1.7] [source] [64-bit] [smp:8:8] [ds:8:8:10] [async-threads:1]

Elixir 1.13.0-dev (compiled with Erlang/OTP 23)
";
        assert_eq!(
            parse_elixir_version(stable_input),
            Some(("23".to_string(), "1.11.3".to_string()))
        );
        assert_eq!(
            parse_elixir_version(rc_input),
            Some(("23".to_string(), "1.12.0-rc.0".to_string()))
        );
        assert_eq!(
            parse_elixir_version(dev_input),
            Some(("23".to_string(), "1.13.0-dev".to_string()))
        );
    }

    #[test]
    fn test_without_mix_file() -> io::Result<()> {
        let dir = tempfile::tempdir()?;

        let expected = None;
        let output = ModuleRenderer::new("elixir").path(dir.path()).collect();

        assert_eq!(output, expected);

        dir.close()
    }

    #[test]
    fn test_with_mix_file() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("mix.exs"))?.sync_all()?;

        let expected = Some(format!("via {}", Color::Purple.bold().paint("💧 v1.10 ")));
        let output = ModuleRenderer::new("elixir").path(dir.path()).collect();

        assert_eq!(output, expected);

        dir.close()
    }

    #[test]
    fn test_with_mix_file_and_otp_version() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("mix.exs"))?.sync_all()?;

        let expected = Some(format!(
            "via {}",
            Color::Purple.bold().paint("💧 v1.12 (OTP 22) ")
        ));
        let output = ModuleRenderer::new("elixir")
            .cmd(
                "elixir --short-version",
                Some(crate::utils::CommandOutput {
                    stdout: "1.12\n".into(),
                    stderr: String::new(),
                }),
            )
            .config(toml::toml! {
                [elixir]
                format = "via [$symbol($version \\(OTP $otp_version\\) )]($style)"
            })
            .path(dir.path())
            .collect();

        assert_eq!(output, expected);

        dir.close()
    }

    #[test]
    fn test_with_mix_file_short_version_fallback() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("mix.exs"))?.sync_all()?;

        let expected = Some(format!("via {}", Color::Purple.bold().paint("💧 v1.10 ")));
        let output = ModuleRenderer::new("elixir")
            .cmd("elixir --short-version", None)
            .path(dir.path())
            .collect();

        assert_eq!(output, expected);

        dir.close()
    }
}
