//! Candidate production for the private AArch64 M2 region.
#![forbid(unsafe_code)]
use serde::Serialize;
use std::fmt::Display;
use trame_compact::{self as compact, Value, value};
mod guest;
mod isa;

pub type Result<T> = std::result::Result<T, Failure>;
#[derive(Debug, Serialize)]
pub struct Failure {
    pub code: &'static str,
    pub detail: String,
    pub status: &'static str,
}
fn reject(code: &'static str, detail: impl Display) -> Failure {
    Failure {
        code,
        detail: detail.to_string(),
        status: "reject",
    }
}
fn unresolved(e: impl Display) -> Failure {
    Failure {
        code: "resource",
        detail: e.to_string(),
        status: "unresolved",
    }
}
impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        Self {
            code: "filesystem",
            detail: e.kind().to_string(),
            status: "io",
        }
    }
}
fn ensure(ok: bool, code: &'static str) -> Result<()> {
    if ok { Ok(()) } else { Err(reject(code, code)) }
}

#[test]
fn actual_guest() {
    let out = guest::run("lower", &[18, 0, 0, 0]).unwrap();
    assert_eq!(out.len(), 56);
    let bin = guest::run("assemble", &out).unwrap();
    let a = isa::decode(&bin).unwrap();
    assert_eq!(isa::flow(&a).unwrap(), 127);
    for (b, x) in out.as_chunks::<8>().0.iter().zip(a) {
        assert_eq!(isa::Inst::unpack(b).unwrap(), x);
    }
}

mod files;
mod handoff;
mod replay;
mod select;
use sha2::{Digest, Sha256};
use std::path::Path;
use trame_bootstrap::{Bootstrap, IMAGE_CAPACITY};
pub const PROFILE: &str = "aarch64/1";

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(s, "{b:02x}").unwrap();
    }
    s
}
fn lower_hex(s: &str) -> bool {
    s.bytes()
        .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
}

#[derive(serde::Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Plan {
    base: String,
    format: String,
    pins: Vec<(usize, String)>,
    profile: String,
}
impl Plan {
    fn parse(raw: &[u8]) -> Result<Self> {
        ensure(raw.starts_with(b"!1 "), "plan.header")?;
        let x: Self = compact::from_slice(raw).map_err(|e| {
            if matches!(e.code, "transport.depth" | "transport.size") {
                unresolved(e)
            } else {
                reject("plan.record", e)
            }
        })?;
        ensure(
            x.format == "rivo.m2/1" && x.profile == PROFILE,
            "plan.profile",
        )?;
        ensure(x.base.len() == 16 && lower_hex(&x.base), "base")?;
        ensure(
            u64::from_str_radix(&x.base, 16).unwrap().is_multiple_of(4),
            "base.alignment",
        )?;
        let mut end = 0;
        for (offset, s) in &x.pins {
            ensure(
                *offset >= end
                    && offset.is_multiple_of(4)
                    && *offset < 1296
                    && s.len() / 2 <= 1296 - offset
                    && !s.is_empty()
                    && s.len().is_multiple_of(8)
                    && lower_hex(s),
                "pin.shape",
            )?;
            end = offset + s.len() / 2;
        }
        Ok(x)
    }
    fn check_pins(&self, code: &[u8]) -> Result<()> {
        for (off, s) in &self.pins {
            let got = code
                .get(*off..*off + s.len() / 2)
                .map(hex)
                .unwrap_or_else(|| "outside".into());
            if &got != s {
                return Err(reject("pin", format!("pin {off} expected {s} saw {got}")));
            }
        }
        Ok(())
    }
}
fn translate(compiler: &Bootstrap, src: &[u8]) -> Result<Vec<u8>> {
    let t = compiler
        .interpret(src, IMAGE_CAPACITY)
        .map_err(unresolved)?;
    if t.status != 0 {
        return Err(reject(t.diagnostic(), t.position));
    }
    t.image.ok_or_else(|| unresolved("no image"))
}
fn words(bytes: &[u8]) -> Result<&[[u8; 4]]> {
    // Only Bootstrap output or an exact byte-for-byte match reaches this view.
    ensure(
        (12..=264).contains(&bytes.len())
            && bytes.len().is_multiple_of(4)
            && &bytes[..6] == b"UM16\x01\0"
            && u16::from_le_bytes([bytes[6], bytes[7]]) as usize == (bytes.len() - 8) / 4,
        "um16.frame",
    )?;
    Ok(bytes[8..].as_chunks().0)
}

struct Candidate {
    post_words: Vec<[u8; 4]>,
    code: Vec<u8>,
    target: Vec<u8>,
    map: Vec<u8>,
    summary: Value,
    history: replay::History,
}
fn submit(raw: &[Vec<u8>; 4]) -> Result<Candidate> {
    let [source, image, post, plan_bytes] = raw;
    let plan = Plan::parse(plan_bytes)?;
    let compiler = Bootstrap::installed().map_err(unresolved)?;
    let original = translate(&compiler, source)?;
    ensure(&original == image, "um16.mismatch")?;
    let optimized = translate(&compiler, post)?;
    let post_rows = words(&optimized)?;
    let mut selection = select::emit(post_rows, true)?;
    let code = match select::seal(&plan, &selection) {
        Err(e) if e.code == "pin" && !selection.packed => {
            let other = select::emit(post_rows, false)?;
            let raw =
                select::seal(&plan, &other).map_err(|f| if f.code == "pin" { e } else { f })?;
            selection = other;
            raw
        }
        result => result?,
    };
    let history = replay::screen(
        words(&original)?,
        words(image)?,
        post_rows,
        &selection.resolved,
        &code,
    )?;
    let rows: Vec<_> = selection
        .resolved
        .iter()
        .zip(code.as_chunks::<4>().0.iter())
        .enumerate()
        .map(|(i, (x, b))| (4 * i, x.op.name(), hex(b)))
        .collect();
    let target = compact::encode(&value!({"format":"rivo.target/1","profile":PROFILE,"rows":rows}))
        .map_err(unresolved)?;
    let map=compact::encode(&value!({"format":"rivo.map/1","base":plan.base,"profile":PROFILE,"source":hash(source),"um16":hash(image),"post":hash(post),"plan":hash(plan_bytes),"spans":selection.spans})).map_err(unresolved)?;
    let cells: Vec<_> = (0..16).map(|i| (i, 3 + i / 4, 16 * (i % 4))).collect();
    let allocation = if selection.packed {
        value!({"cells":cells,"temps":[7,8,9]})
    } else {
        value!({"input":"X0","bound":"W3","predicate":"NZCV","returns":["W0","W1","W2"]})
    };
    let eliminated: Vec<_> = (0..post_rows.len())
        .filter(|i| !selection.spans.iter().any(|s| s[0] == *i))
        .collect();
    let summary = value!({
      "format":"rivo.arm.evidence/1","profile":PROFILE,"loader":"identity","entry":plan.base,"length":code.len(),
      "model":"rivo.arm.base/1","manual":"DDI0487-M.c","isaData":"2026-06","errata":"review-partial",
      "code":hash(&code),"target":hash(&target),"map":hash(&map),"guest":hash(guest::GUEST),
      "bootstrap":hash(trame_bootstrap::COMPILER),"scanner":hash(trame_bootstrap::SCANNER),
      "symbolic":selection.symbolic,"fixups":selection.fixups,"eliminated":eliminated,"allocation":allocation,
      "writes":selection.mask,"reports":history.reports,"cuts":history.intervals.len(),"paths":history.paths.len(),
      "exclusions":["circuit","faults"],"cost":"unmeasured","status":"candidate"
    });
    Ok(Candidate {
        post_words: post_rows.to_vec(),
        code,
        target,
        map,
        summary,
        history,
    })
}

/// Rebuild from immutable inputs for either the closed port or its separate
/// evidence export. Bind an export to the candidate by all three hashes.
pub fn produce(input: &Path, output: &Path, evidence: bool) -> Result<()> {
    let raw = files::read(input)?;
    let destination = files::destination(input, output)?;
    let c = submit(&raw)?;
    ensure(files::read(input)? == raw, "input.changed")?;
    files::install(&destination, |dir| {
        if evidence {
            handoff::write(dir, &raw, &c)?;
        } else {
            for (name, data) in [
                ("code.bin", &c.code),
                ("target.trc", &c.target),
                ("map.trc", &c.map),
            ] {
                files::put(dir, name, data)?;
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod checks;
