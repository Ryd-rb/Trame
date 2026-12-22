//! Development backend for closed, single-task UM-S functions.
//! The caller lends the exact storage. Every offset, access, conversion, tick
//! budget and service boundary remains checked. There is no guest allocator.
#![forbid(unsafe_code)]
#[cfg(trame_installed_frontend)]
mod headers;
#[cfg(trame_installed_frontend)]
pub use headers::{Declaration, DeclarationKind, HeaderError, HeaderIndex, index_headers};
mod shift;
mod trace;
mod words;
use std::{
    ops::Range,
    sync::atomic::{AtomicU64, Ordering},
};

use trace::Log;
#[cfg(trame_installed_frontend)]
pub use trace::{ScanSummary, StreamError, TRACE_WINDOW, stream_headers, stream_record};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Limit,
    Identity,
    Position,
    Access,
    Alignment,
    Uninitialized,
    Boolean,
    Integer,
    Shift,
    Storage,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ptr {
    run: u64,
    region: usize,
    offset: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observed {
    Step,
    Branch(bool),
    Load(usize, u64, usize, u128),
    Store(usize, u64, usize, u128),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site {
    pub function: &'static str,
    pub site: &'static str,
    pub observed: Observed,
}

enum Storage<'a> {
    Immutable(&'a [u8]),
    Exclusive(&'a mut [u8]),
}
pub struct Region<'a> {
    storage: Storage<'a>,
    // Recomputed on every Machine borrow, after applying restrictions.
    word_grant: bool,
    alignment: usize,
    initialized: Option<&'a mut [bool]>,
    read: Range<usize>,
    write: Range<usize>,
}
impl<'a> Region<'a> {
    pub fn input(bytes: &'a [u8], alignment: usize) -> Result<Self, Fault> {
        if bytes.is_empty() || !alignment.is_power_of_two() {
            return Err(Fault::Storage);
        }
        Ok(Self {
            storage: Storage::Immutable(bytes),
            alignment,
            word_grant: false,
            initialized: None,
            read: 0..bytes.len(),
            write: 0..0,
        })
    }
    pub fn owned(bytes: &'a mut [u8], alignment: usize) -> Result<Self, Fault> {
        let len = bytes.len();
        if len == 0 || !alignment.is_power_of_two() {
            return Err(Fault::Storage);
        }
        Ok(Self {
            storage: Storage::Exclusive(bytes),
            alignment,
            word_grant: false,
            initialized: None,
            read: 0..len,
            write: 0..len,
        })
    }
    pub fn uninitialized(
        bytes: &'a mut [u8],
        marks: &'a mut [bool],
        alignment: usize,
    ) -> Result<Self, Fault> {
        if marks.len() != bytes.len() {
            return Err(Fault::Storage);
        }
        let mut region = Self::owned(bytes, alignment)?;
        marks.fill(false);
        region.initialized = Some(marks);
        Ok(region)
    }
    pub fn restrict(mut self, read: Range<usize>, write: Range<usize>) -> Result<Self, Fault> {
        for (old, new) in [(&self.read, &read), (&self.write, &write)] {
            if new.start > new.end || new.start < old.start || new.end > old.end {
                return Err(Fault::Access);
            }
        }
        self.read = read;
        self.write = write;
        Ok(self)
    }
    #[inline(always)]
    pub fn bytes(&self) -> &[u8] {
        match &self.storage {
            Storage::Immutable(b) => b,
            Storage::Exclusive(b) => b,
        }
    }
    #[inline(always)]
    fn check<const N: usize>(&self, offset: u64, write: bool) -> Result<Range<usize>, Fault> {
        let start = usize::try_from(offset).map_err(|_| Fault::Position)?;
        let end = start.checked_add(N).ok_or(Fault::Access)?;
        // Follow the reference order. The Rust borrow already provides
        // physical ownership. Restrictions describe allowed guest effects.
        if end > self.bytes().len() {
            return Err(Fault::Access);
        }
        if self.alignment < N || !start.is_multiple_of(N) {
            return Err(Fault::Alignment);
        }
        let range = start..end;
        if !write
            && self
                .initialized
                .as_ref()
                .is_some_and(|m| m[range.clone()].contains(&false))
        {
            return Err(Fault::Uninitialized);
        }
        let allowed = if write { &self.write } else { &self.read };
        if start < allowed.start || end > allowed.end {
            return Err(Fault::Access);
        }
        Ok(range)
    }
}
static RUN: AtomicU64 = AtomicU64::new(1);

/// A checked guest invocation. Use TRACE for exact site/memory/branch replay.
/// On error the caller discards the private allocations and the entire run.
pub struct Machine<'a, 'b, const TRACE: bool> {
    regions: &'a mut [Region<'b>],
    run: u64,
    // Remaining fuel stays in 0..=limit, including while a fallible
    // instruction is pending. Charge the last tick only on success.
    remaining: u64,
    limit: u64,
    trace: Log<'a>,
}
impl<'a, 'b, const TRACE: bool> Machine<'a, 'b, TRACE> {
    #[inline]
    pub fn new(regions: &'a mut [Region<'b>], limit: u64) -> Result<Self, Fault> {
        let run = RUN
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
            .map_err(|_| Fault::Identity)?;
        for region in &mut *regions {
            region.word_grant = !TRACE && region.unrestricted_words();
        }
        Ok(Self {
            regions,
            run,
            remaining: limit,
            limit,
            trace: Log::Full(Vec::new()),
        })
    }
    #[inline]
    pub fn base(&self, region: usize) -> Result<Ptr, Fault> {
        if region >= self.regions.len() {
            return Err(Fault::Identity);
        }
        Ok(Ptr {
            run: self.run,
            region,
            offset: 0,
        })
    }
    pub fn bytes(&self, region: usize) -> Result<&[u8], Fault> {
        self.regions
            .get(region)
            .map(Region::bytes)
            .ok_or(Fault::Identity)
    }
    /// One tick per completed instruction. A call has completed when its
    /// continuation is installed, even when a later callee instruction faults.
    #[inline]
    pub fn ticks(&self) -> u64 {
        self.limit - self.remaining
    }
    /// Only completed instructions appear in the logical event stream.
    pub fn trace(&self) -> &[Site] {
        if TRACE {
            // Trace storage is reserved before advancing the logical clock.
            self.trace.completed(self.ticks())
        } else {
            &[]
        }
    }
    /// Diagnostic for an attempted but uncompleted instruction. The slot is
    /// separate from the logical prefix. A fuel stop attempts no instruction.
    pub fn failed_site(&self) -> Option<Site> {
        if TRACE {
            self.trace.failed(self.ticks())
        } else {
            None
        }
    }
    // A group consists of infallible operations followed by at most one
    // fallible scalar operation. Check fuel for the whole group, but leave
    // that final operation pending until it has successfully completed.
    #[inline(always)]
    fn charge(&mut self, n: u64, pending: bool) -> Result<(), Fault> {
        debug_assert!(!TRACE && n > 0);
        let Some(left) = self.remaining.checked_sub(n) else {
            self.remaining = 0;
            return Err(Fault::Limit);
        };
        // n is always positive, so adding back at most one cannot overflow.
        self.remaining = left + u64::from(pending);
        Ok(())
    }
    #[inline(always)]
    fn tick(
        &mut self,
        function: &'static str,
        site: &'static str,
        pending: bool,
    ) -> Result<(), Fault> {
        debug_assert!(TRACE);
        self.trace.begin(
            self.ticks(),
            self.limit,
            Site {
                function,
                site,
                observed: Observed::Step,
            },
        )?;
        self.remaining -= u64::from(!pending);
        Ok(())
    }
    fn observe(&mut self, value: Observed) {
        if TRACE {
            self.trace.observe(value);
        }
    }
    fn branch(&mut self, choice: bool) -> bool {
        self.observe(Observed::Branch(choice));
        choice
    }
    #[inline(always)]
    fn region(&self, p: Ptr) -> Result<&Region<'b>, Fault> {
        if p.run != self.run {
            return Err(Fault::Identity);
        }
        self.regions.get(p.region).ok_or(Fault::Identity)
    }
    pub fn position(&self, p: Ptr) -> Result<u64, Fault> {
        if p.offset > self.region(p)?.bytes().len() as u64 {
            return Err(Fault::Position);
        }
        Ok(p.offset)
    }
    #[inline(always)]
    pub fn off(&self, p: Ptr, delta: i128) -> Result<Ptr, Fault> {
        let n = i128::from(p.offset)
            .checked_add(delta)
            .ok_or(Fault::Position)?;
        let offset = u64::try_from(n).map_err(|_| Fault::Position)?;
        if offset > self.region(p)?.bytes().len() as u64 {
            return Err(Fault::Position);
        }
        Ok(Ptr { offset, ..p })
    }
    #[inline(always)]
    fn read<const N: usize>(&mut self, p: Ptr) -> Result<[u8; N], Fault> {
        let region = self.region(p)?;
        let range = region.check::<N>(p.offset, false)?;
        let bytes = region.bytes()[range]
            .try_into()
            .map_err(|_| Fault::Access)?;
        if TRACE {
            self.observe(Observed::Load(p.region, p.offset, N, bits(bytes)));
        }
        Ok(bytes)
    }
    #[inline(always)]
    fn write<const N: usize>(&mut self, p: Ptr, bytes: [u8; N]) -> Result<(), Fault> {
        if p.run != self.run {
            return Err(Fault::Identity);
        }
        let region = self.regions.get_mut(p.region).ok_or(Fault::Identity)?;
        let range = region.check::<N>(p.offset, true)?;
        let Storage::Exclusive(target) = &mut region.storage else {
            return Err(Fault::Access);
        };
        target[range.clone()].copy_from_slice(&bytes);
        if let Some(m) = &mut region.initialized {
            m[range].fill(true)
        }
        if TRACE {
            self.observe(Observed::Store(p.region, p.offset, N, bits(bytes)));
        }
        Ok(())
    }
}
fn bits<const N: usize>(bytes: [u8; N]) -> u128 {
    let mut b = [0; 16];
    b[..N].copy_from_slice(&bytes);
    u128::from_le_bytes(b)
}

include!(concat!(env!("OUT_DIR"), "/installed.rs"));

#[cfg(trame_installed_frontend)]
/// Grammatical result only. Zero reports the number of serialized values
/// for `scan_record`, or declarations for `scan_headers`.
/// Code 15 reports the required scratch capacity in u64 words. Other codes
/// report source failures. An exhausted machine supplies no parse decision.
#[derive(Debug)]
pub struct RecordScan {
    pub status: u8,
    pub value: u64,
    pub ticks: u64,
    pub trace: Vec<Site>,
}
#[cfg(trame_installed_frontend)]
/// Only expose the checked entry. Disjoint loans keep decoded-key offsets
/// tied to immutable bytes across both passes, including on hash collisions.
pub fn scan_record<const TRACE: bool>(
    input: &[u8],
    scratch: &mut [u8],
    budget: u64,
) -> Result<RecordScan, Fault> {
    scan_compact::<TRACE, false>(input, scratch, budget)
}

#[cfg(trame_installed_frontend)]
/// Validate compact syntax and build a private top-level declaration index.
/// Only status zero publishes the index. Its byte offsets belong to this
/// exact source. No layout, type, body or permission proof is implied.
pub fn scan_headers<const TRACE: bool>(
    input: &[u8],
    scratch: &mut [u8],
    budget: u64,
) -> Result<RecordScan, Fault> {
    scan_compact::<TRACE, true>(input, scratch, budget)
}

#[cfg(trame_installed_frontend)]
fn scan_compact<const TRACE: bool, const INDEX: bool>(
    input: &[u8],
    scratch: &mut [u8],
    budget: u64,
) -> Result<RecordScan, Fault> {
    run_scan::<TRACE, INDEX>(input, scratch, budget, Log::Full(Vec::new()))
}

#[cfg(trame_installed_frontend)]
fn run_scan<const TRACE: bool, const INDEX: bool>(
    input: &[u8],
    scratch: &mut [u8],
    budget: u64,
    mut log: Log<'_>,
) -> Result<RecordScan, Fault> {
    let n = input.len() as u64;
    let words = (scratch.len() / 8) as u64;
    let mut pad = [0; 8];
    let input = Region::input(if input.is_empty() { &[0] } else { input }, 1)?
        .restrict(0..input.len(), 0..0)?;
    let bytes = words as usize * 8;
    let table = Region::owned(if bytes == 0 { &mut pad } else { scratch }, 8)?
        .restrict(0..bytes, 0..bytes)?;
    let mut regions = [input, table];
    let mut vm = Machine::<TRACE>::new(&mut regions, budget)?;
    // Reborrow the callback for the lifetime of the local guest regions.
    if let Log::Window(page, ref mut accept) = log {
        vm.trace = Log::Window(page, accept);
    }
    let (source, work) = (vm.base(0)?, vm.base(1)?);
    let result = if INDEX {
        sealed::grammar::v_check_headers(&mut vm, source, n, work, words)
    } else {
        sealed::grammar::v_check_record(&mut vm, source, n, work, words)
    };
    // Flush the completed prefix even if the guest stopped on a fault.
    let ticks = vm.ticks();
    let trace = vm.trace.finish(ticks)?;
    let (status, value) = result?;
    Ok(RecordScan {
        status,
        value,
        ticks,
        trace,
    })
}
