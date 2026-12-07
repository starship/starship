use crate::config::VecOr;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize, Serializer};

#[derive(Clone, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct HostnameConfig<'a> {
    pub ssh_only: bool,
    pub ssh_symbol: &'a str,
    pub trim_at: TrimAt<'a>,
    pub detect_env_vars: Vec<&'a str>,
    pub format: &'a str,
    pub style: &'a str,
    pub disabled: bool,
    pub aliases: IndexMap<String, &'a str>,
}

impl Default for HostnameConfig<'_> {
    fn default() -> Self {
        Self {
            ssh_only: true,
            ssh_symbol: "🌐 ",
            trim_at: TrimAt {
                delimiters: VecOr(vec!["."]),
            },
            detect_env_vars: vec![],
            format: "[$ssh_symbol$hostname]($style) in ",
            style: "green dimmed bold",
            disabled: false,
            aliases: IndexMap::new(),
        }
    }
}

#[derive(Clone, Deserialize)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct TrimAt<'a> {
    #[serde(borrow)]
    delimiters: VecOr<&'a str>,
}

impl<'a> TrimAt<'a> {
    pub fn as_slice(&self) -> &[&'a str] {
        &self.delimiters.0
    }
}

impl Serialize for TrimAt<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.as_slice() {
            [delimiter] => serializer.serialize_str(delimiter),
            delimiters => delimiters.serialize(serializer),
        }
    }
}
