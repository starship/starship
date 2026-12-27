use super::{Context, Module, ModuleConfig};

use crate::configs::cmd_duration::CmdDurationConfig;
use crate::formatter::StringFormatter;
use crate::utils::duration::render_duration;

/// Outputs the time it took the last command to execute
///
/// Will only print if last command took more than a certain amount of time to
/// execute. Default is two seconds, but can be set by config option `min_time`.
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let mut module = context.new_module("cmd_duration");
    let config: CmdDurationConfig = CmdDurationConfig::try_load(module.config);

    if config.min_time < 0 {
        log::warn!(
            "min_time in [cmd_duration] ({}) was less than zero",
            config.min_time
        );
        return None;
    }

    let elapsed = context.get_cmd_duration()?;
    let config_min = config.min_time as u64;

    if elapsed < config_min {
        return None;
    }

    let parsed = StringFormatter::new(config.format).and_then(|formatter| {
        formatter
            .map_style(|variable| match variable {
                "style" => Some(Ok(config.style)),
                _ => None,
            })
            .map(|variable| match variable {
                "duration" => Some(Ok(render_duration(
                    elapsed,
                    config.show_milliseconds,
                    &config.duration_format,
                ))),
                _ => None,
            })
            .parse(None, Some(context))
    });

    module.set_segments(match parsed {
        Ok(segments) => segments,
        Err(error) => {
            log::warn!("Error in module `cmd_duration`: \n{error}");
            return None;
        }
    });

    Some(undistract_me(module, &config, context, elapsed))
}

#[cfg(not(feature = "notify"))]
fn undistract_me<'a>(
    module: Module<'a>,
    _config: &CmdDurationConfig,
    _context: &'a Context,
    _elapsed: u64,
) -> Module<'a> {
    module
}

#[cfg(feature = "notify")]
fn undistract_me<'a>(
    module: Module<'a>,
    config: &CmdDurationConfig,
    context: &'a Context,
    elapsed: u64,
) -> Module<'a> {
    use notify_rust::{Notification, Timeout};

    if config.show_notifications && config.min_time_to_notify as u64 <= elapsed {
        if cfg!(target_os = "linux") {
            let in_graphical_session = ["DISPLAY", "WAYLAND_DISPLAY", "MIR_SOCKET"]
                .iter()
                .find_map(|&var| context.get_env(var).filter(|val| !val.is_empty()))
                .is_some();

            if !in_graphical_session {
                return module;
            }
        }

        // On macOS 26+ notify-rust will get stuck finding the current application identifier
        // so we set it manually to the default terminal app.
        #[cfg(target_os = "macos")]
        let _ = notify_rust::set_application("com.apple.Terminal");

        let body = format!(
            "Command execution {}",
            anstream::adapter::strip_str(&module.get_segments().concat())
        );

        let timeout = match config.notification_timeout {
            Some(v) => Timeout::Milliseconds(v),
            None => Timeout::Default,
        };

        let mut notification = Notification::new();
        notification
            .summary("Command finished")
            .body(&body)
            .icon("utilities-terminal")
            .timeout(timeout);

        if let Err(err) = notification.show() {
            log::trace!("Cannot show notification: {err}");
        }
    }

    module
}

#[cfg(test)]
mod tests {
    use crate::test::ModuleRenderer;
    use nu_ansi_term::Color;

    #[test]
    fn config_blank_duration_1s() {
        let actual = ModuleRenderer::new("cmd_duration")
            .cmd_duration(1000)
            .collect();

        let expected = None;
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_blank_duration_5s() {
        let actual = ModuleRenderer::new("cmd_duration")
            .cmd_duration(5000)
            .collect();

        let expected = Some(format!("took {} ", Color::Yellow.bold().paint("5s")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_5s_duration_3s() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                min_time = 5000
            })
            .cmd_duration(3000)
            .collect();

        let expected = None;
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_5s_duration_10s() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                min_time = 5000
            })
            .cmd_duration(10000)
            .collect();

        let expected = Some(format!("took {} ", Color::Yellow.bold().paint("10s")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_1s_duration_prefix_underwent() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                format = "underwent [$duration]($style) "
            })
            .cmd_duration(1000)
            .collect();

        let expected = None;
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_5s_duration_prefix_underwent() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                format = "underwent [$duration]($style) "
            })
            .cmd_duration(5000)
            .collect();

        let expected = Some(format!("underwent {} ", Color::Yellow.bold().paint("5s")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_preset_legacy() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                duration_format = "legacy"
                show_milliseconds = true
            })
            .cmd_duration(10_000)
            .collect();

        let expected = Some(format!("took {} ", Color::Yellow.bold().paint("10s0ms")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_preset_clock() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                duration_format = "clock"
            })
            .cmd_duration(90_000)
            .collect();

        let expected = Some(format!("took {} ", Color::Yellow.bold().paint("01:30")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_preset_clock_with_hours_and_milliseconds() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                duration_format = "clock"
                show_milliseconds = true
            })
            .cmd_duration(10_110_500)
            .collect();

        let expected = Some(format!(
            "took {} ",
            Color::Yellow.bold().paint("02:48:30.500")
        ));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_custom_builder_options() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                [cmd_duration.duration_format]
                designator = "short"
                spacing = "between_units"
                comma_after_designator = true
            })
            .cmd_duration(10_110_000)
            .collect();

        let expected = Some(format!(
            "took {} ",
            Color::Yellow.bold().paint("2hrs, 48mins, 30secs")
        ));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_custom_fractional_seconds() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                min_time = 0
                [cmd_duration.duration_format]
                fractional = "second"
                precision = 2
            })
            .cmd_duration(1_250)
            .collect();

        let expected = Some(format!("took {} ", Color::Yellow.bold().paint("1.25s")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_custom_unit_bounds_and_rounding() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                [cmd_duration.duration_format]
                largest_unit = "minute"
                smallest_unit = "second"
                round_mode = "half_expand"
                spacing = "between_units"
            })
            .cmd_duration(3_600_500)
            .collect();

        let expected = Some(format!("took {} ", Color::Yellow.bold().paint("60m 1s")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_custom_padding_and_zero_unit() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                min_time = 0
                [cmd_duration.duration_format]
                padding = 2
                zero_unit = "millisecond"
            })
            .cmd_duration(0)
            .collect();

        let expected = Some(format!("took {} ", Color::Yellow.bold().paint("00ms")));
        assert_eq!(expected, actual);
    }

    #[test]
    fn config_unknown_duration_format_key_preserves_rest_of_module_config() {
        let actual = ModuleRenderer::new("cmd_duration")
            .config(toml::toml! {
                [cmd_duration]
                format = "underwent [$duration]($style) "
                [cmd_duration.duration_format]
                spacing = "between_units"
                unknown_nested_key = true
            })
            .cmd_duration(90_000)
            .collect();

        let expected = Some(format!(
            "underwent {} ",
            Color::Yellow.bold().paint("1m 30s")
        ));
        assert_eq!(expected, actual);
    }
}
