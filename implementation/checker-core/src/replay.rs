use crate::{CheckedCode, Contract, Outcome, Result, Step, Trace, evaluate, invalid, trace};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub pc: u8,
    pub to: u8,
    pub outcome: Outcome,
    pub count: u32,
    pub first: Option<u16>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    pub inputs: u32,
    pub instructions: usize,
    pub max_ticks: u8,
    pub paths: BTreeMap<Vec<Step>, u32>,
    pub edges: Vec<Edge>,
    pub sites: Vec<u32>,
    pub returns: BTreeMap<u8, u32>,
    pub stream_bytes: u64,
    pub stream_sha256: String,
}
impl Replay {
    pub fn require_coverage(&self) -> Result<()> {
        if let Some(pc) = self.sites.iter().position(|n| *n == 0) {
            return Err(invalid("coverage.site", format!("unreachable PC {pc}")));
        }
        if let Some(e) = self.edges.iter().find(|e| e.count == 0) {
            return Err(invalid(
                "coverage.outcome",
                format!("unreachable {:?} at PC {}", e.outcome, e.pc),
            ));
        }
        Ok(())
    }
}
fn inventory(code: &CheckedCode) -> Replay {
    let mut edges = Vec::new();
    for (pc, i) in code.instructions().iter().enumerate() {
        let [op, _, _, _] = i.fields();
        let mut push = |to, outcome| {
            edges.push(Edge {
                pc: pc as u8,
                to,
                outcome,
                count: 0,
                first: None,
            })
        };
        match op {
            16 => {
                push(i.target() as u8, Outcome::Zero);
                push(pc as u8 + 1, Outcome::Nonzero)
            }
            17 => push(i.target() as u8, Outcome::Jump),
            18 => (),
            _ => push(pc as u8 + 1, Outcome::Next),
        }
    }
    Replay {
        inputs: 0,
        instructions: code.instructions().len(),
        max_ticks: 0,
        paths: BTreeMap::new(),
        edges,
        sites: vec![0; code.instructions().len()],
        returns: BTreeMap::new(),
        stream_bytes: 0,
        stream_sha256: String::new(),
    }
}
/// Replay all 65536 inputs, streaming checker-owned records to a fallible consumer.
/// The consumer cannot mark completion or replace a trace. This reports missing
/// coverage; `check_finite` additionally requires coverage to be complete.
pub fn replay_with(
    mut visit: impl FnMut(u16, &Trace) -> Result<()>,
    code: &CheckedCode,
    contract: Option<&Contract>,
) -> Result<Replay> {
    let mut report = inventory(code);
    let mut hash = Sha256::new();
    for k in 0..=u16::MAX {
        let t = trace(code, k);
        if let Some(c) = contract {
            let expected = evaluate(c, k)?;
            if t.result != expected {
                return Err(invalid(
                    "replay.result",
                    format!("expected {expected:?}, observed {:?}", t.result),
                )
                .at(k));
            }
            if t.ticks() > c.max_ticks() {
                return Err(invalid(
                    "replay.ticks",
                    format!("{} ticks exceeds {}", t.ticks(), c.max_ticks()),
                )
                .at(k));
            }
        }
        visit(k, &t)?;
        report.inputs += 1;
        report.max_ticks = report.max_ticks.max(t.ticks());
        for s in &t.steps {
            report.sites[usize::from(s.pc)] += 1;
            if s.outcome == Outcome::Ret {
                *report.returns.entry(s.pc).or_default() += 1
            } else {
                let edge = report
                    .edges
                    .iter_mut()
                    .find(|e| e.pc == s.pc && e.outcome == s.outcome)
                    .expect("derived edge");
                edge.count += 1;
                edge.first.get_or_insert(k);
            }
        }
        let bytes = t.record(k);
        report.stream_bytes += bytes.len() as u64;
        hash.update(&bytes);
        *report.paths.entry(t.steps).or_default() += 1;
    }
    report.stream_sha256 = format!("{:x}", hash.finalize());
    Ok(report)
}
pub fn replay(code: &CheckedCode) -> Replay {
    replay_with(|_, _| Ok(()), code, None).expect("checked deterministic code")
}
pub fn check_finite(contract: &Contract, code: &CheckedCode) -> Result<Replay> {
    let r = replay_with(|_, _| Ok(()), code, Some(contract))?;
    r.require_coverage()?;
    Ok(r)
}
/// Compare each byte against independently regenerated traces in ascending input
/// order. Duplicates, omissions, forged tags, truncation and trailing data reject.
pub fn check_stream(contract: &Contract, code: &CheckedCode, stream: &[u8]) -> Result<Replay> {
    let mut offset = 0;
    let r = replay_with(
        |k, t| {
            let bytes = t.record(k);
            let end = offset + bytes.len();
            if stream.get(offset..end) != Some(bytes.as_slice()) {
                return Err(invalid(
                    "stream.record",
                    format!("incorrect, duplicate, missing or truncated record at offset {offset}"),
                )
                .at(k));
            }
            offset = end;
            Ok(())
        },
        code,
        Some(contract),
    )?;
    if offset != stream.len() {
        return Err(invalid("stream.trailing", "trailing replay data"));
    }
    r.require_coverage()?;
    Ok(r)
}
