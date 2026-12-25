use crate::config::{CommandList, DetectConfig, StarshipConfig, VersionDisplayConfig};
use crate::configs::cc::CcConfig;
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
pub struct CppConfig {
    #[serde(flatten)]
    #[starship_config(deref)]
    pub cc: CcConfig,
}

impl Default for CppConfig {
    fn default() -> Self {
        Self {
            cc: CcConfig {
                display: VersionDisplayConfig::new("C++ ", "149 bold")
                    .with_format("via [$symbol($version(-$name) )]($style)")
                    .with_disabled(true),
                detect: DetectConfig::new(
                    &["cpp", "cc", "cxx", "c++", "hpp", "hh", "hxx", "h++", "tcc"],
                    &[],
                    &[],
                ),
                commands: CommandList::from_static(&[
                    &["c++", "--version"],
                    &["g++", "--version"],
                    &["clang++", "--version"],
                ]),
            },
        }
    }
}
