//! The package journals are inert exact transcripts. They never supply executable
//! paths, authorities, or a job namespace to use for a fresh dispatch.
use crate::{
    Error, Objects, Result, add, read, require,
    schema::{Entry, Generation},
};
use std::collections::{BTreeMap, BTreeSet};
use trame_jobs::{Job, Policy, Proposal, Receipt, Role, State, parse_job, parse_reply};
use trame_package::closed;
use trame_platform::Run;
use trame_synthesis::search::{Attempt, Outcome, Plan};
use trame_wire::Artifact;

// A signed interpretation is also a paid job. Its request and each sealed
// output must be the same bytes the supervisor accepted, for both readers.
fn paid_outputs(
    job: &Job,
    proposal: &Proposal,
    get: &mut impl FnMut(&str) -> Result<Vec<u8>>,
) -> Result<()> {
    let reply = parse_reply(&proposal.reply_frame, job)?;
    let outputs = &reply.record().outputs;
    require(
        reply.record().state == State::Proposed
            && get(trame_jobs::reply_name(job.role)?)? == proposal.reply_frame
            && outputs.len() == job.role.outputs().len()
            && proposal.artifacts.len() == outputs.len(),
        "unpaid or unsuccessful selected reply",
    )?;
    for binding in outputs {
        let slot = trame_jobs::output_name(job.role, &binding.port)?;
        let b = get(slot)?;
        require(
            binding.value == Artifact::from_bytes(slot, &b)?
                && proposal
                    .artifacts
                    .iter()
                    .filter(|o| o.port == binding.port && o.bytes == b)
                    .count()
                    == 1,
            "selected output substitution",
        )?;
    }
    Ok(())
}

struct Charges<'a> {
    policy: &'a Policy,
    remaining: [u32; 5],
    ids: BTreeSet<String>,
}

impl<'a> Charges<'a> {
    fn next(
        &mut self,
        i: u32,
        attempt: u32,
        get: &mut impl FnMut(&str) -> Result<Vec<u8>>,
    ) -> Result<(trame_jobs::Parsed<Job>, Proposal)> {
        let policy = self.policy;
        let frame = get(&format!("attempt.jobs.{i}"))?;
        let parsed = parse_job(&frame)?;
        let j = parsed.record();
        require(
            i <= policy.max_attempts
                && j.run == policy.run
                && j.job != policy.run
                && j.profile == "um16"
                && j.policy == policy.policy
                && self.ids.insert(j.job.clone()),
            "charge identity",
        )?;
        require(
            j.attempt == attempt
                && j.limit.fits(policy.per_job)
                && j.limit.wall_ms > 0
                && j.limit.memory_mi_b > 0,
            "job attempt or cap",
        )?;
        for (total, charge) in self.remaining.iter_mut().zip(j.limit.values()) {
            *total = total
                .checked_sub(charge)
                .ok_or(Error::Invalid("aggregate budget exceeded"))?;
        }
        let bytes = get(&format!("job.result.{i}"))?;
        let receipt: Receipt = trame_wire::compact::from_slice(&bytes)?;
        require(
            trame_wire::compact::to_vec(&receipt)? == bytes
                && receipt.model == policy.model
                && receipt.adapter == policy.adapter
                && receipt.complete
                && receipt.request_closed
                && receipt.reply_eof
                && receipt.exit_success
                && receipt.verification_reserved
                && receipt.usage.fits(j.limit),
            "supervision record",
        )?;
        let proposal = receipt
            .proposal
            .ok_or(Error::Invalid("missing job proposal"))?;
        Ok((parsed, proposal))
    }

    // Only one completed pair can govern a fresh build. An interrupted,
    // ambiguous or contradictory reading never authorizes an automatic retry.
    fn open(
        run: &str,
        policy: &'a Policy,
        get: &mut impl FnMut(&str) -> Result<Vec<u8>>,
    ) -> Result<Self> {
        require(
            policy.run == run
                && policy.profile == "um16"
                && policy.translation_rounds > 0
                && get("job.policy")? == trame_wire::compact::to_vec(policy)?,
            "generation policy identity",
        )?;
        let mut charges = Self {
            policy,
            remaining: policy.total.values(),
            ids: BTreeSet::new(),
        };
        let mut roles = BTreeSet::new();
        for index in 1..=2 {
            let (request, proposal) = charges.next(index, 1, get)?;
            let slot = match request.record().role {
                Role::Author => "job.author.request",
                Role::Critic => "job.critic.request",
                _ => return Err(Error::Invalid("missing formalization charges")),
            };
            require(
                roles.insert(slot) && get(slot)? == request.raw_bytes(),
                "replaced or repeated formalization",
            )?;
            paid_outputs(request.record(), &proposal, get)?;
        }
        Ok(charges)
    }
}

/// Check the same pair on the live coordinator before any builder launch.
pub(crate) fn paid_pair(run: &Run, policy: &Policy) -> Result<()> {
    Charges::open(run.id(), policy, &mut |slot| read(run, slot))?;
    Ok(())
}

fn ledger(
    run: &str,
    policy: &Policy,
    selected: u32,
    mut get: impl FnMut(&str) -> Result<Vec<u8>>,
) -> Result<(Plan, u32)> {
    require(
        selected > 0 && selected <= policy.candidate_proposals && selected <= policy.max_attempts,
        "attempt budget",
    )?;
    let mut charges = Charges::open(run, policy, &mut get)?;
    let plan: Plan = closed(&get("job.builder.plan")?)?;
    require(plan.verification_reserved, "no verification budget")?;
    let port =
        |slot: &str, raw: &[u8]| -> Result<Artifact> { Ok(Artifact::from_bytes(slot, raw)?) };
    let mut context = BTreeMap::new();
    for slot in ["constraints", "regressions", "semantics", "contract"] {
        context.insert(slot, port(slot, &get(slot)?)?);
    }
    for slot in [
        "derivations",
        "tests",
        "job.author.prompt",
        "job.author.completion",
        "job.critic.prompt",
        "job.critic.completion",
    ] {
        get(slot)?;
    }
    policy.model.verify(&get("model")?)?;
    let chosen: Artifact = closed(&get("job.builder.selection")?)?;
    for i in 3..=policy.max_attempts {
        let attempts = i - 2;
        let (parsed, proposal) = charges.next(i, attempts, &mut get)?;
        let frame = parsed.raw_bytes();
        let j = parsed.record();
        require(j.role == Role::Builder, "late or unsupported job")?;
        for binding in &j.inputs {
            require(
                context.get(binding.port.as_str()) == Some(&binding.value),
                "builder received a different subject",
            )?;
        }
        let slot = format!("attempt.builder.{attempts}");
        let raw = get(&slot)?;
        let a: Attempt = closed(&raw)?;
        require(
            a.format == "trame.builder-attempt/1"
                && a.run == run
                && a.job == j.job
                && a.attempt == attempts
                && a.contract == context["contract"],
            "attempt binding",
        )?;
        a.request.verify(frame)?;
        for (kind, reference) in [("prompt", &a.prompt), ("completion", &a.completion)] {
            if let Some(r) = reference {
                let name = format!("job.builder.{attempts}.{kind}");
                require(r.name == name, "transcript slot")?;
                r.verify(&get(&name)?)?;
            }
        }
        if let Some(reply) = &a.reply {
            reply.verify(&proposal.reply_frame)?;
        }
        if let Some(s) = &a.source {
            let src = proposal
                .artifacts
                .iter()
                .find(|x| trame_jobs::output_name(Role::Builder, &x.port).ok() == Some("source"))
                .ok_or(Error::Invalid("missing attempt source"))?;
            s.verify(&src.bytes)?;
        }
        let action = get(&format!("job.builder.action.{attempts}"))?;
        if attempts == selected {
            chosen.verify(&raw)?;
            require(
                chosen.name == slot
                    && a.outcome == Outcome::Ready
                    && a.diagnostics.is_empty()
                    && action == b"select",
                "selection",
            )?;
            require(
                a.method_status == Some(State::Proposed)
                    && a.reply.as_ref() == Some(&port("builder-reply", &proposal.reply_frame)?),
                "unsuccessful selected reply",
            )?;
            paid_outputs(j, &proposal, &mut get)?;
            require(
                a.source.as_ref() == Some(&port("source", &get("source")?)?),
                "selected source",
            )?;
            return Ok((plan, i));
        }
        require(
            a.outcome != Outcome::Blocked && action == b"continue",
            "missing failure assessment",
        )?;
    }
    Err(Error::Invalid("missing charges"))
}

pub(crate) fn collect(
    run: &Run,
    policy: &Policy,
    selected: u32,
    objects: &mut Objects,
    source: Artifact,
    prior: Option<&Artifact>,
) -> Result<Generation> {
    let mut rows = vec![];
    let mut seen = BTreeSet::new();
    let mut capture = |name: &str| -> Result<Vec<u8>> {
        let bytes = read(run, name)?;
        if seen.insert(name.to_string()) {
            let document = add(objects, &format!("job.audit.{}", rows.len() + 1), &bytes)?;
            rows.push(Entry {
                slot: name.into(),
                document,
            });
        }
        Ok(bytes)
    };
    let (plan, last) = ledger(run.id(), policy, selected, &mut capture)?;
    // Coordinator reservations are contiguous and immutable. No attempt
    // after the selected one can be silently dropped from a package.
    require(
        matches!(
            run.binding(&format!("attempt.jobs.{}", last + 1)),
            Err(trame_platform::Error::Missing)
        ),
        "additional jobs after selection",
    )?;
    if let Some(a) = prior {
        a.verify(&capture("job.prior-contract")?)?;
    }
    // Clarification records are signed, separate context objects. They cannot
    // authorize dropping an earlier clause or serving a different revision.
    let h = trame_wire::parse_history_refs(&read(run, "history")?)?;
    for i in 1..h.len() {
        let name = format!("clarification.{i}");
        match run.binding(&name) {
            Ok(_) => {
                capture(&name)?;
            }
            Err(trame_platform::Error::Missing) => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(Generation {
        format: "trame.generation/1".into(),
        run: run.id().into(),
        actor_log: rows,
        selected,
        policy: policy.policy.clone(),
        source,
        fixed: plan.fixed.is_some(),
    })
}
pub(crate) fn verify(c: &trame_package::Closure, approved: &Policy) -> Result<Plan> {
    let g: Generation = closed(c.get("generation-log")?)?;
    require(
        g.run == c.manifest().run
            && g.policy == approved.policy
            && &g.policy == c.binding("policy")?
            && &g.source == c.binding("source")?,
        "generation identity",
    )?;
    let mut map = BTreeMap::new();
    for row in &g.actor_log {
        let raw = c.get(&row.document.name)?;
        row.document.verify(raw)?;
        require(
            map.insert(row.slot.as_str(), raw).is_none(),
            "duplicate journal slot",
        )?;
    }
    let mut consumed = BTreeSet::from(["job.prior-contract".to_string()]);
    let (plan, _) = ledger(&g.run, approved, g.selected, |name| {
        consumed.insert(name.to_string());
        Ok(map
            .get(name)
            .ok_or(Error::Invalid("missing audit row"))?
            .to_vec())
    })?;
    let h = trame_wire::parse_history_refs(c.get("history")?)?;
    for i in 1..h.len() {
        consumed.insert(format!("clarification.{i}"));
    }
    require(
        map.keys().all(|n| consumed.contains(*n)),
        "surplus audit row",
    )?;
    require(
        map["source"] == c.get("source")?
            && map["contract"] == c.get("contract")?
            && map["independent"] == c.get("independent")?
            && map["challenge-log"] == c.get("challenge-log")?
            && map["semantics"] == trame_alignment::UM16_SEMANTICS,
        "changed selected subject",
    )?;
    require(plan.fixed.is_some() == g.fixed, "source mode")?;
    if let Some(r) = &plan.fixed {
        require(
            r == &g.source && c.admission().mode == trame_package::Mode::Ordinary,
            "fixed source or trial",
        )?;
    }
    Ok(plan)
}
