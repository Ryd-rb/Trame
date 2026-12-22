//! Private W1 producer. This library supplies no independent checking or release authority.
#![forbid(unsafe_code)]

mod plan;
#[path = "../../../module-02/work/src/request.rs"]
pub mod request;
use serde::{Deserialize, Serialize};
use trame_wire::compact;
use trame_wire::{Artifact, Diagnostic, Instruction, Kind, Program, Record, parse_record};

fn error(detail: impl Into<String>) -> Diagnostic {
    Diagnostic::new("wasm.binding", "", detail)
}
fn compact_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, Diagnostic> {
    compact::to_vec(value).map_err(|e| error(e.to_string()))
}

/// Closed symbolic target, including administrative block and local operations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Op {
    Block,
    End,
    Const(u32),
    Get(u8),
    Set(u8),
    Add,
    Sub,
    Mul,
    Eq,
    Eqz,
    LtU,
    LeU,
    And,
    Or,
    Xor,
    Shl,
    ShrU,
    Br(u8),
    BrIf(u8),
    Return,
}
impl Op {
    fn encode(&self, out: &mut Vec<u8>) {
        use Op::*;
        match *self {
            Block => out.extend([0x02, 0x40]),
            End => out.push(0x0b),
            Const(v) => {
                out.push(0x41);
                signed(v as i32, out);
            }
            Get(v) | Set(v) | Br(v) | BrIf(v) => {
                out.push(match self {
                    Get(_) => 0x20,
                    Set(_) => 0x21,
                    Br(_) => 0x0c,
                    _ => 0x0d,
                });
                unsigned(u32::from(v), out);
            }
            _ => out.push(match self {
                Add => 0x6a,
                Sub => 0x6b,
                Mul => 0x6c,
                Eq => 0x46,
                Eqz => 0x45,
                LtU => 0x49,
                LeU => 0x4d,
                And => 0x71,
                Or => 0x72,
                Xor => 0x73,
                Shl => 0x74,
                ShrU => 0x76,
                Return => 0x0f,
                _ => unreachable!(),
            }),
        }
    }
}
fn unsigned(mut v: u32, out: &mut Vec<u8>) {
    loop {
        let b = (v & 127) as u8;
        v >>= 7;
        out.push(b | if v == 0 { 0 } else { 128 });
        if v == 0 {
            break;
        }
    }
}
fn signed(mut v: i32, out: &mut Vec<u8>) {
    loop {
        let b = (v & 127) as u8;
        v >>= 7;
        let done = (v == 0 && b & 64 == 0) || (v == -1 && b & 64 != 0);
        out.push(b | if done { 0 } else { 128 });
        if done {
            break;
        }
    }
}
fn section(id: u8, data: &[u8], out: &mut Vec<u8>) {
    out.push(id);
    unsigned(data.len() as u32, out);
    out.extend(data);
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    pub pc: u8,
    /// Half-open indices into target operations, excluding preceding block close.
    pub target_start: usize,
    pub target_end: usize,
    /// Half-open absolute byte offsets in the final module.
    pub binary_start: usize,
    pub binary_end: usize,
    pub tick_delta: u8,
    pub successors: Vec<(String, Option<u8>)>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub format: String,
    pub profile: String,
    pub parameter: String,
    pub locals: u8,
    pub results: u8,
    pub ops: Vec<Op>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Map {
    pub format: String,
    pub profile: String,
    pub source: Artifact,
    pub preopt: Artifact,
    pub postopt: Artifact,
    pub target: Artifact,
    pub binary: Artifact,
    pub cuts: Vec<Cut>,
    pub register_locals: [u8; 16],
    pub tick_local: u8,
    pub administrative_ops: Vec<usize>,
}

/// Sealed by construction: only shared byte slices and references leave this value.
pub struct Candidate {
    source: Vec<u8>,
    target: Vec<u8>,
    binary: Vec<u8>,
    map: Vec<u8>,
}
impl Candidate {
    pub fn source(&self) -> &[u8] {
        &self.source
    }
    pub fn target(&self) -> &[u8] {
        &self.target
    }
    pub fn binary(&self) -> &[u8] {
        &self.binary
    }
    pub fn map(&self) -> &[u8] {
        &self.map
    }
    pub fn references(&self) -> Result<[Artifact; 5], Diagnostic> {
        Ok([
            Artifact::from_bytes("source", &self.source)?,
            Artifact::from_bytes("preopt", &self.source)?,
            Artifact::from_bytes("postopt", &self.source)?,
            Artifact::from_bytes("target", &self.target)?,
            Artifact::from_bytes("binary", &self.binary)?,
        ])
    }
    /// Producer consistency only. An independent checker must decode every submitted byte.
    pub fn verify(&self) -> Result<(), Diagnostic> {
        let fresh = lower(&self.source)?;
        if self.target != fresh.target || self.binary != fresh.binary || self.map != fresh.map {
            return Err(error(
                "sealed stage or map differs from deterministic lowering",
            ));
        }
        Ok(())
    }
}

pub fn lower(source: &[u8]) -> Result<Candidate, Diagnostic> {
    let parsed = parse_record(Kind::Program, source)?;
    let Record::Program(program) = parsed.record() else {
        unreachable!()
    };
    lower_program(source, program)
}

/// A producer's canonical seam check; deliberately not an independent decoder or proof.
pub fn verify_parts(
    source: &[u8],
    target: &[u8],
    binary: &[u8],
    map: &[u8],
) -> Result<(), Diagnostic> {
    let expected = lower(source)?;
    if expected.target() != target || expected.binary() != binary || expected.map() != map {
        return Err(error("stage bytes or sealed map changed"));
    }
    Ok(())
}
fn lower_program(source: &[u8], program: &Program) -> Result<Candidate, Diagnostic> {
    use Op::*;
    let plan = plan::Plan::new(program);
    let mut ops = vec![Block; plan.blocks()];
    let mut administrative_ops: Vec<usize> = (0..ops.len()).collect();
    let mut cuts = Vec::new();
    for (pc, instruction) in program.code.iter().enumerate() {
        if plan.closes(pc) {
            administrative_ops.push(ops.len());
            ops.push(End);
        }
        let start = ops.len();
        match plan.after(pc) {
            Some(known) => ops.extend([Const(known), Set(16)]),
            None => ops.extend([Get(16), Const(1), Add, Set(16)]),
        }
        let mut successors = vec![("next".into(), Some((pc + 1) as u8))];
        use Instruction as I;
        match *instruction {
            I::Const(a, w) => ops.extend([Const(u32::from(w)), Set(a)]),
            I::Mov(a, b) => ops.extend([Get(b), Set(a)]),
            I::Br0(a, q) => {
                ops.extend([Get(a), Eqz, BrIf(plan.depth(pc, q))]);
                successors = vec![
                    ("zero".into(), Some(q as u8)),
                    ("nonzero".into(), Some((pc + 1) as u8)),
                ];
            }
            I::Jmp(q) => {
                ops.push(Br(plan.depth(pc, q)));
                successors = vec![("jump".into(), Some(q as u8))];
            }
            I::Ret(a, b, c) => {
                ops.extend([Get(a), Get(b), Get(c), Get(16), Return]);
                successors = vec![("return".into(), None)];
            }
            _ => {
                let (a, b, c, op, shift, mask) = match *instruction {
                    I::Addw(a, b, c) => (a, b, c, Add, false, true),
                    I::Subw(a, b, c) => (a, b, c, Sub, false, true),
                    I::Mulw(a, b, c) => (a, b, c, Mul, false, true),
                    I::Ule(a, b, c) => (a, b, c, LeU, false, false),
                    I::Ult(a, b, c) => (a, b, c, LtU, false, false),
                    I::Eq(a, b, c) => (a, b, c, Eq, false, false),
                    I::And(a, b, c) => (a, b, c, And, false, false),
                    I::Or(a, b, c) => (a, b, c, Or, false, false),
                    I::Xor(a, b, c) => (a, b, c, Xor, false, false),
                    I::Shl(a, b, c) => (a, b, c, Shl, true, true),
                    I::Shr(a, b, c) => (a, b, c, ShrU, true, false),
                    _ => unreachable!(),
                };
                ops.push(Get(b));
                ops.push(if shift { Const(u32::from(c)) } else { Get(c) });
                ops.push(op);
                if mask {
                    ops.extend([Const(65535), And]);
                }
                ops.push(Set(a));
            }
        }
        cuts.push(Cut {
            pc: pc as u8,
            target_start: start,
            target_end: ops.len(),
            binary_start: 0,
            binary_end: 0,
            tick_delta: 1,
            successors,
        });
    }
    administrative_ops.push(ops.len());
    ops.push(End);
    let target = compact_bytes(&Target {
        format: "trame.w1-target/1".into(),
        profile: "web-um16/1".into(),
        parameter: "i32-u16".into(),
        locals: 16,
        results: 4,
        ops: ops.clone(),
    })?;
    let mut binary = b"\0asm\x01\0\0\0".to_vec();
    section(
        1,
        &[1, 0x60, 1, 0x7f, 4, 0x7f, 0x7f, 0x7f, 0x7f],
        &mut binary,
    );
    section(3, &[1, 0], &mut binary);
    section(7, &[1, 3, b'r', b'u', b'n', 0, 0], &mut binary);
    let mut body = vec![1, 16, 0x7f];
    let mut offsets = Vec::new();
    for op in &ops {
        offsets.push(body.len());
        op.encode(&mut body);
    }
    offsets.push(body.len());
    let mut code = vec![1];
    unsigned(body.len() as u32, &mut code);
    let body_prefix = code.len();
    code.extend(&body);
    let mut header = vec![10];
    unsigned(code.len() as u32, &mut header);
    let base = binary.len() + header.len() + body_prefix;
    binary.extend(header);
    binary.extend(code);
    for cut in &mut cuts {
        cut.binary_start = base + offsets[cut.target_start];
        cut.binary_end = base + offsets[cut.target_end];
    }
    let map = compact_bytes(&Map {
        format: "trame.w1-map/1".into(),
        profile: "web-um16/1".into(),
        source: Artifact::from_bytes("source", source)?,
        preopt: Artifact::from_bytes("preopt", source)?,
        postopt: Artifact::from_bytes("postopt", source)?,
        target: Artifact::from_bytes("target", &target)?,
        binary: Artifact::from_bytes("binary", &binary)?,
        cuts,
        register_locals: std::array::from_fn(|i| i as u8),
        tick_local: 16,
        administrative_ops,
    })?;
    Ok(Candidate {
        source: source.into(),
        target,
        binary,
        map,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constant_pattern_roundtrip_preserves_signed_binary() {
        for (bits, expected) in [
            (0x80000000u32, vec![0x41, 0x80, 0x80, 0x80, 0x80, 0x78]),
            (u32::MAX, vec![0x41, 0x7f]),
            (65535, vec![0x41, 0xff, 0xff, 0x03]),
        ] {
            let op = Op::Const(bits);
            let raw = compact::to_vec(&op).unwrap();
            let recovered: Op = compact::from_slice(&raw).unwrap();
            assert_eq!(op, recovered);
            let mut binary = Vec::new();
            recovered.encode(&mut binary);
            assert_eq!(binary, expected);
            assert!(compact::parse(&raw).unwrap()["Const"].as_u64() == Some(u64::from(bits)));
        }
        assert!(compact::from_slice::<Op>(b"!1 (Const 4294967296)").is_err());
    }
}
