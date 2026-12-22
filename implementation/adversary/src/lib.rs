//! Protected host integration with the separately built independent challenge process.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use std::{ffi::OsStr, time::Duration};
use trame_alignment::Agreement;
use trame_process::{Installed, Limits};
use trame_synthesis::{Candidate, Outcome};
use trame_wire::compact::{Value, value};
use trame_wire::{
    Artifact, Edge, EdgeKind, Instruction, ParsedRecord, StageName, StageResult, parse_attachment,
};

pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unverified subject or challenge evidence: {0}")]
    Invalid(&'static str),
    #[error("challenge unresolved: {0}")]
    Unresolved(String),
    #[error("independent finding: {0:?}")]
    Finding(Box<Finding>),
    #[error(transparent)]
    Alignment(#[from] trame_alignment::Issue),
    #[error(transparent)]
    Wire(#[from] trame_wire::Diagnostic),
    #[error(transparent)]
    Compact(#[from] trame_wire::compact::Error),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub status: String,
    pub code: String,
    pub detail: String,
    pub stage: Option<String>,
    pub input: Option<u16>,
    pub duplicates: Vec<u16>,
    pub missing: Vec<u16>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Response {
    format: String,
    status: String,
    inputs: Option<[Artifact; 3]>,
    value: Option<Value>,
    diagnostics: Vec<Finding>,
}

fn response(raw: &[u8]) -> Result<Response> {
    let record = parse_attachment(raw)?;
    let response: Response = trame_wire::compact::from_value(record.clone())?;
    require(
        trame_wire::compact::to_value(&response)? == record,
        "missing or coerced response field",
    )?;
    require(response.diagnostics.len() <= 1, "surplus diagnostics")?;
    for finding in &response.diagnostics {
        require(
            finding.detail.len() <= 16384
                && finding.code.len() <= 128
                && finding.stage.as_ref().is_none_or(|s| s.len() <= 96)
                && finding.duplicates.len() <= 65536
                && finding.missing.len() <= 65536,
            "diagnostic limit exceeded",
        )?;
    }
    Ok(response)
}

/// This object covers the exact two execution-stage subjects. Admitting the
/// tool, reviewing intent and checking the other stages are separate decisions.
pub struct Challenge {
    raw: Vec<u8>,
    checker: String,
    subjects: [Artifact; 3],
    stages: [StageResult; 2],
}
impl Challenge {
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }
    pub fn stages(&self) -> &[StageResult; 2] {
        &self.stages
    }
    pub fn checker(&self) -> &str {
        &self.checker
    }
    pub fn subjects(&self) -> &[Artifact; 3] {
        &self.subjects
    }
    pub fn require_current(
        &self,
        checker: &Installed,
        contract: &[u8],
        source: &[u8],
        binary: &[u8],
    ) -> Result<()> {
        require(checker.digest() == self.checker, "changed challenger")?;
        for (reference, bytes) in self.subjects.iter().zip([contract, source, binary]) {
            reference.verify(bytes)?;
        }
        Ok(())
    }
}
fn require(ok: bool, reason: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::Invalid(reason))
    }
}

/// Independently computed producer ledgers are used only to detect disagreement
/// with the sealed checker result. Only the child has the checker implementation.
/// The returned pair also drives the later inventory cross-check of all five
/// M1 identity stages with each stage's exact stream binding.
pub fn stage_expectation(candidate: &Candidate, name: &str) -> Result<(StageResult, Value)> {
    let stage = match name {
        "source" => StageName::Source,
        "preopt" => StageName::Preopt,
        "postopt" => StageName::Postopt,
        "target" => StageName::Target,
        "binary" => StageName::Binary,
        _ => return Err(Error::Invalid("unknown M1 execution stage")),
    };
    let raw = if name == "binary" {
        candidate.binary()
    } else {
        candidate.source()
    };
    let subject = Artifact::from_bytes(name, raw)?;
    let vm = trame_vm::Program::from_source(candidate.source())
        .map_err(|_| Error::Invalid("source for coverage"))?;
    let instructions = vm.instructions();
    let coverage = candidate.coverage();
    require(
        coverage.inputs == 65536
            && !instructions.is_empty()
            && instructions.len() <= 64
            && coverage.sites.len() == instructions.len(),
        "incomplete producer coverage",
    )?;
    let mut edges = Vec::new();
    let mut terminals = Vec::new();
    let mut sites = Vec::new();
    for (index, op) in instructions.iter().enumerate() {
        let pc = index as u8;
        sites.push(
            coverage
                .sites
                .get(&pc)
                .ok_or(Error::Invalid("unvisited PC"))?
                .count,
        );
        let hit = |tag| {
            coverage
                .outcomes
                .get(&(pc, tag))
                .ok_or(Error::Invalid("unobserved outcome"))
        };
        let mut edge = |to: u8, kind: EdgeKind, tag: Outcome| -> Result<()> {
            let h = hit(tag)?;
            edges.push(Edge {
                pc,
                to,
                kind,
                count: h.count,
                first: Some(h.first),
            });
            Ok(())
        };
        match op {
            Instruction::Br0(_, target) => {
                edge(*target as u8, EdgeKind::Zero, Outcome::Zero)?;
                edge(pc + 1, EdgeKind::Nonzero, Outcome::Nonzero)?;
            }
            Instruction::Jmp(target) => edge(*target as u8, EdgeKind::Jump, Outcome::Jump)?,
            Instruction::Ret(..) => {
                let h = hit(Outcome::Return)?;
                terminals.push(value!({"pc":pc,"count":h.count,"first":h.first}));
            }
            _ => edge(pc + 1, EdgeKind::Next, Outcome::Next)?,
        }
    }
    let executed = coverage
        .paths
        .iter()
        .map(|(steps, hit)| {
            value!({
                "steps":steps.iter().map(|s|[s.pc,s.outcome as u8]).collect::<Vec<_>>(),
                "count":hit.count,"first":hit.first
            })
        })
        .collect::<Vec<_>>();
    let replay = Artifact::from_bytes(&format!("{name}-stream"), candidate.stream())?;
    let result = StageResult {
        stage,
        inputs: coverage.inputs,
        instructions: instructions.len() as u8,
        paths: executed.len() as u32,
        max_ticks: coverage.max_ticks,
        edges,
        replay,
    };
    Ok((
        result,
        value!({"subject":subject,"executed_paths":executed,"sites":sites,"terminals":terminals,"bitmap_bytes":8192}),
    ))
}

fn inspect(
    checker: &Installed,
    contract: &ParsedRecord,
    candidate: &Candidate,
) -> Result<Challenge> {
    require(
        candidate.contract() == &contract.artifact("contract")?,
        "candidate uses another contract",
    )?;
    let subjects = [
        candidate.contract().clone(),
        Artifact::from_bytes("source", candidate.source())?,
        Artifact::from_bytes("binary", candidate.binary())?,
    ];
    let mut frame = b"TRADV1\0\0".to_vec();
    for bytes in [contract.raw_bytes(), candidate.source(), candidate.binary()] {
        if bytes.len() > trame_jobs::MAX_RECORD {
            return Err(Error::Unresolved("approved challenge size exceeded".into()));
        }
        frame.extend((bytes.len() as u32).to_le_bytes());
        frame.extend(bytes);
    }
    let out = checker
        .run(
            &[OsStr::new("--stdin")],
            &frame,
            Limits {
                deadline: Duration::from_secs(90),
                max_input: 3 * trame_jobs::MAX_RECORD + 20,
                max_stdout: trame_jobs::MAX_RECORD,
                max_stderr: 65536,
            },
        )
        .map_err(|e| Error::Unresolved(e.to_string()))?;
    let raw = out.stdout;
    let response = response(&raw)?;
    require(
        response.format == "trame.adversary-result/1"
            && response.inputs.as_ref() == Some(&subjects),
        "response shape or subject substitution",
    )?;
    match (
        out.code,
        response.status.as_str(),
        response.diagnostics.as_slice(),
    ) {
        (0, "checked", []) => (),
        (4, "reject", [finding]) | (5, "unresolved", [finding])
            if finding.status == response.status && response.value.is_none() =>
        {
            return Err(Error::Finding(Box::new(finding.clone())));
        }
        _ => {
            return Err(Error::Unresolved(
                "inconsistent independent checker response".into(),
            ));
        }
    }
    let (source, source_ledger) = stage_expectation(candidate, "source")?;
    let (binary, binary_ledger) = stage_expectation(candidate, "binary")?;
    let stages = [source, binary];
    let expected = value!({"format":"trame.challenge-result/1","model":"UM16/1","inputs":subjects,
        "stages":stages,"evidence":[source_ledger,binary_ledger]});
    require(
        response.value.as_ref() == Some(&expected),
        "independent stream, path or stage evidence mismatch",
    )?;
    Ok(Challenge {
        raw,
        checker: checker.digest().into(),
        subjects,
        stages,
    })
}
pub fn challenge(
    checker: &Installed,
    agreement: &Agreement,
    candidate: &Candidate,
) -> Result<Challenge> {
    agreement.ensure_current()?;
    let checked = inspect(checker, agreement.contract(), candidate)?;
    agreement.ensure_current()?;
    Ok(checked)
}
/// Offline deterministic replay has no proposal capability. Call only with
/// the closure's actual contract, freshly preflighted stages and exact proof.
pub fn replay(
    checker: &Installed,
    contract: &ParsedRecord,
    candidate: &Candidate,
    submitted: &[u8],
) -> Result<Challenge> {
    let checked = inspect(checker, contract, candidate)?;
    require(
        checked.raw() == submitted,
        "challenge reply changed after checking",
    )?;
    Ok(checked)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_response_refuses_hostile_shapes_and_diagnostics() {
        let good = value!({"format":"trame.adversary-result/1","status":"reject","inputs":null,"value":null,"diagnostics":[]});
        let raw = trame_wire::compact::to_vec(&good).unwrap();
        assert!(response(&raw).is_ok());
        for raw in [
            b"!1 [trame.adversary-result/1 reject ~ ~ []]".as_slice(),
            b"!1 (format trame.adversary-result/1 status reject value ~ diagnostics [])",
            b"!1 (format trame.adversary-result/1 status reject inputs ~ value ~ diagnostics [] extra +)",
            br"!1 (format trame.adversary-result/1 status reject inputs ~ value ~ diagnostics [] '\u{73}tatus' checked)",
            br#"{"format":"trame.adversary-result/1"}"#,
        ] { assert!(response(raw).is_err()); }
        let finding = value!({"status":"reject","code":"test","detail":"x".repeat(16385),"stage":null,"input":null,"duplicates":[],"missing":[]});
        let mut bad = good;
        bad["diagnostics"] = value!([finding]);
        assert!(response(&trame_wire::compact::to_vec(&bad).unwrap()).is_err());
    }
}
