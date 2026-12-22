//! Independent challenges over explicit immutable inputs; no generation or publication authority.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use trame_checker_core as core;
pub use trame_inventory::{Artifact, Finding, Result, Status};
use trame_inventory::{StageEvidence, StageResult, Subject, failure, pending};
pub mod transport;

/// A successful challenge is privately constructed and owns all checked bytes.
/// It proves finite formal behavior only, never human alignment or release eligibility.
pub struct Challenged {
    originals: [Vec<u8>; 3],
    report: ChallengeReport,
    streams: [Vec<u8>; 2],
}
#[derive(Debug, Serialize)]
pub struct ChallengeReport {
    pub format: String,
    pub model: String,
    pub inputs: [Artifact; 3],
    pub stages: Vec<StageResult>,
    pub evidence: Vec<StageEvidence>,
}
impl Challenged {
    pub fn report(&self) -> &ChallengeReport {
        &self.report
    }
    pub fn originals(&self) -> &[Vec<u8>; 3] {
        &self.originals
    }
    pub fn streams(&self) -> &[Vec<u8>; 2] {
        &self.streams
    }
    /// Revalidate exact current inputs before any reuse. Even harmless spelling changes invalidate.
    pub fn require_current(&self, raw: [&[u8]; 3]) -> Result<()> {
        for (reference, bytes) in self.report.inputs.iter().zip(raw) {
            reference.verify(&reference.name, bytes)?;
        }
        Ok(())
    }
}

/// Caller supplies only a frozen contract, candidate source and final image.
/// There are no filesystem, producer, model-session or hidden-answer lookups.
pub fn challenge(contract: &[u8], source: &[u8], binary: &[u8]) -> Result<Challenged> {
    let c = core::parse_contract(contract).map_err(Finding::from)?;
    let inputs = [
        Artifact::of("contract", contract)?,
        Artifact::of("source", source)?,
        Artifact::of("binary", binary)?,
    ];
    let subjects = [
        Subject::read("source", &inputs[1], source)?,
        Subject::read("binary", &inputs[2], binary)?,
    ];
    if subjects[0].code().instructions() != subjects[1].code().instructions() {
        let mut f = failure(
            "stage.identity",
            "final image differs from source; M1 identity mapping required",
        );
        f.stage = Some("binary".into());
        return Err(f);
    }
    let mut streams = [Vec::new(), Vec::new()];
    let mut stages = Vec::new();
    let mut evidence = Vec::new();
    for (i, subject) in subjects.into_iter().enumerate() {
        // The checker produces its own trace and mathematical expectations, not producer data.
        core::replay_with(
            |k, t| {
                streams[i].extend(t.record(k));
                Ok(())
            },
            subject.code(),
            Some(&c),
        )
        .map_err(|d| {
            let mut f = Finding::from(d);
            f.stage = Some(subject.reference().name.clone());
            f
        })?;
        let (stage, ev) = trame_inventory::validate_stream(subject, &c, &streams[i])?;
        stages.push(stage);
        evidence.push(ev);
    }
    Ok(Challenged {
        originals: [contract.to_vec(), source.to_vec(), binary.to_vec()],
        report: ChallengeReport {
            format: "trame.challenge-result/1".into(),
            model: "UM16/1".into(),
            inputs,
            stages,
            evidence,
        },
        streams,
    })
}

/// A finite proof attachment is bound to the exact subject and contract, not just its hash.
/// The only supported proof is the complete chapter-07 trace stream, independently replayed.
pub fn check_proof(
    contract: &[u8],
    binary: &[u8],
    proof: Option<&[u8]>,
    kind: &str,
) -> Result<StageResult> {
    if kind != "um16-finite/1" {
        return Err(pending(
            "proof.unsupported",
            "proof rule unavailable; obligation remains open",
        ));
    }
    let proof = proof.ok_or_else(|| {
        pending(
            "proof.missing",
            "finite derivation missing; not evidence of impossibility",
        )
    })?;
    let c = core::parse_contract(contract).map_err(Finding::from)?;
    let a = Artifact::of("binary", binary)?;
    let s = Subject::read("binary", &a, binary)?;
    trame_inventory::validate_stream(s, &c, proof).map(|(r, _)| r)
}

/// Identity maps enumerate actual instructions, including unreachable ones.
/// No map assertion can confer a branch hit or repair differing code.
pub fn check_identity_map(source: &[u8], binary: &[u8], map: &[[u8; 2]]) -> Result<()> {
    let a = core::parse_program(source).map_err(Finding::from)?;
    let b = core::decode(binary).map_err(Finding::from)?;
    if a.instructions() != b.instructions() {
        return Err(failure("map.subject", "identity map subjects differ"));
    }
    if map.len() != a.instructions().len()
        || map
            .iter()
            .enumerate()
            .any(|(i, pair)| *pair != [i as u8, i as u8])
    {
        return Err(failure(
            "map.inventory",
            "missing, duplicate, reordered or incorrect origin mapping",
        ));
    }
    Ok(())
}

/// Bind submitted evidence against a checker-derived role inventory, in deterministic order.
pub fn check_evidence(required: &[Artifact], supplied: &[Artifact]) -> Result<()> {
    let mut names = BTreeSet::new();
    for a in supplied {
        a.validate()?;
        if !names.insert(&a.name) {
            return Err(failure(
                "evidence.duplicate",
                format!("duplicate evidence role {}", a.name),
            ));
        }
    }
    for expected in required {
        expected.validate()?;
        let actual = supplied
            .iter()
            .find(|a| a.name == expected.name)
            .ok_or_else(|| pending("evidence.missing", format!("missing {}", expected.name)))?;
        if actual != expected {
            return Err(failure(
                "evidence.stale",
                format!("stale or substituted {}", expected.name),
            ));
        }
    }
    if required.len() != supplied.len() {
        return Err(failure("evidence.surplus", "unrecognized evidence role"));
    }
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Objective {
    format: String,
    id: String,
    parent: Option<String>,
    origin: String,
    text: String,
}
// Ensure serde's sequence support and nullable defaults cannot introduce alternate record shapes.
fn objective(raw: &[u8]) -> Result<Objective> {
    if raw.len() > 4 * 1024 * 1024 {
        return Err(pending(
            "history.limit",
            "objective transport limit exceeded",
        ));
    }
    let value: Objective =
        serde_json::from_slice(raw).map_err(|e| failure("history.shape", e.to_string()))?;
    let shape: serde_json::Value =
        serde_json::from_slice(raw).map_err(|e| failure("history.shape", e.to_string()))?;
    if serde_json::to_value(&value).map_err(|e| failure("history.shape", e.to_string()))? != shape {
        return Err(failure(
            "history.shape",
            "objective requires all named fields",
        ));
    }
    Ok(value)
}

/// Check immutable objective lineage. Human origin is a claim only; caller authenticates intake.
pub fn check_history(history: &[Artifact], raw: &[Vec<u8>]) -> Result<()> {
    if history.is_empty() || history.len() != raw.len() {
        return Err(failure(
            "history.inventory",
            "nonempty exact objective inventory required",
        ));
    }
    let mut ids = BTreeSet::new();
    let mut prior = None;
    for (reference, bytes) in history.iter().zip(raw) {
        reference.verify("objective", bytes)?;
        let o = objective(bytes)?;
        if o.format != "um.objective/1" {
            return Err(pending("history.profile", "unsupported objective format"));
        }
        if Artifact::of(&o.id, b"").is_err()
            || o.text.is_empty()
            || !matches!(o.origin.as_str(), "human" | "example")
            || !ids.insert(o.id.clone())
        {
            return Err(failure(
                "history.event",
                "invalid or repeated objective event",
            ));
        }
        if o.parent != prior {
            return Err(failure(
                "history.parent",
                "objective parent differs from immediately preceding immutable event",
            ));
        }
        prior = Some(o.id);
    }
    Ok(())
}

/// A same-objective revision cannot weaken timing or change any other frozen guarantee.
/// A new objective returns unresolved: this library cannot authenticate human authorization.
pub fn check_revision(frozen: &[u8], proposed: &[u8]) -> Result<()> {
    let a = core::parse_contract(frozen).map_err(Finding::from)?;
    let b = core::parse_contract(proposed).map_err(Finding::from)?;
    if a.objective() != b.objective() {
        return Err(pending(
            "objective.authorization",
            "new objective requires authenticated human intake and renewed alignment",
        ));
    }
    if a.max_ticks() != b.max_ticks() {
        return Err(failure(
            "objective.timing",
            format!(
                "frozen {}-tick guarantee changed to {}; revision numbers grant no authority",
                a.max_ticks(),
                b.max_ticks()
            ),
        ));
    }
    if frozen != proposed && b.revision() <= a.revision() {
        return Err(failure(
            "objective.revision",
            "changed contract requires a new monotonically increasing immutable revision",
        ));
    }
    // compare_contracts also checks revision; compare behavior ourselves to permit equivalent new revisions.
    for k in 0..=u16::MAX {
        let old = core::evaluate(&a, k).map_err(Finding::from)?;
        let new = core::evaluate(&b, k).map_err(Finding::from)?;
        if old != new {
            let mut f = failure(
                "objective.behavior",
                format!("frozen {old:?} differs from proposed {new:?}"),
            );
            f.input = Some(k);
            return Err(f);
        }
    }
    Ok(())
}
