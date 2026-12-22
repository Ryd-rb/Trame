//! RIVO-02. Pure RV64I regions only. Nothing here authorizes execution or release.
#![forbid(unsafe_code)]
mod audit;
mod guest;
mod isa;
mod port;
mod storage;
pub use audit::{Cut, Evidence, check_paths, replay};
pub use isa::{Inst, decode};
pub use port::{Plan, run};
use serde::Serialize;
use sha2::{Digest, Sha256};
use trame_vm::Program;

pub const PROFILE: &str = "rv64i/1";
pub const CLOBBERS: [u8; 15] = [5, 6, 7, 10, 11, 12, 13, 14, 15, 16, 17, 28, 29, 30, 31];
const MAX: usize = 16_384;
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone)]
pub struct Error {
    pub code: &'static str,
    pub detail: String,
    pub status: &'static str,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.code, self.detail)
    }
}
impl std::error::Error for Error {}
fn bad(code: &'static str, detail: impl ToString) -> Error {
    Error {
        code,
        detail: detail.to_string(),
        status: "reject",
    }
}
fn limit(detail: impl ToString) -> Error {
    Error {
        status: "unresolved",
        ..bad("resource", detail)
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self {
            status: "io",
            ..bad("filesystem", e)
        }
    }
}
impl From<trame_wire::compact::Error> for Error {
    fn from(e: trame_wire::compact::Error) -> Self {
        if matches!(e.code, "transport.depth" | "transport.size")
            || e.code.contains("limit")
            || e.code.contains("resource")
        {
            limit(e)
        } else {
            bad("compact", e)
        }
    }
}
impl From<trame_systems_ir_provisional::Error> for Error {
    fn from(e: trame_systems_ir_provisional::Error) -> Self {
        Error {
            status: "unresolved",
            ..bad("machine", e)
        }
    }
}
fn digest(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(b.len() * 2);
    for x in b {
        write!(&mut s, "{x:02x}").expect("String");
    }
    s
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Pin {
    pub offset: usize,
    pub bytes: Vec<u8>,
}
pub fn check_pins(image: &[u8], pins: &[Pin]) -> Result<()> {
    let mut prev = 0;
    for p in pins {
        let end = p
            .offset
            .checked_add(p.bytes.len())
            .ok_or_else(|| bad("pin.range", "overflow"))?;
        if p.offset < prev
            || !p.offset.is_multiple_of(4)
            || !end.is_multiple_of(4)
            || end > image.len()
            || end == p.offset
        {
            return Err(bad(
                "pin.range",
                format!("invalid final range {}..{end}", p.offset),
            ));
        }
        let actual = &image[p.offset..end];
        if let Some(i) = actual.iter().zip(&p.bytes).position(|(a, b)| a != b) {
            let word = i / 4 * 4;
            return Err(bad(
                "pin.mismatch",
                format!(
                    "byte {} in pin {} expected {} actual {}",
                    p.offset + i,
                    p.offset,
                    hex(&p.bytes[word..word + 4]),
                    hex(&actual[word..word + 4])
                ),
            ));
        }
        prev = end;
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Fixup {
    pub at: usize,
    pub target: usize,
    pub label: Option<usize>,
    pub displacement: u32,
}
#[derive(Debug)]
pub struct Sealed {
    image: Vec<u8>,
    pub(crate) code: Vec<Inst>,
    base: u64,
    pins: Vec<Pin>,
    // Labels include the exclusive-end sentinel. Explicit assembly has no UM16 map.
    labels: Vec<usize>,
    fixups: Vec<Fixup>,
    source: Option<Program>,
    ticks: u64,
}
impl Sealed {
    pub fn image(&self) -> &[u8] {
        &self.image
    }
    pub fn instructions(&self) -> &[Inst] {
        &self.code
    }
    pub fn labels(&self) -> &[usize] {
        &self.labels
    }
    pub fn fixups(&self) -> &[Fixup] {
        &self.fixups
    }
    pub fn guest_ticks(&self) -> u64 {
        self.ticks
    }
    pub fn check(&self, source: &Program) -> Result<Evidence> {
        audit::check(self, source)
    }
    pub fn spans(&self) -> Vec<(usize, usize, usize)> {
        let mut result = Vec::new();
        if let Some(&entry) = self.labels.first() {
            result.push((64, 0, entry));
        }
        for (pc, pair) in self.labels.windows(2).enumerate() {
            result.push((pc, pair[0], pair[1]));
        }
        result
    }
}
/// Translate a validated program. The guest consumes post-optimization UM16 words.
pub fn emit(program: &Program, base: u64, pins: &[Pin]) -> Result<Sealed> {
    let wire = trame_wire::Program {
        format: "um.program/1".into(),
        profile: "UM16".into(),
        code: program.instructions().to_vec(),
    };
    let bytes = trame_encode::emit(&wire).map_err(|e| bad("um16", e))?;
    guest::build(&bytes[8..], Some(program), &[], base, pins)
}
/// Explicit assembly uses the same guest encoder, without a source map.
pub fn seal(code: &[Inst], base: u64, pins: &[Pin]) -> Result<Sealed> {
    guest::build(&[], None, code, base, pins)
}
/// Check opcode fields before invoking the typed encoding entry point.
/// A raw encoding may point backwards. Sealing additionally requires forward flow.
pub fn encode(code: &[Inst]) -> Result<Vec<u8>> {
    Ok(guest::run(&[], code)?.image)
}
