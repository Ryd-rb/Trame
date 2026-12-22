//! Private M1 assembly. The builder never receives a publication handle.
//! Recheck the sealed selection before issuing a proposal. A proposal can
//! be scored privately but cannot be executed as an approved package.
use crate::{
    Checked, Engines, Error, Objects, Result, add, audit, ledgers, probes, read, recompute, record,
    require, schema,
};
use trame_alignment::Agreement;
use trame_intake::Frozen;
use trame_package::{Admission, Closure, Mode, closed};
use trame_platform::Run;
use trame_synthesis::search::{Plan, Search};
use trame_wire::{Artifact, Request, Status, Verdict, compact};

pub fn plan_bytes() -> Result<Vec<u8>> {
    Ok(compact::to_vec(&schema::Plan::default())?)
}
pub struct Build<'a> {
    pub run: &'a Run,
    pub agreement: &'a Agreement,
    pub frozen: &'a Frozen,
    pub engines: &'a Engines<'a>,
}
pub struct Proposal {
    map: Objects,
    admission: Admission,
}
impl Proposal {
    /// Restricted to the protected run. No dependency here is an approval.
    pub fn run(&self) -> &str {
        &self.admission.run
    }
    pub fn mode(&self) -> Mode {
        self.admission.mode
    }
    pub fn request(&self) -> &Artifact {
        &self.admission.request
    }
    pub fn verdict(&self) -> &Artifact {
        &self.admission.verdict
    }
    pub fn subject(&self) -> &Artifact {
        &self.admission.subject
    }
    pub fn private_binary(&self) -> &[u8] {
        &self.map["binary"]
    }
}

pub(super) fn issue(b: Build<'_>) -> Result<Proposal> {
    let Build {
        run,
        agreement,
        frozen,
        engines: e,
    } = b;
    let mode = match run.mode() {
        trame_platform::Mode::Example => {
            return Err(Error::Invalid("example has no release authority"));
        }
        trame_platform::Mode::Ordinary => Mode::Ordinary,
        trame_platform::Mode::Trial => Mode::Trial,
    };
    require(
        run.id() == frozen.run_id() && run.id() == agreement.run_id(),
        "mixed-run context",
    )?;
    frozen.ensure_open()?;
    agreement.ensure_current()?;
    for a in [
        frozen.reference(),
        frozen.history_ref(),
        frozen.log_ref(),
        agreement.alignment(),
    ] {
        a.verify(&read(run, &a.name)?)?;
    }
    let mut map = Objects::new();
    let mut copy = |slot: &str| add(&mut map, slot, &read(run, slot)?);
    let objective = copy("objective")?;
    let history = copy("history")?;
    let intake = copy("intake-log")?;
    let alignment = copy("alignment")?;
    for i in 0..frozen.revision() - 1 {
        copy(&format!("objective.{i}"))?;
    }
    let contract = copy("contract")?;
    let alternate = copy("independent")?;
    let review = copy("review")?;
    copy("challenge-log")?;
    let tool = e.tools;
    for a in [
        &tool.compiler,
        &tool.generator,
        &tool.runner,
        &tool.checker,
        &tool.environment,
        &tool.policy,
    ] {
        require(
            copy(&a.name)? == *a,
            "installed tool differs from local grant",
        )?;
    }
    let checker = copy("job.adversary")?;
    let test_plan = copy("test-plan")?;
    e.check(run.id(), tool, &checker, &test_plan)?;
    require(
        map["test-plan"] == plan_bytes()?,
        "unapproved verification plan",
    )?;
    contract.verify(agreement.contract().raw_bytes())?;
    alternate.verify(agreement.independent().raw_bytes())?;
    review.verify(agreement.review().raw_bytes())?;
    let tools = record(&mut map, "tools", tool)?;
    // The aligned roles see only the solution-free semantics. The evidence
    // package binds the exact normative machine chapter in its own namespace.
    let model = add(&mut map, "model", trame_encode::MODEL_BYTES)?;
    let plan: Plan = closed(&read(run, "job.builder.plan")?)?;
    let search = Search::open(run, agreement, e.jobs.clone(), plan)?;
    let (a, chosen) = search.replay()?;
    let source = add(&mut map, "source", a.source())?;
    let binary = add(&mut map, "binary", a.binary())?;
    for stage in &ledgers::NAMES[1..4] {
        add(&mut map, stage, a.source())?;
    }
    let g = audit::collect(
        run,
        e.jobs,
        chosen.attempt,
        &mut map,
        source,
        frozen.governing_contract(),
    )?;
    let generation = record(&mut map, "generation-log", &g)?;
    let challenge = trame_challenge_port::challenge(e.adversary, agreement, &a)?;
    let receipt = add(&mut map, "challenger-reply", challenge.raw())?;
    let tests = probes::run(e.adversary, agreement.contract(), &a, &mut map)?;
    let challenge_log = record(
        &mut map,
        "challenge-results",
        &schema::Challenge {
            format: "trame.challenges/1".into(),
            model: "UM16/1".into(),
            checker,
            receipt,
            probes: tests,
        },
    )?;
    let checked = ledgers::verify(
        e.inventory,
        e.scratch,
        run.id(),
        agreement.contract(),
        agreement.independent(),
        &a,
    )?;
    require(
        challenge.stages() == &[checked.results()[0].clone(), checked.results()[4].clone()],
        "checkers disagree",
    )?;
    let mut streams = vec![];
    for s in checked.results() {
        let r = add(&mut map, &s.replay.name, a.stream())?;
        require(r == s.replay, "full replay binding")?;
        streams.push(r);
    }
    let proof = add(&mut map, "evidence", checked.report())?;
    let request = record(
        &mut map,
        "request",
        &Request {
            format: "um.request/1".into(),
            run: run.id().into(),
            objective: objective.clone(),
            history: history.clone(),
            contract,
            review: review.clone(),
            model,
            tools,
            stages: checked.stages().to_vec(),
            evidence: vec![generation.clone(), challenge_log.clone(), test_plan],
        },
    )?;
    let verdict = record(
        &mut map,
        "verdict",
        &Verdict {
            format: "um.verdict/1".into(),
            request: request.clone(),
            checker: tool.checker.clone(),
            status: Status::Eligible,
            diagnostics: vec![],
            stages: checked.results().to_vec(),
            released: Some(binary.clone()),
        },
    )?;
    let replay = record(
        &mut map,
        "replay",
        &schema::Replay {
            format: "trame.replay/1".into(),
            run: run.id().into(),
            request: request.clone(),
            verdict: verdict.clone(),
            proof,
            streams,
        },
    )?;
    let provenance = record(
        &mut map,
        "provenance",
        &schema::Provenance {
            format: "trame.provenance/1".into(),
            run: run.id().into(),
            revision: frozen.revision(),
            objective,
            history,
            review,
            generation,
            challenge: challenge_log,
            intake,
            alignment,
        },
    )?;
    let admission = Admission {
        format: "trame.admission/1".into(),
        run: run.id().into(),
        profile: "um16".into(),
        request,
        verdict,
        subject: binary,
        policy: tool.policy.clone(),
        provenance,
        replay,
        mode,
        trial: None,
    };
    frozen.ensure_open()?;
    agreement.ensure_current()?;
    Ok(Proposal { map, admission })
}

/// Dispatch exactly one protected evaluation. The evaluator's private oracle,
/// controls, keys and detailed audit never enter the run or a diagnostic.
/// The durable reservation comes before the call. A lost result cannot be
/// retried, and a lost acknowledgement is recovered by sealing the same result.
/// The scorer service retains its detailed private audit internally. The
/// separate write-once sink persists the redacted score even on discrepancy.
pub fn score(
    run: &Run,
    p: &Proposal,
    evaluator: impl FnOnce(&trame_platform::Snapshot) -> Result<trame_approval::Trial>,
    private_receipt: impl FnOnce(&[u8]) -> Result<()>,
) -> Result<()> {
    use trame_platform::Role;
    require(
        p.mode() == Mode::Trial && run.mode() == trame_platform::Mode::Trial && run.id() == p.run(),
        "private trial required",
    )?;
    let inputs = [
        "request",
        "verdict",
        "binary",
        "replay",
        "policy",
        "objective",
        "source-stream",
        "preopt-stream",
        "postopt-stream",
        "target-stream",
        "binary-stream",
    ];
    let pins = inputs
        .into_iter()
        .map(|slot| crate::publication::pin(run, slot, &p.map[slot]))
        .collect::<Result<Vec<_>>>()?;
    let grant = run.workspace(Role::Scorer, &pins, &["trial"])?;
    let view = grant.snapshot()?;
    let slot = "job.scoring";
    run.workspace(Role::Coordinator, &[], &[slot])?
        .put_once(slot, &compact::to_vec(p.request())?)?;
    let result = evaluator(&view).and_then(|report| {
        let raw = compact::to_vec(&report)?;
        private_receipt(&raw)?;
        report.check_subject(p.run(), p.request(), p.verdict(), p.subject())?;
        grant.put_once("trial", &raw)?;
        Ok(())
    });
    if let Err(failure) = result {
        run.cancel()?;
        return match failure {
            Error::Approval(_) => Err(Error::Invalid("private trial rejected")),
            _ => Err(Error::Unresolved("private trial quarantined")),
        };
    }
    Ok(())
}

pub(super) fn trial_record(run: &Run, request: &Artifact) -> Result<Vec<u8>> {
    use trame_platform::Role;
    let reservation = run.binding("job.scoring")?;
    require(
        run.producer(&reservation)? == Role::Coordinator
            && run.read_verified(&reservation)? == compact::to_vec(request)?,
        "scoring reservation",
    )?;
    let r = match run.binding("trial") {
        Ok(r) => r,
        Err(trame_platform::Error::Missing) => {
            return Err(Error::Unresolved("private score missing"));
        }
        Err(e) => return Err(e.into()),
    };
    require(run.producer(&r)? == Role::Scorer, "wrong scoring authority")?;
    Ok(run.read_verified(&r)?)
}

/// Only the protected publication service may recover an acknowledgement.
/// Reissue the exact proof from the saved selection without any new worker
/// launch or second call to the evaluator.
pub fn resume_trial(b: Build<'_>) -> Result<Checked> {
    let run = b.run;
    let engines = b.engines;
    require(run.mode() == trame_platform::Mode::Trial, "not a trial")?;
    let request = Artifact::from_bytes("request", &read(run, "request")?)?;
    let raw = trial_record(run, &request)?;
    let t: trame_approval::Trial = closed(&raw)?;
    let binary = Artifact::from_bytes("binary", &read(run, "binary")?)?;
    let verdict = Artifact::from_bytes("verdict", &read(run, "verdict")?)?;
    t.check_subject(run.id(), &request, &verdict, &binary)?;
    seal(issue(b)?, run, engines)
}

/// A trial consumes the stored redacted score only. An ordinary release has no
/// scoring channel. Portable approvals are checked under the installed roots.
pub fn seal(p: Proposal, run: &Run, e: &Engines<'_>) -> Result<Checked> {
    let mut p = p;
    require(
        run.id() == p.run()
            && matches!(
                (p.mode(), run.mode()),
                (Mode::Ordinary, trame_platform::Mode::Ordinary)
                    | (Mode::Trial, trame_platform::Mode::Trial)
            ),
        "changed admission disposition",
    )?;
    if p.mode() == Mode::Trial {
        let raw = trial_record(run, p.request())?;
        let t: trame_approval::Trial = closed(&raw)?;
        t.check_subject(p.run(), p.request(), p.verdict(), p.subject())?;
        p.admission.trial = Some(add(&mut p.map, "trial", &raw)?);
    } else {
        require(
            matches!(run.binding("trial"), Err(trame_platform::Error::Missing))
                && matches!(
                    run.binding("job.scoring"),
                    Err(trame_platform::Error::Missing)
                ),
            "unexpected trial evidence",
        )?;
    }
    record(&mut p.map, "admission", &p.admission)?;
    let c = Closure::assemble(p.map, &schema::Um16)?;
    recompute(&c, run.destination(), run.epoch(), e)
}
