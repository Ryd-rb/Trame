//! Candidate producer for the private M2 integer convention. No execution rights.
#![forbid(unsafe_code)]
mod decode;
mod files;
mod fuse;
mod guest;
mod isa;
mod leaf;
mod replay;
pub use files::{emit, write_evidence};
use isa::{Inst, Layout, Stream};
pub use isa::{branch, encode_rr};
use replay::{Row, Runs};
use sha2::{Digest, Sha256};
use std::fmt::Write;
use trame_bootstrap::{Bootstrap, IMAGE_CAPACITY};
use trame_compact::{self as compact, Value, value};

const PROFILE: &str = "x86-64/1";
#[derive(Debug)]
pub struct Error {
    pub status: &'static str,
    pub code: &'static str,
    pub detail: String,
}
impl Error {
    fn new(status: &'static str, code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            status,
            code,
            detail: detail.into(),
        }
    }
    fn reject(code: &'static str, detail: impl Into<String>) -> Self {
        Self::new("reject", code, detail)
    }
    fn unsupported(detail: impl Into<String>) -> Self {
        Self::new("unresolved", "resource", detail)
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::new("io", "io", e.to_string())
    }
}
type Result<T> = std::result::Result<T, Error>;
pub(crate) fn hex(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2);
    for v in b {
        write!(s, "{v:02x}").unwrap()
    }
    s
}
fn digest(b: &[u8]) -> String {
    hex(&Sha256::digest(b))
}
fn lower(s: &str) -> bool {
    s.bytes()
        .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
}
fn record(v: Value) -> Result<Vec<u8>> {
    compact::encode(&v).map_err(|e| Error::unsupported(e.to_string()))
}

pub struct Inputs<'a> {
    pub source: &'a [u8],
    pub um16: &'a [u8],
    pub post: &'a [u8],
    pub plan: &'a [u8],
}
pub struct Plan {
    original: Vec<Row>,
    post: Vec<Row>,
    pins: Vec<(usize, String)>,
    base: u64,
    bindings: Value,
}
fn rows(boot: &Bootstrap, data: &[u8], exact: Option<&[u8]>) -> Result<Vec<Row>> {
    let t = boot
        .interpret(data, IMAGE_CAPACITY)
        .map_err(|e| Error::unsupported(e.0))?;
    if t.status != 0 {
        return Err(Error::reject(
            t.diagnostic(),
            format!("position {}", t.position),
        ));
    }
    let bytes = t
        .image
        .ok_or_else(|| Error::unsupported("no translation"))?;
    if exact.is_some_and(|b| b != bytes) {
        return Err(Error::reject("source.um16", "image differs"));
    }
    if bytes.len() < 12
        || bytes[..6] != *b"UM16\x01\0"
        || bytes[7] != 0
        || bytes.len() != 8 + 4 * bytes[6] as usize
    {
        return Err(Error::unsupported("bootstrap shape"));
    }
    Ok(bytes[8..].as_chunks::<4>().0.to_vec())
}
pub fn plan(u: Inputs<'_>) -> Result<Plan> {
    if [u.source, u.um16, u.post, u.plan]
        .iter()
        .any(|b| b.len() > compact::LIMIT)
    {
        return Err(Error::unsupported("4 MiB limit"));
    }
    let bad = || {
        Error::reject(
            "plan",
            "expected rivo.m2/1 x86-64/1 and ordered whole-instruction pins",
        )
    };
    if !u.plan.starts_with(b"!1 ") {
        return Err(bad());
    }
    let v = compact::parse(u.plan).map_err(|e| {
        if matches!(e.code, "transport.depth" | "transport.size") {
            Error::unsupported(e.to_string())
        } else {
            Error::reject("plan", e.to_string())
        }
    })?;
    if v.as_object().is_none_or(|m| m.len() != 4)
        || v["format"] != "rivo.m2/1"
        || v["profile"] != PROFILE
    {
        return Err(bad());
    }
    let s = v["base"]
        .as_str()
        .filter(|s| s.len() == 16 && lower(s))
        .ok_or_else(bad)?;
    let base = u64::from_str_radix(s, 16).map_err(|_| bad())?;
    let mut pins = vec![];
    let mut end = 0;
    for pin in v["pins"].as_array().ok_or_else(bad)? {
        let [off, data] = pin.as_array().ok_or_else(bad)?.as_slice() else {
            return Err(bad());
        };
        let off = off
            .as_u64()
            .filter(|&n| n <= i32::MAX as u64)
            .ok_or_else(bad)? as usize;
        let data = data
            .as_str()
            .filter(|s| !s.is_empty() && s.len().is_multiple_of(2) && lower(s))
            .ok_or_else(bad)?;
        if off < end {
            return Err(bad());
        }
        end = off + data.len() / 2;
        pins.push((off, data.to_string()));
    }
    let bindings = value!({"format":"rivo.map/1","profile":PROFILE,"base":s,"plan":digest(u.plan),
        "source":digest(u.source),"um16":digest(u.um16),"post":digest(u.post)});
    let boot = Bootstrap::installed().map_err(|e| Error::unsupported(e.0))?;
    let original = rows(&boot, u.source, Some(u.um16))?;
    let post = rows(&boot, u.post, None)?;
    Ok(Plan {
        original,
        post,
        pins,
        base,
        bindings,
    })
}

#[derive(Clone, Copy)]
pub enum Selection {
    Auto,
    Packed,
    ReverseCopy,
}
pub struct Selected {
    plan: Plan,
    stream: Stream,
    packed: bool,
}
pub struct Sealed {
    selected: Selected,
    layout: Layout,
}
pub struct Submission {
    code: Vec<u8>,
    target: Vec<u8>,
    map: Vec<u8>,
    seal: Sealed,
    runs: Runs,
    clobbers: Vec<u8>,
}
impl Plan {
    pub fn select(self, mode: Selection) -> Result<Selected> {
        let fused = match mode {
            Selection::Auto => fuse::guard(&self.post, false).or_else(|| {
                if self.pins.is_empty() {
                    leaf::select(&self.post)
                } else {
                    None
                }
            }),
            Selection::Packed => None,
            Selection::ReverseCopy => {
                Some(fuse::guard(&self.post, true).ok_or_else(|| Error::unsupported("no guard"))?)
            }
        };
        let packed = fused.is_none();
        let stream = match fused {
            Some(s) => s,
            None => isa::select(&self.post).map_err(Error::unsupported)?,
        };
        Ok(Selected {
            plan: self,
            stream,
            packed,
        })
    }
}
fn check_pins(l: &Layout, pins: &[(usize, String)]) -> Result<()> {
    for (off, s) in pins {
        let end = off + s.len() / 2;
        if l.offsets.binary_search(off).is_err() || l.offsets.binary_search(&end).is_err() {
            return Err(Error::reject("pin.boundary", format!("pin {off}")));
        }
        let got = hex(&l.bytes[*off..end]);
        if got != *s {
            return Err(Error::reject(
                "pin",
                format!("pin {off} expected {s} got {got}"),
            ));
        }
    }
    Ok(())
}
impl Selected {
    pub fn seal(self) -> Result<Sealed> {
        let layout = isa::seal(&self.stream.ops).map_err(Error::unsupported)?;
        let base = self.plan.base;
        let end = base
            .checked_add(layout.bytes.len() as u64)
            .ok_or_else(|| Error::reject("address", "exclusive end wraps"))?;
        if base < 0xffff_8000_0000_0000 && end >= 0x8000_0000_0000 {
            return Err(Error::unsupported("outside canonical 48-bit model"));
        }
        check_pins(&layout, &self.plan.pins)?;
        Ok(Sealed {
            selected: self,
            layout,
        })
    }
}
impl Sealed {
    pub fn submit(self) -> Result<Submission> {
        let Selected { plan, stream, .. } = &self.selected;
        let loaded = decode::decode(&self.layout).map_err(|e| Error::reject("decode", e))?;
        let clobbers = decode::check(&loaded).map_err(|e| Error::reject("state", e))?;
        if loaded != stream.ops {
            return Err(Error::reject("correspondence", "typed operands differ"));
        }
        let runs = replay::compare(&plan.original, &plan.post, &stream.ops, &loaded)
            .map_err(|e| Error::reject("replay", e))?;
        let mut target = vec![];
        let mut spans: Vec<[usize; 3]> = vec![];
        for (i, pair) in self.layout.offsets.windows(2).enumerate() {
            let (lo, hi) = (pair[0], pair[1]);
            target.push(value!([
                lo,
                stream.ops[i].name(),
                hex(&self.layout.bytes[lo..hi])
            ]));
            let pc = stream.owners[i] as usize;
            if let Some(last) = spans.last_mut()
                && last[0] == pc
            {
                last[2] = hi
            } else {
                spans.push([pc, lo, hi])
            }
        }
        let mut map = plan.bindings.clone();
        map["spans"] = value!(spans);
        let target = record(value!({"format":"rivo.target/1","profile":PROFILE,"rows":target}))?;
        Ok(Submission {
            code: self.layout.bytes.clone(),
            target,
            map: record(map)?,
            seal: self,
            runs,
            clobbers: clobbers.into_iter().collect(),
        })
    }
}
impl Submission {
    pub fn code(&self) -> &[u8] {
        &self.code
    }
    pub fn target(&self) -> &[u8] {
        &self.target
    }
    pub fn map(&self) -> &[u8] {
        &self.map
    }
    /// Validate one private cut against the already replayed submission.
    pub fn check_cut(&self, i: usize, bytes: &[u8]) -> Result<()> {
        let expected =
            compact::parse(&self.cut(i)?).map_err(|e| Error::unsupported(e.to_string()))?;
        if !bytes.starts_with(b"!1 ") {
            return Err(Error::reject("cut", "header"));
        }
        let proposed = compact::parse(bytes).map_err(|e| Error::reject("cut", e.to_string()))?;
        let lo = self.runs.cuts[i].lo;
        if proposed["ticks"] != expected["ticks"] {
            return Err(Error::reject("cut", format!("ticks {lo}")));
        }
        if proposed != expected {
            return Err(Error::reject("cut", format!("path {lo}")));
        }
        Ok(())
    }
    pub fn cut_count(&self) -> usize {
        self.runs.cuts.len()
    }
    pub fn cut(&self, i: usize) -> Result<Vec<u8>> {
        let cut = self
            .runs
            .cuts
            .get(i)
            .ok_or_else(|| Error::reject("cut", "index"))?;
        let p = &self.seal.selected.plan;
        let ops = &self.seal.selected.stream.ops;
        let k = cut.lo;
        let src = replay::history(&p.original, k);
        let post = replay::history(&p.post, k);
        let target = replay::steps(ops, None, k).map_err(Error::unsupported)?;
        let binary =
            replay::steps(ops, Some(&self.seal.layout.offsets), k).map_err(Error::unsupported)?;
        record(
            value!({"format":"rivo.x64.cut/1","lo":k,"hi":cut.hi,"ticks":cut.ticks,
            "physicalSteps":cut.steps,"outputs":["rax","rdx","rcx"],"source":src,"preopt":src,
            "postopt":post,"target":target,"binary":binary,"events":[]}),
        )
    }
    pub fn evidence(&self) -> Result<Vec<u8>> {
        let sel = &self.seal.selected;
        let s = &sel.stream;
        let o = &self.seal.layout.offsets;
        let typed = s.ops.iter().map(|op| op.record()).collect::<Vec<_>>();
        let mut fixups = vec![];
        for (i, op) in s.ops.iter().enumerate() {
            if let Inst::Jump(_, to, short) = *op {
                fixups.push(value!([
                    i,
                    to,
                    o[i + 1],
                    o[to],
                    if short { 8 } else { 32 },
                    o[to] - o[i + 1]
                ]))
            }
        }
        let eliminated = (0..sel.plan.post.len())
            .filter(|i| !s.owners.contains(&(*i as u8)))
            .collect::<Vec<_>>();
        let labels = s
            .labels
            .iter()
            .map(|(&l, &i)| [l, i, o[i]])
            .collect::<Vec<_>>();
        let lanes = if sel.packed {
            (0..16)
                .map(|i| [i, 8 + i / 4, 16 * (i % 4)])
                .collect::<Vec<_>>()
        } else {
            vec![]
        };
        let flags = s.ops.iter().any(|op| match op {
            Inst::Rr("mov", ..) => false,
            Inst::Rr(..) | Inst::Imm(..) => true,
            Inst::Shift(_, _, _, n) => *n != 0,
            _ => false,
        });
        record(
            value!({"format":"rivo.x64.evidence/1","profile":PROFILE,"model":"x64.integer/1",
            "abi":["rdi","rax","rdx","rcx"],"loader":"identity","entry":0,"end":self.code.len(),
            "hashes":[digest(&self.code),digest(&self.target),digest(&self.map)],"bindings":sel.plan.bindings,
            "typed":typed,"owners":s.owners,"offsets":o,"labels":labels,"fixups":fixups,
            "clobbers":self.clobbers,"arithmeticFlags":flags,"lanes":lanes,"eliminatedPost":eliminated,
            "stages":["source","preopt","postopt","target","binary"],"first":self.runs.first,
            "excluded":["circuit","faults"],"inputs":65536,"cutCount":self.cut_count(),
            "physicalMeasurements":null,"released":null}),
        )
    }
}
#[cfg(test)]
mod tests;
