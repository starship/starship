use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct ViaConfig<'a> {
    pub format: &'a str,
    pub style: &'a str,
    pub disabled: bool,
}

impl Default for ViaConfig<'_> {
    fn default() -> Self {
        Self {
            format: "via ",
            style: "",
            disabled: true,
        }
    }
}
