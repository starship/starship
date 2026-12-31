use super::{Context, Module, ModuleConfig};

use crate::configs::via::ViaConfig;
use crate::formatter::StringFormatter;
use crate::modules;

/// Toolchain version modules whose default format starts with a `via ` prefix.
///
/// Keep this in sync with the toolchain section of `PROMPT_ORDER`.
const TOOLCHAIN_MODULES: &[&str] = &[
    "bun",
    "c",
    "cmake",
    "cobol",
    "cpp",
    "daml",
    "dart",
    "deno",
    "dotnet",
    "elixir",
    "elm",
    "erlang",
    "fennel",
    "fortran",
    "gleam",
    "golang",
    "gradle",
    "haskell",
    "haxe",
    "helm",
    "java",
    "julia",
    "kotlin",
    "lua",
    "maven",
    "mojo",
    "nim",
    "nodejs",
    "ocaml",
    "odin",
    "opa",
    "perl",
    "php",
    "pulumi",
    "purescript",
    "python",
    "quarto",
    "raku",
    "rlang",
    "red",
    "ruby",
    "rust",
    "scala",
    "solidity",
    "swift",
    "terraform",
    "typst",
    "vlang",
    "vagrant",
    "xmake",
    "zig",
];

/// Creates a single shared `via` prefix for all detected toolchain modules.
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("via");
    let config = ViaConfig::try_load(module.config);

    if config.disabled {
        return None;
    }

    let tool_detected = TOOLCHAIN_MODULES.iter().any(|module| {
        !context.is_module_disabled_in_config(module)
            && modules::handle(module, context).is_some_and(|module| !module.is_empty())
    });

    if !tool_detected {
        return None;
    }

    let parsed = StringFormatter::new(config.format).and_then(|formatter| {
        formatter
            .map_style(|variable| match variable {
                "style" => Some(Ok(config.style)),
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::error!("Error in module `via`:\n{error}");
            return None;
        }
    });

    Some(module)
}

#[cfg(test)]
mod tests {
    use crate::test::ModuleRenderer;
    use std::fs::File;
    use std::io;

    fn via_config() -> toml::Table {
        toml::toml! {
            [via]
            disabled = false
        }
    }

    #[test]
    fn no_toolchain_detected() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let actual = ModuleRenderer::new("via")
            .config(via_config())
            .path(dir.path())
            .collect();
        assert_eq!(None, actual);
        dir.close()
    }

    #[test]
    fn toolchain_detected() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("package.json"))?.sync_all()?;

        let actual = ModuleRenderer::new("via")
            .config(via_config())
            .path(dir.path())
            .collect();
        assert_eq!(Some("via ".to_string()), actual);
        dir.close()
    }

    #[test]
    fn disabled_by_default() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("package.json"))?.sync_all()?;

        let actual = ModuleRenderer::new("via").path(dir.path()).collect();
        assert_eq!(None, actual);
        dir.close()
    }

    #[test]
    fn toolchain_disabled_in_config() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        File::create(dir.path().join("package.json"))?.sync_all()?;

        let config = toml::toml! {
            [via]
            disabled = false

            [nodejs]
            disabled = true
        };

        let actual = ModuleRenderer::new("via")
            .config(config)
            .path(dir.path())
            .collect();
        assert_eq!(None, actual);
        dir.close()
    }
}
