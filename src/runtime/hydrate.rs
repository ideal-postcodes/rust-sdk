// Generated from the OpenAPI spec. Do not edit.

use std::fmt;

use serde_json::{Map, Number, Value};

/// Conversion from JSON that cannot lose data: `Err` hands the value back untouched,
/// so the caller can keep it in `extra`.
pub(crate) trait Hydrate: Sized {
    fn hydrate(v: Value) -> Result<Self, Value>;
    fn dehydrate(&self) -> Value;
}

/// A generated object type: built from any JSON object, never failing.
pub(crate) trait Object: Sized {
    fn from_map(m: Map<String, Value>) -> Self;
    fn to_map(&self) -> Map<String, Value>;
}

impl Hydrate for String {
    fn hydrate(v: Value) -> Result<Self, Value> {
        match v {
            Value::String(s) => Ok(s),
            o => Err(o),
        }
    }
    fn dehydrate(&self) -> Value {
        Value::String(self.clone())
    }
}

impl Hydrate for i64 {
    // A whole float such as `2.0` is converted; a fraction or out-of-range value stays raw.
    fn hydrate(v: Value) -> Result<Self, Value> {
        if let Some(i) = v.as_i64() {
            return Ok(i);
        }
        match v.as_f64() {
            Some(f) if f.fract() == 0.0 && f >= i64::MIN as f64 && f < i64::MAX as f64 => {
                Ok(f as i64)
            }
            _ => Err(v),
        }
    }
    fn dehydrate(&self) -> Value {
        Value::from(*self)
    }
}

impl Hydrate for f64 {
    fn hydrate(v: Value) -> Result<Self, Value> {
        match &v {
            Value::Number(n) => n.as_f64().ok_or(v),
            _ => Err(v),
        }
    }
    fn dehydrate(&self) -> Value {
        Number::from_f64(*self).map_or(Value::Null, Value::Number)
    }
}

impl Hydrate for bool {
    fn hydrate(v: Value) -> Result<Self, Value> {
        match v {
            Value::Bool(b) => Ok(b),
            o => Err(o),
        }
    }
    fn dehydrate(&self) -> Value {
        Value::Bool(*self)
    }
}

impl Hydrate for Value {
    fn hydrate(v: Value) -> Result<Self, Value> {
        Ok(v)
    }
    fn dehydrate(&self) -> Value {
        self.clone()
    }
}

impl Hydrate for Map<String, Value> {
    fn hydrate(v: Value) -> Result<Self, Value> {
        match v {
            Value::Object(m) => Ok(m),
            o => Err(o),
        }
    }
    fn dehydrate(&self) -> Value {
        Value::Object(self.clone())
    }
}

impl<T: Hydrate> Hydrate for Box<T> {
    fn hydrate(v: Value) -> Result<Self, Value> {
        T::hydrate(v).map(Box::new)
    }
    fn dehydrate(&self) -> Value {
        (**self).dehydrate()
    }
}

// An item of the wrong kind is dropped, so one bad item never costs the caller the rest.
impl<T: Hydrate> Hydrate for Vec<T> {
    fn hydrate(v: Value) -> Result<Self, Value> {
        match v {
            Value::Array(items) => Ok(items
                .into_iter()
                .filter_map(|i| T::hydrate(i).ok())
                .collect()),
            o => Err(o),
        }
    }
    fn dehydrate(&self) -> Value {
        Value::Array(self.iter().map(Hydrate::dehydrate).collect())
    }
}

/// A value the API sends as either a string or a number, such as a coordinate.
#[derive(Debug, Clone, PartialEq)]
pub enum StringOrNumber {
    /// Sent as a JSON string.
    String(String),
    /// Sent as a JSON number, kept exactly as sent.
    Number(Number),
}

impl StringOrNumber {
    /// The value as a float, parsing a string if needed.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::String(s) => s.trim().parse().ok(),
            Self::Number(n) => n.as_f64(),
        }
    }
}

impl fmt::Display for StringOrNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(s) => f.write_str(s),
            Self::Number(n) => write!(f, "{n}"),
        }
    }
}

impl Hydrate for StringOrNumber {
    fn hydrate(v: Value) -> Result<Self, Value> {
        match v {
            Value::String(s) => Ok(Self::String(s)),
            Value::Number(n) => Ok(Self::Number(n)),
            o => Err(o),
        }
    }
    fn dehydrate(&self) -> Value {
        match self {
            Self::String(s) => Value::String(s.clone()),
            Self::Number(n) => Value::Number(n.clone()),
        }
    }
}

/// Takes `key` out of an object as `T`. Missing or null is `None`; a value of
/// another kind goes back into the map, so it ends up in the type's `extra`.
pub(crate) fn take<T: Hydrate>(m: &mut Map<String, Value>, key: &str) -> Option<T> {
    match m.remove(key)? {
        Value::Null => None,
        v => match T::hydrate(v) {
            Ok(t) => Some(t),
            Err(v) => {
                m.insert(key.to_owned(), v);
                None
            }
        },
    }
}

/// Writes a field back under its JSON name; `None` writes nothing.
pub(crate) fn put<T: Hydrate>(m: &mut Map<String, Value>, key: &str, value: &Option<T>) {
    if let Some(v) = value {
        m.insert(key.to_owned(), v.dehydrate());
    }
}

/// Whether an object satisfies a union rule: each key holds one of its values, and every required key is present.
pub(crate) fn matches(
    m: &Map<String, Value>,
    values: &[(&str, &[Value])],
    required: &[&str],
) -> bool {
    values
        .iter()
        .all(|(k, allowed)| m.get(*k).is_some_and(|v| allowed.contains(v)))
        && required.iter().all(|k| m.contains_key(*k))
}

/// serde impls on top of `Hydrate`. Deserialising cannot fail for an object type.
macro_rules! hydrate_serde {
    ($t:ty) => {
        impl serde::Serialize for $t {
            fn serialize<S: serde::Serializer>(
                &self,
                s: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                $crate::runtime::Hydrate::dehydrate(self).serialize(s)
            }
        }
        impl<'de> serde::Deserialize<'de> for $t {
            fn deserialize<D: serde::Deserializer<'de>>(
                d: D,
            ) -> ::core::result::Result<Self, D::Error> {
                let v = <serde_json::Value as serde::Deserialize>::deserialize(d)?;
                <$t as $crate::runtime::Hydrate>::hydrate(v)
                    .map_err(|v| serde::de::Error::custom(format!("unexpected {v}")))
            }
        }
    };
}

/// `Hydrate` and serde for a generated object type.
macro_rules! object_serde {
    ($t:ty) => {
        impl $crate::runtime::Hydrate for $t {
            fn hydrate(v: serde_json::Value) -> ::core::result::Result<Self, serde_json::Value> {
                match v {
                    serde_json::Value::Object(m) => {
                        Ok(<$t as $crate::runtime::Object>::from_map(m))
                    }
                    o => Err(o),
                }
            }
            fn dehydrate(&self) -> serde_json::Value {
                serde_json::Value::Object($crate::runtime::Object::to_map(self))
            }
        }
        $crate::runtime::hydrate_serde!($t);
    };
}

/// `Hydrate` and serde for a generated open enum with `as_str` and `From<&str>`.
macro_rules! open_enum {
    ($t:ty) => {
        impl $crate::runtime::Hydrate for $t {
            fn hydrate(v: serde_json::Value) -> ::core::result::Result<Self, serde_json::Value> {
                match v {
                    serde_json::Value::String(s) => Ok(<$t>::from(s.as_str())),
                    o => Err(o),
                }
            }
            fn dehydrate(&self) -> serde_json::Value {
                serde_json::Value::String(self.as_str().to_owned())
            }
        }
        $crate::runtime::hydrate_serde!($t);
    };
}

pub(crate) use {hydrate_serde, object_serde, open_enum};

hydrate_serde!(StringOrNumber);
