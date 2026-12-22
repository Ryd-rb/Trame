//! Operations on a trusted host. The host resolves paths to read-only grants,
//! reserves destinations and authenticates roles before loading this module.
//! Workers receive none of those handles.
use crate::{
    Build, Checked, Engines, Error, Proposal, Result, issue,
    publication::{self, Gate},
    require,
};
use std::path::Path;
use trame_jobs::Supervisor;
use trame_package::{
    Closure,
    invocation::{Invocation, Selection},
    result::{Command, Failure, Finding, Outcome, Value},
};
use trame_platform::{Broker, Run};
use trame_synthesis::{
    proposal::Provider,
    search::{Outcome as SearchStatus, Plan, Search, Step},
};
use trame_wire::{Artifact, compact};

/// A host-approved immutable copy. The path is only a grant label. The
/// compiler must never reopen that label after validating the bytes.
#[derive(Clone, Copy)]
pub struct Input<'a> {
    pub path: &'a Path,
    pub data: &'a [u8],
}
pub struct Request<'a> {
    pub objective: Input<'a>,
    pub source: Option<Input<'a>>,
    pub destination: &'a Path,
    pub context: Build<'a>,
    pub plan: Plan,
}
// A durable open obligation survives the final failed job and its restart.
// Identity includes the contract and the complete fixed search allowance.
const OUTSTANDING: &str = "prove all UM16 results, effects and coverage for the reviewed contract. The candidate budget is exhausted. A new approved run is required.";
const GOAL: &str = "job.unresolved";
fn exhausted(b: &Build<'_>) -> Result<Proposal> {
    let contract = b.agreement.contract().artifact("contract")?;
    let data = compact::to_vec(&compact::value!({
        "format": "trame.open-goal/1",
        "run": b.run.id(),
        "contract": contract,
        "policy": b.engines.jobs,
        "status": "unresolved",
        "goal": OUTSTANDING
    }))?;
    publication::pin(b.run, GOAL, &data)?;
    Err(Error::Unresolved(OUTSTANDING))
}

impl Request<'_> {
    /// Generate and check privately. A rejected or exhausted proposal conveys
    /// no fact of impossibility. No automatic retries after a terminal stop.
    pub fn propose(
        self,
        command: &Invocation,
        broker: &Broker,
        supervisor: &mut dyn Supervisor,
        mut provider: Option<&mut dyn Provider>,
    ) -> Result<Proposal> {
        let Invocation::Build {
            objective,
            source,
            selection,
            out,
        } = command
        else {
            return Err(Error::Invalid("expected a build"));
        };
        if *selection != Selection::Um16 {
            return Err(Error::Unresolved(
                "requested target requires its own approved profile",
            ));
        }
        let b = &self.context;
        require(
            objective == self.objective.path
                && self.objective.data == b.frozen.raw()
                && out == self.destination
                && source.as_deref() == self.source.map(|s| s.path),
            "invocation does not match the authorized input or destination",
        )?;
        require(
            b.frozen.run_id() == b.run.id() && b.agreement.run_id() == b.run.id(),
            "mixed build contexts",
        )?;
        b.frozen.ensure_open()?;
        b.agreement.ensure_current()?;
        // Even a cancelled vault retains its original transcript. Reading
        // those bytes for audit must never re-open the proposal channel.
        // The builder sees the same terminal state for every scoring result.
        match b.run.binding("job.scoring") {
            Ok(_) => return Err(Error::Unresolved("generation permanently closed")),
            Err(trame_platform::Error::Missing) => (),
            Err(e) => return Err(e.into()),
        }
        crate::audit::paid_pair(b.run, b.engines.jobs)?;
        let fixed = self.source.map(|s| s.data);
        let pinned = fixed
            .map(|s| Artifact::from_bytes("source", s))
            .transpose()?;
        require(
            self.plan.fixed == pinned,
            "fixed or autonomous source changed",
        )?;
        let search = Search::open(b.run, b.agreement, b.engines.jobs.clone(), self.plan)?;
        // A selected result may be reissued after a lost private response. In
        // particular a restart must never turn a charged job into a free retry.
        match b.run.binding("job.builder.selection") {
            Ok(_) => return issue(self.context),
            Err(trame_platform::Error::Missing) => (),
            Err(e) => return Err(e.into()),
        }
        match b.run.binding(GOAL) {
            Ok(_) => return exhausted(b),
            Err(trame_platform::Error::Missing) => (),
            Err(e) => return Err(e.into()),
        }
        let limit = b
            .engines
            .jobs
            .candidate_proposals
            .min(b.engines.jobs.max_attempts);
        for _ in 0..limit {
            let slot = provider.as_mut().map(|p| &mut **p as &mut dyn Provider);
            let step = match search.step(broker, supervisor, slot, fixed) {
                Err(trame_synthesis::search::Error::Exhausted) => return exhausted(b),
                other => other?,
            };
            match step {
                Step::Failed(_) if fixed.is_some() => {
                    return Err(Error::Invalid("the pinned source failed its obligations"));
                }
                Step::Failed(a) if a.outcome == SearchStatus::Retry => continue,
                Step::Failed(_) => return Err(Error::Unresolved("candidate attempt blocked")),
                Step::Ready(ready) => {
                    trame_challenge_port::challenge(
                        b.engines.adversary,
                        b.agreement,
                        ready.candidate(),
                    )?;
                    ready.select()?;
                    return issue(self.context);
                }
            }
        }
        exhausted(b)
    }
}

/// Installation runs under a fresh authority lease. It never consults a
/// generation provider or falls back to another destination.
pub fn install(run: &Run, approved: &Checked, gate: &Gate<'_>, e: &Engines<'_>) -> Result<Outcome> {
    let ticket = publication::prepare(run, approved, gate)?;
    complete(run, &ticket, gate, e)
}
pub fn complete(
    run: &Run,
    ticket: &trame_platform::Ticket,
    gate: &Gate<'_>,
    e: &Engines<'_>,
) -> Result<Outcome> {
    let manifest = publication::commit(run, ticket, gate, e)?;
    Ok(Outcome::success(
        Command::Build,
        run.id(),
        Value::Artifact(manifest),
    )?)
}

/// Read operations take an immutable package and the exact local grant label.
/// A cryptographically valid old approval is insufficient after withdrawal.
pub struct Reader<'a> {
    pub label: &'a Path,
    pub package: &'a Closure,
    pub engines: &'a Engines<'a>,
    pub gate: &'a Gate<'a>,
}
impl Reader<'_> {
    pub fn execute(&self, command: &Invocation) -> Result<Outcome> {
        let package = self.package;
        let id = &package.manifest().run;
        let value = match command {
            Invocation::Replay { package: path } if path == self.label => {
                Value::Artifact(self.gate.replay(package, self.engines)?)
            }
            Invocation::Run { package: path, k } if path == self.label => {
                Value::Observation(self.gate.run(package, self.engines, *k)?)
            }
            Invocation::Analyze { .. } => {
                return Err(Error::Unresolved(
                    "scope-report is required to analyze a run",
                ));
            }
            _ => return Err(Error::Invalid("command outside read grant")),
        };
        Ok(Outcome::success(command.command(), id, value)?)
    }
    /// Recompute before reporting. Publish only a scoped summary of this
    /// installed, verified UM16 result. Keep the report bytes at the host.
    pub fn explain(&self, command: &Invocation) -> Result<(Outcome, Vec<u8>)> {
        let Invocation::Explain { run } = command else {
            return Err(Error::Invalid("expected explain"));
        };
        require(
            run == &self.package.manifest().run,
            "unrelated report request",
        )?;
        let verdict = self.gate.replay(self.package, self.engines)?;
        let c = self.package;
        let report = compact::value!({"format":"trame.explanation/1","run":run,
            "profile":"um16","scope":"all u16 inputs under UM16/1","inputs":65536,
            "request":c.manifest().request,"verdict":verdict,"binary":c.manifest().subject,
            "model":c.binding("model")?,"evidence":c.binding("evidence")?,
            "costs":compact::value!({"programBytes":c.manifest().subject.bytes,"logicalTicks":"per input in binary-stream","trace":c.binding("binary-stream")?}),
            "unresolved":["physical time, energy and peak memory are outside this model"],
            "witnesses":[]});
        let raw = compact::to_vec(&report)?;
        let r = Artifact::from_bytes("report", &raw)?;
        Ok((
            Outcome::success(Command::Explain, run, Value::Artifact(r))?,
            raw,
        ))
    }
}
/// Keep a saved human stop and its evidence. Other errors must never be
/// treated as a proved contradiction.
pub fn stopped(run: &Run) -> Result<Outcome> {
    let stop = trame_intake::Stop::load(run)?;
    let status = match stop.status() {
        trame_intake::Disposition::AskHuman => Failure::AskHuman,
        trame_intake::Disposition::Stop => Failure::Contradiction,
        trame_intake::Disposition::Reject => Failure::Reject,
        trame_intake::Disposition::Unresolved => Failure::Unresolved,
    };
    let items = stop
        .diagnostics()
        .iter()
        .map(|d| Finding {
            code: d.code.clone(),
            detail: d.detail.clone(),
            input: d.input,
            witness: None,
        })
        .collect();
    Ok(Outcome::failure(run.id(), status, items)?)
}

/// Finish an invocation with its trusted run identity. Persist the returned
/// result alongside the host's private evidence. Never echo checker stderr,
/// an evaluator's reply or unchecked model diagnostics into this channel.
/// Other errors remain with the host for authenticated stop or failure handling.
pub fn checked_reply(run: &str, result: Result<Outcome>) -> Result<Outcome> {
    use crate::ledgers::Error as Ledger;
    use trame_approval::Error as Approval;
    use trame_challenge_port::Error as Challenge;
    use trame_process::Error as Process;
    let (code, detail) = match result {
        Ok(out) => {
            require(out.run() == run, "command run changed")?;
            return Ok(out);
        }
        Err(Error::Inventory(
            Ledger::Unresolved(_)
            | Ledger::Process(Process::Deadline | Process::InputLimit | Process::OutputLimit(_))
            | Ledger::Challenge(Challenge::Unresolved(_)),
        )) => (
            "proof.open",
            "Independently verify all five UM16 stages over every input, including results, effects, execution paths and branch outcomes.",
        ),
        Err(
            Error::Challenge(Challenge::Unresolved(_))
            | Error::Process(Process::Deadline | Process::InputLimit | Process::OutputLimit(_)),
        ) => (
            "proof.open",
            "Complete the independent semantic check and required mutation controls for the exact UM16 binary.",
        ),
        Err(Error::Approval(Approval::Missing(_) | Approval::Stale(_))) => (
            "review.missing",
            "Recheck the installed policy, checker semantics and every dependent approval against this exact subject.",
        ),
        Err(Error::Jobs(trame_jobs::Error::Budget)) => (
            "proof.open",
            "The approved job budget is exhausted. Complete the missing independent evidence under a new approved run.",
        ),
        Err(Error::Search(trame_synthesis::search::Error::Exhausted)) => {
            ("proof.open", OUTSTANDING)
        }
        Err(
            Error::Unresolved(detail) | Error::Package(trame_package::Error::Unresolved(detail)),
        ) => ("command.unresolved", detail),
        Err(e) => return Err(e),
    };
    Ok(Outcome::failure(
        run,
        Failure::Unresolved,
        vec![Finding {
            code: code.into(),
            detail: detail.into(),
            input: None,
            witness: None,
        }],
    )?)
}
