use crate::*;
use std::collections::{BTreeMap, BTreeSet};
use trame_platform::{Role as StoreRole, Snapshot, Workspace};

/// Copies only. Neither paths, store handles, output capabilities nor policy
/// authority are passed to an adapter. Context access cannot widen after sealing.
pub struct SealedContext {
    pub(crate) job: Job,
    inputs: BTreeMap<String, (Artifact, Vec<u8>)>,
    related: BTreeMap<String, (Artifact, Vec<u8>)>,
}
impl SealedContext {
    /// `questions` must come from authenticated intake's verified signed history,
    /// never from a model field. This function checks scope and byte identity;
    /// signature authentication remains the intake service's responsibility.
    pub fn new(job: &Job, snapshot: Snapshot, questions: &[Artifact]) -> Result<Self> {
        job.validate()?;
        let mut inputs = BTreeMap::new();
        for binding in &job.inputs {
            let expected = input_name(job.role, &binding.port)?;
            require(binding.value.name == expected, "input role mapping")?;
            let bytes = snapshot.get(&binding.value.name)?;
            binding.value.verify(bytes)?;
            inputs.insert(
                binding.port.clone(),
                (binding.value.clone(), bytes.to_vec()),
            );
        }
        let mut related = BTreeMap::new();
        if let Some((_, history)) = inputs.get("history") {
            let refs = trame_wire::parse_history_refs(history)?;
            let mut records = Vec::new();
            for r in &refs {
                let bytes = snapshot.get(&r.name)?;
                r.verify(bytes)?;
                let record = trame_wire::parse_record(trame_wire::Kind::Objective, bytes)?;
                require(
                    snapshot.producer(&r.name)? == StoreRole::Intake
                        || snapshot.producer(&r.name)? == StoreRole::Example,
                    "history producer",
                )?;
                require(
                    related
                        .insert(r.name.clone(), (r.clone(), bytes.to_vec()))
                        .is_none(),
                    "repeated history reference",
                )?;
                records.push(record);
            }
            let head =
                trame_wire::parse_record(trame_wire::Kind::Objective, &inputs["objective"].1)?;
            trame_wire::validate_history(&records, &head)?;
            require(
                refs.last() == Some(&inputs["objective"].0),
                "history head identity",
            )?;
            // The authenticated intake Workspace supplies the complete frozen
            // grant. Do not silently drop a signed question present in it.
            let granted_questions = snapshot
                .references()
                .filter(|r| {
                    r.name
                        .strip_prefix("clarification.")
                        .and_then(|s| s.parse::<usize>().ok())
                        .is_some_and(|index| {
                            index > 0
                                && index < refs.len()
                                && r.name == format!("clarification.{index}")
                        })
                        && snapshot
                            .producer(&r.name)
                            .is_ok_and(|role| role == StoreRole::Intake)
                })
                .collect::<Vec<_>>();
            require(
                granted_questions.len() == questions.len()
                    && granted_questions.iter().all(|r| {
                        questions
                            .iter()
                            .any(|q| q.name == r.name && q.bytes == r.bytes && q.sha256 == r.sha256)
                    }),
                "incomplete question grant",
            )?;
            let mut seen = BTreeSet::new();
            for q in questions {
                artifact(q)?;
                let index = q
                    .name
                    .strip_prefix("clarification.")
                    .and_then(|s| s.parse::<usize>().ok())
                    .ok_or(Error::Invalid("question name"))?;
                require(
                    index > 0
                        && index < refs.len()
                        && q.name == format!("clarification.{index}")
                        && seen.insert(index),
                    "question scope",
                )?;
                require(
                    snapshot.producer(&q.name)? == StoreRole::Intake,
                    "question producer",
                )?;
                let bytes = snapshot.get(&q.name)?;
                q.verify(bytes)?;
                trame_wire::parse_attachment(bytes)?;
                related.insert(q.name.clone(), (q.clone(), bytes.to_vec()));
            }
        } else {
            require(questions.is_empty(), "questions without history")?;
        }
        Ok(Self {
            job: job.clone(),
            inputs,
            related,
        })
    }
    pub fn input(&self, port: &str) -> Option<&[u8]> {
        self.inputs.get(port).map(|(_, b)| b.as_slice())
    }
    pub fn reference(&self, port: &str) -> Option<&Artifact> {
        self.inputs.get(port).map(|(r, _)| r)
    }
    /// Only references already authenticated by intake and scoped at sealing.
    pub fn questions(&self) -> impl Iterator<Item = &Artifact> {
        self.related
            .values()
            .map(|(r, _)| r)
            .filter(|r| r.name.starts_with("clarification."))
    }
    pub fn related(&self, reference: &Artifact) -> Result<&[u8]> {
        let (r, b) = self
            .related
            .get(&reference.name)
            .ok_or(Error::Invalid("ungranted related reference"))?;
        require(r == reference, "related identity")?;
        Ok(b)
    }
    pub(crate) fn contains(&self, reference: &Artifact) -> bool {
        self.inputs
            .values()
            .chain(self.related.values())
            .any(|(r, _)| r == reference)
    }
}

fn input_name(role: Role, port: &str) -> Result<&str> {
    match (role, port) {
        (Role::Challenger, "candidate") => Ok("source"),
        (Role::Optimizer, _) => Err(Error::Invalid("platform has no optimizer capability")),
        _ => Ok(port),
    }
}
pub fn output_name(role: Role, port: &str) -> Result<&'static str> {
    Ok(match (role, port) {
        (Role::Author, "contract") => "translation",
        (Role::Author, "clauses") => "author-clauses",
        (Role::Critic, "contract") => "independent",
        (Role::Critic, "clauses") => "critic-clauses",
        (Role::Critic, "challenges") => "challenge-log",
        (Role::Builder, "program") => "source",
        (Role::Builder, "derivations") => "derivations",
        (Role::Builder, "tests") => "tests",
        (Role::Challenger, "challenges") => "challenge-results",
        (Role::Challenger, "tests") => "challenge-tests",
        _ => return Err(Error::Invalid("unsupported output mapping")),
    })
}
pub fn reply_name(role: Role) -> Result<&'static str> {
    Ok(match role {
        Role::Author => "author-reply",
        Role::Critic => "critic-reply",
        Role::Builder => "builder-reply",
        Role::Challenger => "challenger-reply",
        Role::Optimizer => return Err(Error::Invalid("platform has no optimizer capability")),
    })
}

/// Created only after coordinator reservation, supervision and complete reply
/// validation. The owner chooses a winning attempt before promoting it. Consume
/// once and copy immutable bytes, with the original reply as the final seal.
#[derive(Debug)]
pub struct AcceptedReply {
    pub(crate) reply: Parsed<Reply>,
    pub(crate) role: Role,
    pub(crate) artifacts: Vec<Output>,
}
impl AcceptedReply {
    pub fn reply(&self) -> &Parsed<Reply> {
        &self.reply
    }
    pub fn commit_to(self, workspace: &Workspace) -> Result<()> {
        for output in self.artifacts {
            workspace.put_once(output_name(self.role, &output.port)?, &output.bytes)?;
        }
        workspace.put_once(reply_name(self.role)?, self.reply.raw_bytes())?;
        Ok(())
    }
}
pub(crate) fn store_role(role: Role) -> Result<StoreRole> {
    Ok(match role {
        Role::Author => StoreRole::Author,
        Role::Critic => StoreRole::Critic,
        Role::Builder => StoreRole::Builder,
        Role::Challenger => StoreRole::Challenger,
        Role::Optimizer => return Err(Error::Invalid("platform has no optimizer capability")),
    })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    pub port: String,
    pub bytes: Vec<u8>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    pub reply_frame: Vec<u8>,
    pub artifacts: Vec<Output>,
}

/// Provider-neutral untrusted generation port. The trusted supervisor must run
/// it in an actual restricted process/service, not rely on this trait as a sandbox.
pub trait ModelAdapter {
    fn generate(&mut self, job: &Parsed<Job>, context: &SealedContext) -> Result<Proposal>;
}

pub(crate) fn accept_outputs(
    job: &Job,
    reply: &Reply,
    proposal: &Proposal,
    context: &SealedContext,
    workspace: &Workspace,
) -> Result<()> {
    if reply.state != State::Proposed {
        require(proposal.artifacts.is_empty(), "artifacts on finding")?;
        for f in &reply.diagnostics {
            if let Some(w) = &f.witness {
                require(context.contains(w), "unresolved finding witness")?;
            }
        }
        return Ok(());
    }
    require(
        proposal.artifacts.len() == reply.outputs.len(),
        "artifact count",
    )?;
    let mut verified = Vec::new();
    for binding in &reply.outputs {
        let matching: Vec<_> = proposal
            .artifacts
            .iter()
            .filter(|o| o.port == binding.port)
            .collect();
        require(matching.len() == 1, "missing or duplicate output bytes")?;
        let name = output_name(job.role, &binding.port)?;
        require(binding.value.name == name, "output role mapping")?;
        binding.value.verify(&matching[0].bytes)?;
        verified.push((name, &matching[0].bytes));
    }
    // Validate the entire proposal before making any bytes visible. The host
    // withholds the namespace from consumers until this function succeeds.
    for (name, bytes) in verified {
        workspace.put_once(name, bytes)?;
    }
    Ok(())
}
