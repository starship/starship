use super::{Context, Module, ModuleConfig};
use crate::configs::ai_cost::AiCostConfig;
use crate::formatter::StringFormatter;
use crate::utils::{humanize_int, render_time};

pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("ai_cost");
    let config = AiCostConfig::try_load(module.config);

    if config.disabled {
        return None;
    }

    // Read AI statusline data from Context
    let ai_data = context.ai_statusline_data.as_ref()?;
    let cost_info = ai_data.cost.as_ref()?;
    let total_cost = cost_info.total_cost_usd;

    let display_style = config
        .display
        .iter()
        .filter(|s| total_cost >= f64::from(s.threshold))
        .max_by(|a, b| {
            a.threshold
                .partial_cmp(&b.threshold)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    if display_style.is_some_and(|s| s.hidden) {
        return None;
    }
    if let Some(display_style) = display_style {
        let parsed = StringFormatter::new(config.format).and_then(|formatter| {
            formatter
                .map_meta(|variable, _| match variable {
                    "symbol" => Some(config.symbol),
                    _ => None,
                })
                .map_style(|variable| match variable {
                    "style" => Some(Ok(display_style.style)),
                    _ => None,
                })
                .map(|variable| match variable {
                    "cost" => Some(Ok(format!("{total_cost:.2}"))),
                    "duration" => Some(Ok(render_time(cost_info.total_duration_ms, false))),
                    "api_duration" => Some(Ok(render_time(cost_info.total_api_duration_ms, false))),
                    "lines_added" => Some(Ok(humanize_int(cost_info.total_lines_added))),
                    "lines_removed" => Some(Ok(humanize_int(cost_info.total_lines_removed))),
                    _ => None,
                })
                .parse(None, Some(context))
        });

        module.set_segments(match parsed {
            Ok(segments) => segments,
            Err(error) => {
                log::warn!("Error in module `ai_cost`: {error}");
                return None;
            }
        });

        Some(module)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::test::ModuleRenderer;
    use nu_ansi_term::Color;

    #[test]
    fn test_without_data() {
        let actual = ModuleRenderer::new("ai_cost").collect();
        assert_eq!(actual, None);
    }

    #[test]
    fn test_disabled() {
        let data = get_test_ai_data(1.0);
        let actual = ModuleRenderer::new("ai_cost")
            .config(toml::toml! {
                [ai_cost]
                disabled = true
            })
            .ai_statusline_data(data)
            .collect();
        assert_eq!(actual, None);
    }

    #[test]
    fn test_hidden_by_default_below_threshold() {
        let data = get_test_ai_data(0.5); // below default threshold of 1.0

        let actual = ModuleRenderer::new("ai_cost")
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual, None,
            "module should be hidden below the $1.00 threshold"
        );
    }

    #[test]
    fn test_all_format_variables() {
        let data = get_test_ai_data(1.234);
        let actual = ModuleRenderer::new("ai_cost")
            .config(toml::toml! {
                [ai_cost]
                format = "[$cost $duration $api_duration $lines_added $lines_removed]($style) "
                [[ai_cost.display]]
                threshold = 0.0
                style = "bold yellow"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual,
            Some(format!(
                "{} ",
                Color::Yellow.bold().paint("1.23 1m 45s 1.2k 500")
            )),
        );
    }

    #[test]
    fn test_api_duration_variable() {
        let data = get_test_ai_data(1.234); // total_api_duration_ms = 45000

        let actual = ModuleRenderer::new("ai_cost")
            .config(toml::toml! {
                [ai_cost]
                format = "[$api_duration]($style) "
                [[ai_cost.display]]
                threshold = 0.0
                style = "bold yellow"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual,
            Some(format!("{} ", Color::Yellow.bold().paint("45s"))),
        );
    }

    fn get_test_ai_data(total_cost_usd: f64) -> crate::context::AiStatuslineData {
        crate::context::AiStatuslineData {
            model: crate::context::ModelInfo {
                id: "claude-3-5-sonnet".to_string(),
                display_name: "Claude 3.5 Sonnet".to_string(),
                effort: None,
            },
            context_window: crate::context::ContextWindow {
                context_window_size: 200000,
                total_input_tokens: 1000,
                total_output_tokens: 500,
                used_percentage: 0.0,
                current_usage: crate::context::CurrentUsage {
                    input_tokens: 100,
                    output_tokens: 50,
                    cache_creation_input_tokens: 0,
                    cache_read_input_tokens: 0,
                },
                last_call_input_tokens: 0,
            },
            cost: Some(crate::context::CostInfo {
                total_cost_usd,
                total_duration_ms: 60000,
                total_api_duration_ms: 45000,
                total_lines_added: 1200,
                total_lines_removed: 500,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn test_render_with_data() {
        let data = get_test_ai_data(1.234);

        let actual = ModuleRenderer::new("ai_cost")
            .config(toml::toml! {
                [ai_cost]
                format = "[$symbol(\\$$cost) (\\(+ $lines_added - $lines_removed\\))]($style) "
                [[ai_cost.display]]
                threshold = 0.0
                style = "bold yellow"
            })
            .ai_statusline_data(data)
            .collect();

        let expected = Some(format!(
            "{} ",
            Color::Yellow.bold().paint("💰 $1.23 (+ 1.2k - 500)")
        ));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_cost_below_threshold() {
        let data = get_test_ai_data(0.5);

        let actual = ModuleRenderer::new("ai_cost")
            .config(toml::toml! {
                [ai_cost]
                [[ai_cost.display]]
                threshold = 1.0
                style = "bold yellow"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(actual, None);
    }

    #[test]
    fn test_multiple_thresholds() {
        let data_low = get_test_ai_data(0.5);
        let data_medium = get_test_ai_data(2.5);
        let data_high = get_test_ai_data(5.5);

        let config = toml::toml! {
            [ai_cost]
            format = "[$symbol(\\$$cost)]($style) "
            [[ai_cost.display]]
            threshold = 0.0
            style = "bold green"
            [[ai_cost.display]]
            threshold = 2.0
            style = "bold yellow"
            [[ai_cost.display]]
            threshold = 5.0
            style = "bold red"
        };

        let actual_low = ModuleRenderer::new("ai_cost")
            .config(config.clone())
            .ai_statusline_data(data_low)
            .collect();
        let expected_low = Some(format!("{} ", Color::Green.bold().paint("💰 $0.50")));
        assert_eq!(actual_low, expected_low);

        let actual_medium = ModuleRenderer::new("ai_cost")
            .config(config.clone())
            .ai_statusline_data(data_medium)
            .collect();
        let expected_medium = Some(format!("{} ", Color::Yellow.bold().paint("💰 $2.50")));
        assert_eq!(actual_medium, expected_medium);

        let actual_high = ModuleRenderer::new("ai_cost")
            .config(config)
            .ai_statusline_data(data_high)
            .collect();
        let expected_high = Some(format!("{} ", Color::Red.bold().paint("💰 $5.50")));
        assert_eq!(actual_high, expected_high);
    }
}
