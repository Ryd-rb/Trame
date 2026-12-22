//! Strict recursive JSON: escaped duplicate names are rejected before object construction.
use crate::{Error, Result};
use serde::Deserialize;
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};
use std::fmt;
struct Strict(Value);
impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: de::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Strict;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("strict JSON")
            }
            fn visit_bool<E: de::Error>(self, x: bool) -> std::result::Result<Strict, E> {
                Ok(Strict(Value::Bool(x)))
            }
            fn visit_str<E: de::Error>(self, x: &str) -> std::result::Result<Strict, E> {
                Ok(Strict(Value::String(x.into())))
            }
            fn visit_unit<E: de::Error>(self) -> std::result::Result<Strict, E> {
                Ok(Strict(Value::Null))
            }
            fn visit_u64<E: de::Error>(self, _: u64) -> std::result::Result<Strict, E> {
                Err(E::custom("numeric tokens forbidden; use decimal strings"))
            }
            fn visit_i64<E: de::Error>(self, _: i64) -> std::result::Result<Strict, E> {
                Err(E::custom("numeric tokens forbidden"))
            }
            fn visit_f64<E: de::Error>(self, _: f64) -> std::result::Result<Strict, E> {
                Err(E::custom("numeric tokens forbidden"))
            }
            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut a: A,
            ) -> std::result::Result<Strict, A::Error> {
                let mut out = Vec::new();
                while let Some(v) = a.next_element::<Strict>()? {
                    out.push(v.0);
                }
                Ok(Strict(Value::Array(out)))
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut a: A,
            ) -> std::result::Result<Strict, A::Error> {
                let mut out = Map::new();
                while let Some(k) = a.next_key::<String>()? {
                    if out.contains_key(&k) {
                        return Err(de::Error::custom("duplicate decoded key"));
                    }
                    out.insert(k, a.next_value::<Strict>()?.0);
                }
                Ok(Strict(Value::Object(out)))
            }
        }
        d.deserialize_any(V)
    }
}
pub fn json(bytes: &[u8]) -> Result<Value> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(Error("unsupported.transport-size".into()));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| Error("transport.utf8".into()))?;
    let mut d = serde_json::Deserializer::from_str(text);
    let v = Strict::deserialize(&mut d).map_err(|e| {
        Error(if e.to_string().contains("recursion limit") {
            "unsupported.transport-depth".into()
        } else {
            format!("transport: {e}")
        })
    })?;
    d.end()
        .map_err(|e| Error(format!("transport.trailing: {e}")))?;
    Ok(v.0)
}
