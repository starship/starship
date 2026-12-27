use jiff::{SignedDuration, Span, SpanRound, fmt::friendly::SpanPrinter};

use crate::configs::cmd_duration::{
    DurationFormat, DurationFormatPreset, DurationRoundMode, DurationUnit, FriendlyDurationConfig,
};

/// Render a duration (in milliseconds) according to the configured [`DurationFormat`].
pub fn render_duration(raw_millis: u64, show_millis: bool, format: &DurationFormat) -> String {
    match format {
        DurationFormat::Preset(DurationFormatPreset::Default) => {
            render_friendly(raw_millis, show_millis, &FriendlyDurationConfig::default())
        }
        DurationFormat::Preset(DurationFormatPreset::Legacy) => {
            render_time_legacy(raw_millis, show_millis)
        }
        DurationFormat::Preset(DurationFormatPreset::Clock) => {
            render_time_clock(raw_millis, show_millis)
        }
        DurationFormat::Custom(cfg) => render_friendly(raw_millis, show_millis, cfg),
    }
}

fn render_friendly(raw_millis: u64, show_millis: bool, cfg: &FriendlyDurationConfig) -> String {
    let default_smallest = if show_millis {
        DurationUnit::Millisecond
    } else {
        DurationUnit::Second
    };

    // Preserve millisecond granularity when fractional formatting is enabled
    // unless the user explicitly constrained `smallest_unit`.
    let smallest_unit = cfg.smallest_unit.unwrap_or_else(|| {
        if cfg.fractional.is_some() {
            DurationUnit::Millisecond
        } else {
            default_smallest
        }
    });

    let largest_unit = if cfg.largest_unit < smallest_unit {
        log::warn!(
            "largest_unit ({:?}) in [cmd_duration.duration_format] is smaller than smallest_unit ({:?}); clamping largest_unit to smallest_unit",
            cfg.largest_unit,
            smallest_unit
        );
        smallest_unit
    } else {
        cfg.largest_unit
    };

    let Some(span) = build_span(raw_millis, largest_unit, smallest_unit, cfg.round_mode) else {
        return render_time_legacy(raw_millis, show_millis);
    };

    let zero_unit = cfg
        .zero_unit
        .or(cfg.smallest_unit)
        .unwrap_or(default_smallest);

    let mut printer = SpanPrinter::new()
        .designator(cfg.designator.into())
        .spacing(cfg.spacing.into())
        .direction(cfg.direction.into())
        .comma_after_designator(cfg.comma_after_designator)
        .hours_minutes_seconds(cfg.hours_minutes_seconds)
        .fractional(cfg.fractional.map(Into::into))
        .precision(cfg.precision)
        .zero_unit(zero_unit.into());

    if let Some(padding) = cfg.padding {
        printer = printer.padding(padding);
    }

    printer.span_to_string(&span)
}

fn build_span(
    raw_millis: u64,
    largest_unit: DurationUnit,
    smallest_unit: DurationUnit,
    round_mode: DurationRoundMode,
) -> Option<Span> {
    let millis = match i64::try_from(raw_millis) {
        Ok(ms) => ms,
        Err(err) => {
            log::warn!("Duration ({raw_millis}ms) exceeds jiff range: {err}");
            return None;
        }
    };

    let duration = SignedDuration::from_millis(millis);
    let span = match Span::try_from(duration) {
        Ok(span) => span,
        Err(err) => {
            log::warn!("Failed to convert duration ({raw_millis}ms) to jiff Span: {err}");
            return None;
        }
    };

    let round = SpanRound::new()
        .largest(largest_unit.into())
        .smallest(smallest_unit.into())
        .mode(round_mode.into())
        .days_are_24_hours();

    match span.round(round) {
        Ok(rounded) => Some(rounded),
        Err(err) => {
            log::warn!("Failed to round duration span: {err}");
            None
        }
    }
}

/// Adaptive clock formatter: `MM:SS` under 1 hour, `HH:MM:SS` at 1 hour or more,
/// with `.mmm` appended when `show_millis` is enabled.
fn render_time_clock(raw_millis: u64, show_millis: bool) -> String {
    use std::fmt::Write;

    let millis = raw_millis % 1000;
    let total_seconds = raw_millis / 1000;
    let seconds = total_seconds % 60;
    let total_minutes = total_seconds / 60;
    let minutes = total_minutes % 60;
    let hours = total_minutes / 60;

    let mut out = if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    };

    if show_millis {
        let _ = write!(out, ".{millis:03}");
    }

    out
}

/// Legacy Starship duration formatter that preserves intermediate/trailing zero units
/// (e.g. `1d0h0m0s`, `10s0ms`).
pub fn render_time_legacy(raw_millis: u64, show_millis: bool) -> String {
    // Fast returns for zero cases to render something
    match (raw_millis, show_millis) {
        (0, true) => return "0ms".into(),
        (0..=999, false) => return "0s".into(),
        _ => (),
    }

    // Calculate a simple breakdown into days/hours/minutes/seconds/milliseconds
    let (millis, raw_seconds) = (raw_millis % 1000, raw_millis / 1000);
    let (seconds, raw_minutes) = (raw_seconds % 60, raw_seconds / 60);
    let (minutes, raw_hours) = (raw_minutes % 60, raw_minutes / 60);
    let (hours, days) = (raw_hours % 24, raw_hours / 24);

    // Calculate how long the string will be to allocate once in most cases
    let result_capacity = match raw_millis {
        1..=59 => 3,
        60..=3599 => 6,
        3600..=86399 => 9,
        _ => 12,
    } + if show_millis { 5 } else { 0 };

    let components = [(days, "d"), (hours, "h"), (minutes, "m"), (seconds, "s")];

    // Concat components into result starting from the first non-zero one
    let result = components.iter().fold(
        String::with_capacity(result_capacity),
        |acc, (component, suffix)| match component {
            0 if acc.is_empty() => acc,
            n => acc + &n.to_string() + suffix,
        },
    );

    if show_millis {
        result + &millis.to_string() + "ms"
    } else {
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::configs::cmd_duration::{
        DurationDesignator, DurationDirection, DurationFractionalUnit, DurationSpacing,
    };

    #[test]
    fn default_preset_matches_jiff_compact() {
        let fmt = DurationFormat::Preset(DurationFormatPreset::Default);
        assert_eq!(render_duration(0, true, &fmt), "0ms");
        assert_eq!(render_duration(0, false, &fmt), "0s");
        assert_eq!(render_duration(499, false, &fmt), "0s");
        assert_eq!(render_duration(500, true, &fmt), "500ms");
        assert_eq!(render_duration(500, false, &fmt), "1s");
        assert_eq!(render_duration(10_000, true, &fmt), "10s");
        assert_eq!(render_duration(10_500, true, &fmt), "10s500ms");
        assert_eq!(render_duration(90_000, true, &fmt), "1m30s");
        assert_eq!(render_duration(10_110_000, true, &fmt), "2h48m30s");
        assert_eq!(render_duration(86_400_000, false, &fmt), "1d");
    }

    #[test]
    fn legacy_preset_preserves_zero_units() {
        let fmt = DurationFormat::Preset(DurationFormatPreset::Legacy);
        assert_eq!(render_duration(0, true, &fmt), "0ms");
        assert_eq!(render_duration(0, false, &fmt), "0s");
        assert_eq!(render_duration(500, true, &fmt), "500ms");
        assert_eq!(render_duration(500, false, &fmt), "0s");
        assert_eq!(render_duration(10_000, true, &fmt), "10s0ms");
        assert_eq!(render_duration(90_000, true, &fmt), "1m30s0ms");
        assert_eq!(render_duration(10_110_000, true, &fmt), "2h48m30s0ms");
        assert_eq!(render_duration(86_400_000, false, &fmt), "1d0h0m0s");
    }

    #[test]
    fn clock_preset_formats_adaptive_mm_ss_and_hh_mm_ss() {
        let fmt = DurationFormat::Preset(DurationFormatPreset::Clock);
        assert_eq!(render_duration(0, false, &fmt), "00:00");
        assert_eq!(render_duration(5_000, false, &fmt), "00:05");
        assert_eq!(render_duration(90_000, false, &fmt), "01:30");
        assert_eq!(render_duration(3_599_000, false, &fmt), "59:59");
        assert_eq!(render_duration(3_600_000, false, &fmt), "01:00:00");
        assert_eq!(render_duration(10_110_000, false, &fmt), "02:48:30");
        assert_eq!(render_duration(90_000_000, false, &fmt), "25:00:00");
        assert_eq!(render_duration(1_500, true, &fmt), "00:01.500");
        assert_eq!(render_duration(10_110_050, true, &fmt), "02:48:30.050");
    }

    #[test]
    fn custom_designator_spacing_and_commas() {
        let fmt = DurationFormat::Custom(FriendlyDurationConfig {
            designator: DurationDesignator::Verbose,
            spacing: DurationSpacing::BetweenUnitsAndDesignators,
            comma_after_designator: true,
            ..FriendlyDurationConfig::default()
        });
        assert_eq!(
            render_duration(10_110_000, false, &fmt),
            "2 hours, 48 minutes, 30 seconds"
        );
    }

    #[test]
    fn custom_fractional_and_precision() {
        let fmt = DurationFormat::Custom(FriendlyDurationConfig {
            fractional: Some(DurationFractionalUnit::Second),
            precision: Some(2),
            ..FriendlyDurationConfig::default()
        });
        assert_eq!(render_duration(1_500, false, &fmt), "1.50s");
    }

    #[test]
    fn custom_rounding_and_unit_bounds() {
        let fmt = DurationFormat::Custom(FriendlyDurationConfig {
            largest_unit: DurationUnit::Minute,
            smallest_unit: Some(DurationUnit::Second),
            round_mode: DurationRoundMode::HalfExpand,
            ..FriendlyDurationConfig::default()
        });
        assert_eq!(render_duration(3_600_500, false, &fmt), "60m1s");
    }

    #[test]
    fn custom_direction_and_padding() {
        let fmt = DurationFormat::Custom(FriendlyDurationConfig {
            direction: DurationDirection::ForceSign,
            padding: Some(2),
            spacing: DurationSpacing::BetweenUnits,
            ..FriendlyDurationConfig::default()
        });
        assert_eq!(render_duration(65_000, false, &fmt), "+01m 05s");
    }

    #[test]
    fn invalid_largest_smaller_than_smallest_clamps_gracefully() {
        let fmt = DurationFormat::Custom(FriendlyDurationConfig {
            largest_unit: DurationUnit::Second,
            smallest_unit: Some(DurationUnit::Minute),
            ..FriendlyDurationConfig::default()
        });
        assert_eq!(render_duration(125_000, false, &fmt), "2m");
    }
}
