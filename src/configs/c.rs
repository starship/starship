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
pub struct CConfig {
    #[serde(flatten)]
    #[starship_config(deref)]
    pub cc: CcConfig,
}

impl Default for CConfig {
    fn default() -> Self {
        Self {
            cc: CcConfig {
                display: VersionDisplayConfig::new("C ", "149 bold")
                    .with_format("via [$symbol($version(-$name) )]($style)"),
                detect: DetectConfig::new(&["c", "h"], &[], &[]),
                commands: CommandList::from_static(&[
                    // the compiler is usually cc, and --version works on gcc and clang
                    &["cc", "--version"],
                    // but on some platforms gcc is installed as *gcc*, not cc
                    &["gcc", "--version"],
                    // for completeness, although I've never seen a clang that wasn't cc
                    &["clang", "--version"],
                ]),
            },
        }
    }
}
