//! Trusted orchestration around a fallible, narrowly scoped proposal channel.
//! Fresh, private per-job outputs. The only publication here is to a second
//! private role after producer preflight. No release or trial authority.
use crate::{
    Candidate, Failure, Regression, parse_regressions, preflight,
    proposal::{Adapter, Method, Provider, Worker},
};
use serde::{Deserialize, Serialize};
use trame_alignment::Agreement;
use trame_jobs::{
    self as jobs, AcceptedReply, Binding, Coordinator, Finding, Job, Policy, Role, SealedContext,
    State, Supervisor, frame, parse_job, parse_reply,
};
use trame_platform::{Broker, Mode, Role as StoreRole, Run, Snapshot};
use trame_wire::{Artifact, parse_attachment};

const SEMANTICS: &[u8] = include_bytes!("../../../design/spec/02-um16.md");

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("synthesis blocked: {0}")]
    Blocked(&'static str),
    #[error("candidate search exhausted without a verified proposal")]
    Exhausted,
    #[error(transparent)]
    Alignment(#[from] trame_alignment::Issue),
    #[error(transparent)]
    Store(#[from] trame_platform::Error),
    #[error(transparent)]
    Job(#[from] jobs::Error),
    #[error(transparent)]
    Wire(#[from] trame_wire::Diagnostic),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Preflight(#[from] Failure),
}
pub type Result<T> = std::result::Result<T, Error>;
fn require(value: bool, reason: &'static str) -> Result<()> {
    if value {
        Ok(())
    } else {
        Err(Error::Blocked(reason))
    }
}
fn read(run: &Run, slot: &str) -> Result<Vec<u8>> {
    Ok(run.read_verified(&run.binding(slot)?)?)
}
fn optional(run: &Run, slot: &str) -> Result<Option<Vec<u8>>> {
    match run.binding(slot) {
        Ok(r) => Ok(Some(run.read_verified(&r)?)),
        Err(trame_platform::Error::Missing) => Ok(None),
        Err(e) => Err(e.into()),
    }
}
fn store(run: &Run, slot: &str, data: &[u8]) -> Result<Artifact> {
    let grant = run.workspace(StoreRole::Coordinator, &[], &[slot])?;
    grant.put_once(slot, data)?;
    Ok(Artifact::from_bytes(slot, data)?)
}
fn pin(run: &Run, slot: &str, data: &[u8]) -> Result<()> {
    match optional(run, slot)? {
        None => {
            store(run, slot, data)?;
        }
        Some(existing) => require(existing == data, "changed search policy")?,
    }
    Ok(())
}
fn closed<T: Serialize + serde::de::DeserializeOwned>(data: &[u8]) -> Result<T> {
    let v = parse_attachment(data)?;
    let t: T = serde_json::from_value(v.clone())?;
    require(serde_json::to_value(&t)? == v, "evidence shape")?;
    Ok(t)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Plan {
    /// Pin source upfront for a separately declared non-autonomous build.
    pub fixed: Option<Artifact>,
    pub allow_partition: bool,
    pub allow_prompt: bool,
    pub verification_reserved: bool,
}
impl Plan {
    pub fn autonomous(allow_prompt: bool) -> Self {
        Self {
            fixed: None,
            allow_partition: true,
            allow_prompt,
            verification_reserved: true,
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Retry,
    Blocked,
    Ready,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Attempt {
    pub format: String,
    pub run: String,
    pub job: String,
    pub attempt: u32,
    pub method: Method,
    pub contract: Artifact,
    pub request: Artifact,
    pub prompt: Option<Artifact>,
    pub completion: Option<Artifact>,
    pub reply: Option<Artifact>,
    pub source: Option<Artifact>,
    pub method_status: Option<State>,
    pub diagnostics: Vec<Finding>,
    pub outcome: Outcome,
    pub input: Option<u16>,
    pub pc: Option<u8>,
    pub expected: Option<[u16; 3]>,
    pub observed: Option<[u16; 3]>,
}
impl Attempt {
    fn finding(&mut self, code: &str, detail: String) {
        self.diagnostics.push(Finding {
            code: code.into(),
            detail,
            input: self.input,
            witness: None,
        });
    }
    fn failed(&mut self, f: Failure) {
        self.input = f.input;
        self.pc = f.pc;
        self.expected = f.expected;
        self.observed = f.observed;
        self.finding(&f.code, f.detail);
    }
    fn evidence(&self, run: &Run) -> Result<Artifact> {
        let data = serde_json::to_vec(self)?;
        parse_attachment(&data)?;
        store(run, &format!("attempt.builder.{}", self.attempt), &data)
    }
}

/// A host may challenge and discard a ready candidate, then request the next
/// freshly charged proposal. Dropping this value never refunds a charge.
pub struct Ready<'a> {
    agreement: &'a Agreement,
    run: &'a Run,
    candidate: Candidate,
    receipt: AcceptedReply,
    attempt: Attempt,
    evidence: Artifact,
}
impl Ready<'_> {
    pub fn candidate(&self) -> &Candidate {
        &self.candidate
    }
    pub fn attempt(&self) -> &Attempt {
        &self.attempt
    }
    pub fn select(self) -> Result<Candidate> {
        self.agreement.ensure_current()?;
        self.evidence
            .verify(&read(self.run, &self.evidence.name)?)?;
        require(optional(self.run, "stop")?.is_none(), "run stopped")?;
        // Never allow an older retained candidate to bypass a later dispute.
        require(
            optional(
                self.run,
                &format!("attempt.builder.{}", self.attempt.attempt + 1),
            )?
            .is_none(),
            "a later candidate was attempted",
        )?;
        let grant = self.agreement.builder()?;
        // A fresh job and final selection race for the same immutable slot.
        // This precedes dispatch, so an in-flight reply cannot be bypassed.
        pin(
            self.run,
            &format!("job.builder.action.{}", self.attempt.attempt),
            b"select",
        )?;
        let data = serde_json::to_vec(&self.evidence)?;
        store(self.run, "job.builder.selection", &data)?;
        self.receipt.commit_to(&grant)?;
        self.agreement.ensure_current()?;
        Ok(self.candidate)
    }
}
pub enum Step<'a> {
    Failed(Box<Attempt>),
    Ready(Box<Ready<'a>>),
}

pub struct Search<'a> {
    run: &'a Run,
    agreement: &'a Agreement,
    jobs: Coordinator,
    plan: Plan,
    regressions: Vec<Regression>,
}

fn validate_ports(view: &Snapshot, agreement: &Agreement) -> Result<Vec<Regression>> {
    require(
        view.references().count() == 4 && view.get("contract")? == agreement.contract().raw_bytes(),
        "builder contract not exact",
    )?;
    require(
        view.get("semantics")? == SEMANTICS,
        "unapproved machine semantics",
    )?;
    require(
        parse_attachment(view.get("constraints")?)? == serde_json::json!([]),
        "unsupported additional constraints",
    )?;
    Ok(parse_regressions(view.get("regressions")?)?)
}
fn check_artifacts(
    agreement: &Agreement,
    source: &[u8],
    derivations: &[u8],
    tests: &[u8],
    regressions: &[Regression],
) -> Result<Candidate> {
    require(
        parse_attachment(derivations)? == serde_json::json!([]),
        "unsupported derivation scheme",
    )?;
    let mut cases = regressions.to_vec();
    cases.extend(parse_regressions(tests)?);
    Ok(preflight(agreement.contract(), source, &cases)?)
}
impl<'a> Search<'a> {
    pub fn open(
        run: &'a Run,
        agreement: &'a Agreement,
        policy: Policy,
        plan: Plan,
    ) -> Result<Self> {
        agreement.ensure_current()?;
        require(
            run.id() == agreement.run_id()
                && policy.run == run.id()
                && policy.profile == "um16"
                && run.mode() != Mode::Example
                && plan.verification_reserved,
            "run, profile or verification reservation",
        )?;
        agreement.alignment().verify(&read(run, "alignment")?)?;
        require(optional(run, "stop")?.is_none(), "stopped accounting run")?;
        if let Some(fixed) = &plan.fixed {
            require(
                run.mode() == Mode::Ordinary
                    && !plan.allow_partition
                    && !plan.allow_prompt
                    && fixed.name == "source"
                    && fixed.bytes as usize <= jobs::MAX_RECORD,
                "fixed source must be pinned in ordinary mode without replacement",
            )?;
        }
        for (reference, expected) in [
            (&policy.policy, "policy"),
            (&policy.model, "model"),
            (&policy.adapter, "generator"),
            (&policy.verification, "test-plan"),
        ] {
            require(
                reference.name == expected && reference.bytes > 0,
                "installed policy role",
            )?;
            reference.verify(&read(run, expected)?)?;
        }
        let view = agreement.builder()?.snapshot()?;
        for r in view.references() {
            require(
                run.binding(&r.name)? == *r && run.read_verified(r)? == view.get(&r.name)?,
                "builder accounting context",
            )?;
        }
        let regressions = validate_ports(&view, agreement)?;
        let jobs = Coordinator::open(run.clone(), policy)?;
        pin(run, "job.builder.plan", &serde_json::to_vec(&plan)?)?;
        Ok(Self {
            run,
            agreement,
            jobs,
            plan,
            regressions,
        })
    }
    fn next(&self) -> Result<(u32, Vec<Regression>)> {
        self.agreement.ensure_current()?;
        require(
            optional(self.run, "stop")?.is_none()
                && optional(self.run, "job.builder.selection")?.is_none()
                && optional(self.run, "source")?.is_none(),
            "run stopped or already selected",
        )?;
        let policy = self.jobs.policy();
        let mut number = 1;
        let mut regressions = self.regressions.clone();
        for index in 1..=policy.max_attempts {
            let name = format!("attempt.jobs.{index}");
            let Some(frame) = optional(self.run, &name)? else {
                break;
            };
            let job = parse_job(&frame)?;
            let j = job.record();
            if j.role != Role::Builder {
                continue;
            }
            require(
                j.attempt == number && j.run == self.run.id(),
                "builder charge sequence",
            )?;
            if number >= policy.candidate_proposals || self.plan.fixed.is_some() {
                return Err(Error::Exhausted);
            }
            let data = optional(self.run, &format!("attempt.builder.{number}"))?
                .ok_or(Error::Blocked("charged attempt lacks final assessment"))?;
            let a: Attempt = closed(&data)?;
            require(
                a.format == "trame.builder-attempt/1"
                    && a.job == j.job
                    && a.attempt == number
                    && a.run == j.run
                    && a.contract == self.agreement.contract().artifact("contract")?,
                "builder attempt binding",
            )?;
            a.request.verify(&frame)?;
            require(
                a.outcome != Outcome::Blocked,
                "a protected review of the earlier attempt is required",
            )?;
            if let (Some(input), Some(expected)) = (a.input, a.expected) {
                regressions.push(Regression { input, expected });
            }
            number += 1;
        }
        Ok((number, regressions))
    }
    /// Run one attempt. The caller supplies the installed supervisor and
    /// optional provider. Only ordinary regression failures reach preflight.
    pub fn step(
        &self,
        broker: &Broker,
        supervisor: &mut dyn Supervisor,
        provider: Option<&mut dyn Provider>,
        fixed: Option<&[u8]>,
    ) -> Result<Step<'a>> {
        let (number, regressions) = self.next()?;
        let policy = self.jobs.policy();
        let worker = match (&self.plan.fixed, fixed) {
            (Some(reference), Some(bytes)) => {
                reference.verify(bytes)?;
                Worker::Fixed(bytes)
            }
            (None, None) if number == 1 => Worker::Direct,
            (None, None) if number == 2 && self.plan.allow_partition => Worker::Partition,
            (None, None) if self.plan.allow_prompt => {
                Worker::Prompt(provider.ok_or(Error::Blocked("no approved provider"))?)
            }
            (None, None) => return Err(Error::Exhausted),
            _ => return Err(Error::Blocked("attempt to substitute a fixed source")),
        };
        let mut adapter = Adapter::new(worker);
        let method = adapter.method();
        let view = self.agreement.builder()?.snapshot()?;
        let inputs = Role::Builder
            .inputs()
            .iter()
            .map(|port| {
                Ok(Binding {
                    port: (*port).into(),
                    value: Artifact::from_bytes(port, view.get(port)?)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let id = format!(
            "builder.{}.{number}",
            Artifact::from_bytes("run", self.run.id().as_bytes())?.sha256
        );
        let job = Job {
            format: "trame.job/1".into(),
            run: self.run.id().into(),
            job: id.clone(),
            role: Role::Builder,
            attempt: number,
            profile: "um16".into(),
            policy: policy.policy.clone(),
            inputs,
            limit: policy.per_job,
        };
        let job = parse_job(&frame(&serde_json::to_vec(&job)?)?)?;
        let ctx = SealedContext::new(job.record(), view, &[])?;
        // The output namespace is permanently private. A missing result and
        // occupied reservation cannot authorize a duplicate provider call.
        if number > 1 {
            pin(
                self.run,
                &format!("job.builder.action.{}", number - 1),
                b"continue",
            )?;
        }
        let out = broker.reserve(&id, &id, self.run.mode(), self.run.epoch())?;
        let dispatched = self
            .jobs
            .dispatch(&job, &ctx, &out, supervisor, &mut adapter);
        if !adapter.called && matches!(dispatched, Err(jobs::Error::Budget)) {
            return Err(Error::Exhausted);
        }
        if !adapter.called {
            return match dispatched {
                Err(e) => Err(e.into()),
                Ok(_) => Err(Error::Blocked("supervisor omitted generator invocation")),
            };
        }
        let retain = |kind: &str, data: &Option<Vec<u8>>| {
            data.as_ref()
                .map(|bytes| store(self.run, &format!("job.builder.{number}.{kind}"), bytes))
                .transpose()
        };
        let mut attempt = Attempt {
            format: "trame.builder-attempt/1".into(),
            run: self.run.id().into(),
            job: id,
            attempt: number,
            method,
            contract: self.agreement.contract().artifact("contract")?,
            request: Artifact::from_bytes("request", job.raw_bytes())?,
            prompt: retain("prompt", &adapter.prompt)?,
            completion: retain("completion", &adapter.raw)?,
            reply: adapter
                .reply
                .as_ref()
                .map(|data| Artifact::from_bytes("builder-reply", data))
                .transpose()?,
            source: None,
            method_status: None,
            diagnostics: vec![],
            outcome: Outcome::Retry,
            input: None,
            pc: None,
            expected: None,
            observed: None,
        };
        let receipt = match dispatched {
            Ok(receipt) => receipt,
            Err(e) => {
                if !matches!(
                    e,
                    jobs::Error::Invalid(_) | jobs::Error::Json(_) | jobs::Error::Wire(_)
                ) {
                    attempt.outcome = Outcome::Blocked;
                }
                attempt.finding("proposal.failed", e.to_string());
                attempt.evidence(self.run)?;
                return Ok(Step::Failed(Box::new(attempt)));
            }
        };
        let reply = receipt.reply();
        if adapter.reply.as_deref() != Some(reply.raw_bytes()) {
            attempt.outcome = Outcome::Blocked;
            attempt.finding(
                "proposal.identity",
                "Supervisor returned a different reply.".into(),
            );
            attempt.evidence(self.run)?;
            return Ok(Step::Failed(Box::new(attempt)));
        }
        let status = reply.record().state;
        attempt.method_status = Some(status);
        attempt.diagnostics = reply.record().diagnostics.clone();
        if status != State::Proposed {
            if matches!(status, State::Question | State::Conflict) {
                attempt.outcome = Outcome::Blocked;
            }
            attempt.evidence(self.run)?;
            return Ok(Step::Failed(Box::new(attempt)));
        }
        let source = read(&out, "source")?;
        attempt.source = Some(Artifact::from_bytes("source", &source)?);
        let candidate = match check_artifacts(
            self.agreement,
            &source,
            &read(&out, "derivations")?,
            &read(&out, "tests")?,
            &regressions,
        ) {
            Ok(candidate) => candidate,
            Err(e) => {
                match e {
                    Error::Preflight(f) => attempt.failed(f),
                    _ => attempt.finding("proposal.structure", e.to_string()),
                }
                attempt.evidence(self.run)?;
                return Ok(Step::Failed(Box::new(attempt)));
            }
        };
        self.agreement.ensure_current()?;
        attempt.outcome = Outcome::Ready;
        let evidence = attempt.evidence(self.run)?;
        Ok(Step::Ready(Box::new(Ready {
            agreement: self.agreement,
            run: self.run,
            candidate,
            receipt,
            attempt,
            evidence,
        })))
    }
    /// Recompute a sealed selection after restart, including original charges,
    /// input bindings, output references and full contract preflight. There is
    /// no stored "success" fast path. Incomplete selections stay private.
    pub fn replay(&self) -> Result<(Candidate, Attempt)> {
        self.agreement.ensure_current()?;
        require(optional(self.run, "stop")?.is_none(), "run stopped")?;
        let reference: Artifact = closed(&read(self.run, "job.builder.selection")?)?;
        let log = read(self.run, &reference.name)?;
        reference.verify(&log)?;
        let a: Attempt = closed(&log)?;
        require(
            a.format == "trame.builder-attempt/1"
                && reference.name == format!("attempt.builder.{}", a.attempt)
                && a.run == self.run.id()
                && a.contract == self.agreement.contract().artifact("contract")?
                && a.outcome == Outcome::Ready
                && a.diagnostics.is_empty()
                && a.method_status == Some(State::Proposed),
            "invalid generation ledger",
        )?;
        let mut selected = None;
        let view = self.agreement.builder()?.snapshot()?;
        for i in 1..=self.jobs.policy().max_attempts {
            let Some(frame) = optional(self.run, &format!("attempt.jobs.{i}"))? else {
                break;
            };
            let job = parse_job(&frame)?;
            let j = job.record();
            if j.role == Role::Builder {
                require(
                    selected.is_none(),
                    "later attempt invalidates earlier selection",
                )?;
                if j.job == a.job {
                    require(
                        j.run == a.run
                            && j.attempt == a.attempt
                            && j.policy == self.jobs.policy().policy
                            && j.profile == "um16",
                        "wrong charged job",
                    )?;
                    for b in &j.inputs {
                        b.value.verify(view.get(&b.port)?)?;
                    }
                    a.request.verify(&frame)?;
                    selected = Some((job, i));
                }
            }
        }
        let (job, index) = selected.ok_or(Error::Blocked("no charge for selection"))?;
        require(
            read(self.run, &format!("job.builder.action.{}", a.attempt))? == b"select",
            "wrong attempt disposition",
        )?;
        // Internal job receipts are serialized by the supervisor integration.
        // Check the exact stored bytes as well as the decoded fields.
        let original = read(self.run, &format!("job.result.{index}"))?;
        let receipt: jobs::Receipt = serde_json::from_slice(&original)?;
        let approved = self.jobs.policy();
        require(
            serde_json::to_vec(&receipt)? == original
                && receipt.model == approved.model
                && receipt.adapter == approved.adapter
                && receipt.complete
                && receipt.verification_reserved
                && receipt.request_closed
                && receipt.reply_eof
                && receipt.exit_success
                && receipt.usage.fits(job.record().limit)
                && job.record().limit.fits(approved.per_job),
            "incomplete supervision",
        )?;
        let recorded = receipt
            .proposal
            .ok_or(Error::Blocked("missing recorded proposal"))?;
        let data = read(self.run, "builder-reply")?;
        require(
            recorded.reply_frame == data && recorded.artifacts.len() == 3,
            "recorded proposal identity",
        )?;
        a.reply
            .as_ref()
            .ok_or(Error::Blocked("no reply"))?
            .verify(&data)?;
        let reply = parse_reply(&data, job.record())?;
        require(reply.record().state == State::Proposed, "no proposal")?;
        for binding in &reply.record().outputs {
            let slot = jobs::output_name(Role::Builder, &binding.port)?;
            require(binding.value.name == slot, "output role")?;
            let bytes = read(self.run, slot)?;
            binding.value.verify(&bytes)?;
            require(
                recorded
                    .artifacts
                    .iter()
                    .any(|o| o.port == binding.port && o.bytes == bytes),
                "recorded output identity",
            )?;
        }
        let source = read(self.run, "source")?;
        a.source
            .as_ref()
            .ok_or(Error::Blocked("missing source identity"))?
            .verify(&source)?;
        let ctx = SealedContext::new(job.record(), view, &[])?;
        match a.method {
            Method::Fixed => {
                self.plan
                    .fixed
                    .as_ref()
                    .ok_or(Error::Blocked("unapproved fixed source"))?
                    .verify(&source)?;
            }
            Method::Direct => require(
                crate::direct_source(self.agreement.contract())? == source,
                "changed direct lowering",
            )?,
            Method::Partition => require(
                self.plan.allow_partition
                    && crate::repair::partition(self.agreement.contract())
                        .map_err(Error::Blocked)?
                        == source,
                "changed alternative lowering",
            )?,
            Method::Prompt => {
                require(self.plan.allow_prompt, "unapproved model")?;
                let transcript = |r: &Option<Artifact>, name: &str| -> Result<Vec<u8>> {
                    let artifact = r
                        .as_ref()
                        .ok_or(Error::Blocked("missing model transcript"))?;
                    require(
                        artifact.name == format!("job.builder.{}.{name}", a.attempt),
                        "wrong transcript role",
                    )?;
                    let bytes = read(self.run, &artifact.name)?;
                    artifact.verify(&bytes)?;
                    Ok(bytes)
                };
                require(
                    transcript(&a.prompt, "prompt")?
                        == crate::proposal::prompt(job.record(), &ctx)?
                        && crate::proposal::parse_completion(
                            job.record(),
                            &transcript(&a.completion, "completion")?,
                        )?
                        .reply_frame
                            == data,
                    "model transcript did not replay",
                )?;
            }
        }
        let candidate = check_artifacts(
            self.agreement,
            &source,
            &read(self.run, "derivations")?,
            &read(self.run, "tests")?,
            &self.regressions,
        )?;
        self.agreement.ensure_current()?;
        Ok((candidate, a))
    }
}
