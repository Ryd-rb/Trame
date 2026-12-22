//! Compiler with a Trame source-location generator. The executable and
//! the table are both supplied by the preceding generation.
use super::{Buffers, Event, Fault, Program, Run, Stop, Workspace};
pub const PARTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/map.sources"));
pub const LENGTHS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/map.lengths"));
pub const LINKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/map.trame"));
pub const WORDS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/map.words"));
pub const SITES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/map.tsv"));
pub const CLOCKS: (u64, u64) = include!(concat!(env!("OUT_DIR"), "/map.rs"));

pub struct Compiler<'a>(Program<'a>);
impl<'a> Compiler<'a> {
    /// Compare all bytes before decoding, including the final newline.
    /// Decoded names borrow the candidate, never the independent answer.
    pub fn checked(raw: &[u8], labels: &'a [u8]) -> Result<Self, Fault> {
        Program::admit(raw, labels, WORDS, SITES, "emit_sites").map(Self)
    }

    pub fn program(&self) -> &Program<'a> {
        &self.0
    }

    /// Return the exact initialized byte count only on status zero.
    /// On status 64 the value gives required space. Discard partial data.
    pub fn sites(
        &self,
        source: &[u8],
        b: Buffers<'_>,
        stack: Workspace<'_>,
        budget: u64,
        observe: impl FnMut(Event<'_>),
    ) -> Result<Run, Stop> {
        self.0
            .module(("emit_sites", 1), source, b, stack, budget, observe)
    }
}
