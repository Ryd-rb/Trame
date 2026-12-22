//! The package journals are inert exact transcripts. They never supply executable
//! paths, authorities, or a job namespace to use for a fresh dispatch.
use crate::{
    Error, Objects, Result, add, read, require,
    schema::{Entry, Generation},
};
use std::collections::{BTreeMap, BTreeSet};
use trame_jobs::{Policy, Receipt, Role, parse_job};
use trame_package::closed;
use trame_platform::Run;
use trame_synthesis::search::{Attempt, Outcome, Plan};
use trame_wire::Artifact;

fn ledger(
    run: &str,
    policy: &Policy,
    selected: u32,
    mut get: impl FnMut(&str) -> Result<Vec<u8>>,
) -> Result<Plan> {
    require(
        selected > 0 && selected <= policy.candidate_proposals && selected <= policy.max_attempts,
        "attempt budget",
    )?;
    require(
        policy.run == run && policy.profile == "um16",
        "generation policy identity",
    )?;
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
        "translation",
        "author-clauses",
        "author-reply",
        "critic-clauses",
        "critic-reply",
        "job.author.request",
        "job.author.prompt",
        "job.author.completion",
        "job.critic.request",
        "job.critic.prompt",
        "job.critic.completion",
    ] {
        get(slot)?;
    }
    policy.model.verify(&get("model")?)?;
    let chosen: Artifact = closed(&get("job.builder.selection")?)?;
    let mut attempts = 0u32;
    let mut ids = BTreeSet::new();
    let mut roles = BTreeMap::new();
    let mut remaining = policy.total.values();
    for i in 1..=policy.max_attempts {
        let frame = get(&format!("attempt.jobs.{i}"))?;
        let parsed = parse_job(&frame)?;
        let j = parsed.record();
        require(
            j.run == run
                && j.profile == "um16"
                && j.policy == policy.policy
                && ids.insert(j.job.clone()),
            "charge identity",
        )?;
        let count = roles.entry(format!("{:?}", j.role)).or_insert(0u32);
        *count += 1;
        require(
            j.attempt == *count && j.limit.fits(policy.per_job),
            "job attempt or cap",
        )?;
        for (total, charge) in remaining.iter_mut().zip(j.limit.values()) {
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
        if j.role != Role::Builder {
            require(
                matches!(j.role, Role::Author | Role::Critic)
                    && j.attempt <= policy.translation_rounds,
                "unsupported pre-builder charge",
            )?;
            continue;
        }
        attempts += 1;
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
        a.request.verify(&frame)?;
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
            let reply = trame_jobs::parse_reply(&proposal.reply_frame, j)?;
            require(
                reply.record().state == trame_jobs::State::Proposed
                    && a.method_status == Some(trame_jobs::State::Proposed)
                    && a.reply.as_ref() == Some(&port("builder-reply", &proposal.reply_frame)?)
                    && get("builder-reply")? == proposal.reply_frame
                    && proposal.artifacts.len() == 3
                    && reply.record().outputs.len() == 3,
                "unsuccessful selected reply",
            )?;
            for binding in &reply.record().outputs {
                let slot = trame_jobs::output_name(Role::Builder, &binding.port)?;
                let b = get(slot)?;
                require(
                    binding.value == port(slot, &b)?
                        && proposal
                            .artifacts
                            .iter()
                            .filter(|o| o.port == binding.port && o.bytes == b)
                            .count()
                            == 1,
                    "selected output substitution",
                )?;
            }
            require(
                a.source.as_ref() == Some(&port("source", &get("source")?)?),
                "selected source",
            )?;
            break;
        }
        require(
            a.outcome != Outcome::Blocked && action == b"continue",
            "missing failure assessment",
        )?;
    }
    require(attempts == selected, "missing charges")?;
    Ok(plan)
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
    require(
        capture("job.policy")? == trame_wire::compact::to_vec(policy)?,
        "policy changed",
    )?;
    let plan = ledger(run.id(), policy, selected, &mut capture)?;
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
    let expected = trame_wire::compact::to_vec(approved)?;
    require(
        map.get("job.policy") == Some(&expected.as_slice()) && approved.policy == g.policy,
        "unapproved job policy",
    )?;
    let mut consumed = BTreeSet::from(["job.policy".to_string(), "job.prior-contract".to_string()]);
    let plan = ledger(&g.run, approved, g.selected, |name| {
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
