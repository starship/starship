use crate::config::{DetectConfig, StarshipConfig, VersionDisplayConfig};
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Serialize, StarshipConfig)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(default)]
pub struct CcConfig {
    #[serde(flatten)]
    #[config(deref)]
    pub display: VersionDisplayConfig,
    #[serde(flatten)]
    pub detect: DetectConfig,
    pub commands: Vec<Vec<Box<str>>>,
}

impl CcConfig {
    pub fn box_commands(cmds: &[&[&str]]) -> Vec<Vec<Box<str>>> {
        cmds.iter()
            .map(|cmd| cmd.iter().copied().map(Box::from).collect())
            .collect()
    }
}
