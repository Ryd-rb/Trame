//! In-memory values only. No wire reader, writer or implicit type conversions.
//! Structural Serde adapter for unsigned tree values shared by host services.
#![forbid(unsafe_code)]
mod decode;
mod encode;
mod literal;
pub use decode::from_value;
pub use encode::to_value;
use serde::{
    Deserialize, Serialize,
    de::{self, MapAccess, SeqAccess, Visitor},
};
use std::{
    collections::BTreeMap,
    fmt,
    ops::{Index, IndexMut},
};
pub type Map = BTreeMap<String, Value>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
impl serde::ser::Error for Error {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}
impl serde::de::Error for Error {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        Self(msg.to_string())
    }
}
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub enum Value {
    #[default]
    Null,
    Bool(bool),
    Number(u64),
    String(String),
    Array(Vec<Value>),
    Object(Map),
}
impl Value {
    pub fn as_u64(&self) -> Option<u64> {
        if let Self::Number(n) = self {
            Some(*n)
        } else {
            None
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        if let Self::Bool(n) = self {
            Some(*n)
        } else {
            None
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(s) = self {
            Some(s)
        } else {
            None
        }
    }
    pub fn as_object(&self) -> Option<&Map> {
        if let Self::Object(m) = self {
            Some(m)
        } else {
            None
        }
    }
    pub fn as_object_mut(&mut self) -> Option<&mut Map> {
        if let Self::Object(m) = self {
            Some(m)
        } else {
            None
        }
    }
    pub fn as_array(&self) -> Option<&Vec<Value>> {
        if let Self::Array(a) = self {
            Some(a)
        } else {
            None
        }
    }
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Value>> {
        if let Self::Array(a) = self {
            Some(a)
        } else {
            None
        }
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }
    pub fn is_object(&self) -> bool {
        self.as_object().is_some()
    }
    pub fn is_array(&self) -> bool {
        self.as_array().is_some()
    }
    pub fn is_string(&self) -> bool {
        self.as_str().is_some()
    }
    pub fn is_number(&self) -> bool {
        self.as_u64().is_some()
    }
    pub fn is_boolean(&self) -> bool {
        self.as_bool().is_some()
    }
    pub fn get(&self, key: impl Key) -> Option<&Self> {
        key.lookup(self)
    }
    pub fn get_mut(&mut self, key: impl Key) -> Option<&mut Self> {
        key.lookup_mut(self)
    }
    pub fn take(&mut self) -> Self {
        std::mem::take(self)
    }
    /// Resolve a schema/claim pointer. Do not treat unknown or malformed
    /// escape sequences as literal matches.
    pub fn pointer(&self, path: &str) -> Option<&Self> {
        if path.is_empty() {
            return Some(self);
        }
        let mut v = self;
        for raw in path.strip_prefix('/')?.split('/') {
            let mut k = String::new();
            let mut iter = raw.chars();
            while let Some(c) = iter.next() {
                k.push(if c == '~' {
                    match iter.next()? {
                        '0' => '~',
                        '1' => '/',
                        _ => return None,
                    }
                } else {
                    c
                });
            }
            v = if v.is_array() {
                let n = k.parse::<usize>().ok()?;
                if n.to_string() != k {
                    return None;
                }
                v.get(n)?
            } else {
                v.get(k.as_str())?
            };
        }
        Some(v)
    }
}
pub trait Key {
    fn lookup(self, v: &Value) -> Option<&Value>;
    fn lookup_mut(self, v: &mut Value) -> Option<&mut Value>;
    fn index_mut(self, v: &mut Value) -> &mut Value;
}
impl Key for usize {
    fn lookup(self, v: &Value) -> Option<&Value> {
        v.as_array()?.get(self)
    }
    fn lookup_mut(self, v: &mut Value) -> Option<&mut Value> {
        v.as_array_mut()?.get_mut(self)
    }
    fn index_mut(self, v: &mut Value) -> &mut Value {
        self.lookup_mut(v).expect("array index")
    }
}
macro_rules! key {
    ($ty:ty) => {
        impl Key for $ty {
            fn lookup(self, v: &Value) -> Option<&Value> {
                v.as_object()?.get(AsRef::<str>::as_ref(&self))
            }
            fn lookup_mut(self, v: &mut Value) -> Option<&mut Value> {
                v.as_object_mut()?.get_mut(AsRef::<str>::as_ref(&self))
            }
            fn index_mut(self, v: &mut Value) -> &mut Value {
                if v.is_null() {
                    *v = Value::Object(Map::new());
                }
                v.as_object_mut()
                    .expect("map key")
                    .entry(self.to_string())
                    .or_default()
            }
        }
    };
}
key!(&str);
key!(String);
key!(&String);
impl<K: Key> Index<K> for Value {
    type Output = Value;
    fn index(&self, k: K) -> &Self {
        k.lookup(self).unwrap_or(&Value::Null)
    }
}
impl<K: Key> IndexMut<K> for Value {
    fn index_mut(&mut self, k: K) -> &mut Self {
        k.index_mut(self)
    }
}
impl PartialEq<bool> for Value {
    fn eq(&self, v: &bool) -> bool {
        self.as_bool() == Some(*v)
    }
}
impl PartialEq<str> for Value {
    fn eq(&self, v: &str) -> bool {
        self.as_str() == Some(v)
    }
}
impl PartialEq<&str> for Value {
    fn eq(&self, v: &&str) -> bool {
        self.as_str() == Some(*v)
    }
}
impl PartialEq<String> for Value {
    fn eq(&self, v: &String) -> bool {
        self.as_str() == Some(v)
    }
}
macro_rules! numeric{
    ($($i:ty),*)=>{$(
        impl PartialEq<$i> for Value{fn eq(&self,v:&$i)->bool{matches!(self,Self::Number(n) if u64::try_from(*v)==Ok(*n))}}
    )*}
}
numeric!(i8, u8, i16, u16, u32, u64, usize, i32, i64, isize);
impl From<u64> for Value {
    fn from(n: u64) -> Value {
        Self::Number(n)
    }
}
impl From<String> for Value {
    fn from(s: String) -> Value {
        Self::String(s)
    }
}
impl From<&str> for Value {
    fn from(s: &str) -> Value {
        Self::String(s.into())
    }
}
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(s) => write!(f, "{s}"),
            Self::Number(n) => write!(f, "{n}"),
            other => write!(f, "{other:?}"),
        }
    }
}
impl Serialize for Value {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        match self {
            Self::Number(n) => s.serialize_u64(*n),
            Self::String(text) => s.serialize_str(text),
            Self::Null => s.serialize_unit(),
            Self::Bool(b) => s.serialize_bool(*b),
            Self::Object(m) => m.serialize(s),
            Self::Array(a) => a.serialize(s),
        }
    }
}
struct Data;
impl<'de> Visitor<'de> for Data {
    type Value = Value;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a Trame value")
    }
    fn visit_unit<E: de::Error>(self) -> std::result::Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_bool<E: de::Error>(self, b: bool) -> std::result::Result<Value, E> {
        Ok(Value::Bool(b))
    }
    fn visit_u64<E: de::Error>(self, n: u64) -> std::result::Result<Value, E> {
        Ok(Value::Number(n))
    }
    fn visit_str<E: de::Error>(self, s: &str) -> std::result::Result<Value, E> {
        Ok(s.into())
    }
    fn visit_string<E: de::Error>(self, s: String) -> std::result::Result<Value, E> {
        Ok(s.into())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> std::result::Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(v) = seq.next_element()? {
            items.push(v);
        }
        Ok(Value::Array(items))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<Value, A::Error> {
        let mut m = Map::new();
        while let Some((k, v)) = map.next_entry::<String, Value>()? {
            if m.insert(k, v).is_some() {
                return Err(de::Error::custom("duplicate key"));
            }
        }
        Ok(Value::Object(m))
    }
}
impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Value, D::Error> {
        d.deserialize_any(Data)
    }
}
