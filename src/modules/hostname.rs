use super::utils::format;
use super::{Context, Module};

use crate::config::ModuleConfig;
use crate::configs::hostname::HostnameConfig;
use crate::formatter::StringFormatter;

use whoami::hostname;

/// Creates a module with the system hostname
///
/// Will display the hostname if all of the following criteria are met:
///     - `hostname.disabled` is absent or false
///     - `hostname.ssh_only` is false OR the user is currently connected as an SSH session (`$SSH_CONNECTION`, `$SSH_CLIENT`, `$SSH_TTY`)
///     - `hostname.ssh_only` is false AND `hostname.detect_env_vars` is either empty or contains a defined environment variable
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("hostname");
    let config: HostnameConfig = HostnameConfig::try_load(module.config);

    let is_ssh = context.is_ssh_session();
    if (config.ssh_only && !is_ssh) || !context.detect_env_vars(&config.detect_env_vars) {
        return None;
    }

    let host = hostname()
        .inspect_err(|e| log::warn!("Failed to get hostname: {e}"))
        .ok()?;

    let mut host = trim_hostname(&host, config.trim_at.as_slice());

    if let Some(&alias) = config.aliases.get(host) {
        host = alias;
    }

    let parsed = StringFormatter::new(config.format).and_then(|formatter| {
        formatter
            .map_style(|variable| match variable {
                "style" => Some(Ok(config.style)),
                _ => None,
            })
            .map(|variable| match variable {
                "hostname" => Some(Ok(host)),
                _ => None,
            })
            .map_variables_to_segments(|variable| match variable {
                "ssh_symbol" if is_ssh => Some(format::styled(
                    config.ssh_symbol,
                    config.style,
                    context,
                    |variable| (variable == "hostname").then(|| host.to_owned()),
                )),
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `hostname`:\n{error}");
            return None;
        }
    });

    Some(module)
}

/// Cuts `host` off at the earliest occurrence of any non-empty string in `trim_at`.
fn trim_hostname<'a>(host: &'a str, trim_at: &[&str]) -> &'a str {
    trim_at
        .iter()
        .filter(|pattern| !pattern.is_empty())
        .filter_map(|pattern| host.find(pattern))
        .min()
        .map_or(host, |index| &host[..index])
}

#[cfg(test)]
mod tests {
    use super::{HostnameConfig, hostname, trim_hostname};
    use crate::config::ModuleConfig;
    use crate::test::ModuleRenderer;
    use nu_ansi_term::{Color, Style};
    use unicode_segmentation::UnicodeSegmentation;

    macro_rules! get_hostname {
        () => {
            if let Ok(hostname) = hostname() {
                hostname
            } else {
                println!(
                    "hostname was not tested because gethostname failed! \
                     This could be caused by your hostname containing invalid UTF."
                );
                return;
            }
        };
    }

    #[test]
    fn ssh_only_false_with_empty_detect_env_vars() {
        let hostname = get_hostname!();
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = false
                trim_at = ""
                detect_env_vars = []
            })
            .collect();

        let expected = Some(format!("{} in ", style().paint(hostname)));
        assert_eq!(expected, actual);
    }

    #[test]
    fn ssh_only_false_with_matching_negated_env_var() {
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = false
                trim_at = ""
                detect_env_vars = ["!NEGATED"]
            })
            .env("NEGATED", "true")
            .collect();
        let expected = None;

        assert_eq!(expected, actual);
    }

    #[test]
    fn ssh_only_false_with_only_negated_env_vars() {
        let hostname = get_hostname!();
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = false
                trim_at = ""
                detect_env_vars = ["!NEGATED_ONE", "!NEGATED_TWO", "!NEGATED_THREE"]
            })
            .collect();

        let expected = Some(format!("{} in ", style().paint(hostname)));
        assert_eq!(expected, actual);
    }

    #[test]
    fn ssh_only_false_with_matching_env_var() {
        let hostname = get_hostname!();
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = false
                trim_at = ""
                detect_env_vars = ["FORCE_HOSTNAME"]
            })
            .env("FORCE_HOSTNAME", "true")
            .collect();

        let expected = Some(format!("{} in ", style().paint(hostname)));
        assert_eq!(expected, actual);
    }

    #[test]
    fn ssh_only_false_without_matching_env_vars() {
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = false
                trim_at = ""
                detect_env_vars = ["FORCE_HOSTNAME", "!NEGATED"]
            })
            .collect();
        let expected = None;

        assert_eq!(expected, actual);
    }

    #[test]
    fn ssh_only_false_ssh() {
        let hostname = get_hostname!();
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = false
                trim_at = ""
            })
            .collect();
        let expected = Some(format!("{} in ", style().paint(hostname)));

        assert_eq!(expected, actual);
    }

    #[test]
    fn no_ssh() {
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = true
            })
            .collect();
        let expected = None;

        assert_eq!(expected, actual);
    }

    #[test]
    fn conditional_ssh_symbol() {
        let hostname = get_hostname!();
        for (ssh, expected) in [
            (true, format!("via SSH {hostname}")),
            (false, hostname.clone()),
        ] {
            let mut renderer = ModuleRenderer::new("hostname").config(toml::toml! {
                [hostname]
                ssh_only = false
                trim_at = ""
                ssh_symbol = "SSH"
                format = "(via $ssh_symbol )$hostname"
            });
            if ssh {
                renderer = renderer.env("SSH_CONNECTION", "something");
            }
            assert_eq!(Some(expected), renderer.collect(), "ssh: {ssh}");
        }
    }

    #[test]
    fn conditional_ssh_symbol_with_variable() {
        let hostname = get_hostname!();
        let expected = Some(format!("@{hostname} "));
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = true
                trim_at = ""
                ssh_symbol = "@$hostname"
                format = "($ssh_symbol) "
            })
            .env("SSH_CONNECTION", "something")
            .collect();
        assert_eq!(expected, actual);
    }

    #[test]
    fn ssh_connection() {
        let hostname = get_hostname!();
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = true
                trim_at = ""
            })
            .env("SSH_CONNECTION", "something")
            .collect();
        let expected = Some(format!(
            "{} in ",
            style().paint("🌐 ".to_owned() + hostname.as_str())
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn ssh_client() {
        let hostname = get_hostname!();
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = true
                trim_at = ""
            })
            .env("SSH_CLIENT", "192.168.0.50 12345 67")
            .collect();
        let expected = Some(format!(
            "{} in ",
            style().paint("🌐 ".to_owned() + hostname.as_str())
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn ssh_tty() {
        let hostname = get_hostname!();
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = true
                trim_at = ""
            })
            .env("SSH_TTY", "dev/pts/0")
            .collect();
        let expected = Some(format!(
            "{} in ",
            style().paint("🌐 ".to_owned() + hostname.as_str())
        ));

        assert_eq!(expected, actual);
    }

    #[test]
    fn no_trim_at() {
        let hostname = get_hostname!();
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = false
                trim_at = ""
            })
            .collect();
        let expected = Some(format!("{} in ", style().paint(hostname)));

        assert_eq!(expected, actual);
    }

    #[test]
    fn trim_at() {
        let hostname = get_hostname!();
        let mut hostname_iter = hostname.graphemes(true);
        let remainder = hostname_iter.next().unwrap_or_default();
        let trim_at = hostname_iter.collect::<String>();
        let actual = ModuleRenderer::new("hostname")
            .config(toml::toml! {
                [hostname]
                ssh_only = false
                trim_at = trim_at
            })
            .collect();
        let expected = Some(format!("{} in ", style().paint(remainder)));

        assert_eq!(expected, actual);
    }

    #[test]
    fn test_alias() {
        let hostname = get_hostname!();
        let mut toml_config = toml::toml!(
            [hostname]
            ssh_only = false
            trim_at = ""
            aliases = {}
        );
        toml_config["hostname"]["aliases"]
            .as_table_mut()
            .unwrap()
            .insert(hostname, toml::Value::String("homeworld".to_string()));
        let actual = ModuleRenderer::new("hostname")
            .config(toml_config)
            .collect();

        let expected = Some(format!("{} in ", style().paint("homeworld")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_alias_with_trim_at() {
        let hostname = get_hostname!();

        let mut hostname_iter = hostname.graphemes(true);
        let remainder = hostname_iter.next().unwrap_or_default();
        let trim_at = hostname_iter.collect::<String>();

        // Trimmed hostname needs to be non-empty
        if remainder.is_empty() {
            log::warn!("Skipping test_alias_with_trim_at because hostname is too short");
            return;
        }
        let mut toml_config = toml::toml!(
            [hostname]
            ssh_only = false
            trim_at = trim_at
            aliases = {}
        );
        toml_config["hostname"]["aliases"]
            .as_table_mut()
            .unwrap()
            .insert(remainder.to_string(), toml::Value::String("🌍".to_string()));
        let actual = ModuleRenderer::new("hostname")
            .config(toml_config)
            .collect();

        let expected = Some(format!("{} in ", style().paint("🌍")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn trim_hostname_single() {
        assert_eq!(trim_hostname("host.example.com", &["."]), "host");
        assert_eq!(
            trim_hostname("host.dc1.example.net", &[".example.net"]),
            "host.dc1"
        );
        assert_eq!(
            trim_hostname("host.example.com", &[".nope"]),
            "host.example.com"
        );
    }

    #[test]
    fn trim_hostname_multiple() {
        let trim_at = [".example.com", ".corp.example.net"];
        assert_eq!(
            trim_hostname("box1.dc1.corp.example.net", &trim_at),
            "box1.dc1"
        );
        assert_eq!(trim_hostname("box2.dc2.example.com", &trim_at), "box2.dc2");
        assert_eq!(trim_hostname("laptop.local", &trim_at), "laptop.local");
    }

    #[test]
    fn trim_hostname_earliest_match_wins() {
        // Order in the list doesn't matter; the match closest to the start is used.
        assert_eq!(trim_hostname("a.b.c.d", &[".c", ".b"]), "a");
        assert_eq!(trim_hostname("a.b.c.d", &[".b", ".c"]), "a");
    }

    #[test]
    fn trim_hostname_empty_disables() {
        assert_eq!(trim_hostname("host.example.com", &[]), "host.example.com");
        assert_eq!(trim_hostname("host.example.com", &[""]), "host.example.com");
        assert_eq!(trim_hostname("host.example.com", &["", ".example"]), "host");
    }

    #[test]
    fn trim_at_list_config() {
        let config = toml::toml! {
            trim_at = [".example.com", ".corp.example.net"]
        };
        let config = HostnameConfig::from_config(&config).unwrap();

        assert_eq!(
            config.trim_at.as_slice(),
            [".example.com", ".corp.example.net"]
        );
        assert_eq!(
            trim_hostname("box.corp.example.net", config.trim_at.as_slice()),
            "box"
        );
    }

    #[test]
    fn trim_at_config_serialization() {
        let default_config = toml::Value::try_from(HostnameConfig::default()).unwrap();
        assert_eq!(default_config["trim_at"].as_str(), Some("."));

        for config in [
            toml::toml! { trim_at = "" },
            toml::toml! { trim_at = [] },
            toml::toml! { trim_at = [".example.com", ".corp.example.net"] },
        ] {
            let parsed = HostnameConfig::from_config(&config).unwrap();
            let serialized = toml::Value::try_from(parsed).unwrap();
            assert_eq!(serialized["trim_at"], config["trim_at"]);
        }
    }

    fn style() -> Style {
        Color::Green.bold().dimmed()
    }
}
