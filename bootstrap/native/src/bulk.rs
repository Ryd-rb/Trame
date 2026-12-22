//! Summarize only a prefix of *complete* iterations. The original loop resumes
//! at the returned cursor, so a final partial iteration, including a store with
//! insufficient fuel to return, is always executed by the scalar machine.
use super::{Machine, Ptr, Region, Storage};
use std::ops::Range;

// Each grant is one interval. With an eight-byte stride, checking both
// endpoints covers the whole interval including the intermediate alignments.
// Tracked reads need a per-byte initialization check and stay scalar.
fn extent(
    region: &Region<'_>,
    base: u64,
    words: Range<u64>,
    read: bool,
    write: bool,
) -> Option<Range<usize>> {
    if read
        && !matches!(
            region.storage,
            Storage::Immutable(_) | Storage::Exclusive(_)
        )
    {
        return None;
    }
    let first = base.checked_add(words.start.checked_mul(8)?)?;
    let last = base.checked_add(words.end.checked_sub(1)?.checked_mul(8)?)?;
    let check = |offset| {
        if read && write {
            region.check::<8>(offset, false).ok()?;
        }
        region.check::<8>(offset, write).ok()
    };
    Some(check(first)?.start..check(last)?.end)
}

#[allow(dead_code, reason = "a single-module build may omit these patterns")]
impl<const TRACE: bool> Machine<'_, '_, TRACE> {
    fn bulk_prefix(&self, cursor: u64, bound: u64, cost: u64) -> Option<u64> {
        if TRACE {
            return None;
        }
        let end = bound.min(cursor.saturating_add(self.remaining / cost));
        (end > cursor).then_some(end)
    }

    #[inline]
    pub(super) fn bulk_fill(&mut self, p: Ptr, i: u64, bound: u64, value: u64) -> Option<u64> {
        self.fill(p, i, bound, Some(value))
    }

    #[inline]
    pub(super) fn fill_indices(&mut self, p: Ptr, i: u64, bound: u64) -> Option<u64> {
        self.fill(p, i, bound, None)
    }

    #[inline]
    fn fill(&mut self, p: Ptr, i: u64, bound: u64, value: Option<u64>) -> Option<u64> {
        // Header, call + seven helper instructions, increment, backedge.
        const COST: u64 = 2 + 8 + 1 + 1;
        let end = self.bulk_prefix(i, bound, COST)?;
        let span = extent(self.region(p).ok()?, p.offset, i..end, false, true)?;
        let region = &mut self.regions[p.region];
        // The entire span is aligned and writable. One full marker byte per
        // word. No fallible operation may follow the first change of marks.
        let data = match &mut region.storage {
            Storage::Immutable(_) => return None,
            Storage::Exclusive(target) => target,
            Storage::Flags(target, marks) => {
                marks[span.clone()].fill(true);
                target
            }
            Storage::Packed(target, marks) => {
                marks[span.start / 8..span.end / 8].fill(u8::MAX);
                target
            }
        };
        let words = data[span].as_chunks_mut::<8>().0;
        if let Some(word) = value {
            words.fill(word.to_le_bytes());
        } else {
            for (dst, index) in words.iter_mut().zip(i..end) {
                *dst = index.to_le_bytes();
            }
        }
        self.remaining -= (end - i) * COST;
        Some(end)
    }

    #[inline]
    pub(super) fn bulk_zip<const INVERT: bool>(
        &mut self,
        p: Ptr,
        q: Ptr,
        i: u64,
        bound: u64,
        total: u64,
        combine: impl Fn(u64, u64) -> u64,
    ) -> Option<(u64, u64)> {
        // Header, three calls, optional inversion, combine, equality, select,
        // checked change count, increment and backedge. Each change adds <= 1.
        let cost = 2 + 3 * 8 + u64::from(INVERT) + 6;
        let end = self.bulk_prefix(i, bound, cost)?;
        total.checked_add(end - i)?;
        let dst = extent(self.region(p).ok()?, p.offset, i..end, true, true)?;
        let src = extent(self.region(q).ok()?, q.offset, i..end, true, false)?;
        // Distinct safe borrows exclude all overlap. The original graph
        // handles aliased arguments (including shifted aliases) in order.
        let [a, b] = self.regions.get_disjoint_mut([p.region, q.region]).ok()?;
        let Storage::Exclusive(data) = &mut a.storage else {
            return None;
        };
        let left = data[dst].as_chunks_mut::<8>().0;
        let right = b.bytes()[src].as_chunks::<8>().0;
        let mut changed = 0u64;
        for (x, y) in left.iter_mut().zip(right) {
            let old = u64::from_le_bytes(*x);
            let rhs = u64::from_le_bytes(*y);
            let new = combine(old, if INVERT { !rhs } else { rhs });
            changed += u64::from(old != new);
            *x = new.to_le_bytes();
        }
        self.remaining -= (end - i) * cost;
        Some((end, total + changed))
    }

    #[inline]
    pub(super) fn bulk_count(
        &mut self,
        p: Ptr,
        i: u64,
        bound: u64,
        total: u64,
    ) -> Option<(u64, u64)> {
        // Worst case for admission only. Debit the exact number of set bits.
        // Two headers, one call, two back/forward transfers, one increment.
        const BASE: u64 = 2 + 8 + 1 + 2 + 1 + 1;
        const PER_BIT: u64 = 2 + 3 + 1;
        let end = self.bulk_prefix(i, bound, BASE + 64 * PER_BIT)?;
        total.checked_add((end - i).checked_mul(64)?)?;
        let region = self.region(p).ok()?;
        let span = extent(region, p.offset, i..end, true, false)?;
        let set = population(region.bytes()[span].as_chunks::<8>().0);
        self.remaining -= (end - i) * BASE + set * PER_BIT;
        Some((end, total + set))
    }

    #[inline]
    #[allow(dead_code, reason = "a closed module may omit conditional word loops")]
    pub(super) fn map_span<const BASE: u64, const EXTRA: u64>(
        &mut self,
        p: Ptr,
        i: u64,
        n: u64,
        update: impl Fn(u64, u64) -> Option<u64>,
    ) -> Option<()> {
        let count = n.checked_sub(i)?;
        // Accept only if every possible conditional store fits. The actual
        // debit is smaller whenever a lane does not take the store edge.
        if TRACE || count == 0 || count.checked_mul(BASE.checked_add(EXTRA)?)? > self.remaining {
            return None;
        }
        let span = extent(self.region(p).ok()?, p.offset, i..n, true, true)?;
        let Storage::Exclusive(data) = &mut self.regions[p.region].storage else {
            return None;
        };
        let words = data[span].as_chunks_mut::<8>().0;
        let mut writes = 0u64;
        for (j, word) in words.iter_mut().enumerate() {
            // j < n-i, writes <= n-i. These additions cannot overflow.
            if let Some(value) = update(i.wrapping_add(j as u64), u64::from_le_bytes(*word)) {
                *word = value.to_le_bytes();
                writes = writes.wrapping_add(1);
            }
        }
        self.remaining -= BASE * count + EXTRA * writes;
        Some(())
    }
}

// The caller bounds 64 * words.len() by the remaining accumulator range.
// Four independent lanes expose SSE2 parallelism without intrinsics.
// A carry-save adder replaces three same-weight bits with a sum and carry.
// Only carries out of the fours place and the final residues need counting.
#[inline(never)]
fn population(words: &[[u8; 8]]) -> u64 {
    #[inline(always)]
    fn carry(a: &mut u64, b: u64, c: u64) -> u64 {
        let d = *a ^ b;
        let high = (*a & b) | (d & c);
        *a = d ^ c;
        high
    }
    let mut total = 0u64;
    let mut tail = words;
    if cfg!(all(target_arch = "x86_64", not(target_feature = "popcnt"))) && words.len() >= 64 {
        let (blocks, rem) = words.as_chunks::<32>();
        tail = rem;
        let mut ones = [0; 4];
        let mut twos = [0; 4];
        let mut fours = [0; 4];
        for w in blocks {
            for i in 0..4 {
                let mut pair = |j: usize| {
                    carry(
                        &mut ones[i],
                        u64::from_le_bytes(w[i + j]),
                        u64::from_le_bytes(w[i + j + 4]),
                    )
                };
                let a = carry(&mut twos[i], pair(0), pair(8));
                let b = carry(&mut twos[i], pair(16), pair(24));
                total += u64::from(carry(&mut fours[i], a, b).count_ones());
            }
        }
        total *= 8;
        for i in 0..4 {
            total += u64::from(
                ones[i].count_ones() + 2 * twos[i].count_ones() + 4 * fours[i].count_ones(),
            );
        }
    }
    total
        + tail
            .iter()
            .map(|&x| u64::from(u64::from_le_bytes(x).count_ones()))
            .sum::<u64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carry_planes_preserve_each_prefix_and_tail() {
        let mut state = 0x9e3779b97f4a7c15u64;
        for pattern in 0..3 {
            let mut input = Vec::new();
            let mut expected = 0;
            assert_eq!(population(&input), 0);
            for _ in 1..=4096 {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let word = [0, u64::MAX, state][pattern];
                input.push(word.to_le_bytes());
                expected += u64::from(word.count_ones());
                assert_eq!(population(&input), expected);
            }
        }
    }

    #[test]
    fn no_speculative_write_or_tick_on_overflow_or_alias() {
        let mut dst = [0; 24];
        let mut regions = [
            Region::owned(&mut dst, 8).unwrap(),
            Region::input(&[255; 24], 8).unwrap(),
        ];
        let mut vm = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let (p, q) = (vm.base(0).unwrap(), vm.base(1).unwrap());
        assert_eq!(vm.bulk_count(q, 1, 3, u64::MAX - 127), None);
        assert_eq!(
            vm.bulk_zip::<false>(p, q, 1, 3, u64::MAX - 1, |x, y| x | y),
            None
        );
        assert_eq!(vm.bulk_zip::<true>(p, p, 1, 3, 0, |x, y| x | y), None);
        assert_eq!(vm.bulk_fill(p, u64::MAX - 1, u64::MAX, 1), None);
        assert_eq!(vm.ticks(), 0);
        assert_eq!(vm.bytes(0).unwrap(), &[0; 24]);
        assert_eq!(
            vm.bulk_zip::<false>(p, q, 1, 3, u64::MAX - 2, |x, y| x | y),
            Some((3, u64::MAX))
        );
        assert_eq!(vm.ticks(), 64);
        assert_eq!(&vm.bytes(0).unwrap()[..8], &[0; 8]);
        assert_eq!(&vm.bytes(0).unwrap()[8..], &[255; 16]);
    }
}
