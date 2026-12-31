use super::{Context, Module, ModuleConfig};
use crate::configs::ai_model::AiModelConfig;
use crate::formatter::StringFormatter;

pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("ai_model");
    let config = AiModelConfig::try_load(module.config);

    if config.disabled {
        return None;
    }

    // Read AI statusline data from Context
    let ai_data = context.ai_statusline_data.as_ref()?;

    if ai_data.model.id.is_empty() && ai_data.model.display_name.is_empty() {
        return None;
    }

    // Check if there's an alias for this model
    let model_display = config
        .model_aliases
        .get(&ai_data.model.id)
        .or_else(|| {
            config
                .model_aliases
                .get(ai_data.model.display_name.as_str())
        })
        .copied()
        .unwrap_or(if ai_data.model.display_name.is_empty() {
            ai_data.model.id.as_str()
        } else {
            ai_data.model.display_name.as_str()
        });

    let parsed = StringFormatter::new(config.format).and_then(|formatter| {
        formatter
            .map_meta(|variable, _| match variable {
                "symbol" => Some(config.symbol),
                _ => None,
            })
            .map_style(|variable| match variable {
                "style" => Some(Ok(config.style)),
                _ => None,
            })
            .map(|variable| match variable {
                "model" => Some(Ok(model_display)),
                "model_id" => Some(Ok(ai_data.model.id.as_str())),
                "effort" => ai_data.effort_level().map(Ok),
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `ai_model`: {error}");
            return None;
        }
    });

    Some(module)
}

#[cfg(test)]
mod tests {
    use crate::test::ModuleRenderer;
    use nu_ansi_term::Color;

    #[test]
    fn test_without_data() {
        let actual = ModuleRenderer::new("ai_model").collect();
        assert_eq!(actual, None);
    }

    #[test]
    fn test_empty_model_returns_none() {
        let data = crate::context::AiStatuslineData::default();
        let actual = ModuleRenderer::new("ai_model")
            .ai_statusline_data(data)
            .collect();
        assert_eq!(actual, None);
    }

    #[test]
    fn test_disabled() {
        let data = crate::context::AiStatuslineData {
            model: crate::context::ModelInfo {
                id: "claude-3-5-sonnet".to_string(),
                display_name: "Claude 3.5 Sonnet".to_string(),
                effort: None,
            },
            ..Default::default()
        };
        let actual = ModuleRenderer::new("ai_model")
            .config(toml::toml! {
                [ai_model]
                disabled = true
            })
            .ai_statusline_data(data)
            .collect();
        assert_eq!(actual, None);
    }

    #[test]
    fn test_with_model_alias() {
        let data = crate::context::AiStatuslineData {
            model: crate::context::ModelInfo {
                id: "global.anthropic.claude-sonnet-4-5-20250929-v1:0".to_string(),
                display_name: "Claude Sonnet 4.5 (AWS Bedrock)".to_string(),
                effort: None,
            },
            ..Default::default()
        };

        let actual = ModuleRenderer::new("ai_model")
            .config(toml::toml! {
                [ai_model]
                symbol = ""
                [ai_model.model_aliases]
                "global.anthropic.claude-sonnet-4-5-20250929-v1:0" = "Sonnet 4.5"
            })
            .ai_statusline_data(data)
            .collect();

        let expected = Some(format!("{} ", Color::Blue.bold().paint("Sonnet 4.5")));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_without_alias_uses_display_name() {
        let data = crate::context::AiStatuslineData {
            model: crate::context::ModelInfo {
                id: "claude-3-5-sonnet".to_string(),
                display_name: "Claude 3.5 Sonnet".to_string(),
                effort: None,
            },
            ..Default::default()
        };

        let actual = ModuleRenderer::new("ai_model")
            .config(toml::toml! {
                [ai_model]
                symbol = ""
            })
            .ai_statusline_data(data)
            .collect();

        let expected = Some(format!(
            "{} ",
            Color::Blue.bold().paint("Claude 3.5 Sonnet")
        ));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_effort_level() {
        let data = crate::context::AiStatuslineData {
            model: crate::context::ModelInfo {
                id: "claude-opus-4-8".to_string(),
                display_name: "Opus 4.8".to_string(),
                effort: None,
            },
            effort: Some(crate::context::EffortInfo {
                level: "high".to_string(),
            }),
            ..Default::default()
        };

        let actual = ModuleRenderer::new("ai_model")
            .config(toml::toml! {
                [ai_model]
                symbol = ""
                format = "[$model $effort]($style)"
            })
            .ai_statusline_data(data)
            .collect();

        let expected = Some(format!("{}", Color::Blue.bold().paint("Opus 4.8 high")));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_model_nested_effort_level() {
        let data = crate::context::AiStatuslineData {
            model: crate::context::ModelInfo {
                id: "gemini-3.7-pro".to_string(),
                display_name: "Gemini 3.7 Pro".to_string(),
                effort: Some("medium".to_string()),
            },
            ..Default::default()
        };

        let actual = ModuleRenderer::new("ai_model")
            .config(toml::toml! {
                [ai_model]
                symbol = ""
                format = "[$model( \\($effort\\))]($style)"
            })
            .ai_statusline_data(data)
            .collect();

        let expected = Some(format!(
            "{}",
            Color::Blue.bold().paint("Gemini 3.7 Pro (medium)")
        ));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_effort_absent_omits_variable() {
        let data = crate::context::AiStatuslineData {
            model: crate::context::ModelInfo {
                id: "claude-opus-4-8".to_string(),
                display_name: "Opus 4.8".to_string(),
                effort: None,
            },
            ..Default::default()
        };

        let actual = ModuleRenderer::new("ai_model")
            .config(toml::toml! {
                [ai_model]
                symbol = ""
                format = "[$model( \\($effort\\))]($style)"
            })
            .ai_statusline_data(data)
            .collect();

        let expected = Some(format!("{}", Color::Blue.bold().paint("Opus 4.8")));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_alias_by_display_name() {
        let data = crate::context::AiStatuslineData {
            model: crate::context::ModelInfo {
                id: "some-long-vendor-specific-id".to_string(),
                display_name: "Claude Sonnet 4.5 (Vendor Proxy)".to_string(),
                effort: None,
            },
            ..Default::default()
        };

        let actual = ModuleRenderer::new("ai_model")
            .config(toml::toml! {
                [ai_model]
                symbol = ""
                [ai_model.model_aliases]
                "Claude Sonnet 4.5 (Vendor Proxy)" = "Sonnet"
            })
            .ai_statusline_data(data)
            .collect();

        let expected = Some(format!("{} ", Color::Blue.bold().paint("Sonnet")));
        assert_eq!(actual, expected);
    }
}
