use crate::config::ModuleConfig;
use crate::module::ALL_MODULES;
use serde::{
    Deserialize, Serialize,
    de::{
        self, Deserializer, Error, IntoDeserializer, Visitor,
        value::{Error as ValueError, MapDeserializer, SeqDeserializer},
    },
};
pub use starship_module_config_derive::StarshipConfig;
use std::{borrow::Cow, cmp::Ordering, fmt};
use toml::Value;

/// Format a configuration deserialization error with the struct display name and key.
pub(crate) fn format_config_error(struct_name: &str, key: &str, msg: impl fmt::Display) -> String {
    let display_name = struct_name.strip_suffix("Config").unwrap_or(struct_name);
    format!("Error in '{display_name}' at '{key}': {msg}")
}

/// Compute a `" (Did you mean '<field>'?)"` suggestion using Jaro-Winkler similarity.
pub(crate) fn did_you_mean_suggestion(
    key: &str,
    visit_fields: impl FnOnce(&mut dyn FnMut(&'static str)),
) -> String {
    let mut best: Option<(f64, &'static str)> = None;
    visit_fields(&mut |field| {
        let score = strsim::jaro_winkler(key, field);
        if score > 0.8
            && best.is_none_or(|(best_score, _)| {
                score.partial_cmp(&best_score).unwrap_or(Ordering::Equal) == Ordering::Greater
            })
        {
            best = Some((score, field));
        }
    });
    best.map(|(_, field)| format!(" (Did you mean '{field}'?)"))
        .unwrap_or_default()
}

/// A `toml::Value` that borrows its contents instead of owning them.
#[derive(Debug, Clone, Copy)]
pub enum ValueRef<'a> {
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(&'a str),
    Datetime(&'a toml::value::Datetime),
    Array(&'a [Value]),
    Table(&'a toml::map::Map<String, Value>),
}

impl<'de> From<&'de Value> for ValueRef<'de> {
    fn from(value: &'de Value) -> Self {
        match value {
            Value::Boolean(b) => Self::Boolean(*b),
            Value::Integer(i) => Self::Integer(*i),
            Value::Float(f) => Self::Float(*f),
            Value::String(s) => Self::String(s),
            Value::Array(a) => Self::Array(a),
            Value::Table(t) => Self::Table(t),
            Value::Datetime(d) => Self::Datetime(d),
        }
    }
}

impl<'de> From<&'de toml::Table> for ValueRef<'de> {
    fn from(value: &'de toml::Table) -> Self {
        Self::Table(value)
    }
}

/// A helper struct for deserializing a TOML value references with serde.
/// This also prints a warning and suggestions if a key is unknown.
#[derive(Debug)]
pub struct ValueDeserializer<'de> {
    value: ValueRef<'de>,
    info: Option<StructInfo>,
    current_key: Option<&'de str>,
    error_on_ignored: bool,
}

/// When deserializing a struct, this struct stores information about the struct.
#[derive(Debug, Clone, Copy)]
struct StructInfo {
    fields: &'static [&'static str],
    name: &'static str,
}

impl<'de> ValueDeserializer<'de> {
    pub fn new<T: Into<ValueRef<'de>>>(value: T) -> Self {
        Self {
            value: value.into(),
            info: None,
            current_key: None,
            error_on_ignored: true,
        }
    }

    const fn with_info(
        value: ValueRef<'de>,
        info: Option<StructInfo>,
        current_key: &'de str,
        ignored: bool,
    ) -> Self {
        Self {
            value,
            info,
            current_key: Some(current_key),
            error_on_ignored: ignored,
        }
    }

    pub const fn with_allow_unknown_keys(self) -> Self {
        Self {
            error_on_ignored: false,
            ..self
        }
    }
}

impl ValueDeserializer<'_> {
    /// Prettify an error message by adding the current key and struct name to it.
    fn error<T: fmt::Display>(&self, msg: T) -> ValueError {
        match (self.current_key, self.info) {
            (Some(key), Some(StructInfo { name, .. })) => {
                ValueError::custom(format_config_error(name, key, msg))
            }
            // Handling other cases leads to duplicates in the error message.
            _ => ValueError::custom(msg),
        }
    }

    /// Return the fitting `de::Unexpected` type description for the given value.
    /// For use with `Error::invalid_type`.
    const fn serde_unexpected(&self) -> de::Unexpected<'_> {
        match self.value {
            ValueRef::Boolean(b) => de::Unexpected::Bool(b),
            ValueRef::Integer(i) => de::Unexpected::Signed(i),
            ValueRef::Float(f) => de::Unexpected::Float(f),
            ValueRef::String(s) => de::Unexpected::Str(s),
            ValueRef::Array(_v) => de::Unexpected::Other("array"),
            ValueRef::Table(_v) => de::Unexpected::Other("table"),
            ValueRef::Datetime(_v) => de::Unexpected::Other("datetime"),
        }
    }
}

impl<'de> IntoDeserializer<'de> for ValueDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for ValueDeserializer<'de> {
    type Error = ValueError;

    fn deserialize_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            ValueRef::Boolean(b) => visitor.visit_bool(b),
            ValueRef::Integer(i) => visitor.visit_i64(i),
            ValueRef::Float(f) => visitor.visit_f64(f),
            ValueRef::String(s) => visitor.visit_borrowed_str(s),
            ValueRef::Array(a) => {
                let seq = SeqDeserializer::new(a.iter().map(ValueDeserializer::new));
                seq.deserialize_seq(visitor)
            }
            ValueRef::Table(t) => {
                let map = MapDeserializer::new(t.iter().map(|(k, v)| {
                    (
                        k.as_str(),
                        ValueDeserializer::with_info(
                            v.into(),
                            self.info,
                            k.as_str(),
                            self.error_on_ignored,
                        ),
                    )
                }));
                map.deserialize_map(visitor)
            }
            ValueRef::Datetime(d) => visitor.visit_string(d.to_string()),
        }
        .map_err(|e| self.error(e))
    }

    // Save a reference to the struct fields and name for later use in error messages.
    fn deserialize_struct<V>(
        mut self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.info = Some(StructInfo { fields, name });
        self.deserialize_any(visitor)
    }

    // Always `Some` because TOML doesn't have a null type.
    fn deserialize_option<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_some(self)
    }

    // Handle ignored Values. (Values at unknown keys in TOML)
    fn deserialize_ignored_any<V>(self, visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        if self
            .info
            .filter(|StructInfo { name, .. }| name == &"StarshipRootConfig")
            .and(self.current_key)
            .is_some_and(|key| ALL_MODULES.contains(&key) || key == "custom" || key == "env_var")
        {
            return visitor.visit_none();
        }

        if !self.error_on_ignored {
            return visitor.visit_none();
        }

        let did_you_mean = match (self.current_key, self.info) {
            (Some(key), Some(StructInfo { fields, .. })) => did_you_mean_suggestion(key, |visit| {
                for &field in fields {
                    visit(field);
                }
            }),
            _ => String::new(),
        };

        Err(self.error(format!("Unknown key{did_you_mean}")))
    }

    fn deserialize_newtype_struct<V>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        match self.value {
            // de::Value::StrDeserializer implements de::EnumAccess, so we can just use it.
            ValueRef::String(s) => visitor.visit_enum(s.into_deserializer()),
            _ => Err(Self::Error::invalid_type(
                self.serde_unexpected(),
                &"string",
            )),
        }
    }

    // Handle most deserialization cases by deferring to `deserialize_any`.
    serde::forward_to_deserialize_any! {
        bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 char str string unit seq
        bytes byte_buf map unit_struct tuple_struct tuple identifier
    }
}

/// Seed wrapper that delegates to `Deserialize::deserialize_in_place` so nested
/// config structs and flattened fragments can mutate `&mut T` in place across layers.
pub struct InPlaceSeed<'a, T>(pub &'a mut T);

impl<'de, T: Deserialize<'de>> de::DeserializeSeed<'de> for InPlaceSeed<'_, T> {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        T::deserialize_in_place(deserializer, self.0)
    }
}

/// A Visitor that consumes and discards any Serde value via `deserialize_any`
/// without invoking `deserialize_ignored_any`.
// TODO: Replace with serde::de::IgnoredAny once ValueDeserializer is removed or
// no longer reports unknown-key errors from deserialize_ignored_any.
struct SkipValue;

impl<'de> Deserialize<'de> for SkipValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(Self)
    }
}

impl<'de> Visitor<'de> for SkipValue {
    type Value = Self;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("any value")
    }

    fn visit_bool<E>(self, _v: bool) -> Result<Self::Value, E> {
        Ok(Self)
    }
    fn visit_i64<E>(self, _v: i64) -> Result<Self::Value, E> {
        Ok(Self)
    }
    fn visit_u64<E>(self, _v: u64) -> Result<Self::Value, E> {
        Ok(Self)
    }
    fn visit_f64<E>(self, _v: f64) -> Result<Self::Value, E> {
        Ok(Self)
    }
    fn visit_str<E>(self, _v: &str) -> Result<Self::Value, E> {
        Ok(Self)
    }
    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(Self)
    }
    fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        Self::deserialize(deserializer)
    }
    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Self)
    }
    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: de::SeqAccess<'de>,
    {
        while seq.next_element::<Self>()?.is_some() {}
        Ok(Self)
    }
    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        while map.next_entry::<Self, Self>()?.is_some() {}
        Ok(Self)
    }
}

/// Trait implemented by `#[derive(StarshipConfig)]` for in-place streaming deserialization
/// and zero-overhead field flattening that preserves per-module defaults.
pub trait ConfigFragment<'de>: Sized {
    const STRUCT_NAME: &'static str;
    const OWN_FIELDS: &'static [&'static str];

    fn visit_field_names(f: &mut dyn FnMut(&'static str)) {
        for &field in Self::OWN_FIELDS {
            f(field);
        }
    }

    /// Deserializes a single field matching `key`, returning `Ok(Some(canonical_field_name))`
    /// if matched or `Ok(None)` if `key` is unknown.
    fn deserialize_field<A: de::MapAccess<'de>>(
        &mut self,
        key: &str,
        map: &mut A,
    ) -> Result<Option<&'static str>, A::Error>;

    fn deserialize_in_place<D: Deserializer<'de>>(
        &mut self,
        deserializer: D,
    ) -> Result<(), D::Error> {
        deserialize_fragment_in_place(self, deserializer, false)
    }

    /// Like [`Self::deserialize_in_place`], but recovers from per-field deserialization errors
    /// and duplicate-alias warnings by logging them and continuing with the remaining fields.
    ///
    /// Note: This relies on the deserializer's `MapAccess` remaining usable after a value error
    /// (true for tree-backed deserializers such as `toml::Deserializer` and `ValueDeserializer`).
    fn deserialize_in_place_lenient<D: Deserializer<'de>>(
        &mut self,
        deserializer: D,
    ) -> Result<(), D::Error> {
        deserialize_fragment_in_place(self, deserializer, true)
    }

    /// Parse a single TOML string directly into `Self` without building `toml::Value`.
    fn from_toml_str(toml_str: &'de str) -> Result<Self, toml::de::Error>
    where
        Self: Default,
    {
        let mut config = Self::default();
        config.merge_toml_str(toml_str)?;
        Ok(config)
    }

    /// Layer a TOML string in-place onto `&mut self` without building `toml::Value`.
    fn merge_toml_str(&mut self, toml_str: &'de str) -> Result<(), toml::de::Error> {
        let deserializer = toml::Deserializer::parse(toml_str)?;
        self.deserialize_in_place(deserializer)
    }

    /// Layer multiple TOML documents (e.g. presets followed by user config) in order.
    fn from_toml_layers(layers: impl IntoIterator<Item = &'de str>) -> Result<Self, toml::de::Error>
    where
        Self: Default,
    {
        let mut config = Self::default();
        for layer in layers {
            config.merge_toml_str(layer)?;
        }
        Ok(config)
    }

    /// Borrow the static default when `config` is `None`, or load an owned instance when configured.
    fn try_load_cow(config: Option<&Value>) -> Cow<'static, Self>
    where
        Self: StaticDefault + Clone + for<'a> ModuleConfig<'a, ValueError>,
    {
        match config {
            Some(val) => Cow::Owned(Self::load(val)),
            None => Cow::Borrowed(Self::static_default()),
        }
    }
}

/// Provides a process-wide lazily initialized default reference for unconfigured modules.
pub trait StaticDefault: Default + 'static {
    fn static_default() -> &'static Self;
}

/// Niche-optimized lazy wrapper for module configs in `FullConfig`.
/// Unconfigured modules take 8 bytes and 0 heap allocations until accessed or deserialized.
#[derive(Clone, Debug)]
pub struct LazyConfig<T>(Option<Box<T>>);

impl<T> Default for LazyConfig<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> LazyConfig<T> {
    pub fn new(value: T) -> Self {
        Self(Some(Box::new(value)))
    }
}

impl<T: Default> LazyConfig<T> {
    pub fn get_or_init_mut(&mut self) -> &mut T {
        self.0.get_or_insert_with(|| Box::new(T::default()))
    }

    pub const fn is_configured(&self) -> bool {
        self.0.is_some()
    }
}

impl<T: StaticDefault> std::ops::Deref for LazyConfig<T> {
    type Target = T;

    #[inline]
    fn deref(&self) -> &Self::Target {
        match &self.0 {
            Some(v) => v,
            None => T::static_default(),
        }
    }
}

impl<T: StaticDefault> std::ops::DerefMut for LazyConfig<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.get_or_init_mut()
    }
}

impl<T: StaticDefault + PartialEq> PartialEq for LazyConfig<T> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl<T: StaticDefault + Serialize> Serialize for LazyConfig<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        (**self).serialize(serializer)
    }
}

impl<'de, T: Default + ConfigFragment<'de>> Deserialize<'de> for LazyConfig<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let mut slot = Self::default();
        Self::deserialize_in_place(deserializer, &mut slot)?;
        Ok(slot)
    }

    fn deserialize_in_place<D>(deserializer: D, place: &mut Self) -> Result<(), D::Error>
    where
        D: Deserializer<'de>,
    {
        let was_configured = place.is_configured();
        let target = place.get_or_init_mut();
        if let Err(err) = T::deserialize_in_place_lenient(target, deserializer) {
            log::warn!("Failed to load config value: {err}");
            if !was_configured {
                *place = Self::default();
            }
        }
        Ok(())
    }
}

fn deserialize_fragment_in_place<'de, T, D>(
    target: &mut T,
    deserializer: D,
    lenient: bool,
) -> Result<(), D::Error>
where
    T: ConfigFragment<'de>,
    D: Deserializer<'de>,
{
    struct InPlaceVisitor<'a, T> {
        target: &'a mut T,
        lenient: bool,
    }

    impl<'de, T: ConfigFragment<'de>> Visitor<'de> for InPlaceVisitor<'_, T> {
        type Value = ();

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a configuration table")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
            A: de::MapAccess<'de>,
        {
            let mut seen_fields: Vec<&'static str> = Vec::new();
            while let Some(key) = map.next_key::<Cow<'de, str>>()? {
                match self.target.deserialize_field(&key, &mut map) {
                    Ok(Some(canonical_field)) => {
                        if seen_fields.contains(&canonical_field) {
                            let formatted = format_config_error(
                                T::STRUCT_NAME,
                                &key,
                                format_args!("duplicate field `{canonical_field}`"),
                            );
                            if self.lenient {
                                log::warn!("Failed to load config value: {formatted}");
                            } else {
                                return Err(A::Error::custom(formatted));
                            }
                        } else {
                            seen_fields.push(canonical_field);
                        }
                    }
                    Ok(None) => {
                        let did_you_mean = did_you_mean_suggestion(&key, T::visit_field_names);
                        log::warn!(
                            "{}",
                            format_config_error(
                                T::STRUCT_NAME,
                                &key,
                                format_args!("Unknown key{did_you_mean}")
                            )
                        );
                        map.next_value::<SkipValue>()?;
                    }
                    Err(err) => {
                        let msg = err.to_string();
                        if self.lenient {
                            if msg.starts_with("Error in '") {
                                log::warn!("Failed to load config value: {msg}");
                            } else {
                                log::warn!(
                                    "Failed to load config value: {}",
                                    format_config_error(T::STRUCT_NAME, &key, msg)
                                );
                            }
                        } else if msg.starts_with("Error in '") {
                            return Err(err);
                        } else {
                            return Err(A::Error::custom(format_config_error(
                                T::STRUCT_NAME,
                                &key,
                                msg,
                            )));
                        }
                    }
                }
            }
            Ok(())
        }
    }

    deserializer.deserialize_map(InPlaceVisitor { target, lenient })
}

#[cfg(feature = "config-schema")]
impl<T> schemars::JsonSchema for LazyConfig<T>
where
    T: schemars::JsonSchema + Sized,
{
    fn schema_name() -> Cow<'static, str> {
        T::schema_name()
    }

    fn schema_id() -> Cow<'static, str> {
        T::schema_id()
    }

    fn json_schema(generator: &mut schemars::generate::SchemaGenerator) -> schemars::Schema {
        T::json_schema(generator)
    }
}

/// Injects per-module default values onto flattened properties in a `schemars::Schema`.
#[cfg(feature = "config-schema")]
pub fn populate_flattened_defaults<T: Default + Serialize>(schema: &mut schemars::Schema) {
    if let Some(obj) = schema.as_object_mut() {
        obj.remove("required");
        if let Some(props) = obj
            .get_mut("properties")
            .and_then(serde_json::Value::as_object_mut)
            && let Ok(serde_json::Value::Object(defaults)) = serde_json::to_value(T::default())
        {
            for (key, default_val) in defaults {
                if let Some(prop) = props
                    .get_mut(&key)
                    .and_then(serde_json::Value::as_object_mut)
                {
                    prop.insert("default".to_string(), default_val);
                }
            }
        }
    }
}

#[cfg(test)]
mod test {
    use crate::configs::StarshipRootConfig;

    use super::*;
    use serde::Deserialize;

    #[test]
    fn test_skip_value_consumes_nested_unknown_values() {
        use crate::configs::rust::RustConfig;

        let input = r#"
            unknown = { nested = [ { value = true }, { value = false } ] }
            style = "red"
        "#;
        let value: Value = toml::from_str(input).unwrap();
        // IgnoredAny enters the strict unknown-key path even without struct metadata.
        assert!(
            de::IgnoredAny::deserialize(ValueDeserializer::new(&value["unknown"]))
                .unwrap_err()
                .to_string()
                .contains("Unknown key")
        );

        let from_value = RustConfig::deserialize(ValueDeserializer::new(&value)).unwrap();
        let from_stream = RustConfig::from_toml_str(input).unwrap();
        assert_eq!(&*from_value.style, "red");
        assert_eq!(from_value, from_stream);
    }

    #[test]
    fn test_deserialize_bool() {
        let value = Value::Boolean(true);
        let deserializer = ValueDeserializer::new(&value);
        let result: bool = bool::deserialize(deserializer).unwrap();
        assert!(result);
    }

    #[test]
    fn test_deserialize_i64() {
        let value = Value::Integer(42);
        let deserializer = ValueDeserializer::new(&value);
        let result: i64 = i64::deserialize(deserializer).unwrap();
        assert_eq!(result, 42);
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_deserialize_f64() {
        let value = Value::Float(3.14);
        let deserializer = ValueDeserializer::new(&value);
        let result: f64 = f64::deserialize(deserializer).unwrap();
        assert_eq!(result, 3.14);
    }

    #[test]
    fn test_deserialize_string() {
        let value = Value::String("hello".to_string());
        let deserializer = ValueDeserializer::new(&value);
        let result: String = String::deserialize(deserializer).unwrap();
        assert_eq!(result, "hello");
    }

    #[test]
    fn test_deserialize_str() {
        let value = toml::toml! {
            foo = "bar"
        };
        let deserializer = ValueDeserializer::new(&value);

        #[derive(Deserialize)]
        struct StrWrapper<'a> {
            foo: &'a str,
        }

        let result = StrWrapper::deserialize(deserializer).unwrap();
        assert_eq!(result.foo, "bar");
    }

    #[test]
    fn test_deserialize_datetime() {
        let value = toml::toml! {
            foo = 2018-01-01T00:00:00Z
        };
        let deserializer = ValueDeserializer::new(&value);

        #[derive(Deserialize)]
        struct DateWrapper {
            foo: String,
        }

        let result = DateWrapper::deserialize(deserializer).unwrap();
        assert_eq!(result.foo, "2018-01-01T00:00:00Z");
    }

    #[test]
    fn test_deserialize_array() {
        let value = toml::toml! {
            foo = [1, 2, 3]
        };
        let deserializer = ValueDeserializer::new(&value);

        #[derive(Deserialize)]
        struct ArrayWrapper {
            foo: Vec<i32>,
        }

        let result = ArrayWrapper::deserialize(deserializer).unwrap();
        assert_eq!(result.foo, vec![1, 2, 3]);
    }

    #[test]
    fn test_deserialize_map() {
        let value = toml::toml! {
            [foo]
            a = 1
            b = 2
        };
        let deserializer = ValueDeserializer::new(&value);

        #[derive(Deserialize)]
        struct MapWrapper {
            foo: std::collections::HashMap<String, i32>,
        }

        let result = MapWrapper::deserialize(deserializer).unwrap();
        assert_eq!(
            result.foo,
            std::collections::HashMap::from_iter(vec![("a".to_string(), 1), ("b".to_string(), 2)])
        );
    }

    #[test]
    fn test_deserialize_newtype_struct() {
        let value = toml::toml! {
            foo = "bar"
        };

        #[derive(Deserialize)]
        struct NewtypeWrapper(String);
        #[derive(Deserialize)]
        struct Sample {
            foo: NewtypeWrapper,
        }

        let deserializer = ValueDeserializer::new(&value);

        let result = Sample::deserialize(deserializer).unwrap();
        assert_eq!(result.foo.0, "bar".to_owned());
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(rename_all = "snake_case")]
    enum SampleEnum {
        FirstItem,
        Second,
        ThirdItem,
    }

    #[test]
    fn test_deserialize_enum() {
        #[derive(Deserialize)]
        struct Sample {
            foo: SampleEnum,
        }

        let value = toml::toml! {
            foo = "first_item"
        };

        let deserializer = ValueDeserializer::new(&value);

        let result = Sample::deserialize(deserializer).unwrap();
        assert_eq!(result.foo, SampleEnum::FirstItem);
    }

    #[test]
    fn test_deserialize_enum_unknown() {
        #[derive(Deserialize)]
        #[allow(dead_code)]
        struct Sample {
            foo: SampleEnum,
        }

        let value = toml::toml! {
            foo = "unknown"
        };

        let deserializer = ValueDeserializer::new(&value);

        let result = Sample::deserialize(deserializer);
        assert!(result.is_err());
    }

    #[test]
    fn test_deserialize_enum_invalid_type() {
        #[derive(Deserialize, PartialEq, Debug)]
        #[allow(dead_code)]
        struct Sample {
            foo: SampleEnum,
        }

        let value = toml::toml! {
            foo = 1
        };

        let deserializer = ValueDeserializer::new(&value);

        let result = Sample::deserialize(deserializer);
        assert_eq!(
            result,
            Err(serde::de::Error::custom(
                "invalid type: integer `1`, expected string"
            ))
        );
    }

    #[test]
    fn test_deserialize_unknown() {
        let value = toml::toml! {
            foo = "bar"
            unknown_key = 1
        };
        let deserializer = ValueDeserializer::new(&value);

        #[derive(Debug, Deserialize)]
        #[allow(dead_code)]
        struct Sample {
            foo: String,
        }

        let result = Sample::deserialize(deserializer).unwrap_err();
        assert_eq!(
            format!("{result}"),
            "Error in 'Sample' at 'unknown_key': Unknown key"
        );
    }

    #[test]
    fn test_deserialize_unknown_root_config() {
        let value = toml::toml! {
            unknown_key = "foo"
        };

        let deserializer = ValueDeserializer::new(&value);
        let result = StarshipRootConfig::deserialize(deserializer).unwrap_err();
        assert_eq!(
            format!("{result}"),
            "Error in 'StarshipRoot' at 'unknown_key': Unknown key"
        );

        let deserializer2 = ValueDeserializer::new(&value).with_allow_unknown_keys();
        let result = StarshipRootConfig::deserialize(deserializer2);
        assert!(result.is_ok());
    }

    #[test]
    fn test_deserialize_unknown_root_module() {
        let value = toml::toml! {
            [rust]
            disabled = true
        };
        let deserializer = ValueDeserializer::new(&value);

        let result = StarshipRootConfig::deserialize(deserializer);
        assert!(result.is_ok());
    }

    #[test]
    fn test_deserialize_unknown_typo() {
        let value = toml::toml! {
            food = "bar"
        };
        let deserializer = ValueDeserializer::new(&value);

        #[derive(Debug, Deserialize)]
        #[allow(dead_code)]
        struct Sample {
            foo: String,
        }

        let result = Sample::deserialize(deserializer).unwrap_err();
        assert_eq!(
            format!("{result}"),
            "Error in 'Sample' at 'food': Unknown key (Did you mean 'foo'?)"
        );
    }

    #[test]
    fn test_deserialize_wrong_type() {
        let value = toml::toml! {
            foo = 1
        };
        let deserializer = ValueDeserializer::new(&value);

        #[derive(Debug, Deserialize)]
        #[allow(dead_code)]
        struct Sample {
            foo: String,
        }

        let result = Sample::deserialize(deserializer).unwrap_err();
        assert_eq!(
            format!("{result}"),
            "Error in 'Sample' at 'foo': invalid type: integer `1`, expected a string"
        );
    }
}
