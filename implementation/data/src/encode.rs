use crate::{Error, Map, Result, Value};
use serde::ser::{self, Serialize, SerializeMap, SerializeSeq, SerializeStruct};
pub fn to_value<T: Serialize>(v: T) -> Result<Value> {
    v.serialize(Encoder)
}
struct Encoder;
fn fail(s: &str) -> Error {
    Error(s.into())
}
fn variant(name: &str, v: Value) -> Value {
    Value::Object(Map::from([(name.into(), v)]))
}
macro_rules! number{
    ($($name:ident:$ty:ty),*)=>{$(
        fn $name(self,n:$ty)->Result<Value>{
            Ok(Value::Number(u64::try_from(n).map_err(|_|fail("unsigned 64-bit integer required"))?))
        }
    )*}
}
impl ser::Serializer for Encoder {
    type Ok = Value;
    type Error = Error;
    type SerializeSeq = Items;
    type SerializeTuple = Items;
    type SerializeTupleStruct = Items;
    type SerializeTupleVariant = Items;
    type SerializeMap = Fields;
    type SerializeStruct = Fields;
    type SerializeStructVariant = Fields;
    fn serialize_u64(self, n: u64) -> Result<Value> {
        Ok(Value::Number(n))
    }
    number!(serialize_u8:u8,serialize_u16:u16,serialize_u32:u32,serialize_u128:u128,serialize_i8:i8,serialize_i16:i16,serialize_i32:i32,serialize_i64:i64,serialize_i128:i128);
    fn serialize_f32(self, _: f32) -> Result<Value> {
        Err(fail("floating point is not supported"))
    }
    fn serialize_f64(self, _: f64) -> Result<Value> {
        Err(fail("floating point is not supported"))
    }
    fn serialize_char(self, c: char) -> Result<Value> {
        Ok(c.to_string().into())
    }
    fn serialize_str(self, s: &str) -> Result<Value> {
        Ok(s.into())
    }
    fn serialize_bool(self, b: bool) -> Result<Value> {
        Ok(Value::Bool(b))
    }
    fn serialize_bytes(self, x: &[u8]) -> Result<Value> {
        Ok(Value::Array(
            x.iter().map(|n| Value::Number((*n).into())).collect(),
        ))
    }
    fn serialize_unit(self) -> Result<Value> {
        Ok(Value::Null)
    }
    fn serialize_none(self) -> Result<Value> {
        Ok(Value::Null)
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<Value> {
        v.serialize(self)
    }
    fn serialize_unit_struct(self, _: &'static str) -> Result<Value> {
        Ok(Value::Null)
    }
    fn serialize_unit_variant(self, _: &'static str, _: u32, name: &'static str) -> Result<Value> {
        Ok(name.into())
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        v: &T,
    ) -> Result<Value> {
        v.serialize(self)
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _: &'static str,
        _: u32,
        name: &'static str,
        v: &T,
    ) -> Result<Value> {
        Ok(variant(name, v.serialize(self)?))
    }
    fn serialize_seq(self, _: Option<usize>) -> Result<Items> {
        Ok(Items(None, Vec::new()))
    }
    fn serialize_tuple(self, _: usize) -> Result<Items> {
        self.serialize_seq(None)
    }
    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Items> {
        self.serialize_seq(None)
    }
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        n: &'static str,
        _: usize,
    ) -> Result<Items> {
        Ok(Items(Some(n), Vec::new()))
    }
    fn serialize_map(self, _: Option<usize>) -> Result<Fields> {
        Ok(Fields(None, None, Map::new()))
    }
    fn serialize_struct(self, _: &'static str, _: usize) -> Result<Fields> {
        self.serialize_map(None)
    }
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        n: &'static str,
        _: usize,
    ) -> Result<Fields> {
        Ok(Fields(Some(n), None, Map::new()))
    }
}
fn wrap(n: Option<&str>, v: Value) -> Value {
    if let Some(tag) = n {
        variant(tag, v)
    } else {
        v
    }
}
struct Items(Option<&'static str>, Vec<Value>);
impl SerializeSeq for Items {
    type Ok = Value;
    type Error = Error;
    fn serialize_element<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<()> {
        self.1.push(to_value(v)?);
        Ok(())
    }
    fn end(self) -> Result<Value> {
        Ok(wrap(self.0, Value::Array(self.1)))
    }
}
macro_rules! series {
    ($name:ident,$f:ident) => {
        impl ser::$name for Items {
            type Ok = Value;
            type Error = Error;
            fn $f<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<()> {
                SerializeSeq::serialize_element(self, v)
            }
            fn end(self) -> Result<Value> {
                SerializeSeq::end(self)
            }
        }
    };
}
series!(SerializeTuple, serialize_element);
series!(SerializeTupleStruct, serialize_field);
series!(SerializeTupleVariant, serialize_field);

struct Fields(Option<&'static str>, Option<String>, Map);
impl SerializeMap for Fields {
    type Ok = Value;
    type Error = Error;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, k: &T) -> Result<()> {
        let Value::String(k) = to_value(k)? else {
            return Err(fail("string key required"));
        };
        if self.1.is_some() || self.2.contains_key(&k) {
            return Err(fail("duplicate or unpaired key"));
        }
        self.1 = Some(k);
        Ok(())
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<()> {
        let k = self.1.take().ok_or_else(|| fail("absent key"))?;
        self.2.insert(k, to_value(v)?);
        Ok(())
    }
    fn end(self) -> Result<Value> {
        if self.1.is_some() {
            return Err(fail("missing value"));
        }
        Ok(wrap(self.0, Value::Object(self.2)))
    }
}
impl SerializeStruct for Fields {
    type Ok = Value;
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, k: &'static str, v: &T) -> Result<()> {
        self.serialize_entry(k, v)
    }
    fn end(self) -> Result<Value> {
        SerializeMap::end(self)
    }
}
impl ser::SerializeStructVariant for Fields {
    type Ok = Value;
    type Error = Error;
    fn serialize_field<T: Serialize + ?Sized>(&mut self, k: &'static str, v: &T) -> Result<()> {
        SerializeStruct::serialize_field(self, k, v)
    }
    fn end(self) -> Result<Value> {
        SerializeMap::end(self)
    }
}
