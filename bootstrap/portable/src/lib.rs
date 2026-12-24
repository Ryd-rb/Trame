//! Closed portable compiler image. These private words are a development
//! representation. They carry no UM16 or public target identity.
#![forbid(unsafe_code)]
pub const SOURCES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sources"));
pub const LENGTHS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/lengths"));
pub const LINKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/compiler.trame"));
pub const WORDS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/compiler.words"));
pub const SITES: &str = include_str!(concat!(env!("OUT_DIR"), "/sites.tsv"));
pub const CLOCKS: (u64, u64) = include!(concat!(env!("OUT_DIR"), "/clocks.rs"));

#[cfg(feature = "self-host")]
pub mod hosted;
mod image;
mod machine;
pub mod mapping;
mod memory;
pub mod power;
mod scalar;
pub use image::{Difference, Program, difference};
pub use machine::{Event, Frame, Observation, Stop, Workspace};
use memory::Region;
pub use scalar::Slot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Image,
    Limit,
    Storage,
    Type,
    Identity,
    Position,
    Alignment,
    Access,
    Uninitialized,
    Integer,
    Shift,
    Boolean,
}

pub struct Buffers<'a> {
    pub scratch: &'a mut [u8],
    pub scratch_marks: &'a mut [u8],
    pub output: &'a mut [u8],
    pub output_marks: &'a mut [u8],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub status: u8,
    pub part: Option<u64>,
    pub value: u64,
    pub ticks: u64,
}

impl Workspace<'_> {
    fn loan(&mut self) -> Workspace<'_> {
        Workspace {
            frames: self.frames,
            registers: self.registers,
            transfer: self.transfer,
        }
    }
    fn result(&self, ticks: u64, n: usize, link: bool) -> Result<Run, Stop> {
        let row = &self.transfer[..n];
        let (code, part, value) = match row {
            [s, k, v] if link && k.ty == 6 => (s, Some(k.bits as u64), v),
            [s, v] if !link => (s, None, v),
            _ => {
                return Err(Stop {
                    fault: Fault::Type,
                    completed: ticks,
                    word: None,
                });
            }
        };
        if code.ty != 3 || value.ty != 6 {
            return Err(Stop {
                fault: Fault::Type,
                completed: ticks,
                word: None,
            });
        }
        Ok(Run {
            status: code.bits as u8,
            part,
            value: value.bits as u64,
            ticks,
        })
    }
}
impl Run {
    fn readable(self, region: &Region<'_>, width: usize) -> Result<Self, Stop> {
        if self.status == 0 {
            let size = usize::try_from(self.value)
                .ok()
                .and_then(|n| n.checked_mul(width))
                .ok_or(Stop {
                    fault: Fault::Storage,
                    completed: self.ticks,
                    word: None,
                })?;
            region.initialized(size).map_err(|fault| Stop {
                fault,
                completed: self.ticks,
                word: None,
            })?;
        }
        Ok(self)
    }
}
fn natural(n: usize) -> Slot {
    Slot::word(n as u64)
}
fn base(n: usize) -> Slot {
    Slot::pointer(n, 0)
}
fn work<'a>(
    bytes: &'a mut [u8],
    marks: &'a mut [u8],
    alignment: usize,
) -> Result<Region<'a>, Fault> {
    let end = bytes.len() / alignment * alignment;
    Region::fresh(bytes, marks, alignment, 0..end, 0..end)
}

impl Program<'_> {
    /// Rebuild the closed source batch. Only a zero status publishes
    /// value bytes. On all other outcomes discard both destinations.
    pub fn link(
        &self,
        source: &[u8],
        lengths: &[u8],
        b: Buffers<'_>,
        mut stack: Workspace<'_>,
        budget: u64,
        observe: impl FnMut(Event<'_>),
    ) -> Result<Run, Stop> {
        if !lengths.len().is_multiple_of(8) {
            return Err(Fault::Alignment.into());
        }
        let args = [
            base(0),
            natural(source.len()),
            base(1),
            natural(lengths.len() / 8),
            base(2),
            natural(b.scratch.len() / 8),
            base(3),
            natural(b.output.len()),
        ];
        let mut memory = [
            Region::input(source, 1),
            Region::input(lengths, 8),
            work(b.scratch, b.scratch_marks, 8)?,
            work(b.output, b.output_marks, 1)?,
        ];
        let (ticks, n) = self.run(
            "link_core",
            &args,
            &mut memory,
            stack.loan(),
            budget,
            observe,
        )?;
        stack.result(ticks, n, true)?.readable(&memory[3], 1)
    }
    /// Emit private little-endian words. A status zero publishes value
    /// complete words. Admission of executable code still requires checking.
    pub fn emit(
        &self,
        source: &[u8],
        b: Buffers<'_>,
        stack: Workspace<'_>,
        budget: u64,
        observe: impl FnMut(Event<'_>),
    ) -> Result<Run, Stop> {
        self.module(("emit_core", 8), source, b, stack, budget, observe)
    }

    fn module(
        &self,
        (entry, width): (&str, usize),
        source: &[u8],
        b: Buffers<'_>,
        mut stack: Workspace<'_>,
        budget: u64,
        observe: impl FnMut(Event<'_>),
    ) -> Result<Run, Stop> {
        let args = [
            base(0),
            natural(source.len()),
            base(1),
            natural(b.scratch.len() / 8),
            base(2),
            natural(b.output.len() / width),
        ];
        let mut memory = [
            Region::input(source, 1),
            work(b.scratch, b.scratch_marks, 8)?,
            work(b.output, b.output_marks, width)?,
        ];
        let (ticks, n) = self.run(entry, &args, &mut memory, stack.loan(), budget, observe)?;
        stack.result(ticks, n, false)?.readable(&memory[2], width)
    }
    /// Encode exact UM16. A status zero publishes value bytes. Read access
    /// to the output header is excluded for the full execution.
    pub fn encode(
        &self,
        source: &[u8],
        output: &mut [u8],
        marks: &mut [u8],
        stack: Workspace<'_>,
        budget: u64,
        observe: impl FnMut(Event<'_>),
    ) -> Result<Run, Stop> {
        self.compile_entry("compile", source, (output, marks), stack, budget, observe)
    }

    fn compile_entry(
        &self,
        entry: &str,
        source: &[u8],
        (output, marks): (&mut [u8], &mut [u8]),
        mut stack: Workspace<'_>,
        budget: u64,
        observe: impl FnMut(Event<'_>),
    ) -> Result<Run, Stop> {
        let cap = output.len();
        let args = [base(0), natural(source.len()), base(1), natural(cap)];
        let mut memory = [
            Region::input(source, 1),
            Region::fresh(output, marks, 8, cap.min(8)..cap, 0..cap)?,
        ];
        let (ticks, n) = self.run(entry, &args, &mut memory, stack.loan(), budget, observe)?;
        stack.result(ticks, n, false)?.readable(&memory[1], 1)
    }
}

#[cfg(test)]
mod tests;
