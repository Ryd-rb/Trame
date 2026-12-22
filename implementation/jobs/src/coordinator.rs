use crate::*;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use trame_platform::{Role as StoreRole, Run};

/// Installed trusted policy, never decoded from an adapter's answer. Full job
/// allocations are charged, even after failure or crash; no refunds on restart.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub run: String,
    pub profile: String,
    pub policy: Artifact,
    pub model: Artifact,
    pub adapter: Artifact,
    pub verification: Artifact,
    pub per_job: Budget,
    pub total: Budget,
    pub max_attempts: u32,
    pub translation_rounds: u32,
    pub candidate_proposals: u32,
}
impl Policy {
    fn validate(&self) -> Result<()> {
        identifier(&self.run)?;
        identifier(&self.profile)?;
        for r in [&self.policy, &self.model, &self.adapter, &self.verification] {
            artifact(r)?;
        }
        self.per_job.validate()?;
        self.total.validate()?;
        for n in [
            self.max_attempts,
            self.translation_rounds,
            self.candidate_proposals,
        ] {
            counter(n)?;
            require(n > 0, "finite positive attempt policy")?;
        }
        Ok(())
    }
}

/// Trusted host observation, not provider-reported billing. All five meters
/// include tools/subprocesses, failures and stream handling. `complete` means
/// enforcement was active throughout and unavailable meters fail closed.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub model: Artifact,
    pub adapter: Artifact,
    pub usage: Budget,
    pub complete: bool,
    pub request_closed: bool,
    pub reply_eof: bool,
    pub exit_success: bool,
    pub verification_reserved: bool,
    pub proposal: Option<Proposal>,
}

/// Trusted process/service supervisor prerequisite. It must enforce hard
/// deadlines (including EOF), bounded framed IO, isolation, memory, token and
/// tool ceilings in real time, kill/reap on failure, and capture original bytes.
/// It must not expose the adapter to this trait object, broker or credentials.
pub trait Supervisor {
    fn run(
        &mut self,
        policy: &Policy,
        job: &Parsed<Job>,
        context: &SealedContext,
        adapter: &mut dyn ModelAdapter,
    ) -> Result<Receipt>;
}

/// Durable, authenticated immutable coordinator slots backed by trame-platform.
/// No in-memory counter is authoritative; every dispatch replays charges. Only
/// the slot winner may launch. The host must give each job a fresh output Run.
pub struct Coordinator {
    run: Run,
    policy: Policy,
}
impl Coordinator {
    pub fn open(run: Run, policy: Policy) -> Result<Self> {
        policy.validate()?;
        require(run.id() == policy.run, "policy run")?;
        let binding = run.binding(&policy.policy.name)?;
        require(
            wire_ref(&binding) == policy.policy
                && run.producer(&binding)? == StoreRole::Coordinator,
            "policy identity/producer",
        )?;
        policy.policy.verify(&run.read_verified(&binding)?)?;
        let bytes = compact::to_vec(&policy)?;
        match run.binding("job.policy") {
            Ok(r) => require(
                run.read_verified(&r)? == bytes && run.producer(&r)? == StoreRole::Coordinator,
                "frozen job policy",
            )?,
            Err(trame_platform::Error::Missing) => {
                run.workspace(StoreRole::Coordinator, &[], &["job.policy"])?
                    .put_once("job.policy", &bytes)?;
            }
            Err(e) => return Err(e.into()),
        }
        Ok(Self { run, policy })
    }
    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    fn reserve(&self, job: &Parsed<Job>) -> Result<u32> {
        let j = job.record();
        j.validate()?;
        require(
            j.run == self.policy.run
                && j.profile == self.policy.profile
                && j.policy == self.policy.policy,
            "unapproved job identity",
        )?;
        if !j.limit.fits(self.policy.per_job) {
            return Err(Error::Budget);
        }
        let mut remaining = self.policy.total;
        let mut role_attempts = 0;
        let mut candidates = 0;
        for index in 1..=self.policy.max_attempts {
            let slot = format!("attempt.jobs.{index}");
            match self.run.binding(&slot) {
                Ok(r) => {
                    require(
                        self.run.producer(&r)? == StoreRole::Coordinator,
                        "charge producer",
                    )?;
                    let old = parse_job(&self.run.read_verified(&r)?)?;
                    let old = old.record();
                    require(
                        old.run == j.run
                            && old.policy == self.policy.policy
                            && old.profile == self.policy.profile,
                        "charge identity",
                    )?;
                    require(old.job != j.job, "job identity reused")?;
                    remaining = remaining.subtract(old.limit)?;
                    if old.role == j.role {
                        role_attempts += 1;
                    }
                    if matches!(old.role, Role::Builder | Role::Optimizer) {
                        candidates += 1;
                    }
                }
                Err(trame_platform::Error::Missing) => {
                    require(j.attempt == role_attempts + 1, "role attempt sequence")?;
                    if matches!(j.role, Role::Author | Role::Critic)
                        && j.attempt > self.policy.translation_rounds
                    {
                        return Err(Error::Budget);
                    }
                    if matches!(j.role, Role::Builder | Role::Optimizer)
                        && candidates >= self.policy.candidate_proposals
                    {
                        return Err(Error::Budget);
                    }
                    remaining.subtract(j.limit)?;
                    // This atomic immutable write is the durable charge and
                    // job identity reservation, before any provider invocation.
                    self.run
                        .workspace(StoreRole::Coordinator, &[], &[&slot])?
                        .put_once(&slot, job.raw_bytes())?;
                    return Ok(index);
                }
                Err(e) => return Err(e.into()),
            }
        }
        Err(Error::Budget)
    }

    pub fn dispatch(
        &self,
        job: &Parsed<Job>,
        context: &SealedContext,
        output_run: &Run,
        supervisor: &mut dyn Supervisor,
        adapter: &mut dyn ModelAdapter,
    ) -> Result<AcceptedReply> {
        require(&context.job == job.record(), "context job mismatch")?;
        // A worker necessarily occupies memory and elapsed time. These zero
        // allocations prohibit dispatch, regardless of timer granularity.
        if job.record().limit.wall_ms == 0 || job.record().limit.memory_mi_b == 0 {
            return Err(Error::Budget);
        }
        require(
            output_run.id() == job.record().job && output_run.id() != self.run.id(),
            "fresh output namespace identity",
        )?;
        let role = store_role(job.record().role)?;
        let mut names = job
            .record()
            .role
            .outputs()
            .iter()
            .map(|p| output_name(job.record().role, p))
            .collect::<Result<Vec<_>>>()?;
        names.push(reply_name(job.record().role)?);
        for name in &names {
            match output_run.binding(name) {
                Err(trame_platform::Error::Missing) => (),
                Ok(_) => return Err(Error::Invalid("output namespace occupied")),
                Err(e) => return Err(e.into()),
            }
        }
        let workspace = output_run.workspace(role, &[], &names)?;
        let index = self.reserve(job)?;
        let started = Instant::now();
        let receipt = supervisor.run(&self.policy, job, context, adapter);
        // Retain every supervisor result before parsing any untrusted reply or
        // performing output writes. A crash before here still leaves its charge.
        let slot = format!("job.result.{index}");
        let bytes = match &receipt {
            Ok(r) => compact::to_vec(r)?,
            Err(e) => compact::to_vec(&trame_wire::compact::value!({"error": e.to_string()}))?,
        };
        self.run
            .workspace(StoreRole::Coordinator, &[], &[&slot])?
            .put_once(&slot, &bytes)?;
        let receipt = receipt?;
        let elapsed = started.elapsed();
        if !receipt.complete
            || !receipt.request_closed
            || !receipt.reply_eof
            || !receipt.exit_success
            || !receipt.verification_reserved
            || receipt.model != self.policy.model
            || receipt.adapter != self.policy.adapter
            || !receipt.usage.fits(job.record().limit)
            || !within_deadline(elapsed, job.record().limit.wall_ms)
        {
            return Err(Error::Supervision);
        }
        let proposal = receipt.proposal.ok_or(Error::Supervision)?;
        let reply = parse_reply(&proposal.reply_frame, job.record())?;
        accept_outputs(job.record(), reply.record(), &proposal, context, &workspace)?;
        workspace.put_once(reply_name(job.record().role)?, reply.raw_bytes())?;
        Ok(AcceptedReply {
            reply,
            role: job.record().role,
            artifacts: proposal.artifacts,
        })
    }
}
fn within_deadline(elapsed: Duration, wall_ms: u32) -> bool {
    elapsed <= Duration::from_millis(u64::from(wall_ms))
}
fn wire_ref(r: &trame_platform::Artifact) -> Artifact {
    Artifact {
        name: r.name.clone(),
        bytes: r.bytes,
        sha256: r.sha256.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deadline_comparison_keeps_submillisecond_precision() {
        assert!(within_deadline(Duration::from_millis(1), 1));
        assert!(!within_deadline(
            Duration::from_millis(1) + Duration::from_nanos(1),
            1
        ));
        assert!(!within_deadline(Duration::from_nanos(1), 0));
    }
}
