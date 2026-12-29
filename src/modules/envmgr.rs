use std::path::PathBuf;

use super::{Context, Module};

use crate::formatter::StringFormatter;
use crate::utils::{read_file, xdg_dir_from_env_os};

/// The file in the envmgr home holding `<name> <access>` of the current config server
const CURRENT_SERVER_FILE: &str = "config-server.current";

/// Creates a module with the active envmgr profile and config server
///
/// Shows names only, and starts no process: the profile comes from
/// `ENVMGR_PROFILE`, and the config server from `ENVMGR_CONFIG_SERVER`, else
/// `ENVMGR_CONFIG_URL` (shown as `env-url`, never the URL itself), else the
/// current server file in the envmgr home. Only that file tells write access.
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("envmgr");
    let config = &*context.config.typed.envmgr;

    if config.disabled {
        return None;
    }

    let profile = context
        .get_env("ENVMGR_PROFILE")
        .and_then(|name| filter_name(&name));
    let (server, write) = config_server(context);

    if profile.is_none() && server.is_none() {
        return None;
    }

    let parsed = StringFormatter::new(&config.format).and_then(|formatter| {
        formatter
            .map_style(|variable| match variable {
                "style" => Some(Ok(config.style.as_ref())),
                "server_style" if write => Some(Ok(config.write_style.as_ref())),
                "server_style" => Some(Ok(config.style.as_ref())),
                _ => None,
            })
            .map(|variable| match variable {
                "profile" => profile.as_deref().map(Ok),
                "server" => server.as_deref().map(Ok),
                "write_symbol" => write.then_some(config.write_symbol.as_ref()).map(Ok),
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `envmgr`:\n{error}");
            return None;
        }
    });

    Some(module)
}

/// Returns the name of the config server and whether it has write access
fn config_server(context: &Context) -> (Option<String>, bool) {
    let is_set = |key| context.get_env(key).filter(|value| !value.is_empty());

    if let Some(name) = is_set("ENVMGR_CONFIG_SERVER") {
        return (filter_name(&name), false);
    }
    if is_set("ENVMGR_CONFIG_URL").is_some() {
        return (Some("env-url".to_string()), false);
    }

    let Some(contents) =
        envmgr_home(context).and_then(|home| read_file(home.join(CURRENT_SERVER_FILE)).ok())
    else {
        return (None, false);
    };
    let mut words = contents
        .lines()
        .next()
        .unwrap_or_default()
        .split_ascii_whitespace();
    let server = words.next().and_then(filter_name);
    let write = server.is_some() && words.next() == Some("write");

    (server, write)
}

/// Finds the envmgr home directory the same way envmgr does
fn envmgr_home(context: &Context) -> Option<PathBuf> {
    if let Some(home) = context
        .get_env_os("ENVMGR_HOME")
        .filter(|home| !home.is_empty())
    {
        return Some(PathBuf::from(home));
    }

    let config_dir = if cfg!(windows) {
        PathBuf::from(
            context
                .get_env_os("APPDATA")
                .filter(|dir| !dir.is_empty())?,
        )
    } else if cfg!(target_os = "macos") {
        context.get_home()?.join("Library/Application Support")
    } else {
        match xdg_dir_from_env_os(context.get_env_os("XDG_CONFIG_HOME")) {
            Some(dir) => dir,
            None => context.get_home()?.join(".config"),
        }
    };

    Some(config_dir.join("envmgr"))
}

/// Keeps only the characters envmgr shows in a prompt, so that a name can
/// never carry anything else into the terminal
fn filter_name(name: &str) -> Option<String> {
    let name: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .collect();

    (!name.is_empty()).then_some(name)
}

#[cfg(test)]
mod tests {
    use crate::test::ModuleRenderer;
    use nu_ansi_term::Color;
    use std::fs;
    use std::io::{self, Write};
    use std::path::Path;

    fn write_current_server(home: &Path, contents: &str) -> io::Result<()> {
        fs::create_dir_all(home)?;
        let mut file = fs::File::create(home.join(super::CURRENT_SERVER_FILE))?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()
    }

    fn renderer(home: &Path) -> ModuleRenderer<'static> {
        ModuleRenderer::new("envmgr").env("ENVMGR_HOME", home.to_str().unwrap())
    }

    fn yellow(text: &str) -> String {
        format!("{} ", Color::Yellow.bold().paint(text))
    }

    fn red(text: &str) -> String {
        format!("{} ", Color::Red.bold().paint(text))
    }

    #[test]
    fn nothing_to_show() -> io::Result<()> {
        let dir = tempfile::tempdir()?;

        assert_eq!(None, renderer(dir.path()).collect());

        dir.close()
    }

    #[test]
    fn profile_only() -> io::Result<()> {
        let dir = tempfile::tempdir()?;

        let actual = renderer(dir.path()).env("ENVMGR_PROFILE", "dev").collect();

        assert_eq!(Some(yellow("envmgr:dev")), actual);
        dir.close()
    }

    #[test]
    fn server_with_read_access() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_current_server(dir.path(), "home read\n")?;

        let actual = renderer(dir.path()).collect();

        assert_eq!(Some(yellow("cfg:home")), actual);
        dir.close()
    }

    #[test]
    fn profile_and_server_with_write_access() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_current_server(dir.path(), "home-admin write\r\n")?;

        let actual = renderer(dir.path()).env("ENVMGR_PROFILE", "dev").collect();

        let expected = format!("{}{}", yellow("envmgr:dev"), red("cfg:home-admin!"));
        assert_eq!(Some(expected), actual);
        dir.close()
    }

    #[test]
    fn only_the_first_line_is_read() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_current_server(dir.path(), "home\nwrite\n")?;

        let actual = renderer(dir.path()).collect();

        assert_eq!(Some(yellow("cfg:home")), actual);
        dir.close()
    }

    #[test]
    fn server_variable_wins_over_url_and_file() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_current_server(dir.path(), "home write\n")?;

        let actual = renderer(dir.path())
            .env("ENVMGR_CONFIG_SERVER", "work")
            .env("ENVMGR_CONFIG_URL", "https://config.example.com")
            .collect();

        assert_eq!(Some(yellow("cfg:work")), actual);
        dir.close()
    }

    #[test]
    fn url_is_never_shown() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_current_server(dir.path(), "home write\n")?;

        let actual = renderer(dir.path())
            .env("ENVMGR_CONFIG_URL", "https://key@config.example.com")
            .collect();

        assert_eq!(Some(yellow("cfg:env-url")), actual);
        dir.close()
    }

    #[test]
    fn names_are_filtered() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_current_server(dir.path(), "ho\x1b[31mme$(x) write\n")?;

        let actual = renderer(dir.path())
            .env("ENVMGR_PROFILE", "d e\x07v_1.a-b;é")
            .collect();

        let expected = format!("{}{}", yellow("envmgr:dev_1.a-b"), red("cfg:ho31mmex!"));
        assert_eq!(Some(expected), actual);
        dir.close()
    }

    #[test]
    fn hidden_when_filtering_leaves_nothing() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_current_server(dir.path(), "\n")?;

        let actual = renderer(dir.path()).env("ENVMGR_PROFILE", "$()").collect();

        assert_eq!(None, actual);
        dir.close()
    }

    #[test]
    fn default_home() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().to_str().unwrap();
        let (key, config_dir) = if cfg!(windows) {
            ("APPDATA", dir.path().to_path_buf())
        } else if cfg!(target_os = "macos") {
            ("HOME", dir.path().join("Library/Application Support"))
        } else {
            ("XDG_CONFIG_HOME", dir.path().to_path_buf())
        };
        write_current_server(&config_dir.join("envmgr"), "home read\n")?;

        let actual = ModuleRenderer::new("envmgr").env(key, path).collect();

        assert_eq!(Some(yellow("cfg:home")), actual);
        dir.close()
    }

    #[test]
    fn custom_config() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        write_current_server(dir.path(), "home write\n")?;

        let actual = renderer(dir.path())
            .config(toml::toml! {
                [envmgr]
                write_style = "green"
                write_symbol = "(rw)"
            })
            .collect();

        let expected = format!("{} ", Color::Green.paint("cfg:home(rw)"));
        assert_eq!(Some(expected), actual);
        dir.close()
    }

    #[test]
    fn disabled() -> io::Result<()> {
        let dir = tempfile::tempdir()?;

        let actual = renderer(dir.path())
            .env("ENVMGR_PROFILE", "dev")
            .config(toml::toml! {
                [envmgr]
                disabled = true
            })
            .collect();

        assert_eq!(None, actual);
        dir.close()
    }
}
