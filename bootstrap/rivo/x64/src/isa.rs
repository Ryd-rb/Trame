use crate::guest;
use std::collections::BTreeMap;
use trame_compact::{Value, value};

const ARITH: &[(&str, u8)] = &[
    ("mov", 0x89),
    ("add", 1),
    ("sub", 0x29),
    ("and", 0x21),
    ("or", 9),
    ("xor", 0x31),
    ("cmp", 0x39),
    ("test", 0x85),
    ("imul", 0xaf),
];

fn form(op: u16, width: u8, reg: u8, rm: u8, mode: u8, imm: u32, n: u8) -> Result<Vec<u8>, String> {
    if reg >= 16 || rm >= 16 || !matches!(width, 8 | 32 | 64) {
        return Err("register or width".into());
    }
    guest::pack([
        op.into(),
        if op > 255 { 2 } else { 1 },
        width.into(),
        reg.into(),
        rm.into(),
        mode.into(),
        imm.into(),
        n.into(),
    ])
}
/// Architectural register numbers, destination first. The M2 policy is separate.
pub fn encode_rr(op: &str, width: u8, dst: u8, src: u8) -> Result<Vec<u8>, String> {
    if !matches!(width, 32 | 64) {
        return Err("width".into());
    }
    let code = ARITH.iter().find(|p| p.0 == op).ok_or("opcode")?.1;
    if op == "imul" {
        form(0xaf0f, width, dst, src, 1, 0, 0)
    } else {
        form(code.into(), width, src, dst, 1, 0, 0)
    }
}
/// Delta is relative to the first byte following the completed branch.
pub fn branch(cc: Option<u8>, delta: i32) -> Result<Vec<u8>, String> {
    let op = match cc {
        None => 0xe9,
        Some(c @ 0..=15) => u16::from_le_bytes([0x0f, 0x80 | c]),
        _ => return Err("condition".into()),
    };
    form(op, 32, 0, 0, 0, delta as u32, 4)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum Inst {
    Rr(&'static str, u8, u8, u8),
    ReverseMov(u8, u8),
    Mov(u8, u32),
    Imm(&'static str, u8, u32),
    Shift(bool, u8, u8, u8),
    Set(u8, u8),
    Zx(u8, u8),
    Word(u8, u8),
    // The target names a post PC until layout, then an instruction index.
    Jump(Option<u8>, usize, bool),
}
use Inst::*;
impl Inst {
    pub(crate) fn from_guest([k, w, d, s, a, b, c, e]: [u8; 8]) -> Result<Self, String> {
        let v = u32::from_le_bytes([a, b, c, e]);
        Ok(match k {
            1 => Mov(d, v),
            2 => Rr("mov", w, d, s),
            3 => Rr("add", w, d, s),
            4 => Rr("sub", w, d, s),
            5 => Rr("cmp", w, d, s),
            6 => Set(4, d),
            7 => Rr("and", w, d, s),
            8 => Rr("xor", w, d, s),
            9 => Rr("or", w, d, s),
            10 | 11 => Shift(k == 11, w, d, v.try_into().map_err(|_| "count")?),
            12 => Rr("imul", w, d, s),
            13 => Set(2, d),
            14 => Set(6, d),
            15 => Zx(d, s),
            16 => Rr("test", w, d, s),
            17 | 18 => Jump((k == 17).then_some(4), v as usize, false),
            19 => Imm("and", d, v),
            _ => return Err("guest opcode".into()),
        })
    }
    pub(crate) fn name(self) -> &'static str {
        match self {
            Rr(op, ..) | Imm(op, ..) => op,
            ReverseMov(..) | Mov(..) => "mov",
            Shift(true, ..) => "shl",
            Shift(false, ..) => "shr",
            Set(2, _) => "setb",
            Set(4, _) => "sete",
            Set(6, _) => "setbe",
            Zx(..) | Word(..) => "movzx",
            Jump(None, ..) => "jmp",
            Jump(Some(4), ..) => "jz",
            Jump(Some(7), ..) => "ja",
            _ => "unsupported",
        }
    }
    pub(crate) fn record(self) -> Value {
        let op = self.name();
        match self {
            Rr(_, w, d, s) => value!([op, "rr", w, d, s]),
            ReverseMov(d, s) => value!([op, "reverse", 32, d, s]),
            Mov(d, v) | Imm(_, d, v) => value!([op, "imm", 32, d, v]),
            Shift(_, w, d, n) => value!([op, "shift", w, d, n]),
            Set(_, d) => value!([op, "byte", 8, d]),
            Zx(d, s) => value!([op, "zx", 32, d, s]),
            Word(d, s) => value!([op, "zx16", 32, d, s]),
            Jump(_, i, short) => value!([op, "label", if short { 8 } else { 32 }, i]),
        }
    }
    pub(crate) fn bytes(self, delta: i32) -> Result<Vec<u8>, String> {
        match self {
            Rr(op, w, d, s) => encode_rr(op, w, d, s),
            ReverseMov(d, s) => form(0x8b, 32, d, s, 1, 0, 0),
            Mov(d, v) => form(0xb8, 32, 0, d, 2, v, 4),
            Imm(op, d, v) => form(
                0x81,
                32,
                match op {
                    "and" => 4,
                    "cmp" => 7,
                    _ => return Err("group".into()),
                },
                d,
                1,
                v,
                4,
            ),
            Shift(left, w, d, n) if matches!(w, 32 | 64) && n < w => {
                form(0xc1, w, if left { 4 } else { 5 }, d, 1, n.into(), 1)
            }
            Set(c @ (2 | 4 | 6), d) => form(u16::from_le_bytes([15, 0x90 | c]), 8, 0, d, 1, 0, 0),
            Zx(d, s) => form(0xb60f, 8, d, s, 1, 0, 0),
            Word(d, s) => form(0xb70f, 32, d, s, 1, 0, 0),
            Jump(cc, _, false) => branch(cc, delta),
            Jump(cc, _, true) => {
                let op: u8 = match cc {
                    None => 0xeb,
                    Some(c @ 0..=15) => 0x70 | c,
                    _ => return Err("condition".into()),
                };
                form(
                    op.into(),
                    32,
                    0,
                    0,
                    0,
                    i8::try_from(delta).map_err(|_| "rel8")? as u8 as u32,
                    1,
                )
            }
            _ => Err("instruction".into()),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Stream {
    pub ops: Vec<Inst>,
    pub owners: Vec<u8>,
    pub labels: BTreeMap<usize, usize>,
}
pub(crate) fn select(rows: &[[u8; 4]]) -> Result<Stream, String> {
    let mut ops = vec![Rr("mov", 32, 8, 7), Mov(9, 0), Mov(10, 0), Mov(11, 0)];
    let mut owners = vec![64; ops.len()];
    let mut labels = BTreeMap::new();
    for (pc, &row) in rows.iter().enumerate() {
        labels.insert(pc, ops.len());
        ops.extend(guest::select(row, pc + 1 == rows.len())?);
        owners.resize(ops.len(), pc as u8);
    }
    labels.insert(64, ops.len());
    for inst in &mut ops {
        if let Jump(_, label, _) = inst {
            *label = *labels.get(label).ok_or("label")?
        }
    }
    Ok(Stream {
        ops,
        owners,
        labels,
    })
}

#[derive(Debug)]
pub(crate) struct Layout {
    pub offsets: Vec<usize>,
    pub bytes: Vec<u8>,
}
fn displacement(next: usize, target: usize) -> Result<i32, String> {
    i32::try_from(target as i128 - next as i128).map_err(|_| "rel32".into())
}
pub(crate) fn seal(ops: &[Inst]) -> Result<Layout, String> {
    // Widths are frozen. Placeholder encodings and patched forms must agree.
    let mut offsets = vec![0];
    let mut bytes = Vec::new();
    let mut cache = BTreeMap::new();
    for &op in ops {
        if let std::collections::btree_map::Entry::Vacant(e) = cache.entry(op) {
            e.insert(op.bytes(0)?);
        }
        bytes.extend_from_slice(&cache[&op]);
        offsets.push(bytes.len());
    }
    for (i, &op) in ops.iter().enumerate() {
        if let Jump(_, t, _) = op {
            let end = offsets[i + 1];
            let delta = displacement(end, *offsets.get(t).ok_or("destination")?)?;
            let patch = op.bytes(delta)?;
            if t <= i || patch.len() != end - offsets[i] {
                return Err("destination".into());
            }
            bytes[offsets[i]..end].copy_from_slice(&patch);
        }
    }
    Ok(Layout { offsets, bytes })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edges() {
        assert_eq!(displacement(0, i32::MAX as usize), Ok(i32::MAX));
        assert_eq!(displacement(1 << 31, 0), Ok(i32::MIN));
        assert!(displacement(0, 1 << 31).is_err());
        assert!(displacement((1 << 31) + 1, 0).is_err());
        let j = Jump(None, 0, true);
        for d in [-129, -128, 127, 128] {
            assert_eq!(j.bytes(d).is_ok(), (-128..=127).contains(&d))
        }
        assert_eq!(Set(4, 6).bytes(0).unwrap(), [0x40, 15, 0x94, 0xc6]);
        assert_eq!(Zx(10, 7).bytes(0).unwrap(), [0x44, 15, 0xb6, 0xd7]);
        assert_eq!(Zx(11, 13).bytes(0).unwrap(), [0x45, 15, 0xb6, 0xdd]);
        assert_eq!(
            Mov(10, 0x80000000).bytes(0).unwrap(),
            [0x41, 0xba, 0, 0, 0, 128]
        );
        assert!(Shift(true, 32, 0, 32).bytes(0).is_err());
        assert!(Shift(true, 64, 0, 64).bytes(0).is_err());
    }
}
