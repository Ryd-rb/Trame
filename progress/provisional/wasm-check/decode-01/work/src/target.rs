use crate::replay::{binary_record, digest, mapped_run, match_record};
use crate::{Evidence, Instruction, Module, Op, Result, StageReport, Witnesses, fail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use trame_checker_core::{CheckedCode, Contract, evaluate, replay_with, trace};
fn core_error(e: trame_checker_core::Diagnostic) -> crate::Error {
    crate::Error {
        code: e.code.into(),
        detail: e.detail,
        input: e.input,
        offset: None,
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
enum WireOp {
    Block,
    End,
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
    Return,
    Const(i32),
    Get(u8),
    Set(u8),
    Br(u8),
    BrIf(u8),
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct WireTarget {
    format: String,
    profile: String,
    parameter: String,
    locals: u8,
    results: u8,
    ops: Vec<WireOp>,
}
pub struct Target {
    module: Module,
}
impl Target {
    pub fn module(&self) -> &Module {
        &self.module
    }
}
fn closed<T: for<'a> Deserialize<'a> + Serialize>(raw: &[u8]) -> Result<T> {
    if raw.len() > 4 * 1024 * 1024 {
        return Err(fail("target.limit", "JSON exceeds 4 MiB"));
    }
    let t: T = serde_json::from_slice(raw).map_err(|e| fail("target.json", e.to_string()))?;
    let v: serde_json::Value =
        serde_json::from_slice(raw).map_err(|e| fail("target.json", e.to_string()))?;
    if serde_json::to_value(&t).expect("closed serialization") != v {
        return Err(fail("target.shape", "explicit closed objects required"));
    }
    Ok(t)
}
pub fn parse_target(raw: &[u8]) -> Result<Target> {
    let t: WireTarget = closed(raw)?;
    if t.format != "trame.w1-target/1"
        || t.profile != "web-um16/1"
        || t.parameter != "i32-u16"
        || t.locals != 16
        || t.results != 4
    {
        return Err(fail("target.abi", "wrong target format/profile/ABI"));
    }
    let ops = t
        .ops
        .into_iter()
        .enumerate()
        .map(|(offset, op)| Instruction {
            offset,
            op: match op {
                WireOp::Block => Op::Block,
                WireOp::End => Op::End,
                WireOp::Add => Op::Add,
                WireOp::Sub => Op::Sub,
                WireOp::Mul => Op::Mul,
                WireOp::Eq => Op::Eq,
                WireOp::Eqz => Op::Eqz,
                WireOp::LtU => Op::Lt,
                WireOp::LeU => Op::Le,
                WireOp::And => Op::And,
                WireOp::Or => Op::Or,
                WireOp::Xor => Op::Xor,
                WireOp::Shl => Op::Shl,
                WireOp::ShrU => Op::Shr,
                WireOp::Return => Op::Return,
                WireOp::Const(n) => Op::Const(n as u32),
                WireOp::Get(n) => Op::Get(n.into()),
                WireOp::Set(n) => Op::Set(n.into()),
                WireOp::Br(n) => Op::Br(n.into()),
                WireOp::BrIf(n) => Op::BrIf(n.into()),
            },
            target: None,
            target_height: 0,
        })
        .collect();
    Ok(Target {
        module: Module {
            bytes: raw.to_vec(),
            instructions: crate::decode::validate_ops(ops)?,
        },
    })
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub name: String,
    pub bytes: u32,
    pub sha256: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BindingCut {
    pub pc: usize,
    pub target_start: usize,
    pub target_end: usize,
    pub binary_start: usize,
    pub binary_end: usize,
    pub tick_delta: u8,
    pub successors: Vec<(String, Option<usize>)>,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BindingMap {
    pub format: String,
    pub profile: String,
    pub source: Artifact,
    pub preopt: Artifact,
    pub postopt: Artifact,
    pub target: Artifact,
    pub binary: Artifact,
    pub cuts: Vec<BindingCut>,
    pub register_locals: Vec<u8>,
    pub tick_local: u8,
    pub administrative_ops: Vec<usize>,
}
pub fn parse_binding_map(raw: &[u8]) -> Result<BindingMap> {
    closed(raw)
}
pub struct BoundInput<'a> {
    pub stages: [&'a CheckedCode; 3],
    pub contract: &'a Contract,
    pub target: &'a Target,
    pub binary: &'a Module,
    pub map: &'a BindingMap,
}
fn bind(a: &Artifact, name: &str, raw: &[u8]) -> Result<()> {
    if a.name != name || a.bytes as usize != raw.len() || a.sha256 != digest(raw) {
        return Err(fail(
            "binding.identity",
            format!("{name} exact bytes differ"),
        ));
    }
    Ok(())
}
fn maps(input: &BoundInput<'_>) -> Result<(BTreeMap<usize, usize>, BTreeMap<usize, usize>)> {
    let m = input.map;
    let target = input.target.module();
    let binary = input.binary;
    if m.format != "trame.w1-map/1"
        || m.profile != "web-um16/1"
        || m.register_locals != (0..16).collect::<Vec<_>>()
        || m.tick_local != 16
    {
        return Err(fail(
            "binding.profile",
            "map format/profile/local assignment differs",
        ));
    }
    for (a, name, raw) in [
        (&m.source, "source", input.stages[0].raw()),
        (&m.preopt, "preopt", input.stages[1].raw()),
        (&m.postopt, "postopt", input.stages[2].raw()),
        (&m.target, "target", target.bytes()),
        (&m.binary, "binary", binary.bytes()),
    ] {
        bind(a, name, raw)?;
    }
    if target.instructions.len() != binary.instructions.len()
        || target
            .instructions
            .iter()
            .zip(&binary.instructions)
            .any(|(a, b)| a.op != b.op)
    {
        return Err(fail(
            "binding.operations",
            "target operations differ from independently decoded binary",
        ));
    }
    let source = input.stages[2];
    if input
        .stages
        .iter()
        .any(|stage| stage.instructions() != input.stages[0].instructions())
    {
        return Err(fail(
            "binding.source-refinement",
            "nonidentity source optimization needs an independently checked mapping",
        ));
    }
    if m.cuts.len() != source.instructions().len() {
        return Err(fail(
            "binding.cuts",
            "one cut per source instruction required",
        ));
    }
    let n = target.instructions.len();
    let admin: Vec<usize> = target
        .instructions
        .iter()
        .enumerate()
        .filter(|(_, i)| matches!(i.op, Op::Block | Op::End))
        .map(|(n, _)| n)
        .collect();
    if m.administrative_ops != admin {
        return Err(fail(
            "binding.administrative",
            "structural operation inventory differs",
        ));
    }
    let mut assigned = vec![false; n];
    for i in &admin {
        assigned[*i] = true;
    }
    let mut target_cuts = BTreeMap::new();
    let mut binary_cuts = BTreeMap::new();
    for (pc, c) in m.cuts.iter().enumerate() {
        if c.pc != pc
            || c.tick_delta != 1
            || c.target_start >= c.target_end
            || c.target_end >= n
            || c.binary_start != binary.instructions[c.target_start.min(n - 1)].offset
            || c.binary_end != binary.instructions[c.target_end.min(n - 1)].offset
        {
            return Err(fail(
                "binding.interval",
                format!("invalid interval at PC {pc}"),
            ));
        }
        for done in assigned
            .get_mut(c.target_start..c.target_end)
            .ok_or_else(|| fail("binding.interval", "target interval outside body"))?
        {
            if *done {
                return Err(fail(
                    "binding.overlap",
                    "cut overlaps another cut or structural operation",
                ));
            }
            *done = true;
        }
        let i = source.instructions()[pc];
        let expected: Vec<(String, Option<usize>)> = match i.fields()[0] {
            16 => vec![
                ("zero".into(), Some(i.target() as usize)),
                ("nonzero".into(), Some(pc + 1)),
            ],
            17 => vec![("jump".into(), Some(i.target() as usize))],
            18 => vec![("return".into(), None)],
            _ => vec![("next".into(), Some(pc + 1))],
        };
        if c.successors != expected {
            return Err(fail(
                "binding.successors",
                format!("source successors differ at PC {pc}"),
            ));
        }
        target_cuts.insert(c.target_start, pc);
        binary_cuts.insert(c.binary_start, pc);
    }
    if assigned.contains(&false) {
        return Err(fail(
            "binding.omission",
            "target operation not accounted for",
        ));
    }
    Ok((target_cuts, binary_cuts))
}
pub fn check_bound(input: BoundInput<'_>, witnesses: Witnesses<'_>) -> Result<Evidence> {
    if witnesses.streams.iter().any(Option::is_none) {
        return Err(fail(
            "witness.missing",
            "all five actual stage streams required",
        ));
    }
    replay(input, Some(witnesses), &mut |_, _| Ok(()))
}
pub fn generate_bound_witnesses(
    input: BoundInput<'_>,
    mut sink: impl FnMut(usize, &[u8]) -> Result<()>,
) -> Result<Evidence> {
    replay(input, None, &mut sink)
}
fn replay(
    input: BoundInput<'_>,
    w: Option<Witnesses<'_>>,
    sink: &mut dyn FnMut(usize, &[u8]) -> Result<()>,
) -> Result<Evidence> {
    let (tc, bc) = maps(&input)?;
    let mut stages = Vec::new();
    for (index, code) in input.stages.iter().enumerate() {
        let name = ["source", "preopt", "postopt"][index];
        let stream = w.as_ref().and_then(|w| w.streams[index]);
        let mut at = 0;
        let mut size = 0;
        let mut failure = None;
        let r = replay_with(
            |k, t| {
                let result = (|| {
                    if index > 0 && *t != trace(input.stages[index - 1], k) {
                        return Err(fail("stage.trace", name).at(k));
                    }
                    let record = t.record(k);
                    size += record.len();
                    match_record(stream, &mut at, &record, name, k)?;
                    sink(index, &record)
                })();
                if let Err(e) = result {
                    failure = Some(e);
                    return Err(trame_checker_core::Diagnostic {
                        status: trame_checker_core::Status::Reject,
                        code: "bound.replay",
                        detail: name.into(),
                        input: Some(k),
                    });
                }
                Ok(())
            },
            code,
            Some(input.contract),
        );
        if let Some(e) = failure {
            return Err(e);
        }
        let r = r.map_err(core_error)?;
        r.require_coverage().map_err(|e| fail(e.code, e.detail))?;
        if stream.is_some_and(|s| s.len() != at) {
            return Err(fail("witness.trailing", name));
        }
        stages.push(StageReport {
            stage: name.into(),
            subject_sha256: digest(code.raw()),
            inputs: r.inputs,
            paths: r.paths.len(),
            stream_bytes: size,
            stream_sha256: r.stream_sha256,
            sites: r.sites.into_iter().enumerate().collect(),
            outcomes: r
                .edges
                .into_iter()
                .map(|e| {
                    (
                        e.pc as usize,
                        e.outcome as u8,
                        e.count,
                        e.first.expect("covered"),
                    )
                })
                .collect(),
        });
    }
    for (index, name, module, cuts) in [
        (3, "target", input.target.module(), tc),
        (4, "binary", input.binary, bc),
    ] {
        let stream = w.as_ref().and_then(|w| w.streams[index]);
        let mut at = 0;
        let mut size = 0;
        let mut hash = Sha256::new();
        let mut paths = BTreeSet::new();
        let mut sites: BTreeMap<usize, u32> = module
            .instructions
            .iter()
            .filter(|i| !matches!(i.op, Op::Block | Op::End))
            .map(|i| (i.offset, 0))
            .collect();
        let mut outcomes: BTreeMap<(usize, u8), (u32, u16)> = BTreeMap::new();
        for i in &module.instructions {
            if matches!(i.op, Op::Br(_) | Op::BrIf(_)) {
                outcomes.insert((i.offset, 1), (0, 0));
                if matches!(i.op, Op::BrIf(_)) {
                    outcomes.insert((i.offset, 2), (0, 0));
                }
            }
        }
        for k in 0..=u16::MAX {
            let t = mapped_run(module, input.stages[2], &cuts, k)?;
            let expected = evaluate(input.contract, k).map_err(|e| fail(e.code, e.detail).at(k))?;
            if t.result[..3] != expected.map(u32::from) {
                return Err(fail("stage.contract", name).at(k));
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
            match_record(stream, &mut at, &record, name, k)?;
            sink(index, &record)?;
        }
        if let Some((pc, _)) = sites.iter().find(|(_, n)| **n == 0) {
            return Err(fail("stage.dead-site", name).offset(*pc));
        }
        if let Some(((pc, _), _)) = outcomes.iter().find(|(_, v)| v.0 == 0) {
            return Err(fail("stage.dead-outcome", name).offset(*pc));
        }
        if stream.is_some_and(|s| s.len() != at) {
            return Err(fail("witness.trailing", name));
        }
        stages.push(StageReport {
            stage: name.into(),
            subject_sha256: digest(module.bytes()),
            inputs: 65536,
            paths: paths.len(),
            stream_bytes: size,
            stream_sha256: format!("{:x}", hash.finalize()),
            sites: sites.into_iter().collect(),
            outcomes: outcomes
                .into_iter()
                .map(|((p, o), (n, k))| (p, o, n, k))
                .collect(),
        });
    }
    Ok(Evidence {
        format: "trame.w1-bound-replay/1".into(),
        stages,
    })
}
