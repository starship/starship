use crate::configs::Palette;
use crate::context::{Context, Detected};

use crate::utils;
#[cfg(feature = "config-schema")]
pub use crate::utils::serde::populate_flattened_defaults;
pub use crate::utils::serde::{
    ConfigFragment, InPlaceSeed, LazyConfig, StarshipConfig, StaticDefault, ValueDeserializer,
    ValueRef,
};
use nu_ansi_term::Color;
use serde::{
    Deserialize, Deserializer, Serialize, de::Error as SerdeError, de::value::Error as ValueError,
};

use std::borrow::Cow;
use std::clone::Clone;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::PathBuf;

use toml::Value;

/// Zero-allocation wrapper for string lists whose defaults are static slices.
#[derive(Clone, Debug)]
pub enum StrList {
    Static(&'static [&'static str]),
    Owned(Vec<Box<str>>),
}

impl Default for StrList {
    fn default() -> Self {
        Self::Static(&[])
    }
}

impl StrList {
    pub const fn from_static(items: &'static [&'static str]) -> Self {
        Self::Static(items)
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Static(items) => items.len(),
            Self::Owned(items) => items.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> StrListIter<'_> {
        let inner = match self {
            Self::Static(items) => StrListIterInner::Static(items.iter()),
            Self::Owned(items) => StrListIterInner::Owned(items.iter()),
        };
        StrListIter(inner)
    }
}

enum StrListIterInner<'a> {
    Static(std::slice::Iter<'a, &'static str>),
    Owned(std::slice::Iter<'a, Box<str>>),
}

pub struct StrListIter<'a>(StrListIterInner<'a>);

impl<'a> Iterator for StrListIter<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.0 {
            StrListIterInner::Static(iter) => iter.next().copied(),
            StrListIterInner::Owned(iter) => iter.next().map(AsRef::as_ref),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match &self.0 {
            StrListIterInner::Static(iter) => iter.size_hint(),
            StrListIterInner::Owned(iter) => iter.size_hint(),
        }
    }
}

impl DoubleEndedIterator for StrListIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        match &mut self.0 {
            StrListIterInner::Static(iter) => iter.next_back().copied(),
            StrListIterInner::Owned(iter) => iter.next_back().map(AsRef::as_ref),
        }
    }
}

impl ExactSizeIterator for StrListIter<'_> {}

impl<'a> IntoIterator for &'a StrList {
    type Item = &'a str;
    type IntoIter = StrListIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl PartialEq for StrList {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl Eq for StrList {}

impl PartialEq<[&str]> for StrList {
    fn eq(&self, other: &[&str]) -> bool {
        self.iter().eq(other.iter().copied())
    }
}

impl PartialEq<&[&str]> for StrList {
    fn eq(&self, other: &&[&str]) -> bool {
        self.iter().eq(other.iter().copied())
    }
}

impl<const N: usize> PartialEq<[&str; N]> for StrList {
    fn eq(&self, other: &[&str; N]) -> bool {
        self.iter().eq(other.iter().copied())
    }
}

impl From<&'static [&'static str]> for StrList {
    fn from(items: &'static [&'static str]) -> Self {
        Self::Static(items)
    }
}

impl From<Vec<Box<str>>> for StrList {
    fn from(items: Vec<Box<str>>) -> Self {
        Self::Owned(items)
    }
}

impl Serialize for StrList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::Static(items) => items.serialize(serializer),
            Self::Owned(items) => items.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for StrList {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Vec::<Box<str>>::deserialize(deserializer).map(Self::Owned)
    }
}

#[cfg(feature = "config-schema")]
impl schemars::JsonSchema for StrList {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        <Vec<String> as schemars::JsonSchema>::schema_name()
    }

    fn schema_id() -> Cow<'static, str> {
        <Vec<String> as schemars::JsonSchema>::schema_id()
    }

    fn json_schema(generator: &mut schemars::generate::SchemaGenerator) -> schemars::Schema {
        <Vec<String> as schemars::JsonSchema>::json_schema(generator)
    }
}

/// Zero-allocation wrapper for command lists whose defaults are static slices.
#[derive(Clone, Debug)]
pub enum CommandList {
    Static(&'static [&'static [&'static str]]),
    Owned(Vec<Vec<Box<str>>>),
}

impl Default for CommandList {
    fn default() -> Self {
        Self::Static(&[])
    }
}

impl CommandList {
    pub const fn from_static(cmds: &'static [&'static [&'static str]]) -> Self {
        Self::Static(cmds)
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Static(cmds) => cmds.len(),
            Self::Owned(cmds) => cmds.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = StrListIter<'_>> + DoubleEndedIterator {
        (0..self.len()).map(|i| match self {
            Self::Static(cmds) => StrListIter(StrListIterInner::Static(cmds[i].iter())),
            Self::Owned(cmds) => StrListIter(StrListIterInner::Owned(cmds[i].iter())),
        })
    }

    pub fn exec_return_first(&self, context: &Context) -> Option<crate::utils::CommandOutput> {
        match self {
            Self::Static(cmds) => context.exec_cmds_return_first(cmds),
            Self::Owned(cmds) => context.exec_cmds_return_first(cmds),
        }
    }
}

impl PartialEq for CommandList {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().zip(other.iter()).all(|(a, b)| a.eq(b))
    }
}

impl Eq for CommandList {}

impl Serialize for CommandList {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::Static(cmds) => cmds.serialize(serializer),
            Self::Owned(cmds) => cmds.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for CommandList {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Vec::<Vec<Box<str>>>::deserialize(deserializer).map(Self::Owned)
    }
}

#[cfg(feature = "config-schema")]
impl schemars::JsonSchema for CommandList {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        <Vec<Vec<String>> as schemars::JsonSchema>::schema_name()
    }

    fn schema_id() -> Cow<'static, str> {
        <Vec<Vec<String>> as schemars::JsonSchema>::schema_id()
    }

    fn json_schema(generator: &mut schemars::generate::SchemaGenerator) -> schemars::Schema {
        <Vec<Vec<String>> as schemars::JsonSchema>::json_schema(generator)
    }
}

/// Shared base display options flattened into standard module configs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, StarshipConfig)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "config-schema", schemars(description = ""))]
#[serde(default)]
pub struct CommonConfig {
    pub format: Cow<'static, str>,
    pub symbol: Cow<'static, str>,
    pub style: Cow<'static, str>,
    pub disabled: bool,
}

/// Shared display and version formatting options flattened into toolchain version modules.
/// Supplies the common `via [$symbol($version )]($style)` format and `v${raw}` version_format once.
#[derive(Clone, Debug, PartialEq, Serialize, StarshipConfig)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "config-schema", schemars(description = ""))]
#[serde(default)]
pub struct VersionDisplayConfig {
    pub format: Cow<'static, str>,
    pub version_format: Cow<'static, str>,
    pub symbol: Cow<'static, str>,
    pub style: Cow<'static, str>,
    pub disabled: bool,
}

impl Default for VersionDisplayConfig {
    fn default() -> Self {
        Self {
            format: Cow::Borrowed("via [$symbol($version )]($style)"),
            version_format: Cow::Borrowed("v${raw}"),
            symbol: Cow::Borrowed(""),
            style: Cow::Borrowed(""),
            disabled: false,
        }
    }
}

impl VersionDisplayConfig {
    pub const fn new(symbol: &'static str, style: &'static str) -> Self {
        Self {
            format: Cow::Borrowed("via [$symbol($version )]($style)"),
            version_format: Cow::Borrowed("v${raw}"),
            symbol: Cow::Borrowed(symbol),
            style: Cow::Borrowed(style),
            disabled: false,
        }
    }

    #[must_use]
    pub fn with_format(mut self, format: &'static str) -> Self {
        self.format = Cow::Borrowed(format);
        self
    }

    #[must_use]
    pub fn with_version_format(mut self, version_format: &'static str) -> Self {
        self.version_format = Cow::Borrowed(version_format);
        self
    }

    #[must_use]
    pub const fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Shared file/extension/folder/env-var detection options flattened into module configs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, StarshipConfig)]
#[cfg_attr(feature = "config-schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "config-schema", schemars(description = ""))]
#[serde(default)]
pub struct DetectConfig {
    pub detect_extensions: StrList,
    pub detect_files: StrList,
    pub detect_folders: StrList,
    pub detect_env_vars: StrList,
}

impl DetectConfig {
    pub const fn new(
        extensions: &'static [&'static str],
        files: &'static [&'static str],
        folders: &'static [&'static str],
    ) -> Self {
        Self {
            detect_extensions: StrList::Static(extensions),
            detect_files: StrList::Static(files),
            detect_folders: StrList::Static(folders),
            detect_env_vars: StrList::Static(&[]),
        }
    }

    #[must_use]
    pub fn with_env_vars(mut self, env_vars: &'static [&'static str]) -> Self {
        self.detect_env_vars = StrList::Static(env_vars);
        self
    }

    /// Returns whether the current directory in `context` matches the file, extension, and folder rules.
    pub fn is_dir_match(&self, context: &Context) -> bool {
        context.dir_contents().is_ok_and(|dir| {
            dir.matches(
                &self.detect_extensions,
                &self.detect_files,
                &self.detect_folders,
            )
        })
    }

    /// Returns whether the current directory or environment in `context` matches these detection rules.
    pub fn is_match(&self, context: &Context) -> bool {
        match context.detect_env_vars2(&self.detect_env_vars) {
            Detected::Negated => false,
            Detected::Yes => true,
            Detected::Empty => self.is_dir_match(context),
            Detected::No if self.detect_env_vars.iter().all(|env| env.starts_with('!')) => true,
            Detected::No => self.is_dir_match(context),
        }
    }
}

/// Root config of a module.
pub trait ModuleConfig<'a, E>
where
    Self: Default,
    E: SerdeError,
{
    /// Construct a `ModuleConfig` from a toml value.
    fn from_config<V: Into<ValueRef<'a>>>(config: V) -> Result<Self, E>;

    /// Loads the TOML value into the config.
    /// Missing values are set to their default values.
    /// On error, logs an error message.
    fn load<V: Into<ValueRef<'a>>>(config: V) -> Self {
        match Self::from_config(config) {
            Ok(config) => config,
            Err(e) => {
                log::warn!("Failed to load config value: {e}");
                Self::default()
            }
        }
    }

    /// Helper function that will call `ModuleConfig::from_config(config)` if config is Some,
    /// or `ModuleConfig::default()` if config is None.
    fn try_load<V: Into<ValueRef<'a>>>(config: Option<V>) -> Self {
        config.map(Into::into).map(Self::load).unwrap_or_default()
    }
}

impl<'a, T: Deserialize<'a> + Default> ModuleConfig<'a, ValueError> for T {
    /// Create `ValueDeserializer` wrapper and use it to call `Deserialize::deserialize` on it.
    fn from_config<V: Into<ValueRef<'a>>>(config: V) -> Result<Self, ValueError> {
        let config = config.into();
        let deserializer = ValueDeserializer::new(config);
        T::deserialize(deserializer).or_else(|err| {
            // If the error is an unrecognized key, print a warning and run
            // deserialize ignoring that error. Otherwise, just return the error
            if err.to_string().contains("Unknown key") {
                log::warn!("{err}");
                let deserializer2 = ValueDeserializer::new(config).with_allow_unknown_keys();
                T::deserialize(deserializer2)
            } else {
                Err(err)
            }
        })
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[cfg_attr(
    feature = "config-schema",
    derive(schemars::JsonSchema),
    schemars(deny_unknown_fields)
)]
#[serde(untagged)]
pub enum Either<A, B> {
    First(A),
    Second(B),
}

/// A wrapper around `Vec<T>` that implements `ModuleConfig`, and either
/// accepts a value of type `T` or a list of values of type `T`.
#[derive(Clone, Default, Serialize)]
pub struct VecOr<T>(pub Vec<T>);

impl<'de, T> Deserialize<'de> for VecOr<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let either = Either::<Vec<T>, T>::deserialize(deserializer)?;
        match either {
            Either::First(v) => Ok(Self(v)),
            Either::Second(s) => Ok(Self(vec![s])),
        }
    }
}

#[cfg(feature = "config-schema")]
impl<T> schemars::JsonSchema for VecOr<T>
where
    T: schemars::JsonSchema + Sized,
{
    fn schema_name() -> Cow<'static, str> {
        // `Either::<T, Vec<T>>::schema_name()` is not unique per `T`; nested `VecOr`s must not share a `$defs` entry.
        Cow::Owned(format!("VecOr_{}", T::schema_name()))
    }

    fn schema_id() -> Cow<'static, str> {
        Cow::Owned(format!("{}::VecOr<{}>", module_path!(), T::schema_id()))
    }

    fn json_schema(generator: &mut schemars::generate::SchemaGenerator) -> schemars::Schema {
        Either::<T, Vec<T>>::json_schema(generator)
    }
}

macro_rules! define_typed_modules {
    ($($name:ident: $ty:ty),* $(,)?) => {
        /// Directly deserialized module configs that bypass `toml::Value`.
        #[derive(Debug, Default)]
        pub struct TypedModules {
            $(pub $name: LazyConfig<$ty>,)*
        }

        impl TypedModules {
            /// Returns `Some(disabled)` for directly deserialized modules, or `None` for unmigrated modules.
            pub fn is_module_disabled(&self, name: &str) -> Option<bool> {
                match name {
                    $(stringify!($name) => Some(self.$name.disabled),)*
                    _ => None,
                }
            }

            fn deserialize_field<'de, A>(&mut self, key: &str, map: &mut A) -> Result<bool, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                match key {
                    $(stringify!($name) => {
                        map.next_value_seed(InPlaceSeed(&mut self.$name))?;
                        Ok(true)
                    })*
                    _ => Ok(false),
                }
            }

            fn extract_from_table(table: &mut toml::Table) -> Self {
                let mut typed = Self::default();
                $(
                    if let Some(val) = table.remove(stringify!($name)) {
                        typed.$name = LazyConfig::<$ty>::load(&val);
                    }
                )*
                typed
            }
        }
    };
}

define_typed_modules! {
    c: crate::configs::c::CConfig,
    cpp: crate::configs::cpp::CppConfig,
    fortran: crate::configs::fortran::FortranConfig,
    git_commit: crate::configs::git_commit::GitCommitConfig,
    git_tag: crate::configs::git_tag::GitTagConfig,
    golang: crate::configs::go::GoConfig,
    nodejs: crate::configs::nodejs::NodejsConfig,
    rust: crate::configs::rust::RustConfig,
    zig: crate::configs::zig::ZigConfig,
}

/// Root config of starship.
#[derive(Default)]
pub struct StarshipConfig {
    pub config: Option<toml::Table>,
    pub typed: TypedModules,
}

impl StarshipConfig {
    /// Initialize the Config struct
    pub fn initialize(config_file_path: Option<&OsStr>) -> Self {
        let paths: Vec<PathBuf> = config_file_path.map(PathBuf::from).into_iter().collect();
        Self::initialize_from_paths(&paths).0
    }

    /// Initialize the Config struct from an ordered list of candidate paths.
    /// Returns the loaded config and the path of the file that was read, if any.
    pub fn initialize_from_paths(paths: &[PathBuf]) -> (Self, Option<PathBuf>) {
        let Some((path, toml_content)) = Self::read_config_content_from_paths(paths).ok().flatten()
        else {
            return (Self::default(), None);
        };

        let config = match Self::from_toml_str(&toml_content) {
            Ok(parsed) => {
                log::debug!("Config parsed: {:?}", parsed.config);
                parsed
            }
            Err(error) => {
                log::error!("Unable to parse the config file: {error}");
                Self::default()
            }
        };

        (config, Some(path))
    }

    /// Parse a TOML configuration string directly into typed modules where supported,
    /// keeping unmigrated modules and root keys in the fallback `toml::Table`.
    pub fn from_toml_str(toml_content: &str) -> Result<Self, toml::de::Error> {
        struct HybridConfigVisitor;

        impl<'de> serde::de::Visitor<'de> for HybridConfigVisitor {
            type Value = StarshipConfig;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a starship configuration table")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut typed = TypedModules::default();
                let mut table = toml::Table::new();

                while let Some(key) = map.next_key::<Cow<'de, str>>()? {
                    if !typed.deserialize_field(&key, &mut map)? {
                        let value: Value = map.next_value()?;
                        table.insert(key.into_owned(), value);
                    }
                }

                Ok(StarshipConfig {
                    config: Some(table),
                    typed,
                })
            }
        }

        let deserializer = toml::Deserializer::parse(toml_content)?;
        deserializer.deserialize_map(HybridConfigVisitor)
    }

    /// Construct a `StarshipConfig` from an existing `toml::Table`, extracting supported
    /// modules into `typed`.
    pub fn from_table(mut table: toml::Table) -> Self {
        let typed = TypedModules::extract_from_table(&mut table);
        Self {
            config: Some(table),
            typed,
        }
    }

    pub fn read_config_content_as_str(config_file_path: Option<&OsStr>) -> Option<String> {
        let paths: Vec<PathBuf> = config_file_path.map(PathBuf::from).into_iter().collect();
        Self::read_config_content_from_paths(&paths)
            .ok()
            .flatten()
            .map(|(_, content)| content)
    }

    /// Read the first existing config file from an ordered list of candidate paths.
    /// Attempts reading directly (avoiding TOCTOU existence checks), falling through
    /// to the next candidate only on `ErrorKind::NotFound`.
    pub fn read_config_content_from_paths(
        paths: &[PathBuf],
    ) -> std::io::Result<Option<(PathBuf, String)>> {
        if paths.is_empty() {
            log::debug!(
                "Unable to determine `config_file_path`. Perhaps `utils::home_dir` is not defined on your platform?"
            );
            return Ok(None);
        }

        log::trace!("Searching config file candidates: {paths:?}");

        for config_file_path in paths {
            match utils::read_file(config_file_path) {
                Ok(content) => {
                    log::debug!("Loaded config file from {config_file_path:?}");
                    log::trace!("Config file content: \"\n{content}\"");
                    return Ok(Some((config_file_path.clone(), content)));
                }
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    log::debug!("Config file not found at {config_file_path:?}: {e}");
                }
                Err(e) => {
                    log::error!(
                        "Unable to read config file content from {config_file_path:?}: {e}"
                    );
                    return Err(e);
                }
            }
        }

        log::debug!("No config file found in candidate paths: {paths:?}");
        Ok(None)
    }

    /// Get the subset of the table for a module by its name
    pub fn get_module_config(&self, module_name: &str) -> Option<&Value> {
        let module_config = self.get_config(&[module_name]);
        if module_config.is_some() {
            log::debug!("Config found for \"{module_name}\": {module_config:?}");
        }
        module_config
    }

    /// Get the value of the config in a specific path
    pub fn get_config(&self, path: &[&str]) -> Option<&Value> {
        let mut prev_table = self.config.as_ref()?;

        assert_ne!(
            path.len(),
            0,
            "Starship::get_config called with an empty path"
        );

        let (table_options, _) = path.split_at(path.len() - 1);

        // Assumes all keys except the last in path has a table
        for option in table_options {
            if let Some(value) = prev_table.get(*option) {
                if let Some(value) = value.as_table() {
                    prev_table = value;
                } else {
                    log::trace!(
                        "No config found for \"{}\": \"{}\" is not a table",
                        path.join("."),
                        option
                    );
                    return None;
                }
            } else {
                log::trace!(
                    "No config found for \"{}\": Option \"{}\" not found",
                    path.join("."),
                    option
                );
                return None;
            }
        }

        let last_option = path.last().unwrap();
        let value = prev_table.get(*last_option);
        if value.is_none() {
            log::trace!(
                "No config found for \"{}\": Option \"{}\" not found",
                path.join("."),
                last_option
            );
        }
        value
    }

    /// Get the subset of the table for a custom module by its name
    pub fn get_custom_module_config(&self, module_name: &str) -> Option<&Value> {
        let module_config = self.get_config(&["custom", module_name]);
        if module_config.is_some() {
            log::debug!("Custom config found for \"{module_name}\": {module_config:?}");
        }
        module_config
    }

    /// Get the table of all the registered custom modules, if any
    pub fn get_custom_modules(&self) -> Option<&toml::value::Table> {
        self.get_config(&["custom"])?.as_table()
    }
    /// Get the table of all the registered `env_var` modules, if any
    pub fn get_env_var_modules(&self) -> Option<&toml::value::Table> {
        self.get_config(&["env_var"])?.as_table()
    }
}

/// Deserialize a style string in the starship format with serde
pub fn deserialize_style<'de, D>(de: D) -> Result<Style, D::Error>
where
    D: Deserializer<'de>,
{
    Cow::<'_, str>::deserialize(de).and_then(|s| {
        parse_style_string(s.as_ref(), None).ok_or_else(|| D::Error::custom("Invalid style string"))
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum PrevColor {
    Fg,
    Bg,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
/// Wrapper for `nu_ansi_term::Style` that supports referencing the previous style's foreground/background color.
pub struct Style {
    style: nu_ansi_term::Style,
    bg: Option<PrevColor>,
    fg: Option<PrevColor>,
}

impl Style {
    /// Whether the style takes a color from the style before it.
    pub fn references_previous(&self) -> bool {
        self.fg.is_some() || self.bg.is_some()
    }

    pub const fn to_ansi_style(&self, prev: Option<&nu_ansi_term::Style>) -> nu_ansi_term::Style {
        let Some(prev_style) = prev else {
            return self.style;
        };

        let mut current = self.style;

        if let Some(prev_color) = self.bg {
            match prev_color {
                PrevColor::Fg => current.background = prev_style.foreground,
                PrevColor::Bg => current.background = prev_style.background,
            }
        }

        if let Some(prev_color) = self.fg {
            match prev_color {
                PrevColor::Fg => current.foreground = prev_style.foreground,
                PrevColor::Bg => current.foreground = prev_style.background,
            }
        }

        current
    }

    fn map_style<F>(&self, f: F) -> Self
    where
        F: FnOnce(&nu_ansi_term::Style) -> nu_ansi_term::Style,
    {
        Self {
            style: f(&self.style),
            ..*self
        }
    }

    const fn fg(&self, prev_color: PrevColor) -> Self {
        Self {
            fg: Some(prev_color),
            ..*self
        }
    }

    const fn bg(&self, prev_color: PrevColor) -> Self {
        Self {
            bg: Some(prev_color),
            ..*self
        }
    }
}

impl From<nu_ansi_term::Style> for Style {
    fn from(value: nu_ansi_term::Style) -> Self {
        Self {
            style: value,
            ..Default::default()
        }
    }
}

impl From<nu_ansi_term::Color> for Style {
    fn from(value: nu_ansi_term::Color) -> Self {
        Self {
            style: value.into(),
            ..Default::default()
        }
    }
}

/** Parse a style string which represents an ansi style. Valid tokens in the style
 string include the following:
 - 'fg:<color>'    (specifies that the color read should be a foreground color)
 - 'bg:<color>'    (specifies that the color read should be a background color)
 - 'underline'
 - 'bold'
 - 'italic'
 - 'inverted'
 - 'blink'
 - '`prev_fg`'        (specifies the color should be the previous foreground color)
 - '`prev_bg`'        (specifies the color should be the previous background color)
 - '<color>'       (see the `parse_color_string` doc for valid color strings)
*/
pub fn parse_style_string(style_string: &str, context: Option<&Context>) -> Option<Style> {
    style_string
        .split_whitespace()
        .try_fold(Style::default(), |style, token| {
            let token = token.to_lowercase();

            // Check for FG/BG identifiers and strip them off if appropriate
            // If col_fg is true, color the foreground. If it's false, color the background.
            let (token, col_fg) = if token.as_str().starts_with("fg:") {
                (token.trim_start_matches("fg:").to_owned(), true)
            } else if token.as_str().starts_with("bg:") {
                (token.trim_start_matches("bg:").to_owned(), false)
            } else {
                (token, true) // Bare colors are assumed to color the foreground
            };

            match token.as_str() {
                "underline" => Some(style.map_style(nu_ansi_term::Style::underline)),
                "bold" => Some(style.map_style(nu_ansi_term::Style::bold)),
                "italic" => Some(style.map_style(nu_ansi_term::Style::italic)),
                "dimmed" => Some(style.map_style(nu_ansi_term::Style::dimmed)),
                "inverted" => Some(style.map_style(nu_ansi_term::Style::reverse)),
                "blink" => Some(style.map_style(nu_ansi_term::Style::blink)),
                "hidden" => Some(style.map_style(nu_ansi_term::Style::hidden)),
                "strikethrough" => Some(style.map_style(nu_ansi_term::Style::strikethrough)),

                "prev_fg" if col_fg => Some(style.fg(PrevColor::Fg)),
                "prev_fg" => Some(style.bg(PrevColor::Fg)),

                "prev_bg" if col_fg => Some(style.fg(PrevColor::Bg)),
                "prev_bg" => Some(style.bg(PrevColor::Bg)),

                // When the string is supposed to be a color:
                // Decide if we yield none, reset background or set color.
                color_string => {
                    if color_string == "none" && col_fg {
                        None // fg:none yields no style.
                    } else {
                        // Either bg or valid color or both.
                        let parsed = parse_color_string(
                            color_string,
                            context.and_then(|x| {
                                get_palette(
                                    &x.root_config.palettes,
                                    x.root_config.palette.as_deref(),
                                )
                            }),
                        );
                        // bg + invalid color = reset the background to default.
                        if !col_fg && parsed.is_none() {
                            let mut new_style = style;
                            new_style.style.background = Option::None;
                            new_style.bg = None;
                            Some(new_style)
                        } else {
                            // Valid color, apply color to either bg or fg
                            parsed.map(|ansi_color| {
                                if col_fg {
                                    let mut new_style = style.map_style(|s| s.fg(ansi_color));
                                    new_style.fg = None;
                                    new_style
                                } else {
                                    let mut new_style = style.map_style(|s| s.on(ansi_color));
                                    new_style.bg = None;
                                    new_style
                                }
                            })
                        }
                    }
                }
            }
        })
}

/** Parse a string that represents a color setting, returning None if this fails
 There are three valid color formats:
  - #RRGGBB      (a hash followed by an RGB hex)
  - u8           (a number from 0-255, representing an ANSI color)
  - colstring    (one of the 16 predefined color strings or a custom user-defined color)
*/
fn parse_color_string(
    color_string: &str,
    palette: Option<&Palette>,
) -> Option<nu_ansi_term::Color> {
    // Parse RGB hex values
    log::trace!("Parsing color_string: {color_string}");
    if color_string.starts_with('#') {
        log::trace!("Attempting to read hexadecimal color string: {color_string}");
        if color_string.len() != 7
            || !color_string.as_bytes()[1..]
                .iter()
                .all(u8::is_ascii_hexdigit)
        {
            log::debug!("Could not parse hexadecimal string: {color_string}");
            return None;
        }
        let r: u8 = u8::from_str_radix(&color_string[1..3], 16).ok()?;
        let g: u8 = u8::from_str_radix(&color_string[3..5], 16).ok()?;
        let b: u8 = u8::from_str_radix(&color_string[5..7], 16).ok()?;
        log::trace!("Read RGB color string: {r},{g},{b}");
        return Some(Color::Rgb(r, g, b));
    }

    // Parse a u8 (ansi color)
    if let Result::Ok(ansi_color_num) = color_string.parse::<u8>() {
        log::trace!("Read ANSI color string: {ansi_color_num}");
        return Some(Color::Fixed(ansi_color_num));
    }

    // Check palette for a matching user-defined color
    if let Some(palette_color) = palette.as_ref().and_then(|x| x.get(color_string)) {
        log::trace!("Read user-defined color string: {color_string} defined as {palette_color}");
        return parse_color_string(palette_color, None);
    }

    // Check for any predefined color strings
    // There are no predefined enums for bright colors, so we use Color::Fixed
    let predefined_color = match color_string.to_lowercase().as_str() {
        "black" => Some(Color::Black),
        "red" => Some(Color::Red),
        "green" => Some(Color::Green),
        "yellow" => Some(Color::Yellow),
        "blue" => Some(Color::Blue),
        "purple" => Some(Color::Purple),
        "cyan" => Some(Color::Cyan),
        "white" => Some(Color::White),
        "bright-black" => Some(Color::DarkGray), // "bright-black" is dark grey
        "bright-red" => Some(Color::LightRed),
        "bright-green" => Some(Color::LightGreen),
        "bright-yellow" => Some(Color::LightYellow),
        "bright-blue" => Some(Color::LightBlue),
        "bright-purple" => Some(Color::LightPurple),
        "bright-cyan" => Some(Color::LightCyan),
        "bright-white" => Some(Color::LightGray),
        _ => None,
    };

    if predefined_color.is_some() {
        log::trace!("Read predefined color: {color_string}");
    } else {
        log::debug!("Could not parse color in string: {color_string}");
    }
    predefined_color
}

fn get_palette<'a>(
    palettes: &'a HashMap<String, Palette>,
    palette_name: Option<&str>,
) -> Option<&'a Palette> {
    if let Some(palette_name) = palette_name {
        let palette = palettes.get(palette_name);
        if palette.is_some() {
            log::trace!("Found color palette: {palette_name}");
        } else {
            log::warn!("Could not find color palette: {palette_name}");
        }
        palette
    } else {
        log::trace!("No color palette specified, using defaults");
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nu_ansi_term::Style as AnsiStyle;

    // Small wrapper to allow deserializing Style without a struct with #[serde(deserialize_with=)]
    #[derive(Default, Clone, Debug, PartialEq)]
    struct StyleWrapper(Style);

    impl<'de> Deserialize<'de> for StyleWrapper {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserialize_style(deserializer).map(Self)
        }
    }

    #[test]
    fn test_load_config() {
        #[derive(Clone, Default, Deserialize)]
        struct TestConfig<'a> {
            pub symbol: &'a str,
            pub disabled: bool,
            pub some_array: Vec<&'a str>,
        }

        let config = toml::toml! {
            symbol = "T "
            disabled = true
            some_array = ["A"]
        };
        let rust_config = TestConfig::from_config(&config).unwrap();

        assert_eq!(rust_config.symbol, "T ");
        assert!(rust_config.disabled);
        assert_eq!(rust_config.some_array, vec!["A"]);
    }

    #[test]
    fn test_load_nested_config() {
        #[derive(Clone, Default, Deserialize)]
        #[serde(default)]
        struct TestConfig<'a> {
            #[serde(borrow)]
            pub untracked: SegmentDisplayConfig<'a>,
            #[serde(borrow)]
            pub modified: SegmentDisplayConfig<'a>,
        }

        #[derive(PartialEq, Debug, Clone, Default, Deserialize)]
        #[serde(default)]
        struct SegmentDisplayConfig<'a> {
            pub value: &'a str,
            #[serde(deserialize_with = "deserialize_style")]
            pub style: Style,
        }

        let config = toml::toml! {
            untracked.value = "x"
            modified = { value = "∙", style = "red" }
        };

        let git_status_config = TestConfig::from_config(&config).unwrap();

        assert_eq!(
            git_status_config.untracked,
            SegmentDisplayConfig {
                value: "x",
                style: Style::default(),
            }
        );
        assert_eq!(
            git_status_config.modified,
            SegmentDisplayConfig {
                value: "∙",
                style: Color::Red.normal().into(),
            }
        );
    }

    #[test]
    fn test_load_optional_config() {
        #[derive(Clone, Default, Deserialize)]
        #[serde(default)]
        struct TestConfig<'a> {
            pub optional: Option<&'a str>,
            pub hidden: Option<&'a str>,
        }

        let config = toml::toml! {
            optional = "test"
        };
        let rust_config = TestConfig::from_config(&config).unwrap();

        assert_eq!(rust_config.optional, Some("test"));
        assert_eq!(rust_config.hidden, None);
    }

    #[test]
    fn test_load_enum_config() {
        #[derive(Clone, Default, Deserialize)]
        #[serde(default)]
        struct TestConfig {
            pub switch_a: Switch,
            pub switch_b: Switch,
            pub switch_c: Switch,
        }

        #[derive(Debug, PartialEq, Clone, Default)]
        enum Switch {
            On,
            #[default]
            Off,
        }

        impl<'de> Deserialize<'de> for Switch {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                let s = String::deserialize(deserializer)?;
                match s.to_ascii_lowercase().as_str() {
                    "on" => Ok(Self::On),
                    _ => Ok(Self::Off),
                }
            }
        }

        let config = toml::toml! {
            switch_a = "on"
            switch_b = "any"
        };
        let rust_config = TestConfig::from_config(&config).unwrap();

        assert_eq!(rust_config.switch_a, Switch::On);
        assert_eq!(rust_config.switch_b, Switch::Off);
        assert_eq!(rust_config.switch_c, Switch::Off);
    }

    #[test]
    fn test_load_unknown_key_config() {
        #[derive(Clone, Default, Deserialize)]
        #[serde(default)]
        struct TestConfig<'a> {
            pub foo: &'a str,
        }

        let config = toml::toml! {
            foo = "test"
            bar = "ignore me"
        };
        let rust_config = TestConfig::from_config(&config);

        assert!(rust_config.is_ok());
        assert_eq!(rust_config.unwrap().foo, "test");
    }

    #[test]
    fn test_from_string() {
        let config = Value::String(String::from("S"));
        assert_eq!(<&str>::from_config(&config).unwrap(), "S");
    }

    #[test]
    fn test_from_bool() {
        let config = Value::Boolean(true);
        assert!(<bool>::from_config(&config).unwrap());
    }

    #[test]
    fn test_from_i64() {
        let config = Value::Integer(42);
        assert_eq!(<i64>::from_config(&config).unwrap(), 42);
    }

    #[test]
    fn test_from_style() {
        let config = Value::from("red bold");
        assert_eq!(
            <StyleWrapper>::from_config(&config).unwrap().0,
            Color::Red.bold().into()
        );
    }

    #[test]
    fn test_from_hex_color_style() {
        let config = Value::from("#00000");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        let config = Value::from("#0000000");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        let config = Value::from("#NOTHEX");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        let config = Value::from("#a12BcD");
        assert_eq!(
            <StyleWrapper>::from_config(&config).unwrap().0,
            Color::Rgb(0xA1, 0x2B, 0xCD).into()
        );
    }

    #[test]
    fn test_from_vec() {
        let config: Value = Value::Array(vec![Value::from("S")]);
        assert_eq!(<Vec<&str>>::from_config(&config).unwrap(), vec!["S"]);
    }

    #[test]
    fn test_from_option() {
        let config: Value = Value::String(String::from("S"));
        assert_eq!(<Option<&str>>::from_config(&config).unwrap(), Some("S"));
    }

    #[test]
    fn table_get_styles_bold_italic_underline_green_dimmed_silly_caps() {
        let config = Value::from("bOlD ItAlIc uNdErLiNe GrEeN diMMeD");
        let mystyle = <StyleWrapper>::from_config(&config).unwrap().0;
        assert!(mystyle.to_ansi_style(None).is_bold);
        assert!(mystyle.to_ansi_style(None).is_italic);
        assert!(mystyle.to_ansi_style(None).is_underline);
        assert!(mystyle.to_ansi_style(None).is_dimmed);
        assert_eq!(
            mystyle.to_ansi_style(None),
            AnsiStyle::new()
                .bold()
                .italic()
                .underline()
                .dimmed()
                .fg(Color::Green)
        );
    }

    #[test]
    fn table_get_styles_bold_italic_underline_green_dimmed_inverted_silly_caps() {
        let config = Value::from("bOlD ItAlIc uNdErLiNe GrEeN diMMeD InVeRTed");
        let mystyle = <StyleWrapper>::from_config(&config).unwrap().0;
        assert!(mystyle.to_ansi_style(None).is_bold);
        assert!(mystyle.to_ansi_style(None).is_italic);
        assert!(mystyle.to_ansi_style(None).is_underline);
        assert!(mystyle.to_ansi_style(None).is_dimmed);
        assert!(mystyle.to_ansi_style(None).is_reverse);
        assert_eq!(
            mystyle.to_ansi_style(None),
            AnsiStyle::new()
                .bold()
                .italic()
                .underline()
                .dimmed()
                .reverse()
                .fg(Color::Green)
        );
    }

    #[test]
    fn table_get_styles_bold_italic_underline_green_dimmed_blink_silly_caps() {
        let config = Value::from("bOlD ItAlIc uNdErLiNe GrEeN diMMeD bLiNk");
        let mystyle = <StyleWrapper>::from_config(&config).unwrap().0;
        assert!(mystyle.to_ansi_style(None).is_bold);
        assert!(mystyle.to_ansi_style(None).is_italic);
        assert!(mystyle.to_ansi_style(None).is_underline);
        assert!(mystyle.to_ansi_style(None).is_dimmed);
        assert!(mystyle.to_ansi_style(None).is_blink);
        assert_eq!(
            mystyle.to_ansi_style(None),
            AnsiStyle::new()
                .bold()
                .italic()
                .underline()
                .dimmed()
                .blink()
                .fg(Color::Green)
        );
    }

    #[test]
    fn table_get_styles_bold_italic_underline_green_dimmed_hidden_silly_caps() {
        let config = Value::from("bOlD ItAlIc uNdErLiNe GrEeN diMMeD hIDDen");
        let mystyle = <StyleWrapper>::from_config(&config).unwrap().0;
        assert!(mystyle.to_ansi_style(None).is_bold);
        assert!(mystyle.to_ansi_style(None).is_italic);
        assert!(mystyle.to_ansi_style(None).is_underline);
        assert!(mystyle.to_ansi_style(None).is_dimmed);
        assert!(mystyle.to_ansi_style(None).is_hidden);
        assert_eq!(
            mystyle.to_ansi_style(None),
            AnsiStyle::new()
                .bold()
                .italic()
                .underline()
                .dimmed()
                .hidden()
                .fg(Color::Green)
        );
    }

    #[test]
    fn table_get_styles_bold_italic_underline_green_dimmed_strikethrough_silly_caps() {
        let config = Value::from("bOlD ItAlIc uNdErLiNe GrEeN diMMeD StRiKEthROUgh");
        let mystyle = <StyleWrapper>::from_config(&config).unwrap().0;
        assert!(mystyle.to_ansi_style(None).is_bold);
        assert!(mystyle.to_ansi_style(None).is_italic);
        assert!(mystyle.to_ansi_style(None).is_underline);
        assert!(mystyle.to_ansi_style(None).is_dimmed);
        assert!(mystyle.to_ansi_style(None).is_strikethrough);
        assert_eq!(
            mystyle.to_ansi_style(None),
            AnsiStyle::new()
                .bold()
                .italic()
                .underline()
                .dimmed()
                .strikethrough()
                .fg(Color::Green)
        );
    }

    #[test]
    fn table_get_styles_plain_and_broken_styles() {
        // Test a "plain" style with no formatting
        let config = Value::from("");
        let plain_style = <StyleWrapper>::from_config(&config).unwrap().0;
        assert_eq!(plain_style.to_ansi_style(None), AnsiStyle::new());

        // Test a string that's clearly broken
        let config = Value::from("djklgfhjkldhlhk;j");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        // Test a string that's nullified by `none`
        let config = Value::from("fg:red bg:green bold none");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        // Test a string that's nullified by `none` at the start
        let config = Value::from("none fg:red bg:green bold");
        assert!(<StyleWrapper>::from_config(&config).is_err());
    }

    #[test]
    fn table_get_styles_with_none() {
        // Test that none on the end will result in None, overriding bg:none
        let config = Value::from("fg:red bg:none none");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        // Test that none in front will result in None, overriding bg:none
        let config = Value::from("none fg:red bg:none");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        // Test that none in the middle will result in None, overriding bg:none
        let config = Value::from("fg:red none bg:none");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        // Test that fg:none will result in None
        let config = Value::from("fg:none bg:black");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        // Test that bg:none will yield a style
        let config = Value::from("fg:red bg:none");
        assert_eq!(
            <StyleWrapper>::from_config(&config).unwrap().0,
            Color::Red.normal().into()
        );

        // Test that bg:none will yield a style
        let config = Value::from("fg:red bg:none bold");
        assert_eq!(
            <StyleWrapper>::from_config(&config).unwrap().0,
            Color::Red.bold().into()
        );

        // Test that bg:none will overwrite the previous background colour
        let config = Value::from("fg:red bg:green bold bg:none");
        assert_eq!(
            <StyleWrapper>::from_config(&config).unwrap().0,
            Color::Red.bold().into()
        );
    }

    #[test]
    fn table_get_styles_previous() {
        // Test that previous has no effect when there is no previous style
        let both_prevfg = <StyleWrapper>::from_config(&Value::from(
            "bold fg:black fg:prev_bg bg:prev_fg underline",
        ))
        .unwrap()
        .0;

        assert_eq!(
            both_prevfg.to_ansi_style(None),
            AnsiStyle::default().fg(Color::Black).bold().underline()
        );

        // But if there is a style on the previous string, then use that
        let prev_style = AnsiStyle::new()
            .underline()
            .fg(Color::Yellow)
            .on(Color::Red);

        assert_eq!(
            both_prevfg.to_ansi_style(Some(&prev_style)),
            AnsiStyle::new()
                .fg(Color::Red)
                .on(Color::Yellow)
                .bold()
                .underline()
        );

        // Test that all the combinations of previous colors work
        let fg_prev_fg = <StyleWrapper>::from_config(&Value::from("fg:prev_fg"))
            .unwrap()
            .0;
        assert_eq!(
            fg_prev_fg.to_ansi_style(Some(&prev_style)),
            AnsiStyle::new().fg(Color::Yellow)
        );

        let fg_prev_bg = <StyleWrapper>::from_config(&Value::from("fg:prev_bg"))
            .unwrap()
            .0;
        assert_eq!(
            fg_prev_bg.to_ansi_style(Some(&prev_style)),
            AnsiStyle::new().fg(Color::Red)
        );

        let bg_prev_fg = <StyleWrapper>::from_config(&Value::from("bg:prev_fg"))
            .unwrap()
            .0;
        assert_eq!(
            bg_prev_fg.to_ansi_style(Some(&prev_style)),
            AnsiStyle::new().on(Color::Yellow)
        );

        let bg_prev_bg = <StyleWrapper>::from_config(&Value::from("bg:prev_bg"))
            .unwrap()
            .0;
        assert_eq!(
            bg_prev_bg.to_ansi_style(Some(&prev_style)),
            AnsiStyle::new().on(Color::Red)
        );
    }

    #[test]
    fn table_get_styles_ordered() {
        // Test a background style with inverted order (also test hex + ANSI)
        let config = Value::from("bg:#050505 underline fg:120");
        let flipped_style = <StyleWrapper>::from_config(&config).unwrap().0;
        assert_eq!(
            flipped_style.to_ansi_style(None),
            AnsiStyle::new()
                .underline()
                .fg(Color::Fixed(120))
                .on(Color::Rgb(5, 5, 5))
        );

        // Test that the last color style is always the one used
        let config = Value::from("bg:120 bg:125 bg:127 fg:127 122 125");
        let multi_style = <StyleWrapper>::from_config(&config).unwrap().0;
        assert_eq!(
            multi_style.to_ansi_style(None),
            AnsiStyle::new().fg(Color::Fixed(125)).on(Color::Fixed(127))
        );
    }

    #[test]
    fn table_get_colors_palette() {
        // Test using colors defined in palette
        let mut palette = Palette::new();
        palette.insert("mustard".to_string(), "#af8700".to_string());
        palette.insert("sky-blue".to_string(), "51".to_string());
        palette.insert("red".to_string(), "#d70000".to_string());
        palette.insert("blue".to_string(), "17".to_string());
        palette.insert("green".to_string(), "green".to_string());

        assert_eq!(
            parse_color_string("mustard", Some(&palette)),
            Some(Color::Rgb(175, 135, 0))
        );
        assert_eq!(
            parse_color_string("sky-blue", Some(&palette)),
            Some(Color::Fixed(51))
        );

        // Test overriding predefined colors
        assert_eq!(
            parse_color_string("red", Some(&palette)),
            Some(Color::Rgb(215, 0, 0))
        );
        assert_eq!(
            parse_color_string("blue", Some(&palette)),
            Some(Color::Fixed(17))
        );

        // Test overriding a predefined color with itself
        assert_eq!(
            parse_color_string("green", Some(&palette)),
            Some(Color::Green)
        );
    }

    #[test]
    fn table_get_palette() {
        // Test retrieving color palette by name
        let mut palette1 = Palette::new();
        palette1.insert("test-color".to_string(), "123".to_string());

        let mut palette2 = Palette::new();
        palette2.insert("test-color".to_string(), "#ABCDEF".to_string());

        let mut palettes = HashMap::<String, Palette>::new();
        palettes.insert("palette1".to_string(), palette1);
        palettes.insert("palette2".to_string(), palette2);

        assert_eq!(
            get_palette(&palettes, Some("palette1"))
                .unwrap()
                .get("test-color")
                .unwrap(),
            "123"
        );

        assert_eq!(
            get_palette(&palettes, Some("palette2"))
                .unwrap()
                .get("test-color")
                .unwrap(),
            "#ABCDEF"
        );

        // Test retrieving nonexistent color palette
        assert!(get_palette(&palettes, Some("palette3")).is_none());

        // Test default behavior
        assert!(get_palette(&palettes, None).is_none());
    }

    #[test]
    fn test_from_non_ascii_hex_color_style() {
        // 7 UTF-8 bytes with multi-byte character inside slice boundaries
        let config = Value::from("#é1234");
        assert!(<StyleWrapper>::from_config(&config).is_err());

        let config = Value::from("#🔥12");
        assert!(<StyleWrapper>::from_config(&config).is_err());
    }

    #[test]
    fn test_get_config_missing_intermediate_key_returns_none() {
        let config = StarshipConfig {
            config: Some(toml::toml! {
                [existing]
                value = "ok"
            }),
            ..Default::default()
        };

        assert!(config.get_config(&["missing", "leaf"]).is_none());
        assert!(config.get_config(&["existing", "value", "leaf"]).is_none());
        assert_eq!(
            config.get_config(&["existing", "value"]),
            Some(&Value::String("ok".to_string()))
        );
    }

    #[test]
    fn test_explicit_colors_and_bg_none_clear_prev_references() {
        let prev_style = AnsiStyle::new().fg(Color::Yellow).on(Color::Red);

        let fg_override = <StyleWrapper>::from_config(&Value::from("fg:prev_fg green"))
            .unwrap()
            .0;
        assert_eq!(fg_override.fg, None);
        assert_eq!(
            fg_override.to_ansi_style(Some(&prev_style)),
            AnsiStyle::new().fg(Color::Green)
        );

        let bg_override = <StyleWrapper>::from_config(&Value::from("bg:prev_bg bg:blue"))
            .unwrap()
            .0;
        assert_eq!(bg_override.bg, None);
        assert_eq!(
            bg_override.to_ansi_style(Some(&prev_style)),
            AnsiStyle::new().on(Color::Blue)
        );

        let bg_cleared = <StyleWrapper>::from_config(&Value::from("bg:prev_bg bg:none"))
            .unwrap()
            .0;
        assert_eq!(bg_cleared.bg, None);
        assert_eq!(
            bg_cleared.to_ansi_style(Some(&prev_style)),
            AnsiStyle::new()
        );
    }

    #[test]
    fn read_config_no_config_file_path_provided() {
        assert_eq!(
            None,
            StarshipConfig::read_config_content_as_str(None),
            "if the platform doesn't have utils::home_dir(), it should return None"
        );
    }

    #[test]
    fn read_config_from_paths_prefers_first_existing_and_falls_back_on_not_found()
    -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let xdg_path = dir.path().join("starship").join("config.toml");
        let legacy_path = dir.path().join("starship.toml");

        std::fs::write(&legacy_path, "add_newline = false\n")?;

        // Only legacy exists -> falls back to legacy
        let (found_path, content) = StarshipConfig::read_config_content_from_paths(&[
            xdg_path.clone(),
            legacy_path.clone(),
        ])?
        .expect("should read legacy config");
        assert_eq!(found_path, legacy_path);
        assert_eq!(content, "add_newline = false\n");

        // Both exist -> XDG wins
        std::fs::create_dir_all(xdg_path.parent().unwrap())?;
        std::fs::write(&xdg_path, "add_newline = true\n")?;
        let (found_path, content) = StarshipConfig::read_config_content_from_paths(&[
            xdg_path.clone(),
            legacy_path.clone(),
        ])?
        .expect("should read xdg config");
        assert_eq!(found_path, xdg_path);
        assert_eq!(content, "add_newline = true\n");

        dir.close()
    }

    #[test]
    fn read_config_from_paths_stops_on_non_not_found_error() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        // Create a directory where the primary config file is expected (causes InvalidData error)
        let xdg_path = dir.path().join("starship").join("config.toml");
        std::fs::create_dir_all(&xdg_path)?;
        let legacy_path = dir.path().join("starship.toml");
        std::fs::write(&legacy_path, "add_newline = false\n")?;

        let error =
            StarshipConfig::read_config_content_from_paths(&[xdg_path, legacy_path]).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData);

        dir.close()
    }

    /// Guard against schemars `$defs` collisions by requiring distinct IDs for nested `VecOr` types.
    #[cfg(feature = "config-schema")]
    #[test]
    fn vec_or_schema_ids_distinguish_nesting() {
        use schemars::JsonSchema;

        assert_ne!(
            VecOr::<VecOr<&str>>::schema_id(),
            VecOr::<&str>::schema_id(),
        );
        assert_ne!(
            VecOr::<VecOr<&str>>::schema_name(),
            VecOr::<&str>::schema_name(),
        );
    }

    #[test]
    fn test_starship_config_map_fields() {
        #[derive(Default, StarshipConfig)]
        struct MapConfig {
            #[starship_config(deref)]
            values: HashMap<String, HashMap<String, String>>,
            ordered: indexmap::IndexMap<String, String>,
            enabled: bool,
        }

        let config = MapConfig::from_toml_str(
            "enabled = true\nvalues = { outer = { inner = 'value' } }\nordered = { key = 'value' }",
        )
        .unwrap();
        assert_eq!(config.values["outer"]["inner"], "value");
        assert_eq!(config.ordered["key"], "value");
        assert!(config.enabled);
    }

    #[test]
    fn test_starship_config_flattened_preserves_module_defaults() {
        use crate::configs::{
            c::CConfig, cpp::CppConfig, fortran::FortranConfig, go::GoConfig, nodejs::NodejsConfig,
            rust::RustConfig, zig::ZigConfig,
        };

        let rust_cfg = RustConfig::from_toml_str(r#"style = "bold yellow""#).unwrap();
        assert_eq!(&*rust_cfg.symbol, "🦀 ");
        assert_eq!(&*rust_cfg.style, "bold yellow");
        assert_eq!(&*rust_cfg.version_format, "v${raw}");
        assert_eq!(rust_cfg.detect.detect_files, ["Cargo.toml"]);

        let zig_cfg = ZigConfig::from_toml_str(r#"disabled = true"#).unwrap();
        assert_eq!(&*zig_cfg.symbol, "↯ ");
        assert!(zig_cfg.disabled);
        assert_eq!(zig_cfg.detect.detect_extensions, ["zig"]);

        let go_cfg = GoConfig::from_toml_str(r#"not_capable_style = "bold purple""#).unwrap();
        assert_eq!(&*go_cfg.symbol, "🐹 ");
        assert_eq!(&*go_cfg.not_capable_style, "bold purple");
        assert_eq!(go_cfg.detect.detect_folders, ["Godeps"]);

        let node_cfg = NodejsConfig::from_toml_str(r#"symbol = "N ""#).unwrap();
        assert_eq!(&*node_cfg.symbol, "N ");
        assert_eq!(&*node_cfg.style, "bold green");
        assert_eq!(node_cfg.detect.detect_folders, ["node_modules"]);

        let c_cfg = CConfig::from_toml_str(r#"symbol = "cc ""#).unwrap();
        assert_eq!(&*c_cfg.symbol, "cc ");
        assert!(!c_cfg.disabled);
        assert_eq!(c_cfg.detect.detect_extensions, ["c", "h"]);

        let cpp_cfg = CppConfig::from_toml_str(r#"disabled = false"#).unwrap();
        assert_eq!(&*cpp_cfg.symbol, "C++ ");
        assert!(!cpp_cfg.disabled);
        assert_eq!(
            cpp_cfg.commands,
            CommandList::from_static(&[
                &["c++", "--version"],
                &["g++", "--version"],
                &["clang++", "--version"],
            ])
        );

        let fortran_cfg = FortranConfig::from_toml_str(r#"style = "bold blue""#).unwrap();
        assert_eq!(&*fortran_cfg.symbol, "🅵  ");
        assert_eq!(&*fortran_cfg.style, "bold blue");
        assert_eq!(fortran_cfg.detect.detect_files, ["fpm.toml"]);
    }

    #[test]
    fn test_starship_config_in_place_layering_without_toml_value() {
        use crate::configs::rust::RustConfig;

        // Layer 1: Preset overrides symbol
        let preset_layer = r#"symbol = " ""#;
        // Layer 2: User config overrides style and detect_files
        let user_layer = r#"
            style = "bold yellow"
            detect_files = ["Cargo.toml", "rust-toolchain.toml"]
        "#;

        let merged = RustConfig::from_toml_layers([preset_layer, user_layer]).unwrap();
        // Built-in default preserved:
        assert_eq!(&*merged.format, "via [$symbol($version )]($style)");
        assert_eq!(&*merged.version_format, "v${raw}");
        assert_eq!(merged.detect.detect_extensions, ["rs"]);
        // Preset layer preserved:
        assert_eq!(&*merged.symbol, " ");
        // User layer applied:
        assert_eq!(&*merged.style, "bold yellow");
        assert_eq!(
            merged.detect.detect_files,
            ["Cargo.toml", "rust-toolchain.toml"]
        );
    }

    #[cfg(feature = "config-schema")]
    fn validate_object_against_schema(
        schema: &serde_json::Value,
        doc: &serde_json::Value,
    ) -> Result<(), String> {
        let obj = doc.as_object().ok_or("document is not a JSON object")?;
        if let Some(required) = schema.get("required").and_then(serde_json::Value::as_array) {
            for req in required {
                let key = req.as_str().unwrap();
                if !obj.contains_key(key) {
                    return Err(format!("missing required property '{key}'"));
                }
            }
        }
        let props = schema
            .get("properties")
            .and_then(serde_json::Value::as_object)
            .ok_or("schema missing properties object")?;
        let disallow_additional =
            schema.get("additionalProperties") == Some(&serde_json::Value::Bool(false));

        for (k, v) in obj {
            let Some(prop_schema) = props.get(k) else {
                if disallow_additional {
                    return Err(format!("unexpected additional property '{k}'"));
                }
                continue;
            };
            if prop_schema.get("default").is_none() {
                return Err(format!(
                    "property '{k}' is missing default annotation in schema"
                ));
            }
            if let Some(expected_type) = prop_schema.get("type").and_then(serde_json::Value::as_str)
            {
                let type_ok = match expected_type {
                    "string" => v.is_string(),
                    "boolean" => v.is_boolean(),
                    "integer" => v.is_i64() || v.is_u64(),
                    "number" => v.is_number(),
                    "array" => v.is_array(),
                    "object" => v.is_object(),
                    _ => true,
                };
                if !type_ok {
                    return Err(format!(
                        "property '{k}' expected type '{expected_type}', got {v}"
                    ));
                }
            }
        }
        Ok(())
    }

    #[cfg(feature = "config-schema")]
    fn assert_module_schema_valid<T>()
    where
        T: Default + Serialize + schemars::JsonSchema,
    {
        let schema = serde_json::to_value(schemars::schema_for!(T)).unwrap();
        assert!(
            schema.get("description").is_none_or(|value| value == ""),
            "schema for {} inherited a fragment description: {:?}",
            T::schema_name(),
            schema.get("description")
        );
        assert_eq!(schema["additionalProperties"], false);
        assert!(
            schema
                .get("required")
                .and_then(serde_json::Value::as_array)
                .is_none_or(Vec::is_empty),
            "schema for {} should have no required fields, got: {:?}",
            T::schema_name(),
            schema.get("required")
        );

        // 1. Validate empty table `{}`
        validate_object_against_schema(&schema, &serde_json::json!({})).unwrap();
        // 2. Validate one-field override `{"style": "red"}`
        validate_object_against_schema(&schema, &serde_json::json!({"style": "red"})).unwrap();
        // 3. Validate serialized defaults
        let serialized_defaults = serde_json::to_value(T::default()).unwrap();
        validate_object_against_schema(&schema, &serialized_defaults).unwrap();

        // Ensure every schema property is present in serialized defaults with matching default
        let props = schema["properties"].as_object().unwrap();
        let default_obj = serialized_defaults.as_object().unwrap();
        assert_eq!(props.len(), default_obj.len());
        for (k, prop) in props {
            assert_eq!(
                prop.get("default"),
                default_obj.get(k),
                "schema default mismatch for {}.{}",
                T::schema_name(),
                k
            );
        }

        // 4. Reject unknown property `files` on standard modules
        assert!(
            validate_object_against_schema(&schema, &serde_json::json!({"files": ["a"]})).is_err()
        );
    }

    #[cfg(feature = "config-schema")]
    #[test]
    fn test_starship_config_schema_preserves_flattened_defaults() {
        use crate::configs::{
            c::CConfig, cpp::CppConfig, fortran::FortranConfig, go::GoConfig, nodejs::NodejsConfig,
            rust::RustConfig, zig::ZigConfig,
        };

        assert_module_schema_valid::<RustConfig>();
        assert_module_schema_valid::<ZigConfig>();
        assert_module_schema_valid::<GoConfig>();
        assert_module_schema_valid::<NodejsConfig>();
        assert_module_schema_valid::<CConfig>();
        assert_module_schema_valid::<CppConfig>();
        assert_module_schema_valid::<FortranConfig>();
    }

    #[test]
    fn test_detect_config_rejects_unscoped_aliases_and_diagnoses_duplicate_aliases_in_one_layer() {
        use crate::configs::rust::RustConfig;

        // `files` is not accepted on RustConfig (remains scoped to modules that declare it)
        let rust_cfg = RustConfig::from_toml_str(r#"files = ["other.rs"]"#).unwrap();
        assert_eq!(rust_cfg.detect.detect_files, ["Cargo.toml"]);

        // A config struct that explicitly declares an alias diagnoses two spellings in the same layer
        #[derive(Clone, Debug, Default, PartialEq, Serialize, StarshipConfig)]
        #[serde(default)]
        struct AliasedDetectConfig {
            #[serde(alias = "files")]
            pub detect_files: Vec<Box<str>>,
        }

        let err = AliasedDetectConfig::from_toml_str(
            r#"
            files = ["a.txt"]
            detect_files = ["b.txt"]
            "#,
        )
        .unwrap_err();
        assert!(
            err.to_string().contains("duplicate field `detect_files`"),
            "unexpected error: {err}"
        );

        // Across separate layers (e.g. preset then user config), overriding via either spelling succeeds
        let layered = AliasedDetectConfig::from_toml_layers([
            r#"files = ["a.txt"]"#,
            r#"detect_files = ["b.txt"]"#,
        ])
        .unwrap();
        assert_eq!(layered.detect_files, vec![Box::from("b.txt")]);
    }

    #[test]
    fn test_starship_config_parses_raw_alias_and_nested_field_type() {
        #[derive(Debug, Default, PartialEq, Serialize, StarshipConfig)]
        struct Config {
            #[serde(alias = r#"old-name"#)]
            values: Vec<(String, Vec<String>)>,
        }

        let config = Config::from_toml_str(r#"old-name = [["one", ["two"]]]"#).unwrap();
        assert_eq!(config.values, vec![("one".into(), vec!["two".into()])]);
    }

    #[test]
    fn test_detect_config_env_vars() {
        use crate::configs::rust::RustConfig;
        use crate::test::default_context;

        let mut context = default_context();
        // Positive env var triggers match even in an empty directory
        let cfg = RustConfig::from_toml_str(r#"detect_env_vars = ["RUST_ACTIVE"]"#).unwrap();
        assert!(!cfg.detect.is_match(&context));
        context.env.insert("RUST_ACTIVE", "1".to_string());
        assert!(cfg.detect.is_match(&context));

        // Negated env var suppresses match
        let neg_cfg = RustConfig::from_toml_str(r#"detect_env_vars = ["!NO_RUST"]"#).unwrap();
        assert!(neg_cfg.detect.is_match(&context));
        context.env.insert("NO_RUST", "1".to_string());
        assert!(!neg_cfg.detect.is_match(&context));

        let mixed_cfg =
            RustConfig::from_toml_str(r#"detect_env_vars = ["MISSING_RUST", "!NO_RUST"]"#).unwrap();
        let mut context = default_context();
        assert!(!mixed_cfg.detect.is_match(&context));
        context.env.insert("MISSING_RUST", "1".to_string());
        assert!(mixed_cfg.detect.is_match(&context));
        context.env.insert("NO_RUST", "1".to_string());
        assert!(!mixed_cfg.detect.is_match(&context));
    }

    #[test]
    fn test_starship_config_borrowed_struct_with_owned_detect_and_explicit_deref() {
        #[derive(Clone, Debug, PartialEq, Serialize, StarshipConfig)]
        #[serde(default)]
        struct BorrowedPythonLikeConfig<'a> {
            pub pyenv_prefix: &'a str,
            pub generic_venv_names: Vec<&'a str>,
            #[serde(flatten)]
            #[starship_config(deref)]
            pub display: VersionDisplayConfig,
            #[serde(flatten)]
            pub detect: DetectConfig,
        }

        impl Default for BorrowedPythonLikeConfig<'_> {
            fn default() -> Self {
                Self {
                    pyenv_prefix: "pyenv ",
                    generic_venv_names: vec![],
                    display: VersionDisplayConfig::new("🐍 ", "yellow bold"),
                    detect: DetectConfig::new(&["py"], &["pyproject.toml"], &[])
                        .with_env_vars(&["VIRTUAL_ENV"]),
                }
            }
        }

        let toml_input = r#"
            pyenv_prefix = "venv "
            generic_venv_names = [".venv"]
            style = "green bold"
        "#;
        let cfg = BorrowedPythonLikeConfig::from_toml_str(toml_input).unwrap();
        assert_eq!(cfg.pyenv_prefix, "venv ");
        assert_eq!(cfg.generic_venv_names, vec![".venv"]);
        assert_eq!(&*cfg.symbol, "🐍 ");
        assert_eq!(&*cfg.style, "green bold");
        assert_eq!(cfg.detect.detect_files, ["pyproject.toml"]);
        assert_eq!(cfg.detect.detect_env_vars, ["VIRTUAL_ENV"]);
    }

    #[test]
    fn test_static_defaults_and_partial_overrides_avoid_allocating_untouched_fields() {
        use crate::configs::{c::CConfig, rust::RustConfig};

        let rust_default = RustConfig::default();
        assert!(matches!(rust_default.format, Cow::Borrowed(_)));
        assert!(matches!(rust_default.version_format, Cow::Borrowed(_)));
        assert!(matches!(rust_default.symbol, Cow::Borrowed(_)));
        assert!(matches!(rust_default.style, Cow::Borrowed(_)));
        assert!(matches!(
            rust_default.detect.detect_extensions,
            StrList::Static(_)
        ));
        assert!(matches!(
            rust_default.detect.detect_files,
            StrList::Static(_)
        ));
        assert!(matches!(
            rust_default.detect.detect_folders,
            StrList::Static(_)
        ));
        assert!(matches!(
            rust_default.detect.detect_env_vars,
            StrList::Static(_)
        ));

        let c_default = CConfig::default();
        assert!(matches!(c_default.commands, CommandList::Static(_)));

        let partial =
            RustConfig::from_toml_str("style = 'bold yellow'\ndetect_files = ['Cargo.lock']")
                .unwrap();
        assert!(matches!(partial.format, Cow::Borrowed(_)));
        assert!(matches!(partial.version_format, Cow::Borrowed(_)));
        assert!(matches!(partial.symbol, Cow::Borrowed(_)));
        assert!(matches!(partial.style, Cow::Owned(_)));
        assert!(matches!(
            partial.detect.detect_extensions,
            StrList::Static(_)
        ));
        assert!(matches!(partial.detect.detect_files, StrList::Owned(_)));
        assert!(matches!(partial.detect.detect_folders, StrList::Static(_)));
        assert!(matches!(partial.detect.detect_env_vars, StrList::Static(_)));

        assert_eq!(
            StrList::Static(&["rs"]),
            StrList::Owned(vec![Box::from("rs")])
        );
        assert_eq!(
            CommandList::Static(&[&["cc", "--version"]]),
            CommandList::Owned(vec![vec![Box::from("cc"), Box::from("--version")]])
        );
        assert_ne!(
            CommandList::Static(&[&["cc", "--version"]]),
            CommandList::Owned(vec![
                vec![Box::from("cc"), Box::from("--version")],
                vec![Box::from("gcc"), Box::from("--version")],
            ])
        );
        assert_ne!(
            CommandList::Static(&[&["cc", "--version"]]),
            CommandList::Owned(vec![vec![Box::from("cc"), Box::from("-v")]])
        );
    }

    #[test]
    fn test_starship_config_hybrid_direct_parsing_and_fallback() {
        let parsed = StarshipConfig::from_toml_str(
            r#"
            add_newline = false

            [rust]
            symbol = "RS "
            style = "green"
            detect_files = ["Cargo.lock"]

            [cpp]
            disabled = false

            [python]
            symbol = "PY "
            "#,
        )
        .unwrap();

        // Supported modules are deserialized directly into `typed` and absent from fallback table
        assert!(parsed.typed.rust.is_configured());
        assert_eq!(&*parsed.typed.rust.symbol, "RS ");
        assert_eq!(&*parsed.typed.rust.style, "green");
        assert_eq!(parsed.typed.rust.detect.detect_files, ["Cargo.lock"]);
        assert!(parsed.typed.cpp.is_configured());
        assert!(!parsed.typed.cpp.disabled);

        // Unconfigured supported modules stay unallocated
        assert!(!parsed.typed.zig.is_configured());
        assert!(!parsed.typed.golang.is_configured());
        assert_eq!(parsed.typed.is_module_disabled("zig"), Some(false));
        assert_eq!(parsed.typed.is_module_disabled("cpp"), Some(false));
        assert_eq!(parsed.typed.is_module_disabled("python"), None);

        // Fallback table keeps root options and unmigrated modules, not migrated ones
        let table = parsed.config.as_ref().unwrap();
        assert_eq!(table.get("add_newline"), Some(&Value::Boolean(false)));
        assert!(table.contains_key("python"));
        assert!(!table.contains_key("rust"));
        assert!(!table.contains_key("cpp"));
    }

    #[test]
    fn test_starship_config_hybrid_isolates_per_module_errors() {
        let parsed = StarshipConfig::from_toml_str(
            r#"
            add_newline = false

            [rust]
            symbol = "CUSTOM "
            disabled = "not_a_bool"
            style = "bold yellow"

            [c]
            detect_files = 123
            disabled = true

            golang = 42

            [zig]
            symbol = "ZIG "
            unknown_option = true

            [python]
            symbol = "PY "
            "#,
        )
        .unwrap();

        // Invalid fields fall back to their defaults while valid sibling fields survive
        assert!(parsed.typed.rust.is_configured());
        assert_eq!(&*parsed.typed.rust.symbol, "CUSTOM ");
        assert_eq!(&*parsed.typed.rust.style, "bold yellow");
        assert!(!parsed.typed.rust.disabled);

        // `disabled = true` is preserved even when an earlier field in the same module fails
        assert!(parsed.typed.c.is_configured());
        assert!(parsed.typed.c.disabled);
        assert_eq!(parsed.typed.is_module_disabled("c"), Some(true));
        assert_eq!(parsed.typed.c.detect.detect_extensions, ["c", "h"]);

        // Non-table module entry falls back to default without aborting parsing of other modules
        assert!(!parsed.typed.golang.is_configured());

        // Subsequent typed module (even with an unknown key) still loads cleanly
        assert!(parsed.typed.zig.is_configured());
        assert_eq!(&*parsed.typed.zig.symbol, "ZIG ");

        // Root keys and unmigrated modules remain intact
        let table = parsed.config.as_ref().unwrap();
        assert_eq!(table.get("add_newline"), Some(&Value::Boolean(false)));
        assert!(table.contains_key("python"));
    }

    #[test]
    fn test_full_config_isolates_malformed_migrated_modules() {
        use crate::configs::FullConfig;

        let table = toml::toml! {
            add_newline = false
            golang = 42
            [rust]
            detect_files = 123
            disabled = true
            symbol = "RS "
            [zig]
            symbol = "ZIG "
        };

        let full = FullConfig::load(&table);
        let serialized = toml::Value::try_from(full).unwrap();

        // Root setting and valid modules are preserved despite malformed `golang` and `rust.detect_files`
        assert_eq!(serialized.get("add_newline"), Some(&Value::Boolean(false)));
        assert_eq!(
            serialized["rust"]["disabled"],
            Value::Boolean(true),
            "valid sibling fields in a partially invalid module should survive"
        );
        assert_eq!(serialized["rust"]["symbol"], Value::String("RS ".into()));
        assert_eq!(
            serialized["rust"]["detect_files"],
            Value::Array(vec![Value::String("Cargo.toml".into())])
        );
        assert_eq!(serialized["zig"]["symbol"], Value::String("ZIG ".into()));
    }

    #[test]
    fn test_starship_config_from_table_extracts_typed_modules() {
        let table = toml::toml! {
            add_newline = false
            [rust]
            symbol = "RS "
            [python]
            symbol = "PY "
        };
        let config = StarshipConfig::from_table(table);
        assert!(config.typed.rust.is_configured());
        assert_eq!(&*config.typed.rust.symbol, "RS ");
        assert!(!config.typed.zig.is_configured());
        assert_eq!(config.typed.is_module_disabled("cpp"), Some(true));

        let remaining = config.config.as_ref().unwrap();
        assert!(!remaining.contains_key("rust"));
        assert!(remaining.contains_key("python"));
        assert_eq!(remaining.get("add_newline"), Some(&Value::Boolean(false)));
    }
}
