//! Register-only M2 translation checks. No executable mapping or producer dependency.
#![deny(unsafe_code)]
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use trame_checker_core as core16;
use trame_checker_data as wire;
pub use trame_refinement::{Artifact, Closure, hash, selection::check_bundle};
mod decode;
mod engine;
pub mod formal;
mod port;
mod replay;
pub use decode::{Arg, Cond, Instruction, Kind, Op, Profile, disassemble};
pub use port::{check, check_bytes, check_evidence};
pub use replay::{Claims, Cut, Edge, Path, Report, Stage};

pub type Result<T> = std::result::Result<T, Issue>;
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Issue {
    pub code: &'static str,
    pub detail: String,
    pub status: &'static str,
}
impl Issue {
    pub fn reject(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
            status: "reject",
        }
    }
    fn pending(detail: impl Into<String>) -> Self {
        Self {
            code: "unsupported",
            status: "unresolved",
            detail: detail.into(),
        }
    }
    fn at(mut self, pc: usize) -> Self {
        self.detail = format!("pc {pc} {}", self.detail);
        self
    }
    pub fn exit(&self) -> u8 {
        match self.status {
            "ok" => 0,
            "reject" => 4,
            "unresolved" => 5,
            _ => 6,
        }
    }
}
impl From<std::io::Error> for Issue {
    fn from(e: std::io::Error) -> Self {
        Self {
            code: "filesystem",
            detail: e.to_string(),
            status: "io",
        }
    }
}
impl From<core16::Diagnostic> for Issue {
    fn from(e: core16::Diagnostic) -> Self {
        if e.status == core16::Status::Unresolved {
            Self::pending(e.to_string())
        } else {
            Self::reject(e.code, e.to_string())
        }
    }
}
fn need(ok: bool, code: &'static str, detail: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Issue::reject(code, detail))
    }
}
const LIMIT: usize = 4 * 1024 * 1024;
fn parse<T: serde::de::DeserializeOwned + Serialize>(raw: &[u8]) -> Result<T> {
    Ok(wire::closed(raw, LIMIT)?)
}
fn hex(s: &str) -> Result<Vec<u8>> {
    need(
        !s.is_empty()
            && s.len().is_multiple_of(2)
            && s.bytes()
                .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f')),
        "hex",
        "expected nonempty lowercase hexadecimal bytes",
    )?;
    Ok((0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect())
}
fn address(s: &str) -> Result<u64> {
    need(s.len() == 16, "base", "expected 16 lowercase hex digits")?;
    hex(s)?;
    Ok(u64::from_str_radix(s, 16).unwrap())
}
pub fn image(raw: &[u8]) -> Result<Vec<u8>> {
    let p = core16::parse_program(raw)?;
    let mut out = b"UM16\x01\0".to_vec();
    out.extend_from_slice(&(p.instructions().len() as u16).to_le_bytes());
    for i in p.instructions() {
        out.extend_from_slice(&i.fields())
    }
    Ok(out)
}
pub(crate) struct Subject<'a> {
    portable: [&'a [u8]; 3], // original text, independently supplied image, post text
    profile: Profile,
    base: u64,
    code: &'a [u8],
    target: Vec<Instruction>,
    pins: Vec<(usize, Vec<u8>)>,
    max_ticks: u8,
    bindings: BTreeMap<String, Artifact>,
}
