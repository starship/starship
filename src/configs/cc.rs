use crate::config::{CommandList, DetectConfig, StarshipConfig, VersionDisplayConfig};
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Serialize, StarshipConfig)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(default)]
pub struct CcConfig {
    #[serde(flatten)]
    #[starship_config(deref)]
    pub display: VersionDisplayConfig,
    #[serde(flatten)]
    pub detect: DetectConfig,
    pub commands: CommandList,
}
