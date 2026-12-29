use super::{Context, Module, ModuleConfig};
use crate::configs::ai_context::AiContextConfig;
use crate::formatter::StringFormatter;
use crate::utils::humanize_int;

pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("ai_context");
    let config = AiContextConfig::try_load(module.config);

    if config.disabled {
        return None;
    }

    // Read AI statusline data from Context
    let ai_data = context.ai_statusline_data.as_ref()?;

    let total_tokens = ai_data.context_window.context_window_size;
    let percentage_float = ai_data.context_window.used_percentage.clamp(0.0, 100.0);
    let percentage = percentage_float.round() as u8;

    // Determine style based on percentage
    let display_style = config
        .display
        .iter()
        .filter(|s| percentage_float >= s.threshold)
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
                    "gauge" => {
                        let filled_float =
                            (f64::from(percentage) / 100.0) * f64::from(config.gauge_width);
                        let (filled_count, partial) = if config.gauge_partial_symbol.is_empty() {
                            (filled_float.round() as usize, false)
                        } else {
                            let full = filled_float.floor() as usize;
                            let rem = filled_float - full as f64;
                            // Show partial block if remainder is significant enough (> 0.25)
                            // but if it's very close to 1 (> 0.75), just round up to full (handled by empty_count check)
                            if rem >= 0.25 {
                                (full, true)
                            } else {
                                (full, false)
                            }
                        };

                        let filled_count = filled_count.min(config.gauge_width as usize);
                        let partial_count =
                            usize::from(partial && filled_count < config.gauge_width as usize);
                        let empty_count = (config.gauge_width as usize)
                            .saturating_sub(filled_count + partial_count);

                        let gauge = config.gauge_full_symbol.repeat(filled_count)
                            + &config.gauge_partial_symbol.repeat(partial_count)
                            + &config.gauge_empty_symbol.repeat(empty_count);
                        Some(Ok(gauge))
                    }
                    "percentage" => Some(Ok(format!("{percentage}%"))),
                    "input_tokens" => {
                        Some(Ok(humanize_int(ai_data.context_window.total_input_tokens)))
                    }
                    "output_tokens" => {
                        Some(Ok(humanize_int(ai_data.context_window.total_output_tokens)))
                    }
                    "curr_input_tokens" => Some(Ok(humanize_int(
                        ai_data.context_window.current_input_tokens(),
                    ))),
                    "curr_output_tokens" => Some(Ok(humanize_int(
                        ai_data.context_window.current_usage.output_tokens,
                    ))),
                    "curr_cache_creation_tokens" => Some(Ok(humanize_int(
                        ai_data
                            .context_window
                            .current_usage
                            .cache_creation_input_tokens,
                    ))),
                    "curr_cache_read_tokens" => Some(Ok(humanize_int(
                        ai_data.context_window.current_usage.cache_read_input_tokens,
                    ))),
                    "total_tokens" => Some(Ok(humanize_int(total_tokens))),
                    _ => None,
                })
                .parse(None, Some(context))
        });

        module.set_segments(match parsed {
            Ok(segments) => segments,
            Err(error) => {
                log::warn!("Error in module `ai_context`: {error}");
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
        let actual = ModuleRenderer::new("ai_context").collect();
        assert_eq!(actual, None);
    }

    #[test]
    fn test_disabled() {
        let data = get_test_ai_data(50.0);
        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                disabled = true
            })
            .ai_statusline_data(data)
            .collect();
        assert_eq!(actual, None);
    }

    #[test]
    fn test_token_format_variables() {
        let data = get_test_ai_data(0.0);

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                format = "[$input_tokens/$output_tokens/$total_tokens/$curr_input_tokens/$curr_output_tokens/$curr_cache_creation_tokens/$curr_cache_read_tokens]($style) "
                [[ai_context.display]]
                threshold = 0
                style = "bold green"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual,
            Some(format!(
                "{} ",
                Color::Green.bold().paint("1k/500/200k/1k/500/1k/2k")
            )),
        );
    }

    #[test]
    fn test_copilot_last_call_input_tokens() {
        let mut data = get_test_ai_data(42.0);
        data.context_window.current_usage.input_tokens = 0;
        data.context_window.last_call_input_tokens = 85_000;

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                format = "[$curr_input_tokens]($style) "
                [[ai_context.display]]
                threshold = 0
                style = "bold green"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual,
            Some(format!("{} ", Color::Green.bold().paint("85k")))
        );
    }

    #[test]
    fn test_zero_total_tokens() {
        let mut data = get_test_ai_data(0.0);
        data.context_window.context_window_size = 0;

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                [[ai_context.display]]
                threshold = 0
                style = "bold green"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual,
            Some(format!("{} ", Color::Green.bold().paint("░░░░░ 0%"))),
            "zero context window size should render as 0%"
        );
    }

    fn get_test_ai_data(used_percentage: f32) -> crate::context::AiStatuslineData {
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
                used_percentage,
                current_usage: crate::context::CurrentUsage {
                    input_tokens: 1000,
                    output_tokens: 500,
                    cache_creation_input_tokens: 1000,
                    cache_read_input_tokens: 2000,
                },
                last_call_input_tokens: 0,
            },
            ..Default::default()
        }
    }

    #[test]
    fn test_render_with_data() {
        let data = get_test_ai_data(50.0);

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context.display]
                threshold = 0
                style = "bold green"
            })
            .ai_statusline_data(data)
            .collect();

        let expected = Some(format!("{} ", Color::Green.bold().paint("██▒░░ 50%")));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_multiple_thresholds() {
        let data_low = get_test_ai_data(25.0);
        let data_medium = get_test_ai_data(65.0);
        let data_high = get_test_ai_data(85.0);

        let config = toml::toml! {
            [ai_context]
            format = "[$gauge]($style) "
            [[ai_context.display]]
            threshold = 0
            style = "bold green"
            [[ai_context.display]]
            threshold = 60
            style = "bold yellow"
            [[ai_context.display]]
            threshold = 80
            style = "bold red"
        };

        let actual_low = ModuleRenderer::new("ai_context")
            .config(config.clone())
            .ai_statusline_data(data_low)
            .collect();
        let expected_low = Some(format!("{} ", Color::Green.bold().paint("█▒░░░")));
        assert_eq!(actual_low, expected_low);

        let actual_medium = ModuleRenderer::new("ai_context")
            .config(config.clone())
            .ai_statusline_data(data_medium)
            .collect();
        let expected_medium = Some(format!("{} ", Color::Yellow.bold().paint("███▒░")));
        assert_eq!(actual_medium, expected_medium);

        let actual_high = ModuleRenderer::new("ai_context")
            .config(config)
            .ai_statusline_data(data_high)
            .collect();
        let expected_high = Some(format!("{} ", Color::Red.bold().paint("████▒")));
        assert_eq!(actual_high, expected_high);
    }

    #[test]
    fn test_gauge_width() {
        let data = get_test_ai_data(50.0);

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                gauge_width = 10
                [[ai_context.display]]
                threshold = 0
                style = "bold green"
            })
            .ai_statusline_data(data)
            .collect();

        let expected = Some(format!("{} ", Color::Green.bold().paint("█████░░░░░ 50%")));
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_no_partial_symbol_rounds() {
        let data = get_test_ai_data(50.0);

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                gauge_partial_symbol = ""
                [[ai_context.display]]
                threshold = 0
                style = "bold green"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual,
            Some(format!("{} ", Color::Green.bold().paint("███░░ 50%"))),
            "empty gauge_partial_symbol should round to nearest full block"
        );
    }

    #[test]
    fn test_partial_not_shown_when_remainder_below_threshold() {
        let data = get_test_ai_data(22.0); // rem=0.1 < 0.25 at gauge_width=5

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                [[ai_context.display]]
                threshold = 0
                style = "bold green"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual,
            Some(format!("{} ", Color::Green.bold().paint("█░░░░ 22%"))),
            "partial block should not appear when remainder < 0.25"
        );
    }

    #[test]
    fn test_full_gauge_suppresses_partial() {
        let data = get_test_ai_data(100.0);

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                [[ai_context.display]]
                threshold = 0
                style = "bold red"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual,
            Some(format!("{} ", Color::Red.bold().paint("█████ 100%"))),
            "fully filled gauge should show no partial or empty blocks"
        );
    }

    #[test]
    fn test_hidden_when_below_threshold() {
        let data = get_test_ai_data(25.0); // below default threshold of 30

        let actual = ModuleRenderer::new("ai_context")
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual, None,
            "module should be hidden below the 30% threshold"
        );
    }

    #[test]
    fn test_hidden_when_no_display_matches() {
        let data = get_test_ai_data(10.0);

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                [[ai_context.display]]
                threshold = 50
                style = "bold green"
            })
            .ai_statusline_data(data)
            .collect();

        assert_eq!(
            actual, None,
            "module should be hidden when no display entry matches"
        );
    }

    #[test]
    fn test_partial_gauge_symbols() {
        let data = get_test_ai_data(27.5);

        let actual = ModuleRenderer::new("ai_context")
            .config(toml::toml! {
                [ai_context]
                gauge_full_symbol = "f"
                gauge_partial_symbol = "p"
                gauge_empty_symbol = "e"
                gauge_width = 10
                [[ai_context.display]]
                threshold = 0
                style = "bold green"
            })
            .ai_statusline_data(data)
            .collect();

        // 27.5% of 10 is 2.75.
        // Full: 2 (floor of 2.75)
        // Rem: 0.75 -> >= 0.25 so partial is true
        // Gauge: 2 full + 1 partial + 7 empty = 10 total
        let expected = Some(format!("{} ", Color::Green.bold().paint("ffpeeeeeee 28%")));
        assert_eq!(actual, expected);
    }
}
