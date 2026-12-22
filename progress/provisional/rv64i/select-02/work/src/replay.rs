//! Producer self-check, separately decoded from final bytes. This is not the independent checker.
use super::{Error, err};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use trame_vm::Program;

#[derive(Clone, Debug)]
enum Op {
    Upper(u8, u64),
    Imm(u8, u8, u8, i64),
    Shift(u8, u8, u8, bool),
    Reg(u8, u8, u8, u8, bool),
    Branch(u8, u8, u8, usize),
    Jump(usize),
}
impl Op {
    fn inputs(&self) -> Vec<u8> {
        match *self {
            Self::Upper(..) | Self::Jump(..) => vec![],
            Self::Imm(_, a, ..) | Self::Shift(_, a, ..) => vec![a],
            Self::Reg(_, a, b, ..) | Self::Branch(a, b, ..) => vec![a, b],
        }
    }
    fn destination(&self) -> Option<u8> {
        match *self {
            Self::Upper(d, ..) | Self::Imm(d, ..) | Self::Shift(d, ..) | Self::Reg(d, ..) => {
                Some(d)
            }
            _ => None,
        }
    }
    fn successors(&self, pc: usize) -> Vec<usize> {
        match *self {
            Self::Branch(_, _, _, t) => vec![pc + 4, t],
            Self::Jump(t) => vec![t],
            _ => vec![pc + 4],
        }
    }
}
fn signed(n: u32, bits: u32) -> i64 {
    i64::from((n << (32 - bits)) as i32) >> (32 - bits)
}
fn target(pc: usize, delta: i64, len: usize) -> Result<usize, Error> {
    let dest = (pc as i64)
        .checked_add(delta)
        .ok_or_else(|| err("destination overflow"))?;
    if dest <= pc as i64 || dest > len as i64 || dest % 4 != 0 {
        return Err(err(format!(
            "nonforward or unaligned destination from byte {pc} to {dest}"
        )));
    }
    Ok(dest as usize)
}
fn decode(image: &[u8]) -> Result<Vec<Op>, Error> {
    if image.is_empty() || !image.len().is_multiple_of(4) || image.len() / 4 > 16384 {
        return Err(err("region must contain 1..16384 complete instructions"));
    }
    let mut ops = Vec::new();
    for (index, bytes) in image.as_chunks::<4>().0.iter().enumerate() {
        let w = u32::from_le_bytes(*bytes);
        let opcode = w & 127;
        let d = ((w >> 7) & 31) as u8;
        let f = ((w >> 12) & 7) as u8;
        let a = ((w >> 15) & 31) as u8;
        let b = ((w >> 20) & 31) as u8;
        let hi = w >> 25;
        let pc = index * 4;
        let op = match opcode {
            0x37 => Op::Upper(d, signed(w & 0xfffff000, 32) as u64),
            0x13 => match f {
                0 | 3 | 4 | 7 => Op::Imm(d, a, f, signed(w >> 20, 12)),
                1 | 5 if w >> 26 == 0 => Op::Shift(d, a, ((w >> 20) & 63) as u8, f == 1),
                _ => return Err(err(format!("excluded immediate encoding at {pc}"))),
            },
            0x33 if (hi == 0 && matches!(f, 0 | 3 | 4 | 6 | 7)) || (hi == 32 && f == 0) => {
                Op::Reg(d, a, b, f, hi == 32)
            }
            0x63 if matches!(f, 0 | 1 | 6) => {
                let n = ((w >> 31) << 12)
                    | (((w >> 7) & 1) << 11)
                    | (((w >> 25) & 63) << 5)
                    | (((w >> 8) & 15) << 1);
                Op::Branch(a, b, f, target(pc, signed(n, 13), image.len())?)
            }
            0x6f if d == 0 => {
                let n = ((w >> 31) << 20)
                    | (((w >> 12) & 255) << 12)
                    | (((w >> 20) & 1) << 11)
                    | (((w >> 21) & 1023) << 1);
                Op::Jump(target(pc, signed(n, 21), image.len())?)
            }
            _ => return Err(err(format!("excluded encoding at {pc}: {w:08x}"))),
        };
        if let Some(d) = op.destination()
            && !matches!(d,0|5..=7|10..=17|28..=31)
        {
            return Err(err(format!("forbidden clobber x{d} at {pc}")));
        }
        ops.push(op);
    }
    Ok(ops)
}
fn initialized(ops: &[Op]) -> Result<(), Error> {
    let mut known = vec![None; ops.len() + 1];
    known[0] = Some((1u32 << 0) | (1u32 << 10));
    for (index, op) in ops.iter().enumerate() {
        if let Some(mut bits) = known[index] {
            for input in op.inputs() {
                if bits & (1 << input) == 0 {
                    return Err(err(format!("undefined read x{input} at {}", index * 4)));
                }
            }
            if let Some(d) = op.destination() {
                bits |= 1 << d;
            }
            for successor in op.successors(index * 4) {
                known[successor / 4] =
                    Some(known[successor / 4].map_or(bits, |prior| prior & bits));
            }
        }
    }
    let bits = known[ops.len()].ok_or_else(|| err("no terminal boundary"))?;
    if bits & 0x1c00 != 0x1c00 {
        return Err(err(
            "an output register is uninitialized at the terminal boundary",
        ));
    }
    Ok(())
}
pub fn validate(image: &[u8]) -> Result<(), Error> {
    let ops = decode(image)?;
    initialized(&ops)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeStep(pub String, pub usize, pub String);
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replay {
    pub result: [u64; 3],
    pub steps: Vec<NativeStep>,
}
fn execute(
    ops: &[Op],
    k: u16,
    mut observe: impl FnMut(usize, &[u64; 32]) -> Result<(), Error>,
) -> Result<Replay, Error> {
    let mut r = [0x7b1d_4c8f_a529_16e3u64; 32];
    r[0] = 0;
    r[10] = u64::from(k);
    let mut pc = 0;
    let mut steps = Vec::new();
    while pc < ops.len() * 4 {
        observe(pc, &r)?;
        let op = &ops[pc / 4];
        let mut edge = "next";
        let mut next = pc + 4;
        let write = match *op {
            Op::Upper(d, n) => Some((d, n)),
            Op::Imm(d, a, f, n) => {
                let a = r[usize::from(a)];
                let n = n as u64;
                Some((
                    d,
                    match f {
                        0 => a.wrapping_add(n),
                        3 => u64::from(a < n),
                        4 => a ^ n,
                        7 => a & n,
                        _ => unreachable!(),
                    },
                ))
            }
            Op::Shift(d, a, n, left) => Some((
                d,
                if left {
                    r[usize::from(a)] << n
                } else {
                    r[usize::from(a)] >> n
                },
            )),
            Op::Reg(d, a, b, f, sub) => {
                let a = r[usize::from(a)];
                let b = r[usize::from(b)];
                Some((
                    d,
                    match f {
                        0 => {
                            if sub {
                                a.wrapping_sub(b)
                            } else {
                                a.wrapping_add(b)
                            }
                        }
                        3 => u64::from(a < b),
                        4 => a ^ b,
                        6 => a | b,
                        7 => a & b,
                        _ => unreachable!(),
                    },
                ))
            }
            Op::Branch(a, b, f, t) => {
                let a = r[usize::from(a)];
                let b = r[usize::from(b)];
                let taken = match f {
                    0 => a == b,
                    1 => a != b,
                    6 => a < b,
                    _ => unreachable!(),
                };
                if taken {
                    next = t;
                    edge = "taken";
                } else {
                    edge = "fallthrough";
                }
                None
            }
            Op::Jump(t) => {
                next = t;
                edge = "jump";
                None
            }
        };
        if let Some((d, value)) = write
            && d != 0
        {
            r[usize::from(d)] = value;
        }
        // Retain jump and decision labels even when the successor is the end.
        if next == ops.len() * 4 && edge == "next" {
            edge = "end";
        }
        steps.push(NativeStep("code".into(), pc, edge.into()));
        pc = next;
    }
    Ok(Replay {
        result: [r[10], r[11], r[12]],
        steps,
    })
}
pub fn run(image: &[u8], k: u16) -> Result<Replay, Error> {
    let ops = decode(image)?;
    initialized(&ops)?;
    execute(&ops, k, |_, _| Ok(()))
}

/// Normative chapter 15 row shape: [lo,hi,sourceSteps,targetSteps,outputLocations].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cut(
    pub u16,
    pub u16,
    pub Vec<(u8, u8)>,
    pub Vec<NativeStep>,
    pub [String; 3],
);
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SelfCheck {
    pub format: String,
    pub inputs: u32,
    pub cuts: Vec<Cut>,
    pub logical_witnesses: Vec<(u8, u8, u16)>,
    pub native_witnesses: Vec<(usize, String, u16)>,
    pub unexecuted_source: Vec<usize>,
    pub unexecuted_native: Vec<usize>,
    pub missing_source_outcomes: Vec<(usize, u8)>,
    pub missing_native_outcomes: Vec<(usize, String)>,
}
impl SelfCheck {
    /// Compare a proposed finite partition with this freshly reconstructed report.
    /// The caller must compute this report from the exact bytes/source first.
    pub fn verify_cuts(&self, claimed: &[Cut]) -> Result<(), Error> {
        let mut next = 0u32;
        let mut actual = 0;
        for row in claimed {
            if u32::from(row.0) != next || row.1 < row.0 {
                return Err(err(format!("gap, overlap or reversed cut at input {next}")));
            }
            while actual < self.cuts.len() && self.cuts[actual].1 < row.0 {
                actual += 1;
            }
            let mut index = actual;
            while index < self.cuts.len() && self.cuts[index].0 <= row.1 {
                let expected = &self.cuts[index];
                if expected.2 != row.2 || expected.3 != row.3 || expected.4 != row.4 {
                    return Err(err(format!(
                        "cut history, ticks, path or output locations differ at input {}",
                        row.0.max(expected.0)
                    )));
                }
                index += 1;
            }
            next = u32::from(row.1) + 1;
        }
        if next != 65536 {
            return Err(err(format!("incomplete cut domain at input {next}")));
        }
        Ok(())
    }
}
pub fn check(
    source: &Program,
    image: &[u8],
    spans: &[super::Span],
    max_retained_native_steps: usize,
) -> Result<SelfCheck, Error> {
    let ops = decode(image)?;
    initialized(&ops)?;
    let mut cuts: Vec<Cut> = Vec::new();
    let mut logical = BTreeMap::new();
    let mut native = BTreeMap::new();
    let mut retained_native_steps = 0usize;
    for k in 0..=u16::MAX {
        let reference = source.run(k);
        let mut logical_state = trame_vm::State::new(k);
        let mut reconstructed = Vec::new();
        let observed = execute(&ops, k, |pc, registers| {
            if let Ok(index) = spans.binary_search_by_key(&pc, |s| s.first) {
                let span = &spans[index];
                if logical_state.result().is_some()
                    || usize::from(logical_state.pc()) != span.source_pc
                {
                    return Err(err(format!(
                        "logical path mismatch at input {k}, native byte {pc}"
                    )));
                }
                for (cell, &expected) in logical_state.registers().iter().enumerate() {
                    let value = (registers[13 + cell / 4] >> ((cell % 4) * 16)) & 65535;
                    if value != u64::from(expected) {
                        return Err(err(format!(
                            "live cell r{cell} mismatch at input {k}, native byte {pc}: expected {expected}, actual {value}"
                        )));
                    }
                }
                reconstructed.push(
                    source
                        .step(&mut logical_state)
                        .map_err(|e| err(format!("source stepping: {e:?}")))?
                        .step,
                );
            }
            Ok(())
        })?;
        if !spans.is_empty()
            && (reconstructed != reference.steps
                || logical_state.ticks() != reference.ticks
                || logical_state.result() != Some(reference.result))
        {
            return Err(err(format!(
                "logical history or tick mismatch at input {k}"
            )));
        }
        if observed.result != reference.result.map(u64::from) {
            return Err(err(format!(
                "result mismatch at input {k}: expected {:?}, actual {:?}",
                reference.result, observed.result
            )));
        }
        let history: Vec<_> = reference
            .steps
            .iter()
            .map(|s| (s.pc, s.outcome as u8))
            .collect();
        for &(pc, tag) in &history {
            logical.entry((pc, tag)).or_insert(k);
        }
        for NativeStep(_, pc, edge) in &observed.steps {
            native.entry((*pc, edge.clone())).or_insert(k);
        }
        if let Some(last) = cuts
            .last_mut()
            .filter(|last| last.2 == history && last.3 == observed.steps)
        {
            last.1 = k;
        } else {
            retained_native_steps=retained_native_steps.checked_add(observed.steps.len()).filter(|n|*n<=max_retained_native_steps).ok_or_else(||err(format!("unresolved: producer cut evidence budget {max_retained_native_steps} native steps exhausted at input {k}; sealed translation remains available")))?;
            cuts.push(Cut(
                k,
                k,
                history,
                observed.steps,
                ["x10".into(), "x11".into(), "x12".into()],
            ));
        }
    }
    let visited_source: BTreeSet<_> = logical.keys().map(|(pc, _)| usize::from(*pc)).collect();
    let visited_native: BTreeSet<_> = native.keys().map(|(pc, _)| *pc).collect();
    let mut missing_source_outcomes = Vec::new();
    for (pc, op) in source.instructions().iter().enumerate() {
        let tags: &[u8] = match op {
            trame_wire::Instruction::Br0(..) => &[1, 2],
            trame_wire::Instruction::Jmp(..) => &[3],
            trame_wire::Instruction::Ret(..) => &[4],
            _ => &[0],
        };
        for tag in tags {
            if !logical.contains_key(&(pc as u8, *tag)) {
                missing_source_outcomes.push((pc, *tag));
            }
        }
    }
    let mut missing_native_outcomes = Vec::new();
    for (index, op) in ops.iter().enumerate() {
        let edges: &[&str] = match op {
            Op::Branch(..) => &["taken", "fallthrough"],
            Op::Jump(..) => &["jump"],
            _ => {
                if index + 1 == ops.len() {
                    &["end"]
                } else {
                    &["next"]
                }
            }
        };
        for edge in edges {
            if !native.contains_key(&(index * 4, (*edge).into())) {
                missing_native_outcomes.push((index * 4, (*edge).into()));
            }
        }
    }
    Ok(SelfCheck {
        format: "trame.rv64i-producer-replay/1".into(),
        inputs: 65536,
        cuts,
        logical_witnesses: logical
            .into_iter()
            .map(|((pc, tag), k)| (pc, tag, k))
            .collect(),
        native_witnesses: native.into_iter().map(|((pc, e), k)| (pc, e, k)).collect(),
        unexecuted_source: (0..source.instructions().len())
            .filter(|p| !visited_source.contains(p))
            .collect(),
        unexecuted_native: (0..ops.len())
            .map(|p| p * 4)
            .filter(|p| !visited_native.contains(p))
            .collect(),
        missing_source_outcomes,
        missing_native_outcomes,
    })
}
