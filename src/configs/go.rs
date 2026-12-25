use crate::config::{DetectConfig, StarshipConfig, VersionDisplayConfig};
use serde::Serialize;
use std::borrow::Cow;

#[derive(Clone, Debug, PartialEq, Serialize, StarshipConfig)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(
        deny_unknown_fields,
        transform = crate::config::populate_flattened_defaults::<Self>
    )
)]
#[serde(default)]
pub struct GoConfig {
    #[serde(flatten)]
    #[starship_config(deref)]
    pub display: VersionDisplayConfig,
    pub not_capable_style: Cow<'static, str>,
    #[serde(flatten)]
    pub detect: DetectConfig,
}

impl Default for GoConfig {
    fn default() -> Self {
        Self {
            display: VersionDisplayConfig::new("🐹 ", "bold cyan"),
            not_capable_style: Cow::Borrowed("bold red"),
            detect: DetectConfig::new(
                &["go"],
                &[
                    "go.mod",
                    "go.sum",
                    "go.work",
                    "glide.yaml",
                    "Gopkg.yml",
                    "Gopkg.lock",
                    ".go-version",
                ],
                &["Godeps"],
            ),
        }
    }
}
