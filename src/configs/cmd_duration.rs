use jiff::{
    RoundMode, Unit,
    fmt::friendly::{Designator, Direction, FractionalUnit, Spacing},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct CmdDurationConfig<'a> {
    pub min_time: i64,
    pub format: &'a str,
    pub style: &'a str,
    pub show_milliseconds: bool,
    pub duration_format: DurationFormat,
    pub disabled: bool,
    pub show_notifications: bool,
    pub min_time_to_notify: i64,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub notification_timeout: Option<u32>,
}

impl Default for CmdDurationConfig<'_> {
    fn default() -> Self {
        Self {
            min_time: 2_000,
            format: "took [$duration]($style) ",
            show_milliseconds: false,
            duration_format: DurationFormat::default(),
            style: "yellow bold",
            disabled: false,
            show_notifications: false,
            min_time_to_notify: 45_000,
            notification_timeout: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum DurationFormat {
    Preset(DurationFormatPreset),
    Custom(FriendlyDurationConfig),
}

impl<'de> Deserialize<'de> for DurationFormat {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct DurationFormatVisitor;

        impl<'de> serde::de::Visitor<'de> for DurationFormatVisitor {
            type Value = DurationFormat;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str(
                    "a duration format preset string or a table of friendly duration options",
                )
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                DurationFormatPreset::deserialize(serde::de::value::StrDeserializer::new(value))
                    .map(DurationFormat::Preset)
            }

            fn visit_map<M>(self, map: M) -> Result<Self::Value, M::Error>
            where
                M: serde::de::MapAccess<'de>,
            {
                FriendlyDurationConfig::deserialize(serde::de::value::MapAccessDeserializer::new(
                    map,
                ))
                .map(DurationFormat::Custom)
            }
        }

        deserializer.deserialize_any(DurationFormatVisitor)
    }
}

impl Default for DurationFormat {
    fn default() -> Self {
        Self::Preset(DurationFormatPreset::Default)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum DurationFormatPreset {
    #[default]
    Default,
    Legacy,
    Clock,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(default)]
pub struct FriendlyDurationConfig {
    pub designator: DurationDesignator,
    pub spacing: DurationSpacing,
    pub direction: DurationDirection,
    pub comma_after_designator: bool,
    pub hours_minutes_seconds: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fractional: Option<DurationFractionalUnit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "config-schema", schemars(range(max = 9)))]
    pub precision: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zero_unit: Option<DurationUnit>,
    pub largest_unit: DurationUnit,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smallest_unit: Option<DurationUnit>,
    pub round_mode: DurationRoundMode,
}

impl Default for FriendlyDurationConfig {
    fn default() -> Self {
        Self {
            designator: DurationDesignator::Compact,
            spacing: DurationSpacing::None,
            direction: DurationDirection::Auto,
            comma_after_designator: false,
            hours_minutes_seconds: false,
            fractional: None,
            precision: None,
            padding: None,
            zero_unit: None,
            largest_unit: DurationUnit::Day,
            smallest_unit: None,
            round_mode: DurationRoundMode::HalfExpand,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum DurationDesignator {
    Verbose,
    Short,
    #[default]
    Compact,
    HumanTime,
}

impl From<DurationDesignator> for Designator {
    fn from(value: DurationDesignator) -> Self {
        match value {
            DurationDesignator::Verbose => Self::Verbose,
            DurationDesignator::Short => Self::Short,
            DurationDesignator::Compact => Self::Compact,
            DurationDesignator::HumanTime => Self::HumanTime,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum DurationSpacing {
    #[default]
    None,
    BetweenUnits,
    BetweenUnitsAndDesignators,
}

impl From<DurationSpacing> for Spacing {
    fn from(value: DurationSpacing) -> Self {
        match value {
            DurationSpacing::None => Self::None,
            DurationSpacing::BetweenUnits => Self::BetweenUnits,
            DurationSpacing::BetweenUnitsAndDesignators => Self::BetweenUnitsAndDesignators,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum DurationDirection {
    #[default]
    Auto,
    Sign,
    ForceSign,
    Suffix,
}

impl From<DurationDirection> for Direction {
    fn from(value: DurationDirection) -> Self {
        match value {
            DurationDirection::Auto => Self::Auto,
            DurationDirection::Sign => Self::Sign,
            DurationDirection::ForceSign => Self::ForceSign,
            DurationDirection::Suffix => Self::Suffix,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum DurationFractionalUnit {
    Hour,
    Minute,
    Second,
    Millisecond,
    Microsecond,
}

impl From<DurationFractionalUnit> for FractionalUnit {
    fn from(value: DurationFractionalUnit) -> Self {
        match value {
            DurationFractionalUnit::Hour => Self::Hour,
            DurationFractionalUnit::Minute => Self::Minute,
            DurationFractionalUnit::Second => Self::Second,
            DurationFractionalUnit::Millisecond => Self::Millisecond,
            DurationFractionalUnit::Microsecond => Self::Microsecond,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum DurationUnit {
    Millisecond,
    Second,
    Minute,
    Hour,
    #[default]
    Day,
    Week,
}

impl From<DurationUnit> for Unit {
    fn from(value: DurationUnit) -> Self {
        match value {
            DurationUnit::Millisecond => Self::Millisecond,
            DurationUnit::Second => Self::Second,
            DurationUnit::Minute => Self::Minute,
            DurationUnit::Hour => Self::Hour,
            DurationUnit::Day => Self::Day,
            DurationUnit::Week => Self::Week,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum DurationRoundMode {
    Ceil,
    Floor,
    Expand,
    Trunc,
    HalfCeil,
    HalfFloor,
    HalfTrunc,
    #[default]
    HalfExpand,
    HalfEven,
}

impl From<DurationRoundMode> for RoundMode {
    fn from(value: DurationRoundMode) -> Self {
        match value {
            DurationRoundMode::Ceil => Self::Ceil,
            DurationRoundMode::Floor => Self::Floor,
            DurationRoundMode::Expand => Self::Expand,
            DurationRoundMode::Trunc => Self::Trunc,
            DurationRoundMode::HalfCeil => Self::HalfCeil,
            DurationRoundMode::HalfFloor => Self::HalfFloor,
            DurationRoundMode::HalfTrunc => Self::HalfTrunc,
            DurationRoundMode::HalfExpand => Self::HalfExpand,
            DurationRoundMode::HalfEven => Self::HalfEven,
        }
    }
}
