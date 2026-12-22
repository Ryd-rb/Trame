//! Offline replay does not have a generation or model capability. Only the
//! independent process ports installed by the host can supply checker results.
use crate::{Error, Objects, Result, audit, ledgers, probes, require, schema};
use std::path::Path;
use trame_approval::Subject;
use trame_package::{Closure, closed};
use trame_process::Installed;
use trame_wire::{
    Artifact, Kind, Record, Request, Status, Tools, Verdict, parse_history_refs, parse_tools,
    read_record,
};

pub struct Engines<'a> {
    pub roots: &'a crate::ReviewRoots<'a>,
    pub inventory: &'a Installed,
    pub adversary: &'a Installed,
    pub scratch: &'a Path,
    /// Host-installed immutable definitions. These are never sourced from the package.
    pub tools: &'a Tools,
    pub jobs: &'a trame_jobs::Policy,
}
impl Engines<'_> {
    pub(crate) fn check(
        &self,
        run: &str,
        tools: &Tools,
        challenger: &Artifact,
        plan: &Artifact,
    ) -> Result<()> {
        if self.tools != tools
            || self.inventory.digest() != tools.checker.sha256
            || self.adversary.digest() != challenger.sha256
            || self.jobs.policy != tools.policy
            || self.jobs.adapter != tools.generator
            || self.jobs.run != run
            || &self.jobs.verification != plan
        {
            return Err(Error::Unresolved(
                "current checker, adapter, policy, budget or tool set changed",
            ));
        }
        for (r, role) in [
            (&tools.compiler, "compiler"),
            (&tools.generator, "generator"),
            (&tools.runner, "runner"),
            (&tools.checker, "checker"),
            (&tools.environment, "environment"),
            (&tools.policy, "policy"),
            (challenger, "job.adversary"),
            (plan, "test-plan"),
        ] {
            require(r.name == role && r.bytes > 0, "invalid tool binding")?;
        }
        Ok(())
    }
}
/// Successful recomputation is a private result. The public execution capability
/// is issued only after checking independently installed authorities and head.
pub struct Checked {
    pub(crate) closure: Closure,
    pub(crate) subject: Subject,
    pub(crate) program: trame_vm::Program,
}
impl Checked {
    pub fn subject(&self) -> &Subject {
        &self.subject
    }
    pub fn closure(&self) -> &Closure {
        &self.closure
    }
}
/// Re-evaluate the exact closure, all proof streams, independent tests, prior
/// charges and the verdict. The caller supplies the protected destination and
/// epoch, which are external to the publication and never learned from it.
pub fn recompute(
    c: &Closure,
    destination: &str,
    epoch: u32,
    tools: &Engines<'_>,
) -> Result<Checked> {
    // Even callers that built a Closure using a different decoder must pass
    // this installed closed graph. Reuse no role interpretation supplied by them.
    let objects = c.values().map(|(k, b)| (k.into(), b.to_vec())).collect();
    let c = Closure::check(c.raw().to_vec(), objects, &schema::Um16)?;
    let run = &c.manifest().run;
    let parse =
        |kind, port| -> Result<_> { Ok(read_record(kind, c.binding(port)?, c.get(port)?)?) };
    let request = parse(Kind::Request, "request")?;
    let verdict = parse(Kind::Verdict, "verdict")?;
    let objective = parse(Kind::Objective, "objective")?;
    let contract = parse(Kind::Contract, "contract")?;
    let alternate = parse(Kind::Contract, "independent")?;
    let review = parse(Kind::Review, "review")?;
    let (Record::Request(r), Record::Verdict(v), Record::Review(rv)) =
        (request.record(), verdict.record(), review.record())
    else {
        return Err(Error::Invalid("wrong record types"));
    };
    let installed = parse_tools(c.get("tools")?)?;
    tools.check(
        run,
        &installed,
        c.binding("job.adversary")?,
        c.binding("test-plan")?,
    )?;
    let role = |name| -> Result<Artifact> { Ok(c.binding(name)?.clone()) };
    let history = parse_history_refs(c.get("history")?)?;
    let mut chain = Vec::new();
    for (i, h) in history.iter().enumerate() {
        let expected = if i + 1 == history.len() {
            "objective".into()
        } else {
            format!("objective.{i}")
        };
        require(h.name == expected, "unrecognized objective history binding")?;
        chain.push(read_record(Kind::Objective, h, c.get(&expected)?)?);
    }
    rv.bind_subjects(&objective, &contract, &alternate)?;
    require(
        rv.challenge_log == role("challenge-log")? && rv.independent == role("independent")?,
        "review binding",
    )?;
    r.bind_subjects(&objective, &contract, &review, c.get("history")?, &chain)?;
    r.bind_model(c.binding("model")?, [ledgers::CIRCUIT, ledgers::FAULTS])?;
    v.bind_request(&request, &installed.checker)?;
    let plan = audit::verify(&c, tools.jobs)?;
    crate::context::replay(&c, destination, epoch, tools, plan)?;
    let generation: schema::Generation = closed(c.get("generation-log")?)?;
    let audit_get = |name: &str| -> Result<&[u8]> {
        let slot = generation
            .actor_log
            .iter()
            .find(|e| e.slot == name)
            .ok_or(Error::Invalid("missing recorded input"))?;
        Ok(c.get(&slot.document.name)?)
    };
    require(
        trame_wire::parse_attachment(audit_get("constraints")?)? == trame_wire::compact::value!([])
            && trame_wire::parse_attachment(audit_get("derivations")?)?
                == trame_wire::compact::value!([]),
        "unsupported constraints or derivations",
    )?;
    let mut cases = trame_synthesis::parse_regressions(audit_get("regressions")?)?;
    cases.extend(trame_synthesis::parse_regressions(audit_get("tests")?)?);
    let candidate = trame_synthesis::preflight(&contract, c.get("source")?, &cases)?;
    require(
        candidate.binary() == c.get("binary")?,
        "final bytes differ from selected program",
    )?;
    for stage in ledgers::NAMES[..4].iter() {
        require(candidate.source() == c.get(stage)?, "non-identity M1 stage")?;
    }
    let challenge = trame_challenge_port::replay(
        tools.adversary,
        &contract,
        &candidate,
        c.get("challenger-reply")?,
    )?;
    let mut probe_objects = Objects::new();
    let probes = probes::run(tools.adversary, &contract, &candidate, &mut probe_objects)?;
    for (n, b) in probe_objects {
        require(c.get(&n)? == b, "negative control differs on replay")?;
    }
    let challenges = schema::Challenge {
        format: "trame.challenges/1".into(),
        model: "UM16/1".into(),
        checker: role("job.adversary")?,
        receipt: role("challenger-reply")?,
        probes,
    };
    require(
        closed::<schema::Challenge>(c.get("challenge-results")?)? == challenges,
        "challenge record differs",
    )?;
    let checked = ledgers::verify(
        tools.inventory,
        tools.scratch,
        run,
        &contract,
        &alternate,
        &candidate,
    )?;
    require(
        checked.report() == c.get("evidence")?,
        "unequal inventory report",
    )?;
    require(
        challenge.stages() == &[checked.results()[0].clone(), checked.results()[4].clone()],
        "independent checker disagreement",
    )?;
    let mut streams = Vec::new();
    for step in checked.results() {
        let s = &step.replay;
        require(
            c.get(&s.name)? == candidate.stream(),
            "different stage proof",
        )?;
        streams.push(s.clone());
    }
    let built = Request {
        format: "um.request/1".into(),
        run: run.clone(),
        objective: role("objective")?,
        history: role("history")?,
        contract: role("contract")?,
        review: role("review")?,
        model: role("model")?,
        tools: role("tools")?,
        stages: checked.stages().to_vec(),
        evidence: vec![
            role("generation-log")?,
            role("challenge-results")?,
            role("test-plan")?,
        ],
    };
    require(&built == r, "reconstructed request differs")?;
    let expected = Verdict {
        format: "um.verdict/1".into(),
        request: role("request")?,
        checker: installed.checker,
        status: Status::Eligible,
        diagnostics: vec![],
        stages: checked.results().to_vec(),
        released: Some(role("binary")?),
    };
    require(v == &expected, "reconstructed verdict differs")?;
    let replay = schema::Replay {
        format: "trame.replay/1".into(),
        run: run.clone(),
        request: role("request")?,
        verdict: role("verdict")?,
        proof: role("evidence")?,
        streams,
    };
    require(
        closed::<schema::Replay>(c.get("replay")?)? == replay,
        "different replay binding",
    )?;
    let revision = chain
        .len()
        .try_into()
        .map_err(|_| Error::Invalid("invalid history length"))?;
    let provenance = schema::Provenance {
        format: "trame.provenance/1".into(),
        run: run.clone(),
        revision,
        objective: role("objective")?,
        history: role("history")?,
        review: role("review")?,
        generation: role("generation-log")?,
        challenge: role("challenge-results")?,
        intake: role("intake-log")?,
        alignment: role("alignment")?,
    };
    require(
        closed::<schema::Provenance>(c.get("provenance")?)? == provenance,
        "invalid provenance bindings",
    )?;
    let subject = Subject::from_closure(&c, destination, epoch, revision)?;
    let program = trame_vm::Program::from_image(c.get("binary")?)
        .map_err(|_| Error::Invalid("final decode"))?;
    program
        .verify_replay(c.get("binary-stream")?)
        .map_err(|_| Error::Invalid("final VM replay"))?;
    Ok(Checked {
        closure: c,
        subject,
        program,
    })
}
