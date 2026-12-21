use crate::{Diagnostic, unsigned};
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use std::fmt;

/// Bound the input before recursion; reject noncanonical number tokens before rounding.
pub(crate) fn json(bytes: &[u8]) -> Result<Value, Diagnostic> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(Diagnostic::new(
            "transport.size",
            "",
            "record exceeds 4 MiB",
        ));
    }
    std::str::from_utf8(bytes).map_err(|e| Diagnostic::new("transport.utf8", "", e.to_string()))?;
    let mut i = 0;
    let mut depth = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'[' | b'{' => {
                depth += 1;
                if depth > 128 {
                    return Err(Diagnostic::new(
                        "transport.depth",
                        "",
                        "nesting exceeds 128 containers",
                    ));
                }
            }
            b']' | b'}' => {
                depth = depth.saturating_sub(1);
            }
            b'-' | b'+' | b'0'..=b'9' => {
                let start = i;
                while i < bytes.len()
                    && !matches!(
                        bytes[i],
                        b' ' | b'\r' | b'\n' | b'\t' | b',' | b']' | b'}' | b':'
                    )
                {
                    i += 1;
                }
                unsigned(&bytes[start..i], u64::MAX).map_err(|e| {
                    Diagnostic::new(
                        "transport.number",
                        format!("@{start}"),
                        format!("unsigned decimal literal required: {e:?}"),
                    )
                })?;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    deserializer.disable_recursion_limit();
    let value = Strict::deserialize(&mut deserializer)
        .map_err(json_error)?
        .0;
    deserializer.end().map_err(json_error)?;
    Ok(value)
}
fn json_error(e: serde_json::Error) -> Diagnostic {
    Diagnostic::new("transport.json", "", e.to_string())
}
struct Strict(Value);
impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(StrictVisitor)
    }
}
struct StrictVisitor;
impl<'de> Visitor<'de> for StrictVisitor {
    type Value = Strict;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("strict JSON")
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Strict, E> {
        Ok(Strict(Value::Bool(v)))
    }
    fn visit_unit<E: de::Error>(self) -> Result<Strict, E> {
        Ok(Strict(Value::Null))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Strict, E> {
        Ok(Strict(Value::from(v)))
    }
    fn visit_i64<E: de::Error>(self, _: i64) -> Result<Strict, E> {
        Err(E::custom("unsigned number required"))
    }
    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Strict, E> {
        Err(E::custom("integer required"))
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Strict, E> {
        Ok(Strict(Value::String(v.into())))
    }
    fn visit_string<E: de::Error>(self, v: String) -> Result<Strict, E> {
        Ok(Strict(Value::String(v)))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Strict, A::Error> {
        let mut values = Vec::new();
        while let Some(v) = a.next_element::<Strict>()? {
            values.push(v.0);
        }
        Ok(Strict(Value::Array(values)))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Strict, A::Error> {
        let mut values = Map::new();
        while let Some(k) = a.next_key::<String>()? {
            if values.contains_key(&k) {
                return Err(de::Error::custom(format!("duplicate key {k:?}")));
            }
            let v = a.next_value::<Strict>()?;
            values.insert(k, v.0);
        }
        Ok(Strict(Value::Object(values)))
    }
}
