use crate::{
    Artifact, Disposition, Error, Kind, Objective, Origin, ParsedRecord, Record, Result, Role, Run,
    Stop, StorageError, objective, parse_record, persist, read,
};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use trame_platform::{Mode, Workspace};
use trame_wire::{parse_attachment, parse_history_refs, valid_id, validate_history};

/// This channel is provisioned out of band by the human intake service.
/// A model job has no authority to install its own trust anchor.
pub struct Authority {
    actor: String,
    public: [u8; 32],
    registry: Run,
}

pub enum Change<'a> {
    Root,
    /// Retains every prior requirement. The exact question is required.
    Clarify {
        prior: &'a Frozen,
    },
    /// A signed new objective explicitly supersedes the exact prior contract.
    Supersede {
        prior: &'a Frozen,
        contract: &'a ParsedRecord,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Event {
    format: String,
    actor: String,
    run: String,
    mode: String,
    epoch: u32,
    objective: Artifact,
    revision: u32,
    parent: Option<Artifact>,
    question: Option<Artifact>,
    retains: Option<Artifact>,
    supersedes: Option<Artifact>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Signed {
    event: Event,
    signature: Vec<u8>,
}

struct Entry {
    objective: ParsedRecord,
    question: Option<Vec<u8>>,
    signed: Signed,
}

/// Prepared by the intake service, sent to the trusted channel for signature.
/// The only completion port verifies a detached Ed25519 signature.
pub struct Proposal {
    run: Run,
    history: Vec<Entry>,
    current: ParsedRecord,
    question: Option<Vec<u8>>,
    event: Event,
}

impl Proposal {
    pub fn message(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(&self.event)?)
    }
    pub fn document(&self) -> &[u8] {
        self.current.raw_bytes()
    }
}

/// Exact, reverified root-to-head history. No operation picks a latest child.
pub struct Frozen {
    run: Run,
    history: Vec<Entry>,
    head: Objective,
    refs: Vec<Artifact>,
    history_ref: Artifact,
    log_ref: Artifact,
}

fn mode(run: &Run) -> Result<&'static str> {
    match run.mode() {
        Mode::Example => Err(Error::Example),
        Mode::Ordinary => Ok("ordinary"),
        Mode::Trial => Ok("trial"),
    }
}

fn human(parsed: &ParsedRecord) -> Result<&Objective> {
    let o = objective(parsed)?;
    if o.origin != Origin::Human || o.text.trim().is_empty() {
        return Err(Error::Authentication);
    }
    // The distributed example is never a new objective, even reserialized.
    const PUBLIC: &[u8] = include_bytes!("../../../design/examples/split/objective.json");
    if o.text.trim()
        == objective(&parse_record(Kind::Objective, PUBLIC)?)?
            .text
            .trim()
    {
        return Err(Error::Example);
    }
    Ok(o)
}

fn step_ref(s: &Signed) -> Result<Artifact> {
    Ok(Artifact::from_bytes("event", &serde_json::to_vec(s)?)?)
}

fn slot(id: &str) -> Result<String> {
    Ok(format!(
        "objective.{}",
        Artifact::from_bytes("id", id.as_bytes())?.sha256
    ))
}

fn name(i: usize, count: usize) -> String {
    if i + 1 == count {
        "objective".into()
    } else {
        format!("objective.{i}")
    }
}

fn pending(run: &Run) -> Result<Option<Stop>> {
    match run.binding("stop") {
        Ok(_) => Ok(Some(Stop::load(run)?)),
        Err(StorageError::Missing) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

impl Authority {
    /// The registry is a dedicated permanent ordinary broker reservation.
    pub fn new(actor: &str, public: [u8; 32], registry: Run) -> Result<Self> {
        if !valid_id(actor) || registry.mode() != Mode::Ordinary {
            return Err(Error::Authentication);
        }
        Ok(Self {
            actor: actor.into(),
            public,
            registry,
        })
    }

    fn verify(&self, event: &Event, signature: &[u8]) -> Result<()> {
        if event.actor != self.actor
            || event.format != "trame.human-event/1"
            || !valid_id(&event.run)
            || !matches!(event.mode.as_str(), "ordinary" | "trial")
        {
            return Err(Error::Authentication);
        }
        UnparsedPublicKey::new(&ED25519, self.public)
            .verify(&serde_json::to_vec(event)?, signature)
            .map_err(|_| Error::Authentication)
    }

    pub fn propose(&self, run: &Run, bytes: &[u8], change: Change<'_>) -> Result<Proposal> {
        let run_mode = mode(run)?;
        if run.id() == self.registry.id() {
            return Err(Error::History);
        }
        let current = parse_record(Kind::Objective, bytes)?;
        let o = human(&current)?;
        let (history, question, retains, supersedes) = match change {
            Change::Root => (Vec::new(), None, None, None),
            Change::Clarify { prior } | Change::Supersede { prior, .. } => {
                let previous = self.resume(&prior.run)?;
                if previous.log_ref != prior.log_ref || previous.run.mode() != run.mode() {
                    return Err(Error::History);
                }
                let stop = pending(&previous.run)?;
                let (question, supersedes) = if let Change::Supersede { contract, .. } = change {
                    if stop
                        .as_ref()
                        .is_some_and(|s| s.status() == Disposition::AskHuman)
                    {
                        return Err(Error::Question);
                    }
                    previous.check_contract(contract)?;
                    if previous.head.text.trim() == o.text.trim() {
                        return Err(Error::History);
                    }
                    // The superseded contract must actually be frozen in the parent.
                    let approved = read(&previous.run, "contract", Role::Alignment)?;
                    if approved != contract.raw_bytes() {
                        return Err(Error::History);
                    }
                    (None, Some(contract.artifact("contract")?))
                } else {
                    let stop = stop
                        .filter(|s| s.status() == Disposition::AskHuman)
                        .ok_or(Error::Question)?;
                    (Some(serde_json::to_vec(&stop)?), None)
                };
                // A question can arise after a contract has already frozen.
                // Carry its byte identity through subsequent unanswered rounds.
                let retains = if question.is_some() {
                    match read(&previous.run, "contract", Role::Alignment) {
                        Ok(bytes) => {
                            let parent = parse_record(Kind::Contract, &bytes)?;
                            previous.check_contract(&parent)?;
                            Some(parent.artifact("contract")?)
                        }
                        Err(Error::Store(StorageError::Missing)) => previous
                            .history
                            .last()
                            .and_then(|h| h.signed.event.retains.clone()),
                        Err(e) => return Err(e),
                    }
                } else {
                    None
                };
                (previous.history, question, retains, supersedes)
            }
        };
        let parent = history
            .last()
            .map(|e| objective(&e.objective))
            .transpose()?;
        if parent.map(|p| &p.id) != o.parent.as_ref()
            || history.iter().any(|e| {
                e.signed.event.run == run.id()
                    || objective(&e.objective).is_ok_and(|p| p.id == o.id)
            })
        {
            return Err(Error::History);
        }
        let event = Event {
            format: "trame.human-event/1".into(),
            actor: self.actor.clone(),
            run: run.id().into(),
            mode: run_mode.into(),
            epoch: run.epoch(),
            objective: current.artifact("objective")?,
            revision: u32::try_from(history.len() + 1).map_err(|_| Error::History)?,
            parent: history.last().map(|e| step_ref(&e.signed)).transpose()?,
            question: question
                .as_ref()
                .map(|q| Artifact::from_bytes("stop", q))
                .transpose()?,
            retains,
            supersedes,
        };
        Ok(Proposal {
            run: run.clone(),
            history,
            current,
            question,
            event,
        })
    }

    pub fn accept(&self, proposal: Proposal, signature: &[u8]) -> Result<Frozen> {
        let Proposal {
            run,
            mut history,
            current,
            question,
            event,
        } = proposal;
        self.verify(&event, signature)?;
        let id = human(&current)?.id.clone();
        let signed = Signed {
            event,
            signature: signature.into(),
        };
        history.push(Entry {
            objective: current,
            question,
            signed,
        });
        let refs = history
            .iter()
            .enumerate()
            .map(|(i, e)| e.objective.artifact(&name(i, history.len())))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let chain = serde_json::to_vec(&refs)?;
        let log = serde_json::to_vec(&history.iter().map(|e| &e.signed).collect::<Vec<_>>())?;
        parse_history_refs(&chain)?;
        parse_attachment(&log)?;
        // Global ID reservation precedes every attempt-local write. A restart
        // can finish the same event, never replace it with a competing child.
        let record = &history.last().ok_or(Error::History)?.signed;
        persist(
            &self.registry,
            Role::Intake,
            &slot(&id)?,
            &serde_json::to_vec(record)?,
        )?;
        for (i, (r, entry)) in refs.iter().zip(&history).enumerate() {
            persist(&run, Role::Intake, &r.name, entry.objective.raw_bytes())?;
            if let Some(q) = &entry.question {
                persist(&run, Role::Intake, &format!("clarification.{i}"), q)?;
            }
        }
        persist(&run, Role::Intake, "history", &chain)?;
        // Sealed last. No partial sequence is a valid intake.
        persist(&run, Role::Intake, "intake-log", &log)?;
        self.resume(&run)
    }

    /// Rebuild the entire authenticated history after interruption. Check all
    /// commitments again, even for an objective that has already been used.
    pub fn resume(&self, run: &Run) -> Result<Frozen> {
        let run_mode = mode(run)?;
        let log = read(run, "intake-log", Role::Intake)?;
        let chain = read(run, "history", Role::Intake)?;
        let refs = parse_history_refs(&chain)?;
        let signed: Vec<Signed> = serde_json::from_value(parse_attachment(&log)?)?;
        if signed.len() != refs.len() || serde_json::to_vec(&signed)? != log {
            return Err(Error::History);
        }
        let mut history: Vec<Entry> = Vec::new();
        let mut ids = BTreeSet::new();
        let mut runs = BTreeSet::new();
        for (i, (r, s)) in refs.iter().zip(signed).enumerate() {
            let e = &s.event;
            self.verify(e, &s.signature)?;
            if e.mode != run_mode
                || e.revision as usize != i + 1
                || !runs.insert(e.run.clone())
                || r.name != name(i, refs.len())
                || (i + 1 == refs.len() && (e.run != run.id() || e.epoch != run.epoch()))
            {
                return Err(Error::History);
            }
            let raw = read(run, &r.name, Role::Intake)?;
            r.verify(&raw)?;
            let record = parse_record(Kind::Objective, &raw)?;
            let o = human(&record)?;
            if record.artifact("objective")? != e.objective
                || !ids.insert(o.id.clone())
                || read(&self.registry, &slot(&o.id)?, Role::Intake)? != serde_json::to_vec(&s)?
            {
                return Err(Error::History);
            }
            if e.parent != history.last().map(|p| step_ref(&p.signed)).transpose()?
                || o.parent.as_ref()
                    != history
                        .last()
                        .map(|p| objective(&p.objective))
                        .transpose()?
                        .map(|p| &p.id)
            {
                return Err(Error::History);
            }
            if e.retains.is_some() && e.question.is_none() {
                return Err(Error::History);
            }
            let question = match (i, &e.question, &e.supersedes) {
                (0, None, None) => None,
                (0, _, _) => return Err(Error::History),
                (_, Some(a), None) => {
                    let q = read(run, &format!("clarification.{i}"), Role::Intake)?;
                    if *a != Artifact::from_bytes("stop", &q)? {
                        return Err(Error::Question);
                    }
                    let stop = Stop::decode(&q)?;
                    if stop.status() != Disposition::AskHuman
                        || stop.objective() != &history[i - 1].signed.event.objective
                    {
                        return Err(Error::Question);
                    }
                    Some(q)
                }
                (_, None, Some(a)) if a.name == "contract" && a.bytes > 0 => None,
                _ => return Err(Error::History),
            };
            history.push(Entry {
                objective: record,
                question,
                signed: s,
            });
        }
        let records: Vec<_> = history.iter().map(|h| h.objective.clone()).collect();
        let current = records.last().ok_or(Error::History)?;
        validate_history(&records, current)?;
        Ok(Frozen {
            run: run.clone(),
            head: objective(current)?.clone(),
            history,
            refs,
            history_ref: Artifact::from_bytes("history", &chain)?,
            log_ref: Artifact::from_bytes("intake-log", &log)?,
        })
    }
}

impl Frozen {
    pub fn run_id(&self) -> &str {
        self.run.id()
    }
    pub fn current(&self) -> &Objective {
        &self.head
    }
    pub fn raw(&self) -> &[u8] {
        self.history
            .last()
            .expect("authenticated root")
            .objective
            .raw_bytes()
    }
    pub fn revision(&self) -> u32 {
        self.history.len() as u32
    }
    pub fn reference(&self) -> &Artifact {
        self.refs.last().expect("authenticated root")
    }
    pub fn history_ref(&self) -> &Artifact {
        &self.history_ref
    }
    pub fn log_ref(&self) -> &Artifact {
        &self.log_ref
    }
    pub fn history(&self) -> impl Iterator<Item = &ParsedRecord> {
        self.history.iter().map(|h| &h.objective)
    }
    /// Ordered, authenticated context. A non-root entry without a question is
    /// an explicit supersession. Each question precedes its answer at this index.
    pub fn context(&self) -> impl Iterator<Item = (&ParsedRecord, Option<&[u8]>)> {
        self.history
            .iter()
            .map(|h| (&h.objective, h.question.as_deref()))
    }

    /// The caller must supply exactly this contract to check_evolution.
    pub fn governing_contract(&self) -> Option<&Artifact> {
        let event = &self.history.last()?.signed.event;
        event.supersedes.as_ref().or(event.retains.as_ref())
    }
    pub fn ensure_open(&self) -> Result<()> {
        if pending(&self.run)?.is_some() {
            return Err(Error::Stopped);
        }
        Ok(())
    }

    /// Each role has identical intake inputs and disjoint output slots.
    pub fn translator(&self, role: Role) -> Result<Workspace> {
        self.ensure_open()?;
        let outputs: &[&str] = match role {
            Role::Author => &["translation", "author-clauses", "author-reply"],
            Role::Critic => &[
                "independent",
                "critic-clauses",
                "challenge-log",
                "critic-reply",
            ],
            _ => return Err(Error::Authentication),
        };
        Ok(self.run.workspace(role, &self.context_refs()?, outputs)?)
    }

    fn context_refs(&self) -> Result<Vec<trame_platform::Artifact>> {
        let mut refs = self
            .refs
            .iter()
            .map(|r| trame_platform::Artifact {
                name: r.name.clone(),
                bytes: r.bytes,
                sha256: r.sha256.clone(),
            })
            .collect::<Vec<_>>();
        for (i, entry) in self.history.iter().enumerate() {
            if let Some(q) = &entry.question {
                // resume already checked the parent, signature and "stop"
                // identity. Bind those same bytes under the local role name.
                refs.push(trame_platform::Artifact::of(
                    &format!("clarification.{i}"),
                    q,
                )?);
            }
        }
        let history = self.run.binding("history")?;
        self.history_ref
            .verify(&self.run.read_verified(&history)?)?;
        refs.push(history);
        refs.push(self.run.binding("semantics")?);
        Ok(refs)
    }

    /// Both reply slots must be sealed before any unblinding. Each role writes
    /// its output group first and its reply last. Empty groups allow diagnostic
    /// replies. The service must still parse both replies and verify the full
    /// mapping between proposed outputs and their immutable bindings.
    pub fn alignment(&self) -> Result<Workspace> {
        self.ensure_open()?;
        let mut refs = self.context_refs()?;
        refs.push(self.run.binding("author-reply")?);
        refs.push(self.run.binding("critic-reply")?);
        for group in [
            &["translation", "author-clauses"][..],
            &["independent", "critic-clauses", "challenge-log"][..],
        ] {
            let before = refs.len();
            for name in group {
                match self.run.binding(name) {
                    Ok(r) => refs.push(r),
                    Err(StorageError::Missing) => (),
                    Err(e) => return Err(e.into()),
                }
            }
            if refs.len() != before && refs.len() != before + group.len() {
                return Err(Error::Evidence);
            }
        }
        Ok(self
            .run
            .workspace(Role::Alignment, &refs, &["alignment", "contract", "review"])?)
    }

    /// Appraise a complete candidate against the same authenticated context.
    pub fn challenger(&self) -> Result<Workspace> {
        self.ensure_open()?;
        let mut refs = self.context_refs()?;
        for slot in ["contract", "source", "evidence"] {
            refs.push(self.run.binding(slot)?);
        }
        Ok(self.run.workspace(
            Role::Challenger,
            &refs,
            &[
                "challenge-results",
                "challenge-tests",
                "challenger-reply",
                "mutations",
            ],
        )?)
    }

    fn check_contract(&self, record: &ParsedRecord) -> Result<()> {
        let Record::Contract(c) = record.record() else {
            return Err(Error::History);
        };
        if c.revision != self.revision() || c.objective != self.head.id {
            return Err(Error::History);
        }
        Ok(())
    }

    /// Validate the new binding and, where required, the exact old terms.
    /// Only explicit signed supersession can remove a prior obligation.
    pub fn check_evolution(
        &self,
        prior: Option<&ParsedRecord>,
        replacement: &ParsedRecord,
    ) -> Result<()> {
        self.ensure_open()?;
        self.check_contract(replacement)?;
        match read(&self.run, "contract", Role::Alignment) {
            Ok(bytes) if bytes != replacement.raw_bytes() => {
                return Err(Error::Weakening(
                    "A different contract is already frozen for this revision.".into(),
                ));
            }
            Ok(_) | Err(Error::Store(StorageError::Missing)) => (),
            Err(e) => return Err(e),
        }
        let event = &self.history.last().ok_or(Error::History)?.signed.event;
        let governing = self.governing_contract();
        let Some(prior) = prior else {
            return if governing.is_none() {
                Ok(())
            } else {
                Err(Error::Weakening("Prior contract missing.".into()))
            };
        };
        if governing != Some(&prior.artifact("contract")?) {
            return Err(Error::Weakening(
                "Prior contract is not the signed baseline.".into(),
            ));
        }
        let (Record::Contract(old), Record::Contract(new)) = (prior.record(), replacement.record())
        else {
            return Err(Error::History);
        };
        if old.revision >= new.revision
            || !self.history.iter().any(|e| {
                e.signed.event.revision == old.revision
                    && objective(&e.objective).is_ok_and(|o| o.id == old.objective)
            })
        {
            return Err(Error::Weakening(
                "A new parent-linked objective is required.".into(),
            ));
        }
        if event.supersedes.is_some() {
            return Ok(());
        }
        if new.max_ticks > old.max_ticks {
            return Err(Error::Weakening(format!(
                "The deadline would change from {} to {} ticks.",
                old.max_ticks, new.max_ticks
            )));
        }
        let a = old.terms()?;
        let b = new.terms()?;
        for k in 0..=u16::MAX {
            if a.evaluate(k)? != b.evaluate(k)? {
                return Err(Error::Weakening(format!(
                    "The ordered result would change at input {k}."
                )));
            }
        }
        Ok(())
    }
}
