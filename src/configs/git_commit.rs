use crate::config::StarshipConfig;
use serde::Serialize;
use std::borrow::Cow;

#[derive(Clone, Debug, PartialEq, Serialize, StarshipConfig)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct GitCommitConfig {
    pub commit_hash_length: usize,
    pub format: Cow<'static, str>,
    pub style: Cow<'static, str>,
    pub only_detached: bool,
    pub disabled: bool,
}

impl Default for GitCommitConfig {
    fn default() -> Self {
        Self {
            // be consistent with git by default, which has DEFAULT_ABBREV set to 7
            commit_hash_length: 7,
            format: Cow::Borrowed("[\\($hash\\)]($style) "),
            style: Cow::Borrowed("green bold"),
            only_detached: true,
            disabled: false,
        }
    }
}
