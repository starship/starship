use serde::{Deserialize, Serialize};

/// How `starship prompt --stream` draws a prompt.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct AsynchronousConfig {
    pub bus: BusConfig,
}

/// When a streamed prompt is redrawn.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct BusConfig {
    /// How long, in milliseconds, a redraw waits for modules still rendering.
    pub fallback: u64,
}

impl Default for BusConfig {
    fn default() -> Self {
        Self { fallback: 50 }
    }
}
