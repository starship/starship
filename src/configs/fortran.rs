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
pub struct FortranConfig {
    #[serde(flatten)]
    #[starship_config(deref)]
    pub cc: CcConfig,
}

impl Default for FortranConfig {
    fn default() -> Self {
        Self {
            cc: CcConfig {
                display: VersionDisplayConfig::new("🅵  ", "bold purple")
                    .with_format("via [$symbol($version(-$name) )]($style)")
                    .with_version_format("${raw}"),
                detect: DetectConfig::new(
                    &[
                        "f", "F", "for", "FOR", "ftn", "FTN", "f77", "F77", "f90", "F90", "f95",
                        "F95", "f03", "F03", "f08", "F08", "f18", "F18",
                    ],
                    &["fpm.toml"],
                    &[],
                ),
                commands: CommandList::from_static(&[
                    // first check for most common 'gfortran' by default
                    &["gfortran", "--version"],
                    &["flang", "--version"],
                    &["flang-new", "--version"],
                ]),
            },
        }
    }
}
