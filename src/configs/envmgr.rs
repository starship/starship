use std::borrow::Cow;

use crate::config::StarshipConfig;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize, StarshipConfig)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct EnvmgrConfig {
    pub format: Cow<'static, str>,
    pub style: Cow<'static, str>,
    pub write_style: Cow<'static, str>,
    pub write_symbol: Cow<'static, str>,
    pub disabled: bool,
}

impl Default for EnvmgrConfig {
    fn default() -> Self {
        Self {
            format: Cow::Borrowed(
                "([envmgr:$profile]($style) )([cfg:$server$write_symbol]($server_style) )",
            ),
            style: Cow::Borrowed("bold yellow"),
            write_style: Cow::Borrowed("bold red"),
            write_symbol: Cow::Borrowed("!"),
            disabled: false,
        }
    }
}
