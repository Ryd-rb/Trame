//! Closed M1 dependency graph. Decoding the graph never grants eligibility.
//! In particular the exact checker receipts and the authenticated audit journal
//! are reproduced again by the protected host before approval.
use crate::ledgers::NAMES;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use trame_approval::Trial;
use trame_package::{Dependencies, Error, Result, closed};
use trame_wire::{
    Artifact, Kind, Origin, Record, Stage, StageResult, parse_attachment, parse_challenges,
    parse_history_refs, parse_record, parse_tools,
};

pub struct Um16;
fn check(b: bool, reason: &'static str) -> Result<()> {
    if b {
        Ok(())
    } else {
        Err(Error::Invalid(reason))
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub format: String,
    pub model: String,
    pub domain: [u32; 3],
    pub stages: Vec<(String, Option<String>)>,
}
impl Default for Plan {
    fn default() -> Self {
        let mut stages = NAMES.map(|n| (n.to_string(), None)).to_vec();
        stages.push(("circuit".into(), Some(crate::ledgers::CIRCUIT.into())));
        stages.push(("faults".into(), Some(crate::ledgers::FAULTS.into())));
        Self {
            format: "trame.test-plan/1".into(),
            model: "UM16/1".into(),
            domain: [0, 65535, 1],
            stages,
        }
    }
}
/// Indexed transcripts have a local namespace. A failed builder's "source"
/// refers only to the bytes from its own job, never to the accepted source.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub slot: String,
    pub document: Artifact,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Generation {
    pub format: String,
    pub run: String,
    pub actor_log: Vec<Entry>,
    pub selected: u32,
    pub policy: Artifact,
    pub source: Artifact,
    pub fixed: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    pub format: String,
    pub run: String,
    pub revision: u32,
    pub objective: Artifact,
    pub history: Artifact,
    pub review: Artifact,
    pub generation: Artifact,
    pub challenge: Artifact,
    pub intake: Artifact,
    pub alignment: Artifact,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Replay {
    pub format: String,
    pub run: String,
    pub request: Artifact,
    pub verdict: Artifact,
    pub proof: Artifact,
    pub streams: Vec<Artifact>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Challenge {
    pub format: String,
    pub model: String,
    pub checker: Artifact,
    pub receipt: Artifact,
    pub probes: Vec<Probe>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    pub id: String,
    pub offset: u32,
    pub mask: u8,
    pub altered: Artifact,
    pub rejected: Artifact,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bindings {
    format: String,
    run: String,
    model: String,
    contract: Artifact,
    independent: Artifact,
    stages: Vec<Stage>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    subject: Artifact,
    executed_paths: Vec<Value>,
    sites: Vec<Value>,
    terminals: Vec<Value>,
    bitmap_bytes: u32,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Inventory {
    format: String,
    status: String,
    run: String,
    bindings: Bindings,
    stages: Vec<StageResult>,
    evidence: Vec<Evidence>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    format: String,
    status: String,
    inputs: [Artifact; 3],
    value: Option<ChallengeValue>,
    diagnostics: Vec<trame_challenge_port::Finding>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChallengeValue {
    format: String,
    model: String,
    inputs: [Artifact; 3],
    stages: [StageResult; 2],
    evidence: [Evidence; 2],
}

fn positive_number(role: &str, prefix: &str) -> bool {
    role.strip_prefix(prefix)
        .and_then(|s| s.parse::<u32>().ok())
        .is_some_and(|n| n > 0 && role == format!("{prefix}{n}"))
}
fn stage_refs(stages: Vec<Stage>) -> Vec<Artifact> {
    stages.into_iter().filter_map(|s| s.artifact).collect()
}
impl Dependencies for Um16 {
    fn children(&self, parent: &Artifact, raw: &[u8]) -> Result<Vec<Artifact>> {
        let name = parent.name.as_str();
        check(!raw.is_empty(), "empty attachment")?;
        let mut refs = vec![];
        match name {
            "request" => {
                let Record::Request(r) = parse_record(Kind::Request, raw)?.record().clone() else {
                    unreachable!()
                };
                check(
                    r.evidence.len() == 3
                        && r.evidence.iter().map(|r| r.name.as_str()).eq([
                            "generation-log",
                            "challenge-results",
                            "test-plan",
                        ]),
                    "unsupported evidence inventory",
                )?;
                refs.extend([
                    r.objective,
                    r.history,
                    r.contract,
                    r.review,
                    r.model,
                    r.tools,
                ]);
                refs.extend(stage_refs(r.stages));
                refs.extend(r.evidence);
            }
            "verdict" => {
                let Record::Verdict(v) = parse_record(Kind::Verdict, raw)?.record().clone() else {
                    unreachable!()
                };
                check(
                    v.status == trame_wire::Status::Eligible && v.diagnostics.is_empty(),
                    "no eligible verdict",
                )?;
                refs.extend([v.request, v.checker]);
                refs.extend(v.released);
                refs.extend(v.stages.into_iter().map(|s| s.replay));
            }
            "review" => {
                let Record::Review(r) = parse_record(Kind::Review, raw)?.record().clone() else {
                    unreachable!()
                };
                check(r.outcome == trame_wire::Status::Aligned, "unaligned review")?;
                refs.extend([r.objective, r.contract, r.independent, r.challenge_log]);
            }
            "history" => {
                refs.extend(parse_history_refs(raw)?);
            }
            "tools" => {
                let t = parse_tools(raw)?;
                refs.extend([
                    t.compiler,
                    t.generator,
                    t.runner,
                    t.checker,
                    t.environment,
                    t.policy,
                ]);
            }
            "challenge-log" => {
                check(
                    !parse_challenges(raw)?.is_empty(),
                    "no independent challenges",
                )?;
            }
            "contract" | "independent" => {
                parse_record(Kind::Contract, raw)?;
            }
            "source" | "preopt" | "postopt" | "target" => {
                parse_record(Kind::Program, raw)?;
            }
            "binary" => {
                trame_vm::Program::from_image(raw)
                    .map_err(|_| Error::Invalid("invalid final UM16 image"))?;
            }
            "test-plan" => {
                check(
                    closed::<Plan>(raw)? == Plan::default(),
                    "unsupported test plan",
                )?;
            }
            "generation-log" => {
                let g: Generation = closed(raw)?;
                check(
                    g.format == "trame.generation/1" && g.selected > 0 && !g.actor_log.is_empty(),
                    "invalid generation log",
                )?;
                refs.extend([g.policy, g.source]);
                let mut slots = std::collections::BTreeSet::new();
                for (i, e) in g.actor_log.into_iter().enumerate() {
                    check(
                        trame_wire::valid_id(&e.slot)
                            && slots.insert(e.slot)
                            && e.document.name == format!("job.audit.{}", i + 1),
                        "audit namespace",
                    )?;
                    refs.push(e.document);
                }
            }
            "provenance" => {
                let p: Provenance = closed(raw)?;
                check(
                    p.format == "trame.provenance/1" && p.revision > 0,
                    "invalid provenance",
                )?;
                refs.extend([
                    p.objective,
                    p.history,
                    p.review,
                    p.generation,
                    p.challenge,
                    p.intake,
                    p.alignment,
                ]);
            }
            "replay" => {
                let r: Replay = closed(raw)?;
                check(
                    r.format == "trame.replay/1" && r.streams.len() == 5,
                    "invalid replay inventory",
                )?;
                refs.extend([r.request, r.verdict, r.proof]);
                refs.extend(r.streams);
            }
            "trial" => {
                let t: Trial = closed(raw)?;
                check(t.format == "trame.trial/1", "trial version")?;
                refs.extend([t.request, t.verdict, t.subject]);
            }
            "challenge-results" => {
                let c: Challenge = closed(raw)?;
                check(
                    c.format == "trame.challenges/1" && c.model == "UM16/1" && !c.probes.is_empty(),
                    "missing challenger evidence",
                )?;
                refs.extend([c.checker, c.receipt]);
                for p in c.probes {
                    refs.extend([p.altered, p.rejected]);
                }
            }
            "challenger-reply" => {
                let r: Reply = closed(raw)?;
                let v = r.value.ok_or(Error::Invalid("absent challenger value"))?;
                check(
                    r.format == "trame.adversary-result/1"
                        && r.status == "checked"
                        && r.diagnostics.is_empty()
                        && r.inputs == v.inputs
                        && v.format == "trame.challenge-result/1"
                        && v.model == "UM16/1",
                    "invalid challenge receipt",
                )?;
                refs.extend(r.inputs);
                refs.extend(v.stages.into_iter().map(|s| s.replay));
                refs.extend(v.evidence.into_iter().map(|e| e.subject));
            }
            "evidence" => {
                let r: Inventory = closed(raw)?;
                check(
                    r.format == "trame.inventory-result/1"
                        && r.status == "checked"
                        && r.run == r.bindings.run
                        && r.bindings.format == "trame.inventory-inputs/1"
                        && r.bindings.model == "UM16/1"
                        && r.evidence.len() == 5
                        && r.stages.len() == 5,
                    "invalid inventory result",
                )?;
                refs.extend([r.bindings.contract, r.bindings.independent]);
                refs.extend(stage_refs(r.bindings.stages));
                refs.extend(r.stages.into_iter().map(|s| s.replay));
                refs.extend(r.evidence.into_iter().map(|e| e.subject));
            }
            "model" => {
                check(
                    raw == include_bytes!("../../../design/spec/02-um16.md"),
                    "unapproved machine model",
                )?;
            }
            "compiler" | "generator" | "runner" | "checker" | "policy" | "environment"
            | "job.adversary" => {} // opaque bytes pinned by host
            "source-stream" | "preopt-stream" | "postopt-stream" | "target-stream"
            | "binary-stream" => {
                check(raw.len() <= 65536 * (9 + 64 * 2), "stream over bound")?;
            }
            "intake-log" | "alignment" => {
                parse_attachment(raw)?;
            } // authenticated context-local transcripts
            s if s == "objective" || s == "objective.0" || positive_number(s, "objective.") => {
                let obj = parse_record(Kind::Objective, raw)?;
                check(
                    matches!(obj.record(),Record::Objective(o) if o.origin==Origin::Human),
                    "public example cannot be admitted",
                )?;
            }
            s if positive_number(s, "job.audit.") => {} // authenticated exact record from a separate job namespace
            s if positive_number(s, "job.mutation.") => {
                check(raw.len() <= 64 * 5, "bad mutation length")?;
            }
            s if positive_number(s, "job.rejection.") => {
                // The embedded 'binary' name here belongs to the failed attempt,
                // never to this package's selected subject.
                let r: Reply = closed(raw)?;
                check(
                    r.format == "trame.adversary-result/1"
                        && r.status == "reject"
                        && r.value.is_none()
                        && r.diagnostics.len() == 1,
                    "missing negative witness",
                )?;
            }
            _ => return Err(Error::Invalid("unknown M1 attachment")),
        }
        Ok(refs)
    }
}
