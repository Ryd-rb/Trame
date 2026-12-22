//! Sealed chapter 17 records and coordinator. No provider, network or filesystem
//! discovery is available through the model port.
#![forbid(unsafe_code)]

mod coordinator;
mod sealed;
pub use coordinator::*;
pub use sealed::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub use trame_wire::Artifact;
use trame_wire::compact;

pub const MAX_RECORD: usize = 4 * 1024 * 1024;
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid job/reply: {0}")]
    Invalid(&'static str),
    #[error("budget or attempt exhausted")]
    Budget,
    #[error("trusted supervision unavailable or incomplete")]
    Supervision,
    #[error("wire: {0}")]
    Wire(#[from] trame_wire::Diagnostic),
    #[error("storage: {0}")]
    Storage(#[from] trame_platform::Error),
    #[error("compact: {0}")]
    Compact(#[from] compact::Error),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Author,
    Critic,
    Builder,
    Challenger,
    Optimizer,
}

impl Role {
    pub fn inputs(self) -> &'static [&'static str] {
        match self {
            Self::Author | Self::Critic => &["objective", "history", "semantics"],
            Self::Builder => &["contract", "semantics", "constraints", "regressions"],
            Self::Challenger => &[
                "objective",
                "history",
                "contract",
                "candidate",
                "evidence",
                "semantics",
            ],
            Self::Optimizer => &["program", "contract", "constraints", "model", "regressions"],
        }
    }
    pub fn outputs(self) -> &'static [&'static str] {
        match self {
            Self::Author => &["contract", "clauses"],
            Self::Critic => &["contract", "clauses", "challenges"],
            Self::Builder => &["program", "derivations", "tests"],
            Self::Challenger => &["challenges", "tests"],
            Self::Optimizer => &["program", "map", "cost"],
        }
    }
}

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Budget {
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub tool_calls: u32,
    pub wall_ms: u32,
    pub memory_mi_b: u32,
}
impl Budget {
    pub fn values(self) -> [u32; 5] {
        [
            self.input_tokens,
            self.output_tokens,
            self.tool_calls,
            self.wall_ms,
            self.memory_mi_b,
        ]
    }
    pub fn validate(self) -> Result<()> {
        require(
            self.values().iter().all(|n| *n <= i32::MAX as u32),
            "counter range",
        )
    }
    pub fn fits(self, ceiling: Self) -> bool {
        self.values()
            .iter()
            .zip(ceiling.values())
            .all(|(a, b)| *a <= b)
    }
    pub(crate) fn subtract(self, charge: Self) -> Result<Self> {
        if !charge.fits(self) {
            return Err(Error::Budget);
        }
        Ok(Self {
            input_tokens: self.input_tokens - charge.input_tokens,
            output_tokens: self.output_tokens - charge.output_tokens,
            tool_calls: self.tool_calls - charge.tool_calls,
            wall_ms: self.wall_ms - charge.wall_ms,
            memory_mi_b: self.memory_mi_b - charge.memory_mi_b,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub port: String,
    pub value: Artifact,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub format: String,
    pub run: String,
    pub job: String,
    pub role: Role,
    pub attempt: u32,
    pub profile: String,
    pub policy: Artifact,
    pub inputs: Vec<Binding>,
    pub limit: Budget,
}
impl Job {
    pub fn validate(&self) -> Result<()> {
        require(self.format == "trame.job/1", "job format")?;
        for id in [&self.run, &self.job, &self.profile] {
            identifier(id)?;
        }
        counter(self.attempt)?;
        require(self.attempt > 0, "positive attempt")?;
        artifact(&self.policy)?;
        bindings(&self.inputs, self.role.inputs())?;
        self.limit.validate()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Proposed,
    Question,
    Conflict,
    Unsupported,
    Failure,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub code: String,
    pub detail: String,
    pub input: Option<u16>,
    pub witness: Option<Artifact>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reply {
    pub format: String,
    pub run: String,
    pub job: String,
    pub attempt: u32,
    pub state: State,
    pub outputs: Vec<Binding>,
    pub diagnostics: Vec<Finding>,
}
impl Reply {
    pub fn validate(&self, job: &Job) -> Result<()> {
        job.validate()?;
        require(
            self.format == "trame.reply/1"
                && self.run == job.run
                && self.job == job.job
                && self.attempt == job.attempt,
            "reply identity",
        )?;
        if self.state == State::Proposed {
            bindings(&self.outputs, job.role.outputs())?;
            require(self.diagnostics.is_empty(), "proposed diagnostics")?;
        } else {
            require(
                self.outputs.is_empty() && !self.diagnostics.is_empty(),
                "finding disposition",
            )?;
        }
        for f in &self.diagnostics {
            identifier(&f.code)?;
            require(!f.detail.is_empty(), "empty finding")?;
            if let Some(a) = &f.witness {
                artifact(a)?;
            }
        }
        Ok(())
    }
}

/// Immutable parsed value plus the original complete framing bytes.
#[derive(Clone, Debug)]
pub struct Parsed<T> {
    raw: Vec<u8>,
    record: T,
}
impl<T> Parsed<T> {
    pub fn raw_bytes(&self) -> &[u8] {
        &self.raw
    }
    pub fn record(&self) -> &T {
        &self.record
    }
}
pub fn frame(payload: &[u8]) -> Result<Vec<u8>> {
    require(payload.len() <= MAX_RECORD, "record size")?;
    let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
    bytes.extend_from_slice(payload);
    Ok(bytes)
}
fn decode<T: serde::de::DeserializeOwned + Serialize>(bytes: &[u8]) -> Result<Parsed<T>> {
    require(bytes.len() >= 4, "truncated frame")?;
    let length = u32::from_le_bytes(bytes[..4].try_into().expect("four bytes")) as usize;
    require(
        length <= MAX_RECORD && bytes.len() == 4 + length,
        "frame length or trailing bytes",
    )?;
    let value = trame_wire::parse_attachment(&bytes[4..])?;
    let record: T = compact::from_value(value.clone())?;
    // Serde supports positional sequences for derived structs. The protocol
    // requires objects at every record node and all fields, including nulls.
    // Structural Value equality preserves object-order freedom while rejecting
    // arrays, implicit defaults and omitted nullable fields at every depth.
    require(
        compact::to_value(&record)? == value,
        "record object shape or missing fields",
    )?;
    Ok(Parsed {
        raw: bytes.to_vec(),
        record,
    })
}
pub fn parse_job(bytes: &[u8]) -> Result<Parsed<Job>> {
    let p: Parsed<Job> = decode(bytes)?;
    p.record.validate()?;
    Ok(p)
}
pub fn parse_reply(bytes: &[u8], job: &Job) -> Result<Parsed<Reply>> {
    let p: Parsed<Reply> = decode(bytes)?;
    p.record.validate(job)?;
    Ok(p)
}
fn require(ok: bool, why: &'static str) -> Result<()> {
    if ok { Ok(()) } else { Err(Error::Invalid(why)) }
}
fn identifier(id: &str) -> Result<()> {
    require(trame_wire::valid_id(id), "identifier")
}
fn counter(n: u32) -> Result<()> {
    require(n <= i32::MAX as u32, "counter range")
}
fn artifact(a: &Artifact) -> Result<()> {
    identifier(&a.name)?;
    counter(a.bytes)?;
    require(
        a.sha256.len() == 64
            && a.sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "digest",
    )
}
fn bindings(items: &[Binding], ports: &[&str]) -> Result<()> {
    require(items.len() == ports.len(), "port count")?;
    let mut seen = BTreeSet::new();
    for b in items {
        identifier(&b.port)?;
        artifact(&b.value)?;
        require(
            ports.contains(&b.port.as_str()) && seen.insert(&b.port),
            "unknown or duplicate port",
        )?;
    }
    Ok(())
}
