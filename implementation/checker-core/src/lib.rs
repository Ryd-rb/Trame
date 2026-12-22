//! Independent UM16 finite checker. No producer or fixture evaluator code is linked.
#![forbid(unsafe_code)]
pub mod compact;
mod contract;
mod machine;
mod replay;
pub use contract::{Contract, compare_contracts, evaluate, parse_contract};
pub use machine::{
    CheckedCode, Instruction, Outcome, Step, Trace, decode, encode_program, parse_program, trace,
};
pub use replay::{Edge, Replay, check_finite, check_stream, replay, replay_with};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Reject,
    Unresolved,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub status: Status,
    pub code: &'static str,
    pub detail: String,
    pub input: Option<u16>,
}
pub type Result<T> = std::result::Result<T, Diagnostic>;
pub(crate) fn invalid(code: &'static str, detail: impl Into<String>) -> Diagnostic {
    Diagnostic {
        status: Status::Reject,
        code,
        detail: detail.into(),
        input: None,
    }
}
pub(crate) fn unresolved(code: &'static str, detail: impl Into<String>) -> Diagnostic {
    Diagnostic {
        status: Status::Unresolved,
        code,
        detail: detail.into(),
        input: None,
    }
}
impl Diagnostic {
    pub(crate) fn at(mut self, k: u16) -> Self {
        self.input = Some(k);
        self
    }
}
impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} (input {:?})", self.code, self.detail, self.input)
    }
}
impl std::error::Error for Diagnostic {}

#[derive(Debug, PartialEq, Eq)]
pub enum FrameError {
    Header,
    Version,
    Reserved,
    Count,
    Length,
}
#[allow(
    clippy::chunks_exact_to_as_chunks,
    reason = "Preserve the starter framing API returning ChunksExact"
)]
pub fn frame(image: &[u8]) -> std::result::Result<std::slice::ChunksExact<'_, u8>, FrameError> {
    let h = image.get(..8).ok_or(FrameError::Header)?;
    if &h[..4] != b"UM16" {
        return Err(FrameError::Header);
    }
    if h[4] != 1 {
        return Err(FrameError::Version);
    }
    if h[5] != 0 {
        return Err(FrameError::Reserved);
    }
    let n = usize::from(u16::from_le_bytes([h[6], h[7]]));
    if !(1..=64).contains(&n) {
        return Err(FrameError::Count);
    }
    if image.len() != 8 + 4 * n {
        return Err(FrameError::Length);
    }
    Ok(image[8..].chunks_exact(4))
}
#[cfg(test)]
mod tests;
