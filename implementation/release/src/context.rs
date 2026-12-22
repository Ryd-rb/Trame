//! Offline replay of signed human events, both sealed formalizations, role
//! isolation, the finite comparison and the previously charged builder selection.
//! A fresh private broker is used only as scratch. It cannot reach the original
//! broker or authorize a new job, intake event, score or installation.
use crate::{Engines, Error, Result, read, require, schema};
use ring::rand::{SecureRandom, SystemRandom};
use trame_package::{Closure, closed};
use trame_platform::{Broker, Mode, Role, Run, Snapshot};
use trame_synthesis::search::{Plan, Search};
use trame_wire::{
    Artifact, Kind, Record, compact, parse_attachment, parse_history_refs, parse_record,
};

/// Trust anchors acquired before entering the publication transaction.
/// Registry is the authenticated, read-only snapshot of the relevant global
/// human identities. Neither keys nor registry contents come from the package.
pub struct ReviewRoots<'a> {
    pub intake_actor: &'a str,
    pub intake_key: [u8; 32],
    pub registry: &'a Snapshot,
    pub meaning: &'a trame_alignment::Authority,
}
fn put(run: &Run, writer: Role, slot: &str, bytes: &[u8]) -> Result<()> {
    let w = run.workspace(writer, &[], &[slot])?;
    w.put_once(slot, bytes)?;
    Ok(())
}
fn restore_log(run: &Run, c: &Closure, g: &schema::Generation) -> Result<()> {
    for row in &g.actor_log {
        let slot = row.slot.as_str();
        let writer = match slot {
            "translation" | "author-clauses" | "author-reply" => Role::Author,
            "critic-clauses" | "critic-reply" => Role::Critic,
            "source" | "derivations" | "tests" | "builder-reply" => Role::Builder,
            // These have their own package roles. The job audit has already
            // required byte equality with the separately named objects.
            "contract" | "independent" | "challenge-log" => continue,
            s if s.starts_with("clarification.") => Role::Intake,
            _ => Role::Coordinator,
        };
        put(run, writer, slot, c.get(&row.document.name)?)?;
    }
    Ok(())
}
fn restore_intake(
    run: &Run,
    c: &Closure,
    roots: &ReviewRoots<'_>,
    registry: Run,
) -> Result<trame_intake::Frozen> {
    for slot in ["history", "intake-log"] {
        put(run, Role::Intake, slot, c.get(slot)?)?;
    }
    let history = parse_history_refs(c.get("history")?)?;
    let events = parse_attachment(c.get("intake-log")?)?;
    let events = events
        .as_array()
        .ok_or(Error::Invalid("intake event sequence"))?;
    require(history.len() == events.len(), "missing human event")?;
    for (r, event) in history.iter().zip(events) {
        let raw = c.get(&r.name)?;
        r.verify(raw)?;
        put(run, Role::Intake, &r.name, raw)?;
        let parsed = parse_record(Kind::Objective, raw)?;
        let Record::Objective(o) = parsed.record() else {
            return Err(Error::Invalid("history type"));
        };
        let slot = format!(
            "objective.{}",
            Artifact::from_bytes("id", o.id.as_bytes())?.sha256
        );
        let entry = roots.registry.get(&slot)?;
        require(
            roots.registry.producer(&slot)? == Role::Intake && entry == compact::to_vec(event)?,
            "unregistered objective event",
        )?;
        put(&registry, Role::Intake, &slot, entry)?;
    }
    Ok(
        trame_intake::Authority::new(roots.intake_actor, roots.intake_key, registry)?
            .resume(run)?,
    )
}
pub(super) fn replay(
    c: &Closure,
    destination: &str,
    epoch: u32,
    e: &Engines<'_>,
    plan: Plan,
) -> Result<()> {
    let dir = tempfile::Builder::new()
        .prefix("recheck-")
        .tempdir_in(e.scratch)?;
    let mut key = [0u8; 32];
    SystemRandom::new()
        .fill(&mut key)
        .map_err(|_| Error::Unresolved("scratch key unavailable"))?;
    {
        let scratch = Broker::create(dir.path().join("private.db"), key)?;
        let mode = match c.admission().mode {
            trame_package::Mode::Ordinary => Mode::Ordinary,
            trame_package::Mode::Trial => Mode::Trial,
        };
        let run = scratch.reserve(&c.manifest().run, destination, mode, epoch)?;
        // Separate registry storage even if the user's run or destination
        // happens to use our scratch registry label.
        let registry = Broker::create(dir.path().join("registry.db"), key)?.reserve(
            "registry",
            "registry",
            Mode::Ordinary,
            1,
        )?;
        let g: schema::Generation = closed(c.get("generation-log")?)?;
        restore_log(&run, c, &g)?;
        let frozen = restore_intake(&run, c, e.roots, registry)?;
        for (writer, slot) in [
            (Role::Coordinator, "policy"),
            (Role::Coordinator, "generator"),
            (Role::Coordinator, "test-plan"),
            (Role::Critic, "independent"),
            (Role::Critic, "challenge-log"),
        ] {
            put(&run, writer, slot, c.get(slot)?)?;
        }
        let prior = match frozen.governing_contract() {
            Some(a) => {
                let data = read(&run, "job.prior-contract")?;
                a.verify(&data)?;
                Some(parse_record(Kind::Contract, &data)?)
            }
            None => {
                require(
                    !g.actor_log.iter().any(|r| r.slot == "job.prior-contract"),
                    "extraneous prior contract",
                )?;
                None
            }
        };
        for (i, (_, q)) in frozen.context().enumerate() {
            let slot = format!("clarification.{i}");
            require(
                q.is_some() == g.actor_log.iter().any(|r| r.slot == slot),
                "unused or missing clarification",
            )?;
        }
        let raw = parse_attachment(c.get("alignment")?)?;
        let report: trame_alignment::Report =
            compact::from_value(raw["statement"]["report"].clone())?;
        let signature: Vec<u8> = compact::from_value(raw["signature"].clone())?;
        let a = e
            .roots
            .meaning
            .decide(&run, &frozen, prior.as_ref(), &report, &signature)?;
        for slot in ["alignment", "review", "contract"] {
            require(
                read(&run, slot)? == c.get(slot)?,
                "recreated meaning differs",
            )?;
        }
        let (candidate, attempt) = Search::open(&run, &a, e.jobs.clone(), plan)?.replay()?;
        require(
            attempt.attempt == g.selected
                && candidate.source() == c.get("source")?
                && candidate.binary() == c.get("binary")?,
            "selected builder did not replay",
        )?;
    }
    dir.close()?;
    Ok(())
}
