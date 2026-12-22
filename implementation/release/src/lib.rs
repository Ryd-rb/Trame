//! M1 admission, execution and replay on the protected host.
#![forbid(unsafe_code)]
pub mod client;
pub mod commands;
pub mod formalize;
pub mod ledgers;
pub mod publication;
pub mod schema;

mod assemble;
mod audit;
mod context;
pub use context::ReviewRoots;
mod probes;
mod verify;
use assemble::issue;
pub use assemble::{Build, Proposal, plan_bytes, resume_trial, score, seal};
pub use verify::{Checked, Engines, recompute};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("release rejected: {0}")]
    Invalid(&'static str),
    #[error("unresolved: {0}")]
    Unresolved(&'static str),
    #[error(transparent)]
    Wire(#[from] trame_wire::Diagnostic),
    #[error(transparent)]
    Package(#[from] trame_package::Error),
    #[error(transparent)]
    Approval(#[from] trame_approval::Error),
    #[error(transparent)]
    Inventory(#[from] ledgers::Error),
    #[error(transparent)]
    Challenge(#[from] trame_challenge_port::Error),
    #[error(transparent)]
    Platform(#[from] trame_platform::Error),
    #[error(transparent)]
    Jobs(#[from] trame_jobs::Error),
    #[error(transparent)]
    Alignment(#[from] trame_alignment::Issue),
    #[error(transparent)]
    Intake(#[from] trame_intake::Error),
    #[error(transparent)]
    Search(#[from] trame_synthesis::search::Error),
    #[error(transparent)]
    Synthesis(Box<trame_synthesis::Failure>),
    #[error(transparent)]
    Process(#[from] trame_process::Error),
    #[error(transparent)]
    Compact(#[from] trame_wire::compact::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
pub type Result<T> = std::result::Result<T, Error>;
impl From<trame_synthesis::Failure> for Error {
    fn from(e: trame_synthesis::Failure) -> Self {
        Self::Synthesis(Box::new(e))
    }
}
fn require(ok: bool, reason: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::Invalid(reason))
    }
}
type Objects = std::collections::BTreeMap<String, Vec<u8>>;
fn add(map: &mut Objects, role: &str, data: &[u8]) -> Result<trame_wire::Artifact> {
    require(!data.is_empty(), "empty artifact")?;
    let artifact = trame_wire::Artifact::from_bytes(role, data)?;
    require(
        map.insert(role.into(), data.into()).is_none(),
        "duplicate role",
    )?;
    Ok(artifact)
}
fn record(
    map: &mut Objects,
    role: &str,
    value: &impl serde::Serialize,
) -> Result<trame_wire::Artifact> {
    add(map, role, &trame_wire::compact::to_vec(value)?)
}
fn read(run: &trame_platform::Run, role: &str) -> Result<Vec<u8>> {
    Ok(run.read_verified(&run.binding(role)?)?)
}
