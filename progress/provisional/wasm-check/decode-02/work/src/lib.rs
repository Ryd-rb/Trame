//! Independent, closed W1 decoder and finite refinement checker.
#![forbid(unsafe_code)]
mod decode;
mod replay;
mod target;
pub use decode::{Instruction, Module, Op, decode};
pub use replay::{
    Cut, Evidence, Execution, Map, StageReport, Witnesses, check, execute, generate_witnesses,
    parse_map,
};
use serde::Serialize;
pub use target::{
    BindingMap, BoundInput, Target, check_bound, generate_bound_witnesses, parse_binding_map,
    parse_target,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Error {
    pub status: Status,
    pub code: String,
    pub detail: String,
    pub input: Option<u16>,
    pub offset: Option<usize>,
}
pub type Result<T> = std::result::Result<T, Error>;
pub(crate) fn fail(code: &str, detail: impl Into<String>) -> Error {
    Error {
        status: if code.ends_with(".limit") {
            Status::Unresolved
        } else {
            Status::Reject
        },
        code: code.into(),
        detail: detail.into(),
        input: None,
        offset: None,
    }
}
impl Error {
    pub(crate) fn at(mut self, input: u16) -> Self {
        self.input = Some(input);
        self
    }
    pub(crate) fn offset(mut self, offset: usize) -> Self {
        self.offset = Some(offset);
        self
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {} input {:?} offset {:?}",
            self.code, self.detail, self.input, self.offset
        )
    }
}
impl std::error::Error for Error {}

/// No profile coercion is permitted at the checker boundary.
pub fn guard_profile(format: &str, profile: &str) -> Result<()> {
    if format != "trame.web-request/1" || profile != "web-um16/1" {
        return Err(fail(
            "request.profile",
            "expected trame.web-request/1 and web-um16/1",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Reject,
    Unresolved,
}
impl From<trame_checker_core::Status> for Status {
    fn from(s: trame_checker_core::Status) -> Self {
        match s {
            trame_checker_core::Status::Reject => Self::Reject,
            trame_checker_core::Status::Unresolved => Self::Unresolved,
        }
    }
}
pub fn from_core(e: trame_checker_core::Diagnostic) -> Error {
    Error {
        status: e.status.into(),
        code: e.code.into(),
        detail: e.detail,
        input: e.input,
        offset: None,
    }
}
