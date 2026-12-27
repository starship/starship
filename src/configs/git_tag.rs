use crate::config::{CommonConfig, StarshipConfig};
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
pub struct GitTagConfig {
    #[serde(flatten)]
    #[starship_config(deref)]
    pub common: CommonConfig,
    pub only_detached: bool,
    pub max_candidates: usize,
}

impl Default for GitTagConfig {
    fn default() -> Self {
        Self {
            common: CommonConfig {
                format: Cow::Borrowed("[$symbol$tag]($style) "),
                symbol: Cow::Borrowed("🏷  "),
                style: Cow::Borrowed("green bold"),
                disabled: true,
            },
            only_detached: false,
            max_candidates: 0,
        }
    }
}
