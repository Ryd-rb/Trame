//! RIVO-01. Development typing and binding only. No execution authority.
use std::{fmt, path::Path};
use trame_systems_ir_provisional::ir::{Contracts, Module};
#[allow(dead_code)]
#[rustfmt::skip]
#[path = "../../../native/src/lib.rs"]
mod vm;
mod bundle;
mod graph;
#[cfg(test)]
mod installed;
pub mod output;
mod reader;
pub use graph::{Graph, Origin, Site, Symbol};
pub use reader::flow;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Reject,
    Unresolved,
    Io,
}

#[derive(Clone, Debug)]
pub struct Error {
    pub status: Status,
    pub code: &'static str,
    pub detail: String,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.code, self.detail)
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self {
            status: Status::Io,
            code: "io.file",
            detail: e.to_string(),
        }
    }
}
impl From<vm::Fault> for Error {
    fn from(e: vm::Fault) -> Self {
        unresolved("machine.fault", format!("{e:?}"))
    }
}
pub type Result<T> = std::result::Result<T, Error>;
pub fn reject(code: &'static str, detail: impl Into<String>) -> Error {
    Error {
        status: Status::Reject,
        code,
        detail: detail.into(),
    }
}
fn unresolved(code: &'static str, detail: impl Into<String>) -> Error {
    Error {
        status: Status::Unresolved,
        code,
        detail: detail.into(),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum per pass, in 64-bit words.
    pub words: usize,
    /// Shared by both guest passes, across the entire bundle.
    pub fuel: u64,
    /// Closed profile, uniform across all declarations, including unreachable sites.
    pub effects: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            words: 2_000_000,
            fuel: 350_000_000,
            effects: 127,
        }
    }
}

pub struct Linked {
    pub module: Module,
    pub contracts: Contracts,
    pub graph: Graph,
    pub ticks: u64,
}

/// Exact validated input bytes, retained from the same bounded read as the graph.
pub struct Snapshot {
    pub linked: Linked,
    pub manifest: Vec<u8>,
    /// Filename and original bytes, in manifest order.
    pub files: Vec<(String, Vec<u8>)>,
}

pub fn snapshot(source: &Path, limits: Limits) -> Result<Snapshot> {
    let bundle = bundle::read(source)?;
    let linked = graph::check(&bundle, limits)?;
    Ok(Snapshot {
        linked,
        manifest: bundle.manifest,
        files: bundle.units.into_iter().map(|u| (u.file, u.raw)).collect(),
    })
}

/// Load a closed snapshot without creating an output directory.
pub fn load(source: &Path, limits: Limits) -> Result<Linked> {
    let bundle = bundle::read(source)?;
    graph::check(&bundle, limits)
}
pub fn link(source: &Path) -> Result<(Module, Contracts)> {
    let linked = load(source, Limits::default())?;
    Ok((linked.module, linked.contracts))
}
/// Materialize the exact bytes that passed validation, without reopening inputs.
pub fn validate(source: &Path, out: &Path) -> Result<Linked> {
    let bundle = bundle::read(source)?;
    let checked = graph::check(&bundle, Limits::default())?;
    bundle.publish(out)?;
    Ok(checked)
}
