/// AI coding assistant session data structures for statusline integration
use serde::{Deserialize, Deserializer};

/// Deserialize a field, treating explicit `null` the same as a missing field.
/// `#[serde(default)]` alone only covers missing fields, not explicit `null`.
fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// Provider-agnostic AI session data passed via stdin to `starship statusline`
#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct AiStatuslineData {
    pub cwd: Option<String>,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub model: ModelInfo,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub context_window: ContextWindow,
    pub cost: Option<CostInfo>,
    pub workspace: Option<Workspace>,
    pub effort: Option<EffortInfo>,
}

impl AiStatuslineData {
    /// Returns the reasoning/effort level from either top-level `effort.level`
    /// (Claude Code) or `model.effort` (Antigravity CLI), ignoring empty strings.
    pub fn effort_level(&self) -> Option<&str> {
        self.effort
            .as_ref()
            .map(|e| e.level.as_str())
            .filter(|s| !s.is_empty())
            .or_else(|| self.model.effort.as_deref().filter(|s| !s.is_empty()))
    }
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct EffortInfo {
    pub level: String,
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct ModelInfo {
    #[serde(deserialize_with = "deserialize_null_default")]
    pub id: String,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub display_name: String,
    pub effort: Option<String>,
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct ContextWindow {
    #[serde(deserialize_with = "deserialize_null_default")]
    pub context_window_size: u64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub total_input_tokens: u64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub total_output_tokens: u64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub used_percentage: f32,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub current_usage: CurrentUsage,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub last_call_input_tokens: u64,
}

impl ContextWindow {
    /// Returns the input token count for the most recent API call,
    /// preferring `last_call_input_tokens` when present and falling back to
    /// `current_usage.input_tokens`.
    pub const fn current_input_tokens(&self) -> u64 {
        if self.last_call_input_tokens > 0 {
            self.last_call_input_tokens
        } else {
            self.current_usage.input_tokens
        }
    }
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct CurrentUsage {
    #[serde(deserialize_with = "deserialize_null_default")]
    pub input_tokens: u64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub output_tokens: u64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub cache_creation_input_tokens: u64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub cache_read_input_tokens: u64,
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct CostInfo {
    #[serde(alias = "total_usd", deserialize_with = "deserialize_null_default")]
    pub total_cost_usd: f64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub total_duration_ms: u64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub total_api_duration_ms: u64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub total_lines_added: u64,
    #[serde(deserialize_with = "deserialize_null_default")]
    pub total_lines_removed: u64,
}

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct Workspace {
    pub current_dir: String,
    pub project_dir: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserializes_session_start_payload_with_null_context_window_fields() {
        let payload = r#"{
            "model": {
                "id": "claude-opus-4-7[1m]",
                "display_name": "Opus 4.7 (1M context)"
            },
            "context_window": {
                "total_input_tokens": 0,
                "total_output_tokens": 0,
                "context_window_size": 1000000,
                "current_usage": null,
                "used_percentage": null,
                "remaining_percentage": null
            }
        }"#;

        let data: AiStatuslineData =
            serde_json::from_str(payload).expect("session-start payload must deserialize");

        assert_eq!(data.model.display_name, "Opus 4.7 (1M context)");
        assert_eq!(data.context_window.context_window_size, 1_000_000);
        assert_eq!(data.context_window.used_percentage, 0.0);
        assert_eq!(data.context_window.current_usage.input_tokens, 0);
    }

    #[test]
    fn test_deserializes_fully_populated_payload() {
        let payload = r#"{
            "model": {
                "id": "claude-opus-4-7[1m]",
                "display_name": "Opus 4.7 (1M context)"
            },
            "effort": {
                "level": "high"
            },
            "context_window": {
                "total_input_tokens": 1234,
                "total_output_tokens": 567,
                "context_window_size": 1000000,
                "used_percentage": 12.5,
                "current_usage": {
                    "input_tokens": 100,
                    "output_tokens": 50,
                    "cache_creation_input_tokens": 10,
                    "cache_read_input_tokens": 20
                }
            }
        }"#;

        let data: AiStatuslineData =
            serde_json::from_str(payload).expect("populated payload must deserialize");

        assert_eq!(data.effort_level(), Some("high"));
        assert_eq!(data.context_window.total_input_tokens, 1234);
        assert!((data.context_window.used_percentage - 12.5).abs() < f32::EPSILON);
        assert_eq!(
            data.context_window.current_usage.cache_read_input_tokens,
            20
        );
        assert_eq!(data.context_window.current_input_tokens(), 100);
    }

    #[test]
    fn test_deserializes_antigravity_payload() {
        let payload = r#"{
            "cwd": "/workspace/project",
            "product": "antigravity",
            "model": {
                "id": "gemini-3.7-pro",
                "display_name": "Gemini 3.7 Pro",
                "effort": "medium"
            },
            "cost": {
                "total_usd": 0.0412,
                "estimated": true
            },
            "context_window": {
                "total_input_tokens": 45200,
                "total_output_tokens": 8400,
                "context_window_size": 1048576,
                "used_percentage": 5.11,
                "remaining_percentage": 94.89
            }
        }"#;

        let data: AiStatuslineData =
            serde_json::from_str(payload).expect("antigravity payload must deserialize");

        assert_eq!(data.model.id, "gemini-3.7-pro");
        assert_eq!(data.model.display_name, "Gemini 3.7 Pro");
        assert_eq!(data.effort_level(), Some("medium"));
        assert!((data.cost.unwrap().total_cost_usd - 0.0412).abs() < 1e-6);
        assert!((data.context_window.used_percentage - 5.11).abs() < 1e-4);
    }

    #[test]
    fn test_deserializes_null_model_and_context_window() {
        let payload = r#"{
            "model": null,
            "context_window": null
        }"#;

        let data: AiStatuslineData =
            serde_json::from_str(payload).expect("null model/context_window must deserialize");

        assert!(data.model.id.is_empty());
        assert!(data.model.display_name.is_empty());
        assert_eq!(data.effort_level(), None);
        assert_eq!(data.context_window.context_window_size, 0);
    }

    #[test]
    fn test_deserializes_copilot_payload() {
        let payload = r#"{
            "cwd": "/path/to/project",
            "session_id": "abc-123",
            "model": {
                "id": "claude-sonnet-4-5",
                "display_name": "Claude Sonnet 4.5"
            },
            "context_window": {
                "context_window_size": 200000,
                "used_percentage": 42,
                "current_usage": {
                    "input_tokens": 50000
                },
                "last_call_input_tokens": 85000,
                "remaining_tokens": 115000
            },
            "cost": {
                "total_lines_added": 12,
                "total_lines_removed": 3
            }
        }"#;

        let data: AiStatuslineData =
            serde_json::from_str(payload).expect("copilot payload must deserialize");

        assert_eq!(data.model.display_name, "Claude Sonnet 4.5");
        assert!((data.context_window.used_percentage - 42.0).abs() < f32::EPSILON);
        assert_eq!(data.context_window.current_input_tokens(), 85_000);
        let cost = data.cost.expect("cost should be present");
        assert_eq!(cost.total_cost_usd, 0.0);
        assert_eq!(cost.total_lines_added, 12);
        assert_eq!(cost.total_lines_removed, 3);
    }

    #[test]
    fn test_missing_context_window_fields_default() {
        let payload = r#"{ "context_window": {} }"#;
        let data: AiStatuslineData =
            serde_json::from_str(payload).expect("missing fields must default");
        assert_eq!(data.context_window.context_window_size, 0);
        assert_eq!(data.context_window.used_percentage, 0.0);
        assert_eq!(data.context_window.current_usage.input_tokens, 0);
    }

    #[test]
    fn test_wrong_type_still_errors() {
        let payload = r#"{
            "context_window": {
                "used_percentage": "not a number"
            }
        }"#;

        let err = serde_json::from_str::<AiStatuslineData>(payload)
            .expect_err("wrong-type field must not be silently defaulted");
        let msg = err.to_string();
        assert!(
            msg.contains("invalid type") && msg.contains("f32"),
            "error should be a serde type error, got: {msg}"
        );
    }
}
