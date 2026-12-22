//! Development-only UM-S IR and private bounded evaluator. No certification authority.
pub mod arithmetic;
pub mod ir;
pub mod machine;
pub mod put;
pub mod transport;
pub use ir::{Module, Type};
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for Error {}
pub(crate) fn fail<T>(s: impl Into<String>) -> Result<T> {
    Err(Error(s.into()))
}
