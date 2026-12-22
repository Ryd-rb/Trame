//! Fixed second program. Its authority is limited to emitting a suggested
//! same-width UM16 candidate. Full independent refinement is still required.
use super::{Event, Fault, Program, Run, Stop, Workspace};
pub const PARTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/power.sources"));
pub const LENGTHS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/power.lengths"));
pub const LINKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/power.trame"));
pub const WORDS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/power.words"));
pub const SITES: &str = include_str!(concat!(env!("OUT_DIR"), "/power.tsv"));
pub const CLOCKS: (u64, u64) = include!(concat!(env!("OUT_DIR"), "/power.rs"));

pub struct Pass<'a>(Program<'a>);
pub type Strength = Pass<'static>;
impl Strength {
    /// Decode the proposed guest output only after exact comparison with
    /// the prechecked pass. No other word stream can be installed.
    pub fn checked(raw: &[u8]) -> Result<Self, Fault> {
        Self::checked_with_sites(raw, SITES.as_bytes())
    }
}
impl<'a> Pass<'a> {
    /// Borrow the newly produced labels after exact comparison.
    pub fn checked_with_sites(raw: &[u8], sites: &'a [u8]) -> Result<Self, Fault> {
        Program::admit(raw, sites, WORDS, SITES.as_bytes(), "optimize").map(Self)
    }

    /// The original source is immutable. Use a fresh destination and
    /// discard it on failure. Zero reports the exact initialized prefix.
    pub fn propose(
        &self,
        source: &[u8],
        output: &mut [u8],
        marks: &mut [u8],
        stack: Workspace<'_>,
        budget: u64,
        observe: impl FnMut(Event<'_>),
    ) -> Result<Run, Stop> {
        self.0
            .compile_entry("optimize", source, (output, marks), stack, budget, observe)
    }
}
