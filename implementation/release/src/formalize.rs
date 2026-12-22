//! Host-side dispatch for the two blind readings of a frozen objective.
//! The installed supervisor owns process isolation, metering and durable raw
//! capture. No provider receives a broker, a review or the other role's data.
use crate::{Result, require};
use trame_alignment::{Authority, retain_transcript};
use trame_intake::Frozen;
use trame_jobs::{
    self as jobs, Artifact, Binding, Coordinator, Job, ModelAdapter, Parsed, Policy, Proposal,
    Role, SealedContext, State, Supervisor,
};
use trame_platform::{Broker, Role as StoreRole, Run};
use trame_wire::compact;

#[derive(Clone, Copy)]
pub enum Reading<'a> {
    Author(&'a trame_author::ModelEvidence),
    Critic(&'a trame_critic::ModelProfile),
}

pub struct Formalization<'a> {
    pub broker: &'a Broker,
    pub run: &'a Run,
    pub frozen: &'a Frozen,
    pub authority: &'a Authority,
    pub policy: &'a Policy,
    pub record_fields: &'a [&'a str],
}

type Complete<'a> = dyn FnMut(&[u8]) -> jobs::Result<Vec<u8>> + 'a;

struct Adapter<'a> {
    reading: Reading<'a>,
    port: &'a mut Complete<'a>,
    prompt: Option<Vec<u8>>,
    answer: Option<Vec<u8>>,
}

impl ModelAdapter for Adapter<'_> {
    fn generate(&mut self, job: &Parsed<Job>, ctx: &SealedContext) -> jobs::Result<Proposal> {
        if self.prompt.is_some() {
            return Err(jobs::Error::Supervision);
        }
        let prompt = self.prompt.insert(match self.reading {
            Reading::Author(model) => trame_author::prompt(job.record(), ctx, model)?,
            Reading::Critic(model) => trame_critic::prompt_bytes(job, ctx, model)?,
        });
        if prompt.len() > jobs::MAX_RECORD {
            return Err(jobs::Error::Budget);
        }
        let raw = self.answer.insert((self.port)(prompt)?);
        if raw.len() > jobs::MAX_RECORD {
            return Err(jobs::Error::Budget);
        }
        match self.reading {
            Reading::Author(_) => trame_author::parse_completion(job.record(), ctx, raw),
            Reading::Critic(_) => trame_critic::parse_completion(job, ctx, raw),
        }
    }
}

impl Formalization<'_> {
    /// Validate both charges before asking for a meaning review. This does
    /// not grant a build capability or establish agreement between readings.
    pub fn check_charges(&self) -> Result<()> {
        require(
            self.run.id() == self.frozen.run_id(),
            "mixed formalization run",
        )?;
        self.frozen.ensure_open()?;
        crate::audit::paid_pair(self.run, self.policy)
    }

    /// Each role has a separate, single-use output namespace. A finding is
    /// sealed like any other answer and confers no permission to build.
    pub fn dispatch(
        &self,
        reading: Reading<'_>,
        supervisor: &mut dyn Supervisor,
        mut complete: impl FnMut(&[u8]) -> jobs::Result<Vec<u8>>,
    ) -> Result<State> {
        let run = self.run;
        require(
            self.frozen.run_id() == run.id()
                && self.policy.run == run.id()
                && self.policy.profile == "um16"
                && run.mode() != trame_platform::Mode::Example,
            "wrong formalization run or profile",
        )?;
        self.frozen.ensure_open()?;
        let (role, storage, label) = match reading {
            Reading::Author(_) => (Role::Author, StoreRole::Author, "author"),
            Reading::Critic(_) => (Role::Critic, StoreRole::Critic, "critic"),
        };
        let grant = self
            .authority
            .translator(run, self.frozen, storage, self.record_fields)?;
        let view = grant.snapshot()?;
        let inputs = role
            .inputs()
            .iter()
            .map(|name| {
                Ok(Binding {
                    port: (*name).into(),
                    value: Artifact::from_bytes(name, view.get(name)?)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let questions = view
            .references()
            .filter(|r| r.name.starts_with("clarification."))
            .map(|r| Artifact {
                name: r.name.clone(),
                bytes: r.bytes,
                sha256: r.sha256.clone(),
            })
            .collect::<Vec<_>>();
        let id = format!(
            "{label}.{}.1",
            Artifact::from_bytes("run", run.id().as_bytes())?.sha256
        );
        let job = Job {
            format: "trame.job/1".into(),
            run: run.id().into(),
            job: id.clone(),
            role,
            attempt: 1,
            profile: self.policy.profile.clone(),
            policy: self.policy.policy.clone(),
            inputs,
            limit: self.policy.per_job,
        };
        let request = jobs::parse_job(&jobs::frame(&compact::to_vec(&job)?)?)?;
        let context = SealedContext::new(request.record(), view, &questions)?;
        let coordinator = Coordinator::open(run.clone(), self.policy.clone())?;
        let out = self.broker.reserve(&id, &id, run.mode(), run.epoch())?;
        let mut adapter = Adapter {
            reading,
            port: &mut complete,
            prompt: None,
            answer: None,
        };
        let result = coordinator.dispatch(&request, &context, &out, supervisor, &mut adapter);
        if let (Some(prompt), Some(raw)) = (adapter.prompt.as_ref(), adapter.answer.as_ref()) {
            retain_transcript(run, &request, prompt, raw)?;
        }
        let accepted = result?;
        require(adapter.answer.is_some(), "supervisor omitted formalization")?;
        let state = accepted.reply().record().state;
        self.frozen.ensure_open()?;
        accepted.commit_to(&grant)?;
        Ok(state)
    }
}
