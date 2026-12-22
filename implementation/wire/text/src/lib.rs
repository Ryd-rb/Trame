//! Trame compact transport 1, producer implementation. No format detection
//! fallback. Raw bytes remain the caller's authority for identity.
#![forbid(unsafe_code)]
mod read;
mod write;
pub use read::parse;
pub use trame_data::{Map, Value, value};
pub use write::{encode, to_string, to_vec, to_writer};

use serde::{Serialize, de::DeserializeOwned};
pub const LIMIT: usize = 4 * 1024 * 1024;
pub const DEPTH: usize = 128;
pub const PROGRAM: &str = "um.program/1";
pub const SYSTEMS: &str = "trame.systems/1";
pub const APP: &str = "trame.web-app/1";
pub const UM16: &str = "UM16";
pub const UMS: &str = "UM-S";
pub const WEB: &str = "web-app/1";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub code: &'static str,
    pub detail: String,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}
impl std::error::Error for Error {}
impl From<trame_data::Error> for Error {
    fn from(e: trame_data::Error) -> Self {
        error("transport.type", e.0)
    }
}
pub type Result<T> = std::result::Result<T, Error>;
fn error(code: &'static str, detail: impl Into<String>) -> Error {
    Error {
        code,
        detail: detail.into(),
    }
}
fn bad(detail: impl Into<String>) -> Error {
    error("transport.compact", detail)
}
fn bare(s: &str) -> bool {
    let first = |c: u8| c.is_ascii_alphabetic() || b"_.$/@".contains(&c);
    s.as_bytes().first().is_some_and(|c| first(*c))
        && s.bytes()
            .all(|c| first(c) || c.is_ascii_digit() || b":+-".contains(&c))
}
pub fn to_value<T: Serialize>(v: T) -> Result<Value> {
    Ok(trame_data::to_value(v)?)
}
pub fn from_value<T: DeserializeOwned>(v: Value) -> Result<T> {
    Ok(trame_data::from_value(v)?)
}
pub fn from_slice<T: DeserializeOwned>(b: &[u8]) -> Result<T> {
    from_value(parse(b)?)
}
pub fn from_str<T: DeserializeOwned>(s: &str) -> Result<T> {
    from_slice(s.as_bytes())
}
