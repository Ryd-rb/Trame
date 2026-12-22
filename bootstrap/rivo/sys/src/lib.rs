//! Direct UM-S to the closed rivo.sys-x64/1 development monitor.
//! The caller supplies immutable objects. No region is ever executable.
#![forbid(unsafe_code)]
use ir::{Type, arithmetic::Int};
use sha2::{Digest, Sha256};
use std::fmt;
use trame_systems_ir_provisional as ir;
mod budget;
#[cfg(test)]
mod controls;
mod decode;
mod execute;
mod job;
mod layout;
mod lower;
mod observe;
mod pack;
pub use observe::audit_run;
mod port;
pub use port::{Compilation, Frozen, cli, compile, reply, run};
mod service;
pub use execute::{Event, Run};
pub use job::Fault;
pub use lower::{Image, Site};
pub use service::Effect;

pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Reject,
    Unresolved,
    Io,
}
#[derive(Debug)]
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
fn reject(code: &'static str, detail: impl Into<String>) -> Error {
    Error {
        status: Status::Reject,
        code,
        detail: detail.into(),
    }
}
fn unknown(code: &'static str, detail: impl Into<String>) -> Error {
    Error {
        status: Status::Unresolved,
        code,
        detail: detail.into(),
    }
}
fn invariant() -> Error {
    unknown("sys.invariant", "internal target disagreement")
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

// Inversion is total for every scalar type of this monitor.
fn type_code(ty: &Type) -> Result<u8> {
    match ty {
        Type::Bool => Ok(0),
        Type::Ptr => Ok(1),
        Type::Int(t) => {
            let rank = [8, 16, 32, 64, 128]
                .iter()
                .position(|&w| t.width == w)
                .ok_or_else(invariant)?;
            Ok(2 + rank as u8 + 5 * u8::from(t.signed))
        }
        _ => Err(unknown("sys.type", "unsupported non-scalar type")),
    }
}
fn scalar(n: u8) -> Result<Type> {
    match n {
        0 => Ok(Type::Bool),
        1 => Ok(Type::Ptr),
        2..=11 => Ok(Type::Int(Int {
            signed: n >= 7,
            width: 8 << ((n - 2) % 5),
        })),
        _ => Err(invariant()),
    }
}
