use crate::{Error, Module, Op, Result, fail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use trame_checker_core::{CheckedCode, Contract, Trace, evaluate, replay_with, trace};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    pub source_pc: usize,
    pub wasm_pc: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Map {
    pub format: String,
    pub cuts: Vec<Cut>,
}
pub fn parse_map(raw: &[u8]) -> Result<Map> {
    if raw.len() > 4 * 1024 * 1024 {
        return Err(fail("map.limit", "map exceeds 4 MiB"));
    }
    let m: Map = serde_json::from_slice(raw).map_err(|e| fail("map.json", e.to_string()))?;
    let v: serde_json::Value =
        serde_json::from_slice(raw).map_err(|e| fail("map.json", e.to_string()))?;
    if serde_json::to_value(&m).expect("serialize map") != v {
        return Err(fail("map.shape", "require explicit object fields"));
    }
    if m.format != "trame.w1-cuts/1" {
        return Err(fail("map.format", "unsupported map format"));
    }
    Ok(m)
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Control {
    pub offset: usize,
    pub outcome: u8,
}
#[derive(Clone, Debug, Serialize)]
pub struct Execution {
    pub result: [u32; 4],
    pub control: Vec<Control>,
    pub locals: [u32; 17],
}

/// A checked module is straight-line with only forward block exits, so every
/// operation executes at most once per admitted input. No external calls exist.
pub fn execute(module: &Module, k: u16) -> Result<Execution> {
    run(module, k, |_, _, _| Ok(()))
}
fn run(
    module: &Module,
    k: u16,
    mut cut: impl FnMut(usize, &[u32; 17], &[u32]) -> Result<()>,
) -> Result<Execution> {
    let mut locals = [0u32; 17];
    locals[0] = u32::from(k);
    let mut stack = Vec::new();
    let mut pc = 0;
    let mut control = Vec::new();
    let pop = |s: &mut Vec<u32>| {
        s.pop()
            .ok_or_else(|| fail("execution.stack", "validated stack underflow"))
    };
    loop {
        let i = module
            .instructions
            .get(pc)
            .ok_or_else(|| fail("execution.return", "fell off function"))?;
        cut(i.offset, &locals, &stack)?;
        let mut next = pc + 1;
        let mut outcome = 0;
        match i.op {
            Op::Block | Op::End => (),
            Op::Const(x) => stack.push(x),
            Op::Get(n) => stack.push(locals[n as usize]),
            Op::Set(n) => locals[n as usize] = pop(&mut stack)?,
            Op::Br(_) => {
                next = i.target.expect("decoded target");
                stack.truncate(i.target_height);
                outcome = 1;
            }
            Op::BrIf(_) => {
                let c = pop(&mut stack)?;
                outcome = if c != 0 {
                    next = i.target.expect("decoded target");
                    stack.truncate(i.target_height);
                    1
                } else {
                    2
                };
            }
            Op::Return => (),
            Op::Eqz => {
                let a = pop(&mut stack)?;
                stack.push(u32::from(a == 0));
            }
            _ => {
                let b = pop(&mut stack)?;
                let a = pop(&mut stack)?;
                stack.push(match i.op {
                    Op::Eq => u32::from(a == b),
                    Op::Lt => u32::from(a < b),
                    Op::Le => u32::from(a <= b),
                    Op::Add => a.wrapping_add(b),
                    Op::Sub => a.wrapping_sub(b),
                    Op::Mul => a.wrapping_mul(b),
                    Op::And => a & b,
                    Op::Or => a | b,
                    Op::Xor => a ^ b,
                    Op::Shl => a.wrapping_shl(b & 31),
                    Op::Shr => a.wrapping_shr(b & 31),
                    _ => unreachable!(),
                });
            }
        }
        control.push(Control {
            offset: i.offset,
            outcome,
        });
        if matches!(i.op, Op::Return) || pc + 1 == module.instructions.len() {
            if stack.len() != 4 {
                return Err(fail("execution.abi", "expected four return values"));
            }
            let result = [stack[0], stack[1], stack[2], stack[3]];
            return Ok(Execution {
                result,
                control,
                locals,
            });
        }
        if next <= pc {
            return Err(fail("execution.forward", "nonforward transfer"));
        }
        pc = next;
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct StageReport {
    pub stage: String,
    pub subject_sha256: String,
    pub inputs: u32,
    pub paths: usize,
    pub stream_bytes: usize,
    pub stream_sha256: String,
    pub sites: Vec<(usize, u32)>,
    pub outcomes: Vec<(usize, u8, u32, u16)>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Evidence {
    pub format: String,
    pub stages: Vec<StageReport>,
}
pub struct Witnesses<'a> {
    pub streams: [Option<&'a [u8]>; 5],
}
fn core(e: trame_checker_core::Diagnostic) -> Error {
    fail(e.code, e.detail).with_input(e.input)
}
impl Error {
    fn with_input(mut self, k: Option<u16>) -> Self {
        self.input = k;
        self
    }
}
pub(crate) fn digest(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}
fn validate_map(
    module: &Module,
    source: &CheckedCode,
    map: &Map,
) -> Result<BTreeMap<usize, usize>> {
    if map.format != "trame.w1-cuts/1" || map.cuts.len() != source.instructions().len() {
        return Err(fail(
            "map.complete",
            "exactly one cut per source instruction required",
        ));
    }
    let mut cuts = BTreeMap::new();
    let mut pcs = BTreeSet::new();
    for c in &map.cuts {
        if c.source_pc >= source.instructions().len()
            || !pcs.insert(c.source_pc)
            || cuts.insert(c.wasm_pc, c.source_pc).is_some()
        {
            return Err(fail("map.cut", "duplicate or invalid cut"));
        }
        if !module
            .instructions
            .iter()
            .any(|i| i.offset == c.wasm_pc && !matches!(i.op, Op::Block | Op::End))
        {
            return Err(fail(
                "map.offset",
                "cut must start an executable instruction",
            ));
        }
    }
    Ok(cuts)
}
struct SourceState {
    regs: [u16; 16],
    pc: Option<usize>,
    ticks: u32,
}
impl SourceState {
    fn new(k: u16) -> Self {
        let mut regs = [0; 16];
        regs[0] = k;
        Self {
            regs,
            pc: Some(0),
            ticks: 0,
        }
    }
    fn advance(&mut self, code: &CheckedCode) {
        let pc = self.pc.expect("nonterminal source cut");
        let i = code.instructions()[pc];
        let [op, a, b, c] = i.fields();
        let a = a as usize;
        let bi = b as usize;
        let ci = c as usize;
        self.ticks += 1;
        self.pc = Some(pc + 1);
        let r = &mut self.regs;
        match op {
            1 => r[a] = i.target(),
            2 => r[a] = r[bi],
            3 => r[a] = r[bi].wrapping_add(r[ci]),
            4 => r[a] = r[bi].wrapping_sub(r[ci]),
            5 => r[a] = u16::from(r[bi] <= r[ci]),
            6 => r[a] = u16::from(r[bi] == r[ci]),
            7 => r[a] = r[bi] & r[ci],
            8 => r[a] = r[bi] ^ r[ci],
            9 => r[a] = r[bi] | r[ci],
            10 => r[a] = r[bi] >> c,
            11 => r[a] = r[bi] << c,
            12 => r[a] = r[bi].wrapping_mul(r[ci]),
            13 => r[a] = u16::from(r[bi] < r[ci]),
            16 => {
                if r[a] == 0 {
                    self.pc = Some(i.target() as usize);
                }
            }
            17 => self.pc = Some(i.target() as usize),
            18 => self.pc = None,
            _ => unreachable!("checked source"),
        }
    }
}
pub(crate) fn mapped_run(
    module: &Module,
    source: &CheckedCode,
    cuts: &BTreeMap<usize, usize>,
    k: u16,
) -> Result<Execution> {
    let mut state = SourceState::new(k);
    let result = run(module, k, |offset, locals, stack| {
        if let Some(&pc) = cuts.get(&offset) {
            if state.pc != Some(pc) {
                return Err(fail(
                    "refinement.control",
                    format!("expected source {:?}, saw {pc}", state.pc),
                )
                .offset(offset));
            }
            if !stack.is_empty() {
                return Err(
                    fail("refinement.stack", "cut requires empty operand stack").offset(offset)
                );
            }
            if locals[16] != state.ticks
                || locals[..16]
                    .iter()
                    .zip(state.regs)
                    .any(|(a, b)| *a != u32::from(b))
            {
                return Err(fail(
                    "refinement.state",
                    format!("source state/ticks mismatch at PC {pc}"),
                )
                .offset(offset));
            }
            state.advance(source);
        }
        Ok(())
    })
    .map_err(|e| e.at(k))?;
    let t = trace(source, k);
    if state.pc.is_some() {
        return Err(fail(
            "refinement.missing",
            "module returned before source trace complete",
        )
        .at(k));
    }
    if result.locals[16] != state.ticks || result.result[3] != state.ticks {
        return Err(fail(
            "refinement.ticks",
            format!("expected {}, saw {}", state.ticks, result.result[3]),
        )
        .at(k));
    }
    if result.locals[..16]
        .iter()
        .zip(state.regs)
        .any(|(a, b)| *a != u32::from(b))
    {
        return Err(fail(
            "refinement.final-state",
            "registers changed after final cut",
        )
        .at(k));
    }
    if result.result[..3] != t.result.map(u32::from) {
        return Err(fail("refinement.result", "terminal triple mismatch").at(k));
    }
    Ok(result)
}
pub(crate) fn binary_record(k: u16, t: &Execution) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(k.to_le_bytes());
    for x in t.result {
        out.extend(x.to_le_bytes());
    }
    out.extend((t.control.len() as u32).to_le_bytes());
    for c in &t.control {
        out.extend((c.offset as u32).to_le_bytes());
        out.push(c.outcome);
    }
    out
}
pub(crate) fn match_record(
    stream: Option<&[u8]>,
    offset: &mut usize,
    record: &[u8],
    stage: &str,
    k: u16,
) -> Result<()> {
    if let Some(bytes) = stream {
        let end = offset
            .checked_add(record.len())
            .ok_or_else(|| fail("witness.length", "overflow"))?;
        if bytes.get(*offset..end) != Some(record) {
            return Err(fail(
                "witness.record",
                format!(
                    "{stage} witness missing, duplicate, changed or truncated at {}",
                    *offset
                ),
            )
            .at(k));
        }
        *offset = end;
    }
    Ok(())
}

/// Full finite replay. Required witness streams are matched byte for byte;
/// no source witness is usable as binary evidence. This yields development
/// evidence only, never an eligible verdict or publication permission.
pub fn check(
    stages: [&CheckedCode; 4],
    contract: &Contract,
    module: &Module,
    map: &Map,
    witnesses: Witnesses<'_>,
) -> Result<Evidence> {
    if witnesses.streams.iter().any(Option::is_none) {
        return Err(fail(
            "witness.missing",
            "each of source/preopt/postopt/target/binary requires its own stream",
        ));
    }
    replay_all(stages, contract, module, map, Some(witnesses), None)
}
/// Regenerate deterministic checker evidence into a streaming sink. Generation
/// grants no completion: callers must separately invoke check with the streams.
pub fn generate_witnesses(
    stages: [&CheckedCode; 4],
    contract: &Contract,
    module: &Module,
    map: &Map,
    mut sink: impl FnMut(usize, &[u8]) -> Result<()>,
) -> Result<Evidence> {
    replay_all(stages, contract, module, map, None, Some(&mut sink))
}
type Sink<'a> = Option<&'a mut dyn FnMut(usize, &[u8]) -> Result<()>>;
fn replay_all(
    stages: [&CheckedCode; 4],
    contract: &Contract,
    module: &Module,
    map: &Map,
    witnesses: Option<Witnesses<'_>>,
    mut sink: Sink<'_>,
) -> Result<Evidence> {
    if stages
        .iter()
        .any(|stage| stage.instructions() != stages[0].instructions())
    {
        return Err(fail(
            "stage.refinement",
            "nonidentity source optimization needs a checked mapping",
        ));
    }
    let cuts = validate_map(module, stages[3], map)?;
    let names = ["source", "preopt", "postopt", "target", "binary"];
    let mut reports = Vec::new();
    for (index, code) in stages.iter().enumerate() {
        let mut offset = 0;
        let mut size = 0;
        let stream = witnesses.as_ref().and_then(|w| w.streams[index]);
        let report = replay_with(
            |k, t: &Trace| {
                if index > 0 && *t != trace(stages[index - 1], k) {
                    return Err(trame_checker_core::Diagnostic {
                        status: trame_checker_core::Status::Reject,
                        code: "stage.trace",
                        detail: format!("{} differs from preceding stage", names[index]),
                        input: Some(k),
                    });
                }
                let record = t.record(k);
                size += record.len();
                match_record(stream, &mut offset, &record, names[index], k).map_err(to_core)?;
                if let Some(s) = sink.as_mut() {
                    s(index, &record).map_err(to_core)?;
                }
                Ok(())
            },
            code,
            Some(contract),
        )
        .map_err(core)?;
        report.require_coverage().map_err(core)?;
        if stream.is_some_and(|s| s.len() != offset) {
            return Err(fail("witness.trailing", names[index]));
        }
        reports.push(StageReport {
            stage: names[index].into(),
            subject_sha256: digest(code.raw()),
            inputs: report.inputs,
            paths: report.paths.len(),
            stream_bytes: size,
            stream_sha256: report.stream_sha256,
            sites: report.sites.iter().copied().enumerate().collect(),
            outcomes: report
                .edges
                .iter()
                .map(|e| {
                    (
                        e.pc as usize,
                        e.outcome as u8,
                        e.count,
                        e.first.expect("complete coverage"),
                    )
                })
                .collect(),
        });
    }
    let mut sites: BTreeMap<usize, u32> = module
        .instructions
        .iter()
        .filter(|i| !matches!(i.op, Op::Block | Op::End))
        .map(|i| (i.offset, 0))
        .collect();
    let mut outcomes: BTreeMap<(usize, u8), (u32, u16)> = BTreeMap::new();
    for i in &module.instructions {
        match i.op {
            Op::BrIf(_) => {
                outcomes.insert((i.offset, 1), (0, 0));
                outcomes.insert((i.offset, 2), (0, 0));
            }
            Op::Br(_) => {
                outcomes.insert((i.offset, 1), (0, 0));
            }
            _ => (),
        }
    }
    let mut paths = BTreeSet::new();
    let mut hash = Sha256::new();
    let mut size = 0;
    let mut offset = 0;
    let stream = witnesses.as_ref().and_then(|w| w.streams[4]);
    for k in 0..=u16::MAX {
        let expected = evaluate(contract, k).map_err(core)?;
        let t = mapped_run(module, stages[3], &cuts, k)?;
        if t.result[..3] != expected.map(u32::from) {
            return Err(fail("binary.contract", "binary contract mismatch").at(k));
        }
        let mut path = Vec::new();
        for c in &t.control {
            if let Some(n) = sites.get_mut(&c.offset) {
                *n += 1;
            }
            if let Some((n, first)) = outcomes.get_mut(&(c.offset, c.outcome)) {
                if *n == 0 {
                    *first = k;
                }
                *n += 1;
                path.push((c.offset, c.outcome));
            }
        }
        paths.insert(path);
        let record = binary_record(k, &t);
        size += record.len();
        hash.update(&record);
        match_record(stream, &mut offset, &record, "binary", k)?;
        if let Some(s) = sink.as_mut() {
            s(4, &record)?;
        }
    }
    if let Some((pc, _)) = sites.iter().find(|(_, n)| **n == 0) {
        return Err(fail("binary.dead-site", format!("unreachable instruction {pc}")).offset(*pc));
    }
    if let Some(((pc, outcome), _)) = outcomes.iter().find(|(_, v)| v.0 == 0) {
        return Err(fail(
            "binary.dead-outcome",
            format!("unreachable outcome {outcome}"),
        )
        .offset(*pc));
    }
    if stream.is_some_and(|s| s.len() != offset) {
        return Err(fail("witness.trailing", "binary"));
    }
    reports.push(StageReport {
        stage: "binary".into(),
        subject_sha256: digest(module.bytes()),
        inputs: 65536,
        paths: paths.len(),
        stream_bytes: size,
        stream_sha256: format!("{:x}", hash.finalize()),
        sites: sites.into_iter().collect(),
        outcomes: outcomes
            .into_iter()
            .map(|((pc, o), (n, k))| (pc, o, n, k))
            .collect(),
    });
    Ok(Evidence {
        format: "trame.w1-replay/1".into(),
        stages: reports,
    })
}
fn to_core(e: Error) -> trame_checker_core::Diagnostic {
    trame_checker_core::Diagnostic {
        status: trame_checker_core::Status::Reject,
        code: "w1.witness",
        detail: e.to_string(),
        input: e.input,
    }
}
