use serde::{Deserialize, Serialize};

use crate::configs::ai_context::AiDisplayConfig;

#[derive(Clone, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct AiCostConfig<'a> {
    pub format: &'a str,
    pub symbol: &'a str,
    #[serde(borrow)]
    pub display: Vec<AiDisplayConfig<'a>>,
    pub disabled: bool,
}

impl Default for AiCostConfig<'_> {
    fn default() -> Self {
        Self {
            format: "[$symbol(\\$$cost)]($style) ",
            symbol: "💰 ",
            display: vec![
                AiDisplayConfig {
                    threshold: 0.00,
                    hidden: true,
                    ..Default::default()
                },
                AiDisplayConfig {
                    threshold: 1.0,
                    style: "bold yellow",
                    ..Default::default()
                },
                AiDisplayConfig {
                    threshold: 5.0,
                    style: "bold red",
                    ..Default::default()
                },
            ],
            disabled: false,
        }
    }
}
