//! Producer-side UM16 reference execution. No checker or oracle code is used.
#![forbid(unsafe_code)]

use std::io::Write;
pub use trame_wire::{Diagnostic, Instruction};
use trame_wire::{Kind, Program as WireProgram, Record, parse_record};

fn error(code: &str, pc: Option<u8>, detail: impl Into<String>) -> Diagnostic {
    Diagnostic::new(
        code,
        pc.map_or_else(String::new, |p| format!("/code/{p}")),
        detail,
    )
}

/// Owns validated, immutable instructions. Construct once, then reuse for all inputs.
#[derive(Clone, Debug)]
pub struct Program {
    source: WireProgram,
}

impl Program {
    pub fn new(source: &WireProgram) -> Result<Self, Diagnostic> {
        source.validate()?;
        Ok(Self {
            source: source.clone(),
        })
    }

    pub fn from_source(bytes: &[u8]) -> Result<Self, Diagnostic> {
        let record = parse_record(Kind::Program, bytes)?;
        let Record::Program(source) = record.record() else {
            unreachable!()
        };
        Self::new(source)
    }

    /// Decode all words, including unreachable words, before execution.
    pub fn from_image(bytes: &[u8]) -> Result<Self, Diagnostic> {
        if bytes.len() < 8 || &bytes[..4] != b"UM16" || bytes[4] != 1 || bytes[5] != 0 {
            return Err(error(
                "vm.header",
                None,
                "expected UM16 version 1 and zero reserved byte",
            ));
        }
        let n = usize::from(u16::from_le_bytes([bytes[6], bytes[7]]));
        if !(1..=64).contains(&n) || bytes.len() != 8 + 4 * n {
            return Err(error(
                "vm.length",
                None,
                "require 1..64 complete words and no trailing data",
            ));
        }
        let mut code = Vec::with_capacity(n);
        use Instruction::*;
        for (pc, &[op, a, b, c]) in bytes[8..].as_chunks::<4>().0.iter().enumerate() {
            let w = u16::from_le_bytes([b, c]);
            let instruction = match op {
                1 => Const(a, w),
                2 if c == 0 => Mov(a, b),
                3 => Addw(a, b, c),
                4 => Subw(a, b, c),
                5 => Ule(a, b, c),
                6 => Eq(a, b, c),
                7 => And(a, b, c),
                8 => Xor(a, b, c),
                9 => Or(a, b, c),
                10 => Shr(a, b, c),
                11 => Shl(a, b, c),
                12 => Mulw(a, b, c),
                13 => Ult(a, b, c),
                16 => Br0(a, w),
                17 if a == 0 => Jmp(w),
                18 => Ret(a, b, c),
                _ => {
                    return Err(error(
                        "vm.opcode",
                        Some(pc as u8),
                        "unknown opcode or nonzero reserved operand",
                    ));
                }
            };
            code.push(instruction);
        }
        Self::new(&WireProgram {
            format: "um.program/1".into(),
            profile: "UM16".into(),
            code,
        })
    }

    pub fn instructions(&self) -> &[Instruction] {
        &self.source.code
    }

    /// One instruction, reading the complete incoming register file before writing.
    /// On any error the state is unchanged. Returning consumes one logical tick.
    pub fn step(&self, state: &mut State) -> Result<Transition, Diagnostic> {
        if state.result.is_some() {
            return Err(error(
                "vm.halted",
                Some(state.pc),
                "cannot step a returned state",
            ));
        }
        let Some(instruction) = self.source.code.get(usize::from(state.pc)) else {
            return Err(error("vm.pc", Some(state.pc), "PC outside this program"));
        };
        if state.ticks >= 64 {
            return Err(error(
                "vm.ticks",
                Some(state.pc),
                "logical tick limit exhausted",
            ));
        }
        let pc = state.pc;
        // All reads finish before the single destination write below.
        let read = |i: u8| state.registers[usize::from(i)];
        let mut destination = None;
        let mut outcome = Outcome::Next;
        let mut next = pc + 1;
        use Instruction::*;
        match *instruction {
            Const(a, w) => destination = Some((a, w)),
            Mov(a, b) => destination = Some((a, read(b))),
            Addw(a, b, c) => destination = Some((a, read(b).wrapping_add(read(c)))),
            Subw(a, b, c) => destination = Some((a, read(b).wrapping_sub(read(c)))),
            Ule(a, b, c) => destination = Some((a, u16::from(read(b) <= read(c)))),
            Eq(a, b, c) => destination = Some((a, u16::from(read(b) == read(c)))),
            And(a, b, c) => destination = Some((a, read(b) & read(c))),
            Xor(a, b, c) => destination = Some((a, read(b) ^ read(c))),
            Or(a, b, c) => destination = Some((a, read(b) | read(c))),
            Shr(a, b, c) => destination = Some((a, read(b) >> c)),
            Shl(a, b, c) => destination = Some((a, read(b) << c)),
            Mulw(a, b, c) => destination = Some((a, read(b).wrapping_mul(read(c)))),
            Ult(a, b, c) => destination = Some((a, u16::from(read(b) < read(c)))),
            Br0(a, w) => {
                if read(a) == 0 {
                    outcome = Outcome::Zero;
                    next = w as u8;
                } else {
                    outcome = Outcome::Nonzero;
                }
            }
            Jmp(w) => {
                outcome = Outcome::Jump;
                next = w as u8;
            }
            Ret(a, b, c) => {
                outcome = Outcome::Return;
                state.result = Some([read(a), read(b), read(c)]);
                next = pc;
            }
        }
        if let Some((a, w)) = destination {
            state.registers[usize::from(a)] = w;
        }
        state.pc = next;
        state.ticks += 1;
        Ok(Transition {
            step: TraceStep { pc, outcome },
            next_pc: (outcome != Outcome::Return).then_some(next),
            ticks: state.ticks,
            result: state.result,
        })
    }

    pub fn run(&self, k: u16) -> Trace {
        self.run_with_steps(k, Vec::with_capacity(self.source.code.len()))
    }

    // Recycle only the allocation. Each input starts with a fresh machine and
    // an empty path, even when the previous input took a longer branch.
    fn run_with_steps(&self, k: u16, mut steps: Vec<TraceStep>) -> Trace {
        steps.clear();
        let mut state = State::new(k);
        while state.result.is_none() {
            // Validation gives a decreasing N-PC rank and at most 64 instructions.
            steps.push(
                self.step(&mut state)
                    .expect("validated program starting from initial state")
                    .step,
            );
        }
        Trace {
            result: state.result.expect("returned"),
            ticks: state.ticks,
            steps,
        }
    }

    /// Complete ascending-domain chapter 07 stream. No certification is implied.
    pub fn write_replay(&self, output: &mut impl Write) -> std::io::Result<()> {
        let mut steps = Vec::with_capacity(self.source.code.len());
        for k in 0..=u16::MAX {
            let trace = self.run_with_steps(k, steps);
            trace.write_row(k, output)?;
            steps = trace.steps;
        }
        Ok(())
    }

    /// Independently reconstruct every row and reject the first altered field.
    /// Result/tick mismatches identify the return PC; path mismatches identify
    /// the first expected original PC. `input` is always the failing row's k.
    pub fn verify_replay(&self, bytes: &[u8]) -> Result<(), Diagnostic> {
        let mut offset = 0;
        let mut steps = Vec::with_capacity(self.source.code.len());
        for k in 0..=u16::MAX {
            let trace = self.run_with_steps(k, steps);
            let return_pc = trace.steps.last().expect("return step").pc;
            let fail = |code: &str, pc: u8, detail: String| {
                let mut d = error(code, Some(pc), detail);
                d.input = Some(k);
                d
            };
            if bytes.len().saturating_sub(offset) < 9 {
                return Err(fail(
                    "replay.truncated",
                    0,
                    format!("incomplete row header at byte {offset}"),
                ));
            }
            let row = &bytes[offset..];
            if u16::from_le_bytes([row[0], row[1]]) != k {
                return Err(fail(
                    "replay.input",
                    0,
                    "expected ascending unique input index".into(),
                ));
            }
            for (i, w) in trace.result.iter().enumerate() {
                if u16::from_le_bytes([row[2 + 2 * i], row[3 + 2 * i]]) != *w {
                    return Err(fail(
                        "replay.result",
                        return_pc,
                        format!("result component {i} differs"),
                    ));
                }
            }
            if row[8] != trace.ticks {
                return Err(fail(
                    "replay.ticks",
                    return_pc,
                    format!("expected {} logical ticks", trace.ticks),
                ));
            }
            for (i, step) in trace.steps.iter().enumerate() {
                let pos = 9 + 2 * i;
                if row.len() < pos + 2 {
                    return Err(fail(
                        "replay.truncated",
                        step.pc,
                        "incomplete logical step".into(),
                    ));
                }
                if row[pos] != step.pc || row[pos + 1] != step.outcome as u8 {
                    return Err(fail(
                        "replay.step",
                        step.pc,
                        format!("logical step {i} differs"),
                    ));
                }
            }
            offset += 9 + 2 * usize::from(trace.ticks);
            steps = trace.steps;
        }
        if offset != bytes.len() {
            return Err(error("replay.trailing", None, "trailing replay bytes"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pc: u8,
    ticks: u8,
    registers: [u16; 16],
    result: Option<[u16; 3]>,
}
impl State {
    pub fn new(k: u16) -> Self {
        let mut registers = [0; 16];
        registers[0] = k;
        Self {
            pc: 0,
            ticks: 0,
            registers,
            result: None,
        }
    }
    pub fn pc(&self) -> u8 {
        self.pc
    }
    pub fn ticks(&self) -> u8 {
        self.ticks
    }
    pub fn registers(&self) -> &[u16; 16] {
        &self.registers
    }
    pub fn result(&self) -> Option<[u16; 3]> {
        self.result
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Outcome {
    Next = 0,
    Zero = 1,
    Nonzero = 2,
    Jump = 3,
    Return = 4,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TraceStep {
    pub pc: u8,
    pub outcome: Outcome,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transition {
    pub step: TraceStep,
    pub next_pc: Option<u8>,
    pub ticks: u8,
    pub result: Option<[u16; 3]>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    pub result: [u16; 3],
    pub ticks: u8,
    pub steps: Vec<TraceStep>,
}
impl Trace {
    pub fn write_row(&self, k: u16, output: &mut impl Write) -> std::io::Result<()> {
        output.write_all(&k.to_le_bytes())?;
        for word in self.result {
            output.write_all(&word.to_le_bytes())?;
        }
        output.write_all(&[self.ticks])?;
        for step in &self.steps {
            output.write_all(&[step.pc, step.outcome as u8])?;
        }
        Ok(())
    }
}

/// Earliest logical trace discrepancy; result/tick differences name the return PC.
/// Does not equate physical costs with logical observations.
pub fn first_difference(expected: &Trace, observed: &Trace) -> Option<TraceDifference> {
    let common = expected.steps.len().min(observed.steps.len());
    for i in 0..common {
        if expected.steps[i] != observed.steps[i] {
            return Some(TraceDifference {
                index: i,
                pc: expected.steps[i].pc,
                detail: "PC or outcome differs",
            });
        }
    }
    if expected.steps.len() != observed.steps.len() {
        let step = expected
            .steps
            .get(common)
            .or_else(|| observed.steps.get(common))
            .expect("unequal lengths");
        return Some(TraceDifference {
            index: common,
            pc: step.pc,
            detail: "trace length differs",
        });
    }
    if expected.result != observed.result || expected.ticks != observed.ticks {
        return Some(TraceDifference {
            index: common.saturating_sub(1),
            pc: expected.steps.last().map_or(0, |s| s.pc),
            detail: "result or logical ticks differ",
        });
    }
    None
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceDifference {
    pub index: usize,
    pub pc: u8,
    pub detail: &'static str,
}

pub fn step(program: &Program, state: &mut State) -> Result<Transition, Diagnostic> {
    program.step(state)
}
pub fn run(program: &Program, k: u16) -> Trace {
    program.run(k)
}
