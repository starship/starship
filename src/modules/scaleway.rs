use std::collections::HashMap;
use std::path::PathBuf;

use serde::Deserialize;

use crate::config::ModuleConfig;
use crate::configs::scaleway::ScalewayConfig;
use crate::context::Context;
use crate::formatter::StringFormatter;
use crate::module::Module;

/// Settings shared between the Scaleway config root and each named profile.
#[derive(Default, Deserialize)]
#[serde(default)]
struct ScwSettings {
    access_key: Option<String>,
    secret_key: Option<String>,
    default_organization_id: Option<String>,
    default_project_id: Option<String>,
    default_region: Option<String>,
    default_zone: Option<String>,
    api_url: Option<String>,
    apiurl: Option<String>,
}

impl ScwSettings {
    /// Overlay fields present in an active profile on top of the root settings.
    fn overlay(&mut self, profile: Self) {
        self.access_key = profile.access_key.or(self.access_key.take());
        self.secret_key = profile.secret_key.or(self.secret_key.take());
        self.default_organization_id = profile
            .default_organization_id
            .or(self.default_organization_id.take());
        self.default_project_id = profile
            .default_project_id
            .or(self.default_project_id.take());
        self.default_region = profile.default_region.or(self.default_region.take());
        self.default_zone = profile.default_zone.or(self.default_zone.take());
        self.api_url = profile.api_url.or(self.api_url.take());
        self.apiurl = profile.apiurl.or(self.apiurl.take());
    }
}

/// Raw Scaleway config file structure.
#[derive(Default, Deserialize)]
#[serde(default)]
struct ScwConfigYaml {
    #[serde(flatten)]
    settings: ScwSettings,
    active_profile: Option<String>,
    profile: Option<String>,
    profiles: Option<HashMap<String, Option<ScwSettings>>>,
}

/// Values resolved from the Scaleway config file.
struct ScwConfigFile {
    /// Root settings overlaid with the active profile's settings.
    values: ScwSettings,
    /// The resolved active profile name, if any.
    profile: Option<String>,
}

/// Locate the Scaleway config file, following the scaleway SDK precedence:
/// `$SCW_CONFIG_PATH` > `$XDG_CONFIG_HOME/scw/config.{yaml,yml}` > `$HOME/.config/scw/config.{yaml,yml}`.
fn config_path(context: &Context) -> Option<PathBuf> {
    if let Some(path) = context.get_env("SCW_CONFIG_PATH") {
        return Some(PathBuf::from(path));
    }
    let config_home = context
        .get_env("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| context.get_home().map(|home| home.join(".config")))?;
    ["config.yaml", "config.yml"]
        .iter()
        .map(|file| config_home.join("scw").join(file))
        .find(|path| path.exists())
}

/// Load the config file, overlaying the active profile's settings on top of the
/// root settings. The active profile is `$SCW_PROFILE` if set, otherwise the
/// `active_profile` (or legacy `profile`) key of the config file.
fn read_config_file(context: &Context, profile_env: Option<&str>) -> Option<ScwConfigFile> {
    let path = config_path(context)?;
    let content = crate::utils::read_file(&path).ok()?;
    let raw: ScwConfigYaml = serde_saphyr::from_str(&content).ok()?;

    let mut values = raw.settings;
    let profile = profile_env
        .map(ToOwned::to_owned)
        .or(raw.active_profile)
        .or(raw.profile);

    if let Some(name) = &profile
        && let Some(active_profile) = raw
            .profiles
            .and_then(|mut profiles| profiles.remove(name))
            .flatten()
    {
        values.overlay(active_profile);
    }

    Some(ScwConfigFile { values, profile })
}

/// Creates a module for displaying the current Scaleway configuration.
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("scaleway");
    let config: ScalewayConfig = ScalewayConfig::try_load(module.config);

    if config.disabled {
        return None;
    }

    let profile_env = context
        .get_env("SCW_PROFILE")
        .filter(|profile| !profile.is_empty());
    let file = read_config_file(context, profile_env.as_deref()).unwrap_or_else(|| ScwConfigFile {
        values: ScwSettings::default(),
        profile: profile_env,
    });

    // Environment variable names are derived from the Scaleway config file keys
    // (`default_region` -> `SCW_DEFAULT_REGION`); env vars override the file.
    let resolve = |env_var: &str, file_value: Option<String>| -> Option<String> {
        context.get_env(env_var).or(file_value)
    };
    let access_key = resolve("SCW_ACCESS_KEY", file.values.access_key);
    let secret_key = resolve("SCW_SECRET_KEY", file.values.secret_key);
    let organization = resolve(
        "SCW_DEFAULT_ORGANIZATION_ID",
        file.values.default_organization_id,
    );
    let project = resolve("SCW_DEFAULT_PROJECT_ID", file.values.default_project_id);
    let region = resolve("SCW_DEFAULT_REGION", file.values.default_region);
    let zone = resolve("SCW_DEFAULT_ZONE", file.values.default_zone);
    // The generated config writes `apiurl` at the root, profiles use `api_url`.
    let api_url = resolve("SCW_API_URL", file.values.api_url).or(file.values.apiurl);
    let profile = file.profile;

    let has_credentials = access_key.is_some() && secret_key.is_some();
    let has_config = organization.is_some()
        || project.is_some()
        || region.is_some()
        || zone.is_some()
        || profile.is_some()
        || api_url.is_some();

    // Display when there is a configuration to show, as long as credentials are
    // available (or `force_display` is set).
    if !has_config || (!config.force_display && !has_credentials) {
        return None;
    }

    // Apply aliases so raw values can be shown as friendly names or emojis.
    let aliased = |value: String, aliases: &HashMap<String, &str>| {
        aliases
            .get(&value)
            .map(ToString::to_string)
            .unwrap_or(value)
    };
    let organization = organization.map(|v| aliased(v, &config.organization_aliases));
    let project = project.map(|v| aliased(v, &config.project_aliases));
    let region = region.map(|v| aliased(v, &config.region_aliases));
    let zone = zone.map(|v| aliased(v, &config.zone_aliases));
    let api_url = api_url.map(|v| aliased(v, &config.api_url_aliases));

    let parsed = StringFormatter::new(config.format).and_then(|formatter| {
        formatter
            .map_meta(|variable, _| match variable {
                "symbol" => Some(config.symbol),
                _ => None,
            })
            .map_style(|variable| match variable {
                "style" => Some(Ok(config.style)),
                _ => None,
            })
            .map(|variable| match variable {
                "organization" => organization.as_ref().map(Ok),
                "project" => project.as_ref().map(Ok),
                "zone" => zone.as_ref().map(Ok),
                "region" => region.as_ref().map(Ok),
                "profile" => profile.as_ref().map(Ok),
                "api_url" => api_url.as_ref().map(Ok),
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `scaleway`: \n{error}");
            return None;
        }
    });

    Some(module)
}

#[cfg(test)]
mod tests {
    use crate::test::ModuleRenderer;
    use nu_ansi_term::Color;
    use std::fs;
    use std::io;
    use std::io::Write;

    fn project_id() -> &'static str {
        "11111111-1111-1111-1111-111111111111"
    }

    #[test]
    fn no_configuration() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        assert_eq!(None, module_renderer.collect());
        dir.close()
    }

    #[test]
    fn disabled() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let actual = module_renderer
            .env("SCW_PROFILE", "production")
            .config(toml::toml! {
                [scaleway]
                disabled = true
            })
            .collect();
        assert_eq!(None, actual);
        dir.close()
    }

    #[test]
    fn profile_env() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let actual = module_renderer
            .env("SCW_PROFILE", "production")
            .env("SCW_ACCESS_KEY", "dummy")
            .env("SCW_SECRET_KEY", "dummy")
            .config(toml::toml! {
                [scaleway]
                disabled = false
            })
            .collect();
        let expected = Some(format!("on {}", Color::Purple.paint("☁️  production ")));
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn profile_env_without_credentials() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let actual = module_renderer
            .env("SCW_PROFILE", "production")
            .config(toml::toml! {
                [scaleway]
                disabled = false
            })
            .collect();
        assert_eq!(None, actual);
        dir.close()
    }

    #[test]
    fn project_env() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let actual = module_renderer
            .env("SCW_DEFAULT_PROJECT_ID", project_id())
            .env("SCW_ACCESS_KEY", "dummy")
            .env("SCW_SECRET_KEY", "dummy")
            .config(toml::toml! {
                [scaleway]
                disabled = false
                format = "on [$symbol($project )]($style)"
            })
            .collect();
        let expected = Some(format!(
            "on {}",
            Color::Purple.paint(format!("☁️  {} ", project_id()))
        ));
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn zone_env() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let actual = module_renderer
            .env("SCW_DEFAULT_ZONE", "fr-par-1")
            .env("SCW_ACCESS_KEY", "dummy")
            .env("SCW_SECRET_KEY", "dummy")
            .config(toml::toml! {
                [scaleway]
                disabled = false
            })
            .collect();
        let expected = Some(format!("on {}", Color::Purple.paint("☁️  (fr-par-1) ")));
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn zone_and_region_emoji_aliases() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let actual = module_renderer
            .env("SCW_DEFAULT_ZONE", "fr-par-1")
            .env("SCW_DEFAULT_REGION", "fr-par")
            .env("SCW_ACCESS_KEY", "dummy")
            .env("SCW_SECRET_KEY", "dummy")
            .config(toml::toml! {
                [scaleway]
                disabled = false
                format = "on [$symbol$region $zone]($style)"
                [scaleway.region_aliases]
                "fr-par" = "🇫🇷"
                [scaleway.zone_aliases]
                "fr-par-1" = "🗼"
            })
            .collect();
        let expected = Some(format!("on {}", Color::Purple.paint("☁️  🇫🇷 🗼")));
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn all_variables_with_aliases() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let actual = module_renderer
            .env("SCW_PROFILE", "production")
            .env("SCW_DEFAULT_ORGANIZATION_ID", "11111111-1111-1111-1111-111111111111")
            .env("SCW_DEFAULT_PROJECT_ID", "22222222-2222-2222-2222-222222222222")
            .env("SCW_DEFAULT_ZONE", "fr-par-1")
            .env("SCW_DEFAULT_REGION", "fr-par")
            .env("SCW_API_URL", "https://api.scaleway.com")
            .env("SCW_ACCESS_KEY", "dummy")
            .env("SCW_SECRET_KEY", "dummy")
            .config(toml::toml! {
                [scaleway]
                disabled = false
                format = "on [$symbol$profile/$organization/$project/$zone/$region/$api_url]($style)"
                [scaleway.organization_aliases]
                "11111111-1111-1111-1111-111111111111" = "acme"
                [scaleway.project_aliases]
                "22222222-2222-2222-2222-222222222222" = "prod"
                [scaleway.region_aliases]
                "fr-par" = "paris"
                [scaleway.api_url_aliases]
                "https://api.scaleway.com" = "prod-api"
            })
            .collect();
        let expected = Some(format!(
            "on {}",
            Color::Purple.paint("☁️  production/acme/prod/fr-par-1/paris/prod-api")
        ));
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn config_file_active_profile_overrides_root() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let config_path = dir.path().join("config.yaml");
        let mut file = fs::File::create(&config_path)?;
        file.write_all(
            b"default_region: fr-par\ndefault_zone: fr-par-1\nprofile: hashicorp\nprofiles:\n  hashicorp:\n    default_project_id: 00000000-0000-0000-0000-000000000000\n    default_zone: nl-ams-2\n    default_region: nl-ams\n",
        )?;
        file.sync_all()?;
        let actual = module_renderer
            .env("SCW_CONFIG_PATH", config_path.to_string_lossy().to_string())
            .env("SCW_ACCESS_KEY", "dummy")
            .env("SCW_SECRET_KEY", "dummy")
            .config(toml::toml! {
                [scaleway]
                disabled = false
            })
            .collect();
        let expected = Some(format!(
            "on {}",
            Color::Purple.paint("☁️  hashicorp (nl-ams-2) ")
        ));
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn config_file_keeps_root_values_without_profile() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let config_path = dir.path().join("config.yaml");
        let mut file = fs::File::create(&config_path)?;
        file.write_all(b"default_region: fr-par\ndefault_zone: fr-par-1\n")?;
        file.sync_all()?;
        let actual = module_renderer
            .env("SCW_CONFIG_PATH", config_path.to_string_lossy().to_string())
            .env("SCW_ACCESS_KEY", "dummy")
            .env("SCW_SECRET_KEY", "dummy")
            .config(toml::toml! {
                [scaleway]
                disabled = false
            })
            .collect();
        let expected = Some(format!("on {}", Color::Purple.paint("☁️  (fr-par-1) ")));
        assert_eq!(expected, actual);
        dir.close()
    }

    #[test]
    fn force_display_without_credentials() -> io::Result<()> {
        let (module_renderer, dir) = ModuleRenderer::new_with_home("scaleway")?;
        let actual = module_renderer
            .env("SCW_PROFILE", "production")
            .config(toml::toml! {
                [scaleway]
                disabled = false
                force_display = true
            })
            .collect();
        let expected = Some(format!("on {}", Color::Purple.paint("☁️  production ")));
        assert_eq!(expected, actual);
        dir.close()
    }
}
