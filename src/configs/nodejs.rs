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
pub struct NodejsConfig {
    #[serde(flatten)]
    #[starship_config(deref)]
    pub display: VersionDisplayConfig,
    pub not_capable_style: Cow<'static, str>,
    #[serde(flatten)]
    pub detect: DetectConfig,
}

impl Default for NodejsConfig {
    fn default() -> Self {
        Self {
            display: VersionDisplayConfig::new(" ", "bold green"),
            not_capable_style: Cow::Borrowed("bold red"),
            detect: DetectConfig::new(
                &["js", "mjs", "cjs", "ts", "mts", "cts"],
                &[
                    "package.json",
                    ".node-version",
                    ".nvmrc",
                    "!bunfig.toml",
                    "!bun.lock",
                    "!bun.lockb",
                    "!deno.json",
                    "!deno.jsonc",
                    "!deno.lock",
                ],
                &["node_modules"],
            ),
        }
    }
}
