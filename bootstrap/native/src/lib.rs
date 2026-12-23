//! Development backend for closed, single-task UM-S functions.
//! The caller lends the exact storage. Every offset, access, conversion, tick
//! budget and service boundary remains checked. There is no guest allocator.
#![forbid(unsafe_code)]
mod bulk;
mod bytes;
#[cfg(trame_installed_frontend)]
mod headers;
#[cfg(trame_installed_frontend)]
pub use headers::{Declaration, DeclarationKind, HeaderError, HeaderIndex, index_headers};
#[cfg(trame_installed_frontend)]
mod link;
mod loan;
#[cfg(trame_installed_frontend)]
pub use link::{LinkResult, LinkStorage, link_modules};
mod shift;
mod sift;
mod trace;
mod words;
use std::{
    ops::Range,
    sync::atomic::{AtomicU64, Ordering},
};

use trace::Log;
#[cfg(trame_installed_frontend)]
pub use trace::{
    ScanSummary, StreamError, TRACE_WINDOW, stream_headers, stream_module, stream_record,
};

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
    // Only this writable variant can qualify for untracked bulk operations.
    Exclusive(&'a mut [u8]),
    Flags(&'a mut [u8], &'a mut [bool]),
    Packed(&'a mut [u8], &'a mut [u8]),
}
impl Storage<'_> {
    // Arbitrary slices can span partial markers at either end. Keep this
    // general case out of the naturally aligned scalar load path.
    fn covers(&self, range: Range<usize>) -> bool {
        if range.is_empty() {
            return true;
        }
        let marks = match self {
            Self::Immutable(_) | Self::Exclusive(_) => return true,
            Self::Flags(_, marks) => return !marks[range].contains(&false),
            Self::Packed(_, marks) => marks,
        };
        let first = range.start / 8;
        let last = (range.end - 1) / 8;
        let left = u8::MAX << (range.start % 8);
        let right = u8::MAX >> (7 - (range.end - 1) % 8);
        if first == last {
            let mask = left & right;
            return marks[first] & mask == mask;
        }
        marks[first] & left == left
            && marks[last] & right == right
            && marks[first + 1..last].iter().all(|&b| b == u8::MAX)
    }

    #[inline(always)]
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Immutable(b) => b,
            Self::Exclusive(b) | Self::Flags(b, _) | Self::Packed(b, _) => b,
        }
    }
}

// Each scalar touches at most 16 bytes. Even with a 7-bit displacement its
// marks fit into a u32. Only visit bitmap bytes belonging to the checked range.
#[inline]
fn packed_masks(range: Range<usize>) -> impl Iterator<Item = (usize, u8)> {
    debug_assert!((1..=16).contains(&range.len()));
    let mask = ((1u32 << range.len()) - 1) << (range.start % 8);
    (range.start / 8..range.end.div_ceil(8))
        .enumerate()
        .map(move |(i, slot)| (slot, (mask >> (8 * i)) as u8))
}

// Keep bitmap iteration out of every inlined scalar access, including those
// in the fallback of an otherwise untracked word operation.
#[inline(never)]
fn packed_ready(marks: &[u8], range: Range<usize>) -> bool {
    packed_masks(range).all(|(i, mask)| marks[i] & mask == mask)
}

#[inline(never)]
fn packed_set(marks: &mut [u8], range: Range<usize>) {
    for (i, mask) in packed_masks(range) {
        marks[i] |= mask;
    }
}

pub struct Region<'a> {
    storage: Storage<'a>,
    // Recomputed on every Machine borrow, after applying restrictions.
    word_grant: bool,
    read_words: bool,
    write_words: bool,
    align_log2: u8,
    read: Range<usize>,
    write: Range<usize>,
}
impl<'a> Region<'a> {
    /// Exact scratch length for `uninitialized_packed`, in bytes.
    pub const fn packed_mark_bytes(len: usize) -> usize {
        len.div_ceil(8)
    }

    #[inline(always)]
    fn supports_alignment<const N: usize>(&self) -> bool {
        const { assert!(N.is_power_of_two()) }
        self.align_log2 >= N.trailing_zeros() as u8
    }

    fn grant(mut storage: Storage<'a>, alignment: usize) -> Result<Self, Fault> {
        let len = storage.bytes().len();
        if len == 0 || !alignment.is_power_of_two() {
            return Err(Fault::Storage);
        }
        match &mut storage {
            Storage::Immutable(_) | Storage::Exclusive(_) => {}
            Storage::Flags(_, marks) if marks.len() == len => marks.fill(false),
            Storage::Packed(_, marks) if marks.len() == Self::packed_mark_bytes(len) => {
                marks.fill(0)
            }
            _ => return Err(Fault::Storage),
        }
        let write = if matches!(storage, Storage::Immutable(_)) {
            0..0
        } else {
            0..len
        };
        Ok(Self {
            storage,
            word_grant: false,
            read_words: false,
            write_words: false,
            align_log2: alignment.trailing_zeros() as u8,
            read: 0..len,
            write,
        })
    }
    pub fn input(bytes: &'a [u8], alignment: usize) -> Result<Self, Fault> {
        Self::grant(Storage::Immutable(bytes), alignment)
    }
    pub fn owned(bytes: &'a mut [u8], alignment: usize) -> Result<Self, Fault> {
        Self::grant(Storage::Exclusive(bytes), alignment)
    }
    pub fn uninitialized(
        bytes: &'a mut [u8],
        marks: &'a mut [bool],
        alignment: usize,
    ) -> Result<Self, Fault> {
        Self::grant(Storage::Flags(bytes, marks), alignment)
    }
    /// Like `uninitialized`, using exactly `bytes.len().div_ceil(8)` bytes of
    /// caller-owned metadata. A successful grant clears every mark. Guest byte
    /// `i` uses bit `i % 8` of `marks[i / 8]`. Unused high bits stay zero.
    pub fn uninitialized_packed(
        bytes: &'a mut [u8],
        marks: &'a mut [u8],
        alignment: usize,
    ) -> Result<Self, Fault> {
        Self::grant(Storage::Packed(bytes, marks), alignment)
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
        self.storage.bytes()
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
        if !self.supports_alignment::<N>() || !start.is_multiple_of(N) {
            return Err(Fault::Alignment);
        }
        let range = start..end;
        if !write {
            let initialized = match &self.storage {
                Storage::Immutable(_) | Storage::Exclusive(_) => true,
                Storage::Flags(_, marks) => !marks[range.clone()].contains(&false),
                Storage::Packed(_, marks) => packed_ready(marks, range.clone()),
            };
            if !initialized {
                return Err(Fault::Uninitialized);
            }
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
    // Two access bits per region for the ordered column prefix. The
    // exclusive borrow prevents changes to grants during this run.
    column_rights: u16,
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
        let mut column_rights = 0;
        for (i, region) in regions.iter_mut().enumerate() {
            (region.read_words, region.write_words) = if TRACE {
                (false, false)
            } else {
                region.word_rights()
            };
            // Legacy views can be used by a read-modify-write operation.
            // Preserve their full-grant requirement for mutable storage.
            region.word_grant = region.read_words
                && (region.write_words || matches!(region.storage, Storage::Immutable(_)));
            if i < loan::COLUMNS {
                column_rights |= region.column_bits() << (2 * i);
            }
        }
        Ok(Self {
            regions,
            column_rights,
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
    /// Inspect readable, initialized bytes without spending guest ticks or
    /// recording a guest load. Byte slices need no scalar alignment. An empty
    /// range must still start within the read grant or at its exclusive end.
    pub fn checked_bytes(&self, p: Ptr, len: usize) -> Result<&[u8], Fault> {
        let region = self.region(p)?;
        let start = usize::try_from(p.offset).map_err(|_| Fault::Position)?;
        let end = start.checked_add(len).ok_or(Fault::Position)?;
        if start < region.read.start || end > region.read.end {
            return Err(Fault::Access);
        }
        if !region.storage.covers(start..end) {
            return Err(Fault::Uninitialized);
        }
        Ok(&region.bytes()[start..end])
    }
    /// Raw host storage. Use checked_bytes for permission-aware inspection.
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
        match &mut region.storage {
            Storage::Immutable(_) => return Err(Fault::Access),
            Storage::Exclusive(target) => target[range].copy_from_slice(&bytes),
            Storage::Flags(target, marks) => {
                target[range.clone()].copy_from_slice(&bytes);
                marks[range].fill(true);
            }
            Storage::Packed(target, marks) => {
                target[range.clone()].copy_from_slice(&bytes);
                packed_set(marks, range);
            }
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
/// Each stage includes its predecessors. No stage validates external
/// contracts or grants permission to execute a source module.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScanStage {
    Record,
    Headers,
    Blocks,
    Flow,
    Operations,
    Moves,
    Statics,
}

#[cfg(trame_installed_frontend)]
/// For status zero, value counts serialized values (Record), declarations
/// (Headers) or ordered body records (later stages). Code 15 gives required
/// scratch words. Code 48 leaves external typing unresolved. Discard scratch
/// on any nonzero status or fault. Exhaustion supplies no parse decision.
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
    scan_module::<TRACE>(ScanStage::Record, input, scratch, budget)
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
    scan_module::<TRACE>(ScanStage::Headers, input, scratch, budget)
}

#[cfg(trame_installed_frontend)]
/// Run through a selected Trame-written frontend stage. Source and scratch
/// must remain disjoint. Only the complete words of scratch are accessible.
pub fn scan_module<const TRACE: bool>(
    stage: ScanStage,
    input: &[u8],
    scratch: &mut [u8],
    budget: u64,
) -> Result<RecordScan, Fault> {
    run_scan::<TRACE>(stage, input, scratch, budget, Log::Full(Vec::new()))
}

#[cfg(trame_installed_frontend)]
fn run_scan<const TRACE: bool>(
    stage: ScanStage,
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
    use sealed::grammar;
    let result = match stage {
        ScanStage::Record => grammar::v_check_record(&mut vm, source, n, work, words),
        ScanStage::Headers => grammar::v_check_headers(&mut vm, source, n, work, words),
        ScanStage::Blocks => grammar::v_check_blocks(&mut vm, source, n, work, words),
        ScanStage::Flow => grammar::v_check_flow(&mut vm, source, n, work, words),
        ScanStage::Operations => grammar::v_check_ops(&mut vm, source, n, work, words),
        ScanStage::Moves => grammar::v_check_moves(&mut vm, source, n, work, words),
        ScanStage::Statics => grammar::v_check_statics(&mut vm, source, n, work, words),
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

#[cfg(test)]
mod packed_tests {
    use super::*;

    // Not all scalar widths have public entry points in the installed modules.
    fn check_width<const N: usize>() {
        const LEN: usize = 35;
        for start in (0..=LEN - N).step_by(N) {
            let mut bytes = [0; LEN];
            let mut marks = [0xff; LEN.div_ceil(8)];
            let mut regions = [Region::uninitialized_packed(&mut bytes, &mut marks, 16).unwrap()];
            let mut m = Machine::<false>::new(&mut regions, 0).unwrap();
            let base = m.base(0).unwrap();
            let at = m.off(base, start as i128).unwrap();
            assert_eq!(m.read::<N>(at), Err(Fault::Uninitialized));
            m.write(at, [0x5a; N]).unwrap();
            assert_eq!(m.read::<N>(at), Ok([0x5a; N]));
            for i in 0..LEN {
                let expected = if (start..start + N).contains(&i) {
                    Ok([0x5a])
                } else {
                    Err(Fault::Uninitialized)
                };
                assert_eq!(m.read::<1>(m.off(base, i as i128).unwrap()), expected);
            }
            assert_eq!(marks[4] & !7, 0);
        }
    }

    #[test]
    fn scalar_stores_initialize_exact_bytes_including_the_partial_tail() {
        check_width::<1>();
        check_width::<2>();
        check_width::<4>();
        check_width::<8>();
        check_width::<16>();
    }

    #[test]
    fn a_single_missing_byte_blocks_a_wide_load() {
        for missing in 0..16 {
            let mut bytes = [0; 16];
            let mut marks = [0; 2];
            let mut regions = [Region::uninitialized_packed(&mut bytes, &mut marks, 16).unwrap()];
            let mut m = Machine::<false>::new(&mut regions, 0).unwrap();
            let base = m.base(0).unwrap();
            for i in 0..16 {
                if i != missing {
                    m.write(m.off(base, i).unwrap(), [1]).unwrap();
                }
            }
            assert_eq!(m.read::<16>(base), Err(Fault::Uninitialized));
            m.write(m.off(base, missing).unwrap(), [1]).unwrap();
            assert_eq!(m.read::<16>(base), Ok([1; 16]));
        }
    }
}

#[cfg(test)]
mod bitmap_tests {
    use super::*;

    #[test]
    fn every_partial_marker_checks_each_required_bit() {
        for bits in 0..=u8::MAX {
            let mut bytes = [0; 19];
            let mut marks = [0xff; 3];
            let region = Region::uninitialized_packed(&mut bytes, &mut marks, 16).unwrap();
            let mut regions = [region];
            let mut m = Machine::<false>::new(&mut regions, 0).unwrap();
            let p = m.base(0).unwrap();
            m.write(p, [7; 8]).unwrap();
            for i in 0..8 {
                if bits & (1 << i) != 0 {
                    m.write(m.off(p, 8 + i).unwrap(), [7]).unwrap();
                }
            }
            for i in 0..4 {
                let q = m.off(p, 8 + 2 * i).unwrap();
                let expected = ((bits >> (2 * i)) & 3 == 3)
                    .then_some([7; 2])
                    .ok_or(Fault::Uninitialized);
                assert_eq!(m.read::<2>(q), expected);
            }
            assert_eq!(m.read::<16>(p).is_ok(), bits == 0xff);
            for start in 0..8 {
                let q = m.off(p, 8 + start).unwrap();
                for len in 0..=8 - start as usize {
                    let mask = ((1u16 << len) - 1) << start;
                    assert_eq!(
                        m.checked_bytes(q, len).is_ok(),
                        u16::from(bits) & mask == mask
                    );
                }
            }
            let tail = m.off(p, 16).unwrap();
            m.write(tail, [1, 2]).unwrap();
            assert_eq!(m.read::<2>(tail), Ok([1, 2]));
            assert_eq!(
                m.read::<1>(m.off(tail, 2).unwrap()),
                Err(Fault::Uninitialized)
            );
            assert_eq!(m.read::<4>(tail), Err(Fault::Access));
            assert_eq!(marks, [0xff, bits, 3]);
        }
    }

    #[test]
    fn authorized_wide_store_cannot_initialize_neighbors() {
        let mut bytes = [0; 33];
        let mut marks = [0xff; 5];
        let mut regions = [Region::uninitialized_packed(&mut bytes, &mut marks, 16)
            .unwrap()
            .restrict(8..33, 16..32)
            .unwrap()];
        let mut m = Machine::<false>::new(&mut regions, 0).unwrap();
        let p = m.base(0).unwrap();
        assert_eq!(m.read::<8>(m.off(p, 1).unwrap()), Err(Fault::Alignment));
        assert_eq!(m.read::<8>(m.off(p, 9).unwrap()), Err(Fault::Alignment));
        assert_eq!(m.write(p, [5; 16]), Err(Fault::Access));
        let q = m.off(p, 16).unwrap();
        m.write(q, [7; 16]).unwrap();
        assert_eq!(m.read::<16>(q), Ok([7; 16]));
        assert_eq!(m.read::<8>(m.off(p, 8).unwrap()), Err(Fault::Uninitialized));
        assert_eq!(
            m.read::<1>(m.off(p, 32).unwrap()),
            Err(Fault::Uninitialized)
        );
        assert_eq!(marks, [0, 0, 0xff, 0xff, 0]);
    }
}
