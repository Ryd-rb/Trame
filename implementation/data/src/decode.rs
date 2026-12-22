use crate::{Error, Result, Value};
use serde::{
    Deserializer,
    de::{
        self, DeserializeSeed, IntoDeserializer, Visitor,
        value::{MapDeserializer, SeqDeserializer, StringDeserializer},
    },
    forward_to_deserialize_any,
};
pub fn from_value<T: de::DeserializeOwned>(v: Value) -> Result<T> {
    T::deserialize(v)
}
fn fail(msg: &str) -> Error {
    Error(msg.into())
}
impl<'de> IntoDeserializer<'de, Error> for Value {
    type Deserializer = Self;
    fn into_deserializer(self) -> Self {
        self
    }
}
impl<'de> Deserializer<'de> for Value {
    type Error = Error;
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value> {
        match self {
            Self::Null => visitor.visit_unit(),
            Self::Number(n) => visitor.visit_u64(n),
            Self::Bool(b) => visitor.visit_bool(b),
            Self::String(s) => visitor.visit_string(s),
            Self::Array(a) => {
                let mut seq = SeqDeserializer::new(a.into_iter());
                let x = visitor.visit_seq(&mut seq)?;
                seq.end()?;
                Ok(x)
            }
            Self::Object(m) => {
                let mut map = MapDeserializer::new(m.into_iter());
                let x = visitor.visit_map(&mut map)?;
                map.end()?;
                Ok(x)
            }
        }
    }
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        v: V,
    ) -> Result<V::Value> {
        if !self.is_object() {
            return Err(fail("expected a named record"));
        }
        self.deserialize_any(v)
    }
    fn deserialize_option<V: Visitor<'de>>(self, v: V) -> Result<V::Value> {
        if self.is_null() {
            v.visit_none()
        } else {
            v.visit_some(self)
        }
    }
    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        v: V,
    ) -> Result<V::Value> {
        v.visit_newtype_struct(self)
    }
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        v: V,
    ) -> Result<V::Value> {
        match self {
            Self::String(k) => v.visit_enum(Tag(k, None)),
            Self::Object(mut m) if m.len() == 1 => {
                let (k, x) = m.pop_first().unwrap();
                v.visit_enum(Tag(k, Some(x)))
            }
            _ => Err(fail("enum tag expected")),
        }
    }
    // Unsigned mathematical values are the sole wire number kind.
    fn deserialize_f32<V: Visitor<'de>>(self, _: V) -> Result<V::Value> {
        Err(fail("floating point is not supported"))
    }
    fn deserialize_f64<V: Visitor<'de>>(self, _: V) -> Result<V::Value> {
        Err(fail("floating point is not supported"))
    }
    forward_to_deserialize_any!(bool u8 u16 u32 u64 u128 i8 i16 i32 i64 i128 str string char bytes byte_buf unit unit_struct identifier map seq tuple tuple_struct ignored_any);
}
struct Tag(String, Option<Value>);
impl<'de> de::EnumAccess<'de> for Tag {
    type Error = Error;
    type Variant = Payload;
    fn variant_seed<V: DeserializeSeed<'de>>(self, seed: V) -> Result<(V::Value, Payload)> {
        Ok((
            seed.deserialize(StringDeserializer::<Error>::new(self.0))?,
            Payload(self.1),
        ))
    }
}
struct Payload(Option<Value>);
impl<'de> de::VariantAccess<'de> for Payload {
    type Error = Error;
    fn unit_variant(self) -> Result<()> {
        if self.0.is_none() {
            Ok(())
        } else {
            Err(fail("unexpected variant payload"))
        }
    }
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value> {
        seed.deserialize(self.0.ok_or_else(|| fail("missing payload"))?)
    }
    fn tuple_variant<V: Visitor<'de>>(self, n: usize, v: V) -> Result<V::Value> {
        self.0
            .ok_or_else(|| fail("missing tuple"))?
            .deserialize_tuple(n, v)
    }
    fn struct_variant<V: Visitor<'de>>(self, f: &'static [&'static str], v: V) -> Result<V::Value> {
        self.0
            .ok_or_else(|| fail("missing record"))?
            .deserialize_struct("", f, v)
    }
}
