//! Publish only the exact closure reverified in the broker's no-replace
//! transaction. A committed installation alone confers no execution rights.
use crate::{Checked, Engines, Error, Result, recompute, require, schema};
use trame_approval::{Domain, Head, Installed};
use trame_package::{Closure, Mode, result::Observation};
use trame_platform::{self as host, Installation, Role, Run, Ticket};
use trame_wire::Artifact;

/// A read lease on the publisher's independent, protected installation state.
/// Keep the lease (including the current policy and tool registry) locked for
/// the whole operation. Never populate these fields from a proposed package.
pub struct Gate<'a> {
    pub authorities: &'a Installed,
    pub scope: Domain,
    pub current: Option<&'a Head>,
    pub approvals: Option<&'a [u8]>,
}
impl Gate<'_> {
    fn authorize(&self, c: &Checked) -> Result<()> {
        let trial = c
            .subject
            .trial
            .as_ref()
            .map(|_| c.closure.get("trial"))
            .transpose()?;
        let permit = self
            .authorities
            .check(self.current, &c.subject, self.approvals, trial)?;
        require(permit.domain() == self.scope, "authority domain mismatch")
    }
    /// Offline replay requires an independent current head and the publication log.
    /// No model or dispatch service is reachable through this path.
    pub fn replay(&self, package: &Closure, e: &Engines<'_>) -> Result<Artifact> {
        Ok(self.check(package, e)?.subject.verdict)
    }
    fn check(&self, package: &Closure, e: &Engines<'_>) -> Result<Checked> {
        let head = self
            .current
            .ok_or(Error::Unresolved("current head unavailable"))?;
        let c = recompute(package, &head.destination, head.epoch, e)?;
        self.authorize(&c)?;
        Ok(c)
    }
    /// Execute only the VM object constructed from the verified immutable copy.
    pub fn run(&self, package: &Closure, e: &Engines<'_>, k: u16) -> Result<Observation> {
        let checked = self.check(package, e)?;
        let t = checked.program.run(k);
        Ok(Observation {
            result: t.result,
            ticks: t.ticks,
        })
    }
}
fn disposition(m: host::Mode) -> Result<Mode> {
    match m {
        host::Mode::Ordinary => Ok(Mode::Ordinary),
        host::Mode::Trial => Ok(Mode::Trial),
        host::Mode::Example => Err(Error::Invalid("public fixture")),
    }
}
// The job registry has its own model reference. The manifest's model is the
// machine definition. Both are pinned and must use distinct storage slots.
fn storage(role: &str) -> (&str, Role) {
    match role {
        "model" => ("job.machine-model", Role::Coordinator),
        "objective" | "history" | "intake-log" | "provenance" => (role, Role::Intake),
        name if name.starts_with("objective.") => (name, Role::Intake),
        "independent" | "challenge-log" => (role, Role::Critic),
        "contract" | "review" | "alignment" => (role, Role::Alignment),
        "source" => (role, Role::Builder),
        "preopt" | "postopt" | "target" | "binary" => (role, Role::Encoder),
        "challenge-results" | "challenger-reply" => (role, Role::Challenger),
        "verdict" => (role, Role::Checker),
        name if name.ends_with("-stream") => (name, Role::Checker),
        "replay" => (role, Role::Replay),
        "trial" => (role, Role::Scorer),
        "manifest" | "admission" => (role, Role::Publisher),
        _ => (role, Role::Coordinator),
    }
}
pub(super) fn pin(run: &Run, role: &str, data: &[u8]) -> Result<host::Artifact> {
    let (slot, owner) = storage(role);
    let r = match run.binding(slot) {
        Ok(r) => r,
        Err(host::Error::Missing) => run.workspace(owner, &[], &[slot])?.put_once(slot, data)?,
        Err(e) => return Err(e.into()),
    };
    require(
        run.producer(&r)? == owner && run.read_verified(&r)? == data,
        "slot changed or wrong producer",
    )?;
    Ok(r)
}
fn live(run: &Run) -> Result<()> {
    match run.binding("stop") {
        Ok(_) => Err(Error::Unresolved("run has stopped")),
        Err(host::Error::Missing) => Ok(()),
        Err(e) => Err(e.into()),
    }
}
/// Freeze the selected objects in the private broker. The broker's persisted
/// ticket supports restart. Preparing a package grants no public visibility.
pub fn prepare(run: &Run, c: &Checked, gate: &Gate<'_>) -> Result<Ticket> {
    live(run)?;
    let h = &c.subject.head;
    require(
        run.id() == h.run
            && run.destination() == h.destination
            && run.epoch() == h.epoch
            && disposition(run.mode())? == h.mode,
        "wrong publication reservation",
    )?;
    gate.authorize(c)?;
    if h.mode == Mode::Trial {
        require(
            crate::assemble::trial_record(run, &c.subject.request)? == c.closure.get("trial")?,
            "missing or changed private score",
        )?;
    }
    let mut list = vec![pin(run, "manifest", c.closure.raw())?];
    for a in c.closure.roles() {
        list.push(pin(run, &a.name, c.closure.get(&a.name)?)?);
    }
    let ticket = run.publisher()?.prepare(&list)?;
    // No new outputs can appear once prepared. Check a concurrent stop after
    // freezing and check again on every resumed commit.
    live(run)?;
    Ok(ticket)
}
fn reconstruct(i: &Installation) -> Result<Closure> {
    let s = &i.objects;
    let manifest = s.get("manifest")?;
    let mut objects = std::collections::BTreeMap::new();
    for r in s.references().filter(|r| r.name != "manifest") {
        let raw = s.get(&r.name)?;
        if let Some(old) = objects.insert(r.sha256.clone(), raw.to_vec()) {
            require(old == raw, "conflicting stored objects")?;
        }
    }
    let c = Closure::check(manifest.to_vec(), objects, &schema::Um16)?;
    require(
        i.ticket.run == c.manifest().run
            && disposition(i.ticket.mode)? == c.admission().mode
            && i.ticket.manifest == host::Artifact::of("manifest", manifest)?
            && s.producer("manifest")? == Role::Publisher
            && s.references().count() == 1 + c.roles().count(),
        "installation identity or role count",
    )?;
    for a in c.roles() {
        let (slot, actor) = storage(&a.name);
        require(
            s.get(slot)? == c.get(&a.name)? && s.producer(slot)? == actor,
            "wrong installed role",
        )?;
    }
    Ok(c)
}
fn recheck(i: &Installation, gate: &Gate<'_>, e: &Engines<'_>) -> Result<Checked> {
    let c = reconstruct(i)?;
    let checked = recompute(&c, &i.ticket.destination, i.ticket.epoch, e)?;
    gate.authorize(&checked)?;
    Ok(checked)
}
/// Read a committed installation through the broker, then recheck the complete
/// closure and current authorities. The returned bytes still require a fresh
/// execution gate when used later.
pub fn inspect(i: &Installation, gate: &Gate<'_>, e: &Engines<'_>) -> Result<Closure> {
    Ok(recheck(i, gate, e)?.closure)
}
/// Resume the exact ticket. A prior commit is checked idempotently. A private
/// preparation is rechecked inside the installation transaction and must
/// never be retried against a replacement ticket or a different destination.
pub fn commit(run: &Run, ticket: &Ticket, gate: &Gate<'_>, e: &Engines<'_>) -> Result<Artifact> {
    live(run)?;
    let publisher = run.publisher()?;
    if let Some(installed) = publisher.recover(ticket)? {
        return Ok(inspect(&installed, gate, e)?.reference().clone());
    }
    let epoch = gate
        .current
        .ok_or(Error::Unresolved("missing current policy"))?
        .epoch;
    let mut result = None;
    let outcome = publisher.commit(ticket, epoch, |i| match recheck(i, gate, e) {
        Ok(checked) => {
            result = Some(Ok(checked.subject.manifest));
            Ok(())
        }
        Err(error) => {
            result = Some(Err(error));
            Err(host::Error::Denied)
        }
    });
    match (outcome, result) {
        (Ok(()), Some(Ok(identity))) => Ok(identity),
        (Err(host::Error::Denied), Some(Err(e))) => Err(e),
        (Err(e), _) => Err(e.into()),
        _ => Err(Error::Invalid("broker skipped the publication gate")),
    }
}
