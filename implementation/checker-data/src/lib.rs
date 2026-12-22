//! Auxiliary checker service record adapter, using only the independent
//! text reader and writer. Semantic checks always consume raw subjects through
//! checker-core directly. This crate has no source or contract evaluator.
#![forbid(unsafe_code)]
use serde::{Serialize, de::DeserializeOwned};
use trame_checker_core::compact::{self, Value as Raw};
pub use trame_data::{Error, Map, Value, from_value, to_value, value};
pub type Result<T> = std::result::Result<T, Error>;
fn lower(v: Raw) -> Result<Value> {
    Ok(match v {
        Raw::Null => Value::Null,
        Raw::Bool(b) => Value::Bool(b),
        Raw::String(s) => Value::String(s),
        Raw::Number(s) => Value::Number(
            s.parse()
                .map_err(|_| Error("unsigned integer expected".into()))?,
        ),
        Raw::Array(a) => Value::Array(a.into_iter().map(lower).collect::<Result<_>>()?),
        Raw::Object(m) => Value::Object(
            m.into_iter()
                .map(|(k, x)| Ok((k, lower(x)?)))
                .collect::<Result<_>>()?,
        ),
    })
}
fn lift(v: Value) -> Raw {
    match v {
        Value::Null => Raw::Null,
        Value::Bool(b) => Raw::Bool(b),
        Value::String(s) => Raw::String(s),
        Value::Number(n) => Raw::Number(n.to_string()),
        Value::Array(a) => Raw::Array(a.into_iter().map(lift).collect()),
        Value::Object(m) => Raw::Object(m.into_iter().map(|(k, x)| (k, lift(x))).collect()),
    }
}
pub fn parse_with_limit(b: &[u8], limit: usize) -> Result<Value> {
    lower(compact::parse_with_limit(b, limit).map_err(|e| Error(e.to_string()))?)
}
pub fn from_slice<T: DeserializeOwned>(b: &[u8]) -> Result<T> {
    from_value(parse_with_limit(b, compact::MAX_BYTES)?)
}
pub fn closed<T: DeserializeOwned + Serialize>(raw: &[u8], limit: usize) -> Result<T> {
    let v = parse_with_limit(raw, limit)?;
    let parsed: T = from_value(v.clone())?;
    if to_value(&parsed)? != v {
        return Err(Error("missing, extra or coerced field".into()));
    }
    Ok(parsed)
}
pub fn to_vec<T: Serialize + ?Sized>(v: &T) -> Result<Vec<u8>> {
    compact::encode(&lift(to_value(v)?)).map_err(|e| Error(e.to_string()))
}
pub fn to_string<T: Serialize + ?Sized>(v: &T) -> Result<String> {
    String::from_utf8(to_vec(v)?).map_err(|e| Error(e.to_string()))
}
pub fn to_writer<T: Serialize + ?Sized>(mut out: impl std::io::Write, v: &T) -> Result<()> {
    out.write_all(&to_vec(v)?).map_err(|e| Error(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    #[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
    #[serde(deny_unknown_fields)]
    struct Detail {
        detail: String,
        input: Option<u16>,
    }
    #[test]
    fn no_positional_or_absent_nullable() {
        let d = Detail {
            detail: "any value".into(),
            input: None,
        };
        let raw = to_vec(&d).unwrap();
        assert_eq!(raw, b"!1 (detail 'any value' input ~)");
        assert_eq!(closed::<Detail>(&raw, raw.len()).unwrap(), d);
        assert!(closed::<Detail>(&raw, raw.len() - 1).is_err());
        for v in [
            b"!1 [a ~]".as_slice(),
            b"!1 (detail a)",
            b"!1 (detail a input ~ other 1)",
            b"!1 (detail a input 65536)",
            br"!1 (detail a input 1 '\u{69}nput' ~)",
            br#"{"detail":"a","input":null}"#,
        ] {
            assert!(closed::<Detail>(v, 1024).is_err());
        }
    }
    #[test]
    fn ordinary_attachments_are_never_programs() {
        assert!(from_slice::<Value>(b"!u1\nret 0 0 0\n").is_err());
        for tag in ["um.program/1", "trame.systems/1", "trame.web-app/1"] {
            let v = value!({"format":tag});
            assert!(to_vec(&v).is_err());
            assert!(from_slice::<Value>(format!("!1 (format {tag})").as_bytes()).is_err());
        }
    }
    #[test]
    fn exact_tree_boundaries() {
        let doc = value!([false,true,null,{"a":"00","b":u64::MAX,"x":[0,1]}]);
        let raw = to_vec(&doc).unwrap();
        assert_eq!(raw, b"!1 [- + ~ (a '00' b 18446744073709551615 x [0 1])]");
        assert_eq!(from_slice::<Value>(&raw).unwrap(), doc);
        assert!(from_slice::<Value>(b"!1 18446744073709551616").is_err());
    }
}
