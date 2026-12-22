use crate::{Edge, MODEL, NativeStep, Package, Result, fail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alu {
    Add,
    Sub,
    And,
    Or,
    Xor,
    Slt,
    Sltu,
    Sll,
    Srl,
    Sra,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Eq,
    Ne,
    Lt,
    Ge,
    Ltu,
    Geu,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instruction {
    Reg {
        op: Alu,
        rd: u8,
        a: u8,
        b: u8,
    },
    Imm {
        op: Alu,
        rd: u8,
        a: u8,
        imm: i64,
    },
    Lui {
        rd: u8,
        value: i64,
    },
    Branch {
        condition: Condition,
        a: u8,
        b: u8,
        target: usize,
    },
    Jump {
        target: usize,
    },
}
fn signed(v: u32, bits: u32) -> i64 {
    i64::from((v << (32 - bits)) as i32 >> (32 - bits))
}

/// Decodes all bytes; never trusts the symbolic stream or an assembler listing.
pub fn decode(bytes: &[u8]) -> Result<Vec<Instruction>> {
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return fail(
            "encoding",
            0,
            "nonempty four-byte instruction stream required",
        );
    }
    let mut out = Vec::new();
    for (index, word) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let pc = index * 4;
        let w = u32::from_le_bytes(*word);
        let rd = ((w >> 7) & 31) as u8;
        let a = ((w >> 15) & 31) as u8;
        let b = ((w >> 20) & 31) as u8;
        let f = (w >> 12) & 7;
        let top = w >> 25;
        let instruction = match w & 127 {
            0x33 => {
                let op = match (f, top) {
                    (0, 0) => Alu::Add,
                    (0, 32) => Alu::Sub,
                    (1, 0) => Alu::Sll,
                    (2, 0) => Alu::Slt,
                    (3, 0) => Alu::Sltu,
                    (4, 0) => Alu::Xor,
                    (5, 0) => Alu::Srl,
                    (5, 32) => Alu::Sra,
                    (6, 0) => Alu::Or,
                    (7, 0) => Alu::And,
                    _ => {
                        return fail(
                            "encoding",
                            pc,
                            "unsupported register encoding or optional extension",
                        );
                    }
                };
                Instruction::Reg { op, rd, a, b }
            }
            0x13 => {
                let op = match f {
                    0 => Alu::Add,
                    2 => Alu::Slt,
                    3 => Alu::Sltu,
                    4 => Alu::Xor,
                    6 => Alu::Or,
                    7 => Alu::And,
                    1 if w >> 26 == 0 => Alu::Sll,
                    5 if w >> 26 == 0 => Alu::Srl,
                    5 if w >> 26 == 16 => Alu::Sra,
                    _ => return fail("encoding", pc, "unsupported immediate encoding"),
                };
                let imm = if matches!(op, Alu::Sll | Alu::Srl | Alu::Sra) {
                    i64::from((w >> 20) & 63)
                } else {
                    signed(w >> 20, 12)
                };
                Instruction::Imm { op, rd, a, imm }
            }
            0x37 => Instruction::Lui {
                rd,
                value: i64::from((w & 0xfffff000) as i32),
            },
            0x63 => {
                let condition = match f {
                    0 => Condition::Eq,
                    1 => Condition::Ne,
                    4 => Condition::Lt,
                    5 => Condition::Ge,
                    6 => Condition::Ltu,
                    7 => Condition::Geu,
                    _ => return fail("encoding", pc, "reserved branch condition"),
                };
                let immediate = ((w >> 31) << 12)
                    | (((w >> 7) & 1) << 11)
                    | (((w >> 25) & 63) << 5)
                    | (((w >> 8) & 15) << 1);
                let target = relative(pc, signed(immediate, 13))?;
                Instruction::Branch {
                    condition,
                    a,
                    b,
                    target,
                }
            }
            0x6f if rd == 0 => {
                let immediate = ((w >> 31) << 20)
                    | (((w >> 12) & 255) << 12)
                    | (((w >> 20) & 1) << 11)
                    | (((w >> 21) & 1023) << 1);
                Instruction::Jump {
                    target: relative(pc, signed(immediate, 21))?,
                }
            }
            _ => {
                return fail(
                    "encoding",
                    pc,
                    "unsupported encoding: no memory, indirect transfer, link, system, compressed or optional extension",
                );
            }
        };
        out.push(instruction);
    }
    Ok(out)
}
fn relative(pc: usize, delta: i64) -> Result<usize> {
    let target = pc as i128 + i128::from(delta);
    usize::try_from(target).map_err(|_| crate::Diagnostic {
        code: "destination",
        input: None,
        offset: Some(pc),
        detail: "address underflow or overflow".into(),
    })
}

pub fn validate_package(p: &Package) -> Result<Vec<Instruction>> {
    if p.profile != "rv64i/1" || p.model != MODEL {
        return fail("model", 0, "unsupported profile or semantics binding");
    }
    if p.asset_count != 1
        || p.asset.is_empty()
        || !p
            .asset
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return fail("asset", 0, "one named code asset required");
    }
    if p.alignment < 4
        || !p.alignment.is_power_of_two()
        || !p.base.is_multiple_of(p.alignment)
        || p.base.checked_add(p.image.len() as u64).is_none()
    {
        return fail("address", 0, "alignment or nonwrapping base/end violated");
    }
    if p.entry != 0 || p.end != p.image.len() {
        return fail(
            "region",
            0,
            "M2 requires the whole code asset and entry zero",
        );
    }
    if p.image != p.loaded {
        let i = p
            .image
            .iter()
            .zip(&p.loaded)
            .position(|(a, b)| a != b)
            .unwrap_or(p.image.len().min(p.loaded.len()));
        return fail(
            "loader-image",
            i,
            format!(
                "submitted {:?}, loaded {:?}",
                p.image.get(i),
                p.loaded.get(i)
            ),
        );
    }
    let mut ranges = Vec::new();
    for pin in &p.pins {
        let end = pin.offset.checked_add(pin.bytes.len());
        if pin.bytes.is_empty()
            || !pin.offset.is_multiple_of(4)
            || !pin.bytes.len().is_multiple_of(4)
            || end.is_none_or(|x| x > p.loaded.len())
        {
            return fail(
                "pin-range",
                pin.offset,
                "positive aligned in-asset pin required",
            );
        }
        let end = end.expect("checked end");
        if ranges.iter().any(|&(lo, hi)| pin.offset < hi && lo < end) {
            return fail("pin-overlap", pin.offset, "overlapping pins");
        }
        ranges.push((pin.offset, end));
        if p.loaded[pin.offset..end] != pin.bytes {
            let delta = p.loaded[pin.offset..end]
                .iter()
                .zip(&pin.bytes)
                .position(|(a, b)| a != b)
                .expect("unequal slices");
            return fail(
                "pin",
                pin.offset + delta,
                format!(
                    "required {:02x}, loaded {:02x}",
                    pin.bytes[delta],
                    p.loaded[pin.offset + delta]
                ),
            );
        }
    }
    let decoded = decode(&p.loaded)?;
    validate(&decoded, &p.clobbers)?;
    Ok(decoded)
}
fn permitted(r: u8) -> bool {
    matches!(r,5..=7|13..=17|28..=31)
}
fn destination(i: Instruction) -> Option<u8> {
    match i {
        Instruction::Reg { rd, .. } | Instruction::Imm { rd, .. } | Instruction::Lui { rd, .. } => {
            Some(rd)
        }
        _ => None,
    }
}
fn reads(i: Instruction) -> Vec<u8> {
    match i {
        Instruction::Reg { a, b, .. } | Instruction::Branch { a, b, .. } => vec![a, b],
        Instruction::Imm { a, .. } => vec![a],
        _ => vec![],
    }
}
fn successors(i: Instruction, pc: usize, end: usize) -> Vec<(usize, Edge)> {
    match i {
        Instruction::Jump { target } => vec![(target, Edge::Jump)],
        Instruction::Branch { target, .. } => {
            vec![(target, Edge::Taken), (pc + 4, Edge::Fallthrough)]
        }
        _ => vec![(pc + 4, if pc + 4 == end { Edge::End } else { Edge::Next })],
    }
}
/// Full-register definite assignment is a sufficient noninterference proof.
/// It deliberately refuses algebraic unknown-read identities pending a proof rule.
pub fn validate(instructions: &[Instruction], clobbers: &[u8]) -> Result<()> {
    if instructions.is_empty() || instructions.len() > 16384 {
        return fail(
            "region",
            0,
            "supported region size is 1..16384 instructions",
        );
    }
    let mut declared = 0u32;
    for &r in clobbers {
        if !permitted(r) || declared & (1u32 << r) != 0 {
            return fail(
                "clobber",
                0,
                "invalid, protected or duplicate declared scratch",
            );
        }
        declared |= 1u32 << r;
    }
    let end = instructions.len() * 4;
    let mut incoming = vec![None; instructions.len() + 1];
    incoming[0] = Some((1u32 << 0) | (1u32 << 10));
    for (index, &i) in instructions.iter().enumerate() {
        let pc = index * 4;
        if reads(i).iter().any(|&r| r >= 32) || destination(i).is_some_and(|r| r >= 32) {
            return fail("register", pc, "register outside x0..x31");
        }
        if let Instruction::Imm { op, imm, .. } = i
            && (matches!(op, Alu::Sub)
                || (if matches!(op, Alu::Sll | Alu::Srl | Alu::Sra) {
                    !(0..64).contains(&imm)
                } else {
                    !(-2048..=2047).contains(&imm)
                }))
        {
            return fail("symbolic-encoding", pc, "unencodable immediate");
        }
        if let Instruction::Lui { value, .. } = i
            && (value != i64::from(value as i32) || value & 4095 != 0)
        {
            return fail(
                "symbolic-encoding",
                pc,
                "LUI must be a sign-extended 32-bit upper immediate",
            );
        }
        if let Some(rd) = destination(i)
            && rd != 0
            && !matches!(rd, 10..=12)
            && (declared & (1u32 << rd) == 0)
        {
            return fail("clobber", pc, format!("undeclared or protected x{rd}"));
        }
        for (target, _) in successors(i, pc, end) {
            if target <= pc || target > end || !target.is_multiple_of(4) {
                return fail(
                    "destination",
                    pc,
                    format!("invalid forward instruction destination {target}"),
                );
            }
            let max_delta = match i {
                Instruction::Branch { .. } => 4094,
                Instruction::Jump { .. } => 1_048_574,
                _ => 4,
            };
            if target - pc > max_delta {
                return fail(
                    "symbolic-encoding",
                    pc,
                    "direct displacement exceeds encoding range",
                );
            }
        }
        let Some(mut known) = incoming[index] else {
            return fail("target-unreachable", pc, "no structural predecessor");
        };
        for r in reads(i) {
            if known & (1u32 << r) == 0 {
                return fail(
                    "undefined-read",
                    pc,
                    format!("unknown arbitrary initial x{r}"),
                );
            }
        }
        if let Some(rd) = destination(i) {
            known |= 1u32 << rd;
        }
        for (target, _) in successors(i, pc, end) {
            let slot = &mut incoming[target / 4];
            *slot = Some(slot.map_or(known, |old| old & known));
        }
    }
    if incoming[instructions.len()].is_none_or(|known| known & 0x1c00 != 0x1c00) {
        return fail(
            "exit",
            end,
            "outputs x10,x11,x12 must be fully initialized on every exit",
        );
    }
    Ok(())
}

fn alu(op: Alu, a: u64, b: u64) -> u64 {
    match op {
        Alu::Add => a.wrapping_add(b),
        Alu::Sub => a.wrapping_sub(b),
        Alu::And => a & b,
        Alu::Or => a | b,
        Alu::Xor => a ^ b,
        Alu::Slt => u64::from((a as i64) < (b as i64)),
        Alu::Sltu => u64::from(a < b),
        Alu::Sll => a << (b & 63),
        Alu::Srl => a >> (b & 63),
        Alu::Sra => ((a as i64) >> (b & 63)) as u64,
    }
}
fn condition(c: Condition, a: u64, b: u64) -> bool {
    match c {
        Condition::Eq => a == b,
        Condition::Ne => a != b,
        Condition::Lt => (a as i64) < (b as i64),
        Condition::Ge => (a as i64) >= (b as i64),
        Condition::Ltu => a < b,
        Condition::Geu => a >= b,
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub outputs: [u64; 3],
    pub steps: Vec<NativeStep>,
}
/// Safe public entry point: validate before every direct evaluation.
pub fn evaluate(instructions: &[Instruction], clobbers: &[u8], input: u16) -> Result<Run> {
    validate(instructions, clobbers)?;
    Ok(run(instructions, input))
}
/// Called only after structural validation and initial-state reduction.
pub(crate) fn run(instructions: &[Instruction], input: u16) -> Run {
    let mut r = [0u64; 32];
    r[10] = u64::from(input);
    let mut pc = 0;
    let end = instructions.len() * 4;
    let mut steps = Vec::new();
    while pc < end {
        let i = instructions[pc / 4];
        let mut next = pc + 4;
        let edge = match i {
            Instruction::Reg { op, rd, a, b } => {
                let v = alu(op, r[a as usize], r[b as usize]);
                r[rd as usize] = v;
                if next == end { Edge::End } else { Edge::Next }
            }
            Instruction::Imm { op, rd, a, imm } => {
                let v = alu(op, r[a as usize], imm as u64);
                r[rd as usize] = v;
                if next == end { Edge::End } else { Edge::Next }
            }
            Instruction::Lui { rd, value } => {
                r[rd as usize] = value as u64;
                if next == end { Edge::End } else { Edge::Next }
            }
            Instruction::Branch {
                condition: c,
                a,
                b,
                target,
            } => {
                if condition(c, r[a as usize], r[b as usize]) {
                    next = target;
                    Edge::Taken
                } else {
                    Edge::Fallthrough
                }
            }
            Instruction::Jump { target } => {
                next = target;
                Edge::Jump
            }
        };
        r[0] = 0;
        steps.push(NativeStep { offset: pc, edge });
        pc = next;
    }
    Run {
        outputs: [r[10], r[11], r[12]],
        steps,
    }
}
pub(crate) fn inventory(instructions: &[Instruction]) -> Vec<(usize, Edge)> {
    instructions
        .iter()
        .enumerate()
        .flat_map(|(n, &i)| {
            successors(i, n * 4, instructions.len() * 4)
                .into_iter()
                .map(move |(_, e)| (n * 4, e))
        })
        .collect()
}
