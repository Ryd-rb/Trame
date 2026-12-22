use crate::{Fault, Result, io, transform};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use trame_vm::Program;
use trame_wire::compact::{self, LIMIT};

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub base: String,
    pub format: String,
    pub pins: Vec<(usize, String)>,
    pub profile: String,
}

pub fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub fn hex(s: &str) -> Result<Vec<u8>> {
    if s.is_empty()
        || !s.len().is_multiple_of(2)
        || !s
            .bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
    {
        return Err(Fault::bad("hex", "expected complete lowercase bytes"));
    }
    Ok(s.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect())
}
pub fn record<T: serde::de::DeserializeOwned>(data: &[u8]) -> Result<T> {
    if !data.starts_with(b"!1 ") {
        return Err(Fault::bad("header", "expected !1 record"));
    }
    Ok(compact::from_slice(data)?)
}

impl Plan {
    pub fn parse(b: &[u8]) -> Result<Self> {
        let p: Self = record(b)?;
        if p.format != "rivo.m2/1"
            || !matches!(p.profile.as_str(), "rv64i/1" | "x86-64/1" | "aarch64/1")
        {
            return Err(Fault::bad("plan", "format or profile"));
        }
        if p.base.len() != 16 || hex(&p.base)?.len() != 8 {
            return Err(Fault::bad("base", "16 hex digits"));
        }
        p.end(p.alignment())?;
        let mut last = 0;
        for (off, s) in &p.pins {
            let size = hex(s)?.len();
            if *off < last
                || !off.is_multiple_of(p.alignment())
                || !size.is_multiple_of(p.alignment())
            {
                return Err(Fault::bad(
                    "pin.order",
                    format!("overlap, order or alignment at {off}"),
                ));
            }
            last = off
                .checked_add(size)
                .ok_or_else(|| Fault::bad("pin.offset", "overflow"))?;
            p.end(last)?;
        }
        Ok(p)
    }
    pub fn alignment(&self) -> usize {
        if self.profile == "x86-64/1" { 1 } else { 4 }
    }
    pub fn end(&self, len: usize) -> Result<u64> {
        let base =
            u64::from_str_radix(&self.base, 16).map_err(|_| Fault::bad("base", "address"))?;
        if !base.is_multiple_of(self.alignment() as u64) || len > LIMIT {
            return Err(Fault::bad("layout", "alignment or region size"));
        }
        base.checked_add(len as u64)
            .ok_or_else(|| Fault::bad("layout", "address wrap"))
    }
    pub fn allowance(&self) -> &'static str {
        match self.profile.as_str() {
            "rv64i/1" => "out x10-x12 scratch x5-x7 x13-x17 x28-x31",
            "x86-64/1" => "out RAX RDX RCX scratch RDI RSI R8-R11 arithmetic flags",
            _ => "out X0-X2 scratch X3-X15 NZCV",
        }
    }
}

pub const FILES: [&str; 4] = ["source.trame", "source.um16", "post.trame", "plan.trc"];
pub struct Unit {
    pub raw: [Vec<u8>; 4],
    pub plan: Plan,
    pub source: Program,
    pub post: Program,
}
fn read_raw(p: &Path) -> Result<[Vec<u8>; 4]> {
    io::closed(p, &FILES)?;
    let [a, b, c, d] = FILES.map(|name| io::read(p, name));
    Ok([a?, b?, c?, d?])
}
impl Unit {
    pub fn load(p: &Path) -> Result<Self> {
        let raw = read_raw(p)?;
        let plan = Plan::parse(&raw[3])?;
        let source = Program::from_source(&raw[0])?;
        let original = Program::from_image(&raw[1])?;
        if source.instructions() != original.instructions() {
            return Err(Fault::bad("source.image", "source and UM16 differ"));
        }
        let post = Program::from_source(&raw[2])?;
        Ok(Self {
            raw,
            plan,
            source,
            post,
        })
    }
    pub fn write(&self, path: &Path, post: &[u8]) -> Result<()> {
        fs::create_dir(path)?;
        for (i, name) in FILES.iter().enumerate() {
            io::put(path, name, if i == 2 { post } else { &self.raw[i] })?;
        }
        Ok(())
    }
    pub fn unchanged(&self, path: &Path, post: &[u8]) -> Result<()> {
        for (i, buf) in read_raw(path)?.iter().enumerate() {
            if buf.as_slice() != if i == 2 { post } else { &self.raw[i] } {
                return Err(Fault::bad("changed", FILES[i]));
            }
        }
        Ok(())
    }
    pub fn original(&self) -> transform::Code {
        transform::rows(&self.raw[1])
    }
}
