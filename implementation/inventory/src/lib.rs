//! Stage-specific finite ledgers. All executable semantics come from the independent checker.
#![forbid(unsafe_code)]
pub mod component;
pub mod transport;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use trame_checker_core::{self as core, CheckedCode, Contract, Outcome, Step, Trace};

pub const STAGES: [&str; 5] = ["source", "preopt", "postopt", "target", "binary"];
pub const CIRCUIT: &str = "UM16 virtual instruction semantics only";
pub const FAULTS: &str = "Healthy UM16 model without fault inputs";
pub const MAX_STREAM: usize = 65536 * (9 + 2 * 64);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Reject,
    Unresolved,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub status: Status,
    pub code: String,
    pub detail: String,
    pub stage: Option<String>,
    pub input: Option<u16>,
    pub duplicates: Box<[u16]>,
    pub missing: Box<[u16]>,
}
pub type Result<T> = std::result::Result<T, Finding>;
pub fn failure(code: &str, detail: impl Into<String>) -> Finding {
    Finding {
        status: Status::Reject,
        code: code.into(),
        detail: detail.into(),
        stage: None,
        input: None,
        duplicates: Box::default(),
        missing: Box::default(),
    }
}
pub fn pending(code: &str, detail: impl Into<String>) -> Finding {
    let mut f = failure(code, detail);
    f.status = Status::Unresolved;
    f
}
fn located(mut f: Finding, stage: &str, k: Option<u16>) -> Finding {
    f.stage = Some(stage.into());
    if k.is_some() {
        f.input = k
    }
    f
}
impl From<core::Diagnostic> for Finding {
    fn from(d: core::Diagnostic) -> Self {
        let mut f = failure(d.code, d.detail);
        f.status = match d.status {
            core::Status::Reject => Status::Reject,
            core::Status::Unresolved => Status::Unresolved,
        };
        f.input = d.input;
        f
    }
}
impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}
impl std::error::Error for Finding {}
fn id(s: &str) -> bool {
    (1..=96).contains(&s.len())
        && s.bytes().enumerate().all(|(i, b)| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || (i > 0 && matches!(b, b'.' | b'_' | b'-'))
        })
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    pub name: String,
    pub bytes: u32,
    pub sha256: String,
}
impl Artifact {
    pub fn validate(&self) -> Result<()> {
        if !id(&self.name)
            || self.bytes > i32::MAX as u32
            || self.sha256.len() != 64
            || !self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
        {
            return Err(failure(
                "binding.shape",
                "invalid role-local name, byte count or lowercase SHA-256",
            ));
        }
        Ok(())
    }
    pub fn of(name: &str, bytes: &[u8]) -> Result<Self> {
        if !id(name) || bytes.len() > i32::MAX as usize {
            return Err(failure("binding.shape", "invalid artifact name or length"));
        }
        Ok(Self {
            name: name.into(),
            bytes: bytes.len() as u32,
            sha256: format!("{:x}", Sha256::digest(bytes)),
        })
    }
    pub fn verify(&self, role: &str, bytes: &[u8]) -> Result<()> {
        self.validate()?;
        if self.name != role || self != &Self::of(role, bytes)? {
            return Err(failure(
                "binding.mismatch",
                format!("exact role/length/digest mismatch for {role}"),
            ));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Disposition {
    pub name: String,
    pub artifact: Option<Artifact>,
    pub exclusion: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bindings {
    pub format: String,
    pub run: String,
    pub model: String,
    pub contract: Artifact,
    pub independent: Artifact,
    pub stages: Vec<Disposition>,
}
impl Bindings {
    pub fn validate(&self) -> Result<()> {
        if self.format != "trame.inventory-inputs/1" || self.model != "UM16/1" {
            return Err(pending(
                "binding.profile",
                "unsupported inventory framing or machine model",
            ));
        }
        if !id(&self.run) || self.stages.len() != 7 {
            return Err(failure("binding.inventory", "invalid run or stage count"));
        }
        self.contract.validate()?;
        self.independent.validate()?;
        if self.contract.name != "contract" || self.independent.name != "independent" {
            return Err(failure(
                "binding.role",
                "contract and independent references must use their exact role names",
            ));
        }
        for (i, s) in self.stages.iter().enumerate() {
            if let Some(artifact) = &s.artifact {
                artifact.validate()?;
            }
            let expected = if i < 5 {
                STAGES[i]
            } else if i == 5 {
                "circuit"
            } else {
                "faults"
            };
            if s.name != expected {
                return Err(failure(
                    "binding.order",
                    format!("expected stage {expected} at index {i}"),
                ));
            }
            if i < 5 {
                if s.artifact.as_ref().is_none_or(|a| a.name != expected) || s.exclusion.is_some() {
                    return Err(failure(
                        "binding.stage",
                        "M1 execution stage must have its exact role and no exclusion",
                    ));
                }
            } else if s.artifact.is_some()
                || s.exclusion.as_deref() != Some(if i == 5 { CIRCUIT } else { FAULTS })
            {
                return Err(failure(
                    "binding.exclusion",
                    format!("invalid {expected} exclusion"),
                ));
            }
        }
        Ok(())
    }
}
/// Exact bound copy, never a worker-controlled path or cached decoded subject.
#[derive(Debug, Clone)]
pub struct Subject {
    reference: Artifact,
    raw: Vec<u8>,
    code: CheckedCode,
}
impl Subject {
    pub fn read(stage: &str, reference: &Artifact, raw: &[u8]) -> Result<Self> {
        reference.verify(stage, raw)?;
        let code = if stage == "binary" {
            core::decode(raw)
        } else if STAGES[..4].contains(&stage) {
            core::parse_program(raw)
        } else {
            return Err(failure("stage.name", "unknown execution stage"));
        }
        .map_err(|e| located(e.into(), stage, None))?;
        Ok(Self {
            reference: reference.clone(),
            raw: raw.to_vec(),
            code,
        })
    }
    pub fn reference(&self) -> &Artifact {
        &self.reference
    }
    pub fn bytes(&self) -> &[u8] {
        &self.raw
    }
    pub fn code(&self) -> &CheckedCode {
        &self.code
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StageResult {
    pub stage: String,
    pub inputs: u32,
    pub instructions: usize,
    pub paths: usize,
    pub max_ticks: u8,
    pub edges: Vec<Edge>,
    pub replay: Artifact,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Edge {
    pub pc: u8,
    pub to: u8,
    pub kind: String,
    pub count: u32,
    pub first: Option<u16>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PathEvidence {
    pub steps: Vec<[u8; 2]>,
    pub count: u32,
    pub first: u16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Terminal {
    pub pc: u8,
    pub count: u32,
    pub first: Option<u16>,
}
#[derive(Debug, Clone, Serialize)]
pub struct StageEvidence {
    pub subject: Artifact,
    pub executed_paths: Vec<PathEvidence>,
    pub sites: Vec<u32>,
    pub terminals: Vec<Terminal>,
    pub bitmap_bytes: usize,
}
struct Completion {
    bits: Box<[u8; 8192]>,
    count: u32,
    duplicates: BTreeSet<u16>,
}
impl Completion {
    fn new() -> Self {
        Self {
            bits: Box::new([0; 8192]),
            count: 0,
            duplicates: BTreeSet::new(),
        }
    }
    fn contains(&self, k: u16) -> bool {
        self.bits[usize::from(k) / 8] & (1 << (k % 8)) != 0
    }
    fn mark(&mut self, k: u16) -> bool {
        if self.contains(k) {
            self.duplicates.insert(k);
            false
        } else {
            self.bits[usize::from(k) / 8] |= 1 << (k % 8);
            self.count += 1;
            true
        }
    }
    fn missing(&self) -> Vec<u16> {
        (0..=u16::MAX).filter(|k| !self.contains(*k)).collect()
    }
}
/// A ledger is permanently tied to one immutable stage subject and contract.
/// Every submitted trace is independently recomputed before its completion bit.
pub struct StageLedger {
    stage: String,
    subject: Subject,
    contract: Contract,
    completion: Completion,
    edges: Vec<Edge>,
    sites: Vec<u32>,
    terminals: Vec<Terminal>,
    paths: BTreeMap<Vec<Step>, (u32, u16)>,
    max_ticks: u8,
    violation: Option<Finding>,
}
fn kind(o: Outcome) -> &'static str {
    match o {
        Outcome::Next => "next",
        Outcome::Zero => "zero",
        Outcome::Nonzero => "nonzero",
        Outcome::Jump => "jump",
        Outcome::Ret => "ret",
    }
}
impl StageLedger {
    pub fn new(stage: &str, subject: Subject, contract: &Contract) -> Result<Self> {
        if subject.reference.name != stage {
            return Err(failure(
                "ledger.subject",
                "subject belongs to a different stage",
            ));
        }
        let mut edges = Vec::new();
        let mut terminals = Vec::new();
        let n = subject.code.instructions().len();
        for (pc, i) in subject.code.instructions().iter().enumerate() {
            let [op, _, _, _] = i.fields();
            let mut push = |to, tag: Outcome| {
                edges.push(Edge {
                    pc: pc as u8,
                    to,
                    kind: kind(tag).into(),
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
                18 => terminals.push(Terminal {
                    pc: pc as u8,
                    count: 0,
                    first: None,
                }),
                _ => push(pc as u8 + 1, Outcome::Next),
            }
        }
        Ok(Self {
            stage: stage.into(),
            subject,
            contract: contract.clone(),
            completion: Completion::new(),
            edges,
            sites: vec![0; n],
            terminals,
            paths: BTreeMap::new(),
            max_ticks: 0,
            violation: None,
        })
    }
    pub fn record(&mut self, k: u16, submitted: &Trace) -> Result<()> {
        if let Some(f) = &self.violation {
            return Err(f.clone());
        }
        let result = self.record_checked(k, submitted);
        if let Err(f) = &result
            && f.code != "completion.duplicate"
        {
            self.violation = Some(f.clone());
        }
        result
    }
    fn record_checked(&mut self, k: u16, submitted: &Trace) -> Result<()> {
        let actual = core::trace(&self.subject.code, k);
        if submitted != &actual {
            return Err(located(
                failure(
                    "trace.mismatch",
                    "submitted observation/steps differ from independent replay",
                ),
                &self.stage,
                Some(k),
            ));
        }
        let expected = core::evaluate(&self.contract, k)
            .map_err(|e| located(e.into(), &self.stage, Some(k)))?;
        if actual.result != expected || actual.ticks() > self.contract.max_ticks() {
            return Err(located(
                failure(
                    "trace.contract",
                    format!(
                        "expected {expected:?} in at most {} ticks; observed {:?} in {}",
                        self.contract.max_ticks(),
                        actual.result,
                        actual.ticks()
                    ),
                ),
                &self.stage,
                Some(k),
            ));
        }
        if !self.completion.mark(k) {
            return Err(located(
                failure("completion.duplicate", "input was already completed"),
                &self.stage,
                Some(k),
            ));
        } // retain duplicates for a joint duplicate/missing diagnosis
        self.max_ticks = self.max_ticks.max(actual.ticks());
        for s in &actual.steps {
            self.sites[s.pc as usize] += 1;
            if s.outcome == Outcome::Ret {
                let t = self
                    .terminals
                    .iter_mut()
                    .find(|t| t.pc == s.pc)
                    .expect("derived terminal");
                t.count += 1;
                t.first = Some(t.first.map_or(k, |old| old.min(k)))
            } else {
                let e = self
                    .edges
                    .iter_mut()
                    .find(|e| e.pc == s.pc && e.kind == kind(s.outcome))
                    .expect("derived edge");
                e.count += 1;
                e.first = Some(e.first.map_or(k, |old| old.min(k)))
            }
        }
        let p = self.paths.entry(actual.steps).or_insert((0, k));
        p.0 += 1;
        p.1 = p.1.min(k);
        Ok(())
    }
    pub fn finish(self, stream: &[u8]) -> Result<(StageResult, StageEvidence)> {
        if let Some(f) = self.violation {
            return Err(f);
        }
        let missing = self.completion.missing();
        if !missing.is_empty() || !self.completion.duplicates.is_empty() {
            let mut f = located(
                failure(
                    "completion.domain",
                    "duplicate and/or missing input; supplied evidence does not close the domain",
                ),
                &self.stage,
                missing.first().copied(),
            );
            f.duplicates = self.completion.duplicates.into_iter().collect();
            f.missing = missing.into_boxed_slice();
            return Err(f);
        }
        if let Some(pc) = self.sites.iter().position(|n| *n == 0) {
            return Err(located(
                failure(
                    "coverage.site",
                    format!("unreachable site {pc}; remove and recheck"),
                ),
                &self.stage,
                None,
            ));
        }
        if let Some(e) = self.edges.iter().find(|e| e.count == 0) {
            return Err(located(
                failure(
                    "coverage.outcome",
                    format!("unreachable {} at PC {}; remove and recheck", e.kind, e.pc),
                ),
                &self.stage,
                None,
            ));
        }
        if let Some(t) = self.terminals.iter().find(|t| t.count == 0) {
            return Err(located(
                failure(
                    "coverage.terminal",
                    format!("unreachable terminal {}", t.pc),
                ),
                &self.stage,
                None,
            ));
        }
        core::check_stream(&self.contract, &self.subject.code, stream)
            .map_err(|e| located(e.into(), &self.stage, None))?;
        let replay = Artifact::of(&format!("{}-stream", self.stage), stream)?;
        let result = StageResult {
            stage: self.stage,
            inputs: self.completion.count,
            instructions: self.sites.len(),
            paths: self.paths.len(),
            max_ticks: self.max_ticks,
            edges: self.edges,
            replay,
        };
        let evidence = StageEvidence {
            subject: self.subject.reference,
            executed_paths: self
                .paths
                .into_iter()
                .map(|(steps, (count, first))| PathEvidence {
                    steps: steps.into_iter().map(|s| [s.pc, s.outcome as u8]).collect(),
                    count,
                    first,
                })
                .collect(),
            sites: self.sites,
            terminals: self.terminals,
            bitmap_bytes: 8192,
        };
        Ok((result, evidence))
    }
}
/// Validate submitted stream records with a duplicate-resistant stage ledger.
/// All records are consumed before completion errors, so A31 reports both facts.
pub fn validate_stream(
    subject: Subject,
    contract: &Contract,
    stream: &[u8],
) -> Result<(StageResult, StageEvidence)> {
    if stream.len() > MAX_STREAM {
        return Err(pending(
            "stream.limit",
            "replay exceeds maximum complete UM16 stream size",
        ));
    }
    let stage = subject.reference.name.clone();
    let mut ledger = StageLedger::new(&stage, subject, contract)?;
    let mut offset = 0;
    while offset < stream.len() {
        let head = stream.get(offset..offset + 9).ok_or_else(|| {
            located(
                failure("stream.truncated", "truncated record header"),
                &stage,
                None,
            )
        })?;
        let k = u16::from_le_bytes([head[0], head[1]]);
        let ticks = head[8] as usize;
        if !(1..=64).contains(&ticks) {
            return Err(located(
                failure("stream.ticks", "ticks outside 1..64"),
                &stage,
                Some(k),
            ));
        }
        let pairs = stream
            .get(offset + 9..offset + 9 + 2 * ticks)
            .ok_or_else(|| {
                located(
                    failure("stream.truncated", "truncated step sequence"),
                    &stage,
                    Some(k),
                )
            })?;
        let mut steps = Vec::new();
        for pair in pairs.as_chunks::<2>().0 {
            let outcome = match pair[1] {
                0 => Outcome::Next,
                1 => Outcome::Zero,
                2 => Outcome::Nonzero,
                3 => Outcome::Jump,
                4 => Outcome::Ret,
                _ => {
                    return Err(located(
                        failure("stream.tag", "unknown outcome tag"),
                        &stage,
                        Some(k),
                    ));
                }
            };
            steps.push(Step {
                pc: pair[0],
                outcome,
            })
        }
        let result = [
            u16::from_le_bytes([head[2], head[3]]),
            u16::from_le_bytes([head[4], head[5]]),
            u16::from_le_bytes([head[6], head[7]]),
        ];
        if let Err(f) = ledger.record(k, &Trace { result, steps })
            && f.code != "completion.duplicate"
        {
            return Err(f);
        }
        offset += 9 + 2 * ticks;
    }
    ledger.finish(stream)
}
/// A checked collection, with no release, authentication or publication authority.
pub struct Verified {
    bindings: Bindings,
    contract: Contract,
    independent: Contract,
    subjects: Vec<Subject>,
    results: Vec<StageResult>,
    evidence: Vec<StageEvidence>,
    streams: Vec<Vec<u8>>,
}
impl Verified {
    pub fn contract(&self) -> &Contract {
        &self.contract
    }
    pub fn independent(&self) -> &Contract {
        &self.independent
    }
    pub fn bindings(&self) -> &Bindings {
        &self.bindings
    }
    pub fn subjects(&self) -> &[Subject] {
        &self.subjects
    }
    pub fn stages(&self) -> &[StageResult] {
        &self.results
    }
    pub fn evidence(&self) -> &[StageEvidence] {
        &self.evidence
    }
    pub fn stream(&self, stage: &str) -> Result<&[u8]> {
        let i = STAGES
            .iter()
            .position(|s| *s == stage)
            .ok_or_else(|| failure("stage.name", "unknown stage"))?;
        Ok(&self.streams[i])
    }
}
/// Inputs are contract, independent translation, source/preopt/postopt/target/binary.
pub fn verify(bindings: &Bindings, raw: &[Vec<u8>; 7]) -> Result<Verified> {
    bindings.validate()?;
    bindings.contract.verify("contract", &raw[0])?;
    bindings.independent.verify("independent", &raw[1])?;
    let contract = core::parse_contract(&raw[0]).map_err(Finding::from)?;
    let independent = core::parse_contract(&raw[1]).map_err(Finding::from)?;
    core::compare_contracts(&contract, &independent).map_err(Finding::from)?;
    let mut subjects = Vec::new();
    for i in 0..5 {
        subjects.push(Subject::read(
            STAGES[i],
            bindings.stages[i].artifact.as_ref().expect("validated"),
            &raw[i + 2],
        )?)
    }
    for i in 1..5 {
        if subjects[i].code.instructions() != subjects[0].code.instructions() {
            return Err(located(
                failure(
                    "stage.identity",
                    "M1 instruction sequence differs from source; no verified refinement mapping",
                ),
                STAGES[i],
                None,
            ));
        }
    }
    let mut streams = Vec::new();
    let mut results = Vec::new();
    let mut evidence = Vec::new();
    for (i, subject) in subjects.iter().enumerate() {
        let mut ledger = StageLedger::new(STAGES[i], subject.clone(), &contract)?;
        let mut stream = Vec::new();
        for k in 0..=u16::MAX {
            let t = core::trace(&subject.code, k);
            if i > 0 {
                let prior = core::trace(&subjects[i - 1].code, k);
                if prior != t {
                    return Err(located(
                        failure(
                            "stage.correspondence",
                            "logical trace, result or ticks differ",
                        ),
                        STAGES[i],
                        Some(k),
                    ));
                }
            }
            ledger.record(k, &t)?;
            stream.extend(t.record(k))
        }
        let (result, ev) = ledger.finish(&stream)?;
        results.push(result);
        evidence.push(ev);
        streams.push(stream);
    }
    Ok(Verified {
        bindings: bindings.clone(),
        contract,
        independent,
        subjects,
        results,
        evidence,
        streams,
    })
}
#[cfg(test)]
mod tests;
