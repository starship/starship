use crate::config::{DetectConfig, StarshipConfig, VersionDisplayConfig};
use serde::Serialize;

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
pub struct ZigConfig {
    #[serde(flatten)]
    #[starship_config(deref)]
    pub display: VersionDisplayConfig,
    #[serde(flatten)]
    pub detect: DetectConfig,
}

impl Default for ZigConfig {
    fn default() -> Self {
        Self {
            display: VersionDisplayConfig::new("↯ ", "bold yellow"),
            detect: DetectConfig::new(&["zig"], &[], &[]),
        }
    }
}
