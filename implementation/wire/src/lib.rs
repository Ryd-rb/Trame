//! Producer-side lexical primitives for chapter 07. They expect whole tokens.
#![forbid(unsafe_code)]

pub use trame_compact as compact;
mod attachments;
mod models;
mod schema;
mod semantics;
mod transport;
pub use attachments::*;
pub use models::*;
pub use semantics::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use trame_compact::Value;
include!(concat!(env!("OUT_DIR"), "/adapters.rs"));

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: String,
    pub detail: String,
    pub path: String,
    pub input: Option<u16>,
}
impl Diagnostic {
    pub fn new(
        code: impl Into<String>,
        path: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            path: path.into(),
            detail: detail.into(),
            input: None,
        }
    }
}
impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {}: {}", self.code, self.path, self.detail)
    }
}
impl std::error::Error for Diagnostic {}

pub fn valid_id(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 96
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-".contains(c))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Objective,
    Contract,
    Program,
    Review,
    Request,
    Verdict,
}
impl Kind {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Objective => "um.objective/1",
            Self::Contract => "um.contract/1",
            Self::Program => "um.program/1",
            Self::Review => "um.review/1",
            Self::Request => "um.request/1",
            Self::Verdict => "um.verdict/1",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    Objective(Objective),
    Contract(Contract),
    Program(Program),
    Review(Review),
    Request(Request),
    Verdict(Verdict),
}
/// A checked record with the exact transport bytes, including whitespace and escapes.
#[derive(Clone, Debug)]
pub struct ParsedRecord {
    raw: Arc<[u8]>,
    value: Value,
    record: Record,
}
impl ParsedRecord {
    pub fn raw_bytes(&self) -> &[u8] {
        &self.raw
    }
    pub fn value(&self) -> &Value {
        &self.value
    }
    pub fn record(&self) -> &Record {
        &self.record
    }
    pub fn artifact(&self, name: &str) -> Result<Artifact, Diagnostic> {
        Artifact::from_bytes(name, &self.raw)
    }
}

pub fn parse_record(kind: Kind, bytes: &[u8]) -> Result<ParsedRecord, Diagnostic> {
    if kind == Kind::Objective && bytes.len() > 1024 * 1024 {
        return Err(Diagnostic::new(
            "transport.size",
            "",
            "objective exceeds 1 MiB",
        ));
    }
    let value = transport::read(bytes)?;
    if value["format"].as_str() != Some(kind.tag()) {
        return Err(Diagnostic::new(
            "record.tag",
            "/format",
            format!("expected {}", kind.tag()),
        ));
    }
    let record = match kind {
        Kind::Objective => {
            validate_objective(&value)?;
            let o: Objective = convert(&value)?;
            o.validate()?;
            Record::Objective(o)
        }
        Kind::Contract => {
            validate_contract(&value)?;
            let c: Contract = convert(&value)?;
            c.validate()?;
            Record::Contract(c)
        }
        Kind::Program => {
            validate_program(&value)?;
            let p: Program = convert(&value)?;
            p.validate()?;
            Record::Program(p)
        }
        Kind::Review => {
            validate_review(&value)?;
            let r: Review = convert(&value)?;
            r.validate()?;
            Record::Review(r)
        }
        Kind::Request => {
            validate_request(&value)?;
            let r: Request = convert(&value)?;
            r.validate()?;
            Record::Request(r)
        }
        Kind::Verdict => {
            validate_verdict(&value)?;
            let v: Verdict = convert(&value)?;
            v.validate()?;
            Record::Verdict(v)
        }
    };
    Ok(ParsedRecord {
        raw: bytes.into(),
        value,
        record,
    })
}
fn convert<T: serde::de::DeserializeOwned>(v: &Value) -> Result<T, Diagnostic> {
    trame_compact::from_value(v.clone())
        .map_err(|e| Diagnostic::new("record.adapter", "", e.to_string()))
}

/// Strict compact attachment, with the same lexical, depth and size constraints.
pub fn parse_attachment(bytes: &[u8]) -> Result<Value, Diagnostic> {
    transport::read(bytes)
}

#[derive(Debug, PartialEq, Eq)]
pub enum IntegerError {
    Syntax,
    OutOfRange,
}

/// Parse an unquoted JSON number token without rounding or implicit wrapping.
pub fn unsigned(token: &[u8], upper: u64) -> Result<u64, IntegerError> {
    if token.is_empty()
        || (token[0] == b'0' && token.len() != 1)
        || !token.iter().all(u8::is_ascii_digit)
    {
        return Err(IntegerError::Syntax);
    }
    token.iter().try_fold(0u64, |v, &digit| {
        v.checked_mul(10)
            .and_then(|n| n.checked_add(u64::from(digit - b'0')))
            .filter(|&n| n <= upper)
            .ok_or(IntegerError::OutOfRange)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_boundaries() {
        assert_eq!(unsigned(b"0", 0), Ok(0));
        assert_eq!(unsigned(b"65535", 65535), Ok(65535));
        assert_eq!(unsigned(b"65536", 65535), Err(IntegerError::OutOfRange));
        assert_eq!(unsigned(b"16", 15), Err(IntegerError::OutOfRange));
    }

    #[test]
    fn integer_overflow_cannot_turn_into_a_valid_number() {
        assert_eq!(unsigned(b"18446744073709551615", u64::MAX), Ok(u64::MAX));
        assert_eq!(
            unsigned(b"18446744073709551616", u64::MAX),
            Err(IntegerError::OutOfRange)
        );
    }

    #[test]
    fn reject_other_spellings() {
        for s in ["", "01", " 1", "1 ", "1.0", "1e2", "+2", "-0", "0x0"] {
            assert_eq!(unsigned(s.as_bytes(), u64::MAX), Err(IntegerError::Syntax));
        }
    }
}
