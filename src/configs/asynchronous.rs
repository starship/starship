use serde::{Deserialize, Serialize};

/// How `starship prompt --stream` draws a prompt.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct AsynchronousConfig {
    /// Draw a prompt before every module has rendered, then refine it as they
    /// do. When disabled, the prompt is drawn once every module has rendered.
    pub enabled: bool,

    /// While the prompt is shown, render again the modules that go stale on
    /// their own, which each have a `refresh` option too.
    pub refresh: bool,
    pub bus: BusConfig,
}

impl Default for AsynchronousConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            refresh: true,
            bus: BusConfig::default(),
        }
    }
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
    /// Plan redraws from what each module did for the previous prompt. When
    /// disabled, every module is waited for as one never measured is.
    pub adaptive: bool,

    /// How long, in milliseconds, a draw waits at most for modules still
    /// rendering. It waits this long for one never measured.
    pub fallback: u64,
}

impl Default for BusConfig {
    fn default() -> Self {
        Self {
            adaptive: true,
            fallback: 50,
        }
    }
}
