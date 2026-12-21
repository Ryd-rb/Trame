use crate::{Error, Result, Run};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn valid_id(s: &str) -> bool {
    let first = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    (1..=96).contains(&s.len())
        && first(s.as_bytes()[0])
        && s.bytes()
            .all(|b| first(b) || matches!(b, b'.' | b'-' | b'_'))
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Artifact {
    pub name: String,
    pub bytes: u32,
    pub sha256: String,
}

impl Artifact {
    /// An identity by itself conveys no access or provenance.
    pub fn of(name: &str, data: &[u8]) -> Result<Self> {
        if !valid_id(name) {
            return Err(Error::Name);
        }
        if data.len() > i32::MAX as usize {
            return Err(Error::Limit);
        }
        Ok(Self {
            name: name.into(),
            bytes: data.len() as u32,
            sha256: format!("{:x}", Sha256::digest(data)),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Example = 0,
    Ordinary = 1,
    Trial = 2,
}

impl Mode {
    pub(crate) fn parse(value: u8) -> Result<Self> {
        match value {
            0 => Ok(Self::Example),
            1 => Ok(Self::Ordinary),
            2 => Ok(Self::Trial),
            _ => Err(Error::Mismatch),
        }
    }
}

/// A class of grant. Only the trusted host issues the actual capability.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Role {
    Intake = 1,
    Author,
    Critic,
    Alignment,
    Builder,
    Encoder,
    Challenger,
    Coordinator,
    Checker,
    Replay,
    Scorer,
    Publisher,
    Example,
}

impl Role {
    pub(crate) fn writer(name: &str) -> Result<Self> {
        use Role::*;
        if !valid_id(name) {
            return Err(Error::Name);
        }
        Ok(match name {
            "objective" | "history" | "intake-log" | "provenance" => Intake,
            s if s.starts_with("objective.") || s.starts_with("clarification.") => Intake,
            "translation" | "author-clauses" | "author-reply" => Author,
            "independent" | "critic-clauses" | "challenge-log" | "critic-reply" => Critic,
            "contract" | "review" | "alignment" => Alignment,
            "source" | "derivations" | "tests" | "builder-reply" => Builder,
            "preopt" | "postopt" | "target" | "binary" => Encoder,
            "challenge-results" | "challenge-tests" | "challenger-reply" | "mutations" => {
                Challenger
            }
            "policy" | "request" | "tools" | "model" | "environment" | "compiler" | "runner"
            | "checker" | "generator" | "generation-log" | "test-plan" | "semantics"
            | "constraints" | "regressions" | "stop" | "evidence" => Coordinator,
            s if s.starts_with("job.") || s.starts_with("attempt.") => Coordinator,
            "source-stream" | "preopt-stream" | "postopt-stream" | "target-stream"
            | "binary-stream" | "verdict" => Checker,
            "replay" => Replay,
            "trial" => Scorer,
            "admission" | "manifest" => Publisher,
            _ => return Err(Error::Denied),
        })
    }

    pub(crate) fn permitted_writer(name: &str, mode: Mode) -> Result<Self> {
        match (Self::writer(name)?, mode) {
            (Self::Intake, Mode::Example) => Ok(Self::Example),
            (Self::Scorer, m) if m != Mode::Trial => Err(Error::Denied),
            (Self::Publisher, Mode::Example) => Err(Error::Denied),
            (role, _) => Ok(role),
        }
    }

    fn reads(self, name: &str) -> bool {
        use Role::*;
        // History is indexed within the attempt. Never expose registry slots,
        // raw signature logs or unrecognized names via a prefix wildcard.
        let indexed = |prefix: &str, min: u32| {
            name.strip_prefix(prefix).is_some_and(|s| {
                s.parse::<u32>()
                    .is_ok_and(|index| index >= min && index.to_string() == s)
            })
        };
        let context = indexed("objective.", 0) || indexed("clarification.", 1);
        match self {
            Author | Critic => matches!(name, "objective" | "history" | "semantics") || context,
            Builder => matches!(
                name,
                "contract" | "semantics" | "constraints" | "regressions"
            ),
            Encoder => name == "source",
            Challenger => {
                context
                    || matches!(
                        name,
                        "objective" | "history" | "contract" | "source" | "evidence" | "semantics"
                    )
            }
            Intake | Example => {
                matches!(name, "objective" | "history" | "intake-log")
                    || name.starts_with("objective.")
            }
            Alignment => {
                context
                    || matches!(
                        name,
                        "objective"
                            | "history"
                            | "semantics"
                            | "translation"
                            | "author-clauses"
                            | "independent"
                            | "critic-clauses"
                            | "challenge-log"
                            | "author-reply"
                            | "critic-reply"
                    )
            }
            Scorer => matches!(
                name,
                "request"
                    | "verdict"
                    | "binary"
                    | "replay"
                    | "policy"
                    | "objective"
                    | "source-stream"
                    | "preopt-stream"
                    | "postopt-stream"
                    | "target-stream"
                    | "binary-stream"
            ),
            Checker | Replay => !matches!(name, "trial" | "admission" | "manifest"),
            Coordinator => name != "trial",
            Publisher => true,
        }
    }
}

/// A coherent set of verified *copies*. No ambient directory or resolver.
#[derive(Default)]
pub struct Snapshot(pub(crate) BTreeMap<String, (Artifact, Role, Vec<u8>)>);

impl Snapshot {
    pub fn get(&self, name: &str) -> Result<&[u8]> {
        self.0
            .get(name)
            .map(|(_, _, b)| b.as_slice())
            .ok_or(Error::Missing)
    }

    pub fn producer(&self, name: &str) -> Result<Role> {
        self.0.get(name).map(|(_, r, _)| *r).ok_or(Error::Missing)
    }

    pub fn references(&self) -> impl Iterator<Item = &Artifact> {
        self.0.values().map(|(r, _, _)| r)
    }
}

/// A single run and role with an exact grant, narrower than the role ceiling.
/// No mutable permissions, privileged downcast, path lookup or publish operation.
pub struct Workspace {
    run: Run,
    role: Role,
    inputs: BTreeSet<Artifact>,
    outputs: BTreeSet<String>,
}

impl Run {
    pub fn workspace(
        &self,
        role: Role,
        inputs: &[Artifact],
        outputs: &[&str],
    ) -> Result<Workspace> {
        if inputs.iter().any(|a| !role.reads(&a.name)) {
            return Err(Error::Denied);
        }
        let mut allowed = BTreeSet::new();
        for name in outputs {
            if Role::permitted_writer(name, self.mode())? != role
                || !allowed.insert((*name).to_owned())
            {
                return Err(Error::Denied);
            }
        }
        self.snapshot(inputs)?;
        Ok(Workspace {
            run: self.clone(),
            role,
            inputs: inputs.iter().cloned().collect(),
            outputs: allowed,
        })
    }
}

impl Workspace {
    pub fn put_once(&self, name: &str, bytes: &[u8]) -> Result<Artifact> {
        if !self.outputs.contains(name) {
            return Err(Error::Denied);
        }
        self.run.write(name, self.role, bytes)
    }

    pub fn read_verified(&self, artifact: &Artifact) -> Result<Vec<u8>> {
        if !self.inputs.contains(artifact) {
            return Err(Error::Denied);
        }
        self.run.read_verified(artifact)
    }

    pub fn snapshot(&self) -> Result<Snapshot> {
        self.run
            .snapshot(&self.inputs.iter().cloned().collect::<Vec<_>>())
    }
}
