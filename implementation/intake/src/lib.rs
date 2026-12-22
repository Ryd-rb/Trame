//! Authenticated objective intake, immutable event history and stop decisions.
#![forbid(unsafe_code)]

use trame_wire::compact;

mod history;
mod stop;
pub use history::{Authority, Change, Frozen, Proposal};
pub use stop::{Conflict, Disposition, Finding, Stop};

use trame_platform::{Error as StorageError, Role, Run};
use trame_wire::{
    Artifact, Diagnostic, Kind, Objective, Origin, ParsedRecord, Record, parse_record,
};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("missing, stale or invalid human-channel authentication")]
    Authentication,
    #[error("public example has no intake authority")]
    Example,
    #[error("inconsistent objective history, repeated ID or wrong parent")]
    History,
    #[error("clarification does not resolve a recorded question")]
    Question,
    #[error("attempt is stopped. A new review is required")]
    Stopped,
    #[error("contract change lacks a new signed human objective and revision. {0}")]
    Weakening(String),
    #[error("invalid diagnostic evidence")]
    Evidence,
    #[error(transparent)]
    Wire(#[from] Diagnostic),
    #[error(transparent)]
    Store(#[from] StorageError),
    #[error("malformed intake record: {0}")]
    Compact(#[from] compact::Error),
}

/// Prepare the exact document to show to the human channel. This creates
/// data only. It cannot grant an authenticated identity to a document.
pub fn document(id: &str, parent: Option<&str>, text: &str) -> Result<Vec<u8>> {
    let raw = compact::to_vec(&Objective {
        format: "um.objective/1".into(),
        id: id.into(),
        parent: parent.map(str::to_owned),
        origin: Origin::Human,
        text: text.into(),
    })?;
    parse_record(Kind::Objective, &raw)?;
    Ok(raw)
}

fn objective(p: &ParsedRecord) -> Result<&Objective> {
    match p.record() {
        Record::Objective(o) => Ok(o),
        _ => Err(Error::History),
    }
}

fn read(run: &Run, name: &str, role: Role) -> Result<Vec<u8>> {
    let r = run.binding(name)?;
    if run.producer(&r)? != role {
        return Err(Error::Authentication);
    }
    Ok(run.read_verified(&r)?)
}

/// A lost acknowledgement can retry the identical write only.
fn persist(run: &Run, role: Role, name: &str, data: &[u8]) -> Result<Artifact> {
    let w = run.workspace(role, &[], &[name])?;
    match w.put_once(name, data) {
        Ok(_) => (),
        Err(StorageError::Occupied) if read(run, name, role)? == data => (),
        Err(e) => return Err(e.into()),
    }
    Ok(Artifact::from_bytes(name, data)?)
}
