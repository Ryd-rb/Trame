//! A word access is eligible only inside the checked, full region lifetime.
//! A declined probe leaves ticks and all caller state untouched.
use super::{Machine, Ptr, Region, Storage};
use std::ops::Range;

impl Region<'_> {
    #[inline(always)]
    pub(super) fn word_rights(&self) -> (bool, bool) {
        // Compute independent rights once per machine borrow. Only whole
        // words can be reached through these views. Byte access to a suffix
        // still checks its original grant and initialization.
        let end = self.bytes().len() / 8 * 8;
        if end == 0
            || !self.supports_alignment::<8>()
            || !matches!(self.storage, Storage::Immutable(_) | Storage::Exclusive(_))
        {
            return (false, false);
        }
        let read = self.read.start == 0 && self.read.end >= end;
        let write = matches!(self.storage, Storage::Exclusive(_))
            && self.write.start == 0
            && self.write.end >= end;
        (read, write)
    }
}

impl Region<'_> {
    // UM-S indices are relative to the supplied pointer, never to the start
    // of a grant. If the base precedes the grant, do not slide it forward.
    // Slice::get below checks both the ordering and the physical endpoint.
    #[inline(always)]
    fn word_range(&self, base: u64, grant: &Range<usize>) -> Option<Range<usize>> {
        let start = usize::try_from(base).ok()?;
        if !matches!(self.storage, Storage::Immutable(_) | Storage::Exclusive(_))
            || !self.supports_alignment::<8>()
            || !start.is_multiple_of(8)
            || start < grant.start
        {
            return None;
        }
        Some(start..grant.end)
    }
}

impl<const TRACE: bool> Machine<'_, '_, TRACE> {
    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit read-only word loops")]
    pub(super) fn read_span(&self, p: Ptr) -> Option<&[[u8; 8]]> {
        if TRACE || p.run != self.run {
            return None;
        }
        let region = self.regions.get(p.region)?;
        let range = region.word_range(p.offset, &region.read)?;
        Some(region.bytes().get(range)?.as_chunks::<8>().0)
    }

    // A terminal commit may read AND write via the same slice. Only
    // grant their intersection, including for a nested read-only walk.
    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit terminal updates")]
    pub(super) fn commit_span(&mut self, p: Ptr) -> Option<&mut [[u8; 8]]> {
        if TRACE || p.run != self.run {
            return None;
        }
        let r = self.regions.get_mut(p.region)?;
        let grant = r.read.start.max(r.write.start)..r.read.end.min(r.write.end);
        let range = r.word_range(p.offset, &grant)?;
        let Storage::Exclusive(data) = &mut r.storage else {
            return None;
        };
        Some(data.get_mut(range)?.as_chunks_mut::<8>().0)
    }
}

impl<const TRACE: bool> Machine<'_, '_, TRACE> {
    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit read-only word loops")]
    pub(super) fn word_view(&self, p: Ptr) -> Option<&[[u8; 8]]> {
        if TRACE || p.run != self.run || p.offset != 0 {
            return None;
        }
        let region = self.regions.get(p.region)?;
        region.word_grant.then(|| region.bytes().as_chunks::<8>().0)
    }

    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit terminal updates")]
    pub(super) fn write_view(&mut self, p: Ptr) -> Option<&mut [[u8; 8]]> {
        if TRACE || p.run != self.run || p.offset != 0 {
            return None;
        }
        let region = self.regions.get_mut(p.region)?;
        if !region.word_grant {
            return None;
        }
        let Storage::Exclusive(data) = &mut region.storage else {
            return None;
        };
        Some(data.as_chunks_mut::<8>().0)
    }

    // The original loop costs two header ticks, five inspection ticks
    // and seven per load. A taken update costs three more plus seven
    // per store. Reserve the worst case before any observable mutation.
    #[inline]
    #[allow(dead_code, reason = "a closed module may omit conditional scans")]
    pub(super) fn conditional_or(
        &mut self,
        p: Ptr,
        start: u64,
        end: u64,
        bit: u64,
        mask: u64,
    ) -> Option<()> {
        self.map_span::<14, 10>(p, start, end, |_, old| {
            (old & bit != 0).then_some(old | mask)
        })
    }

    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit word reads")]
    pub(super) fn read_word(&mut self, p: Ptr, i: u64) -> Option<u64> {
        if self.remaining < 7 {
            return None;
        }
        let v = u64::from_le_bytes(*self.word_view(p)?.get(usize::try_from(i).ok()?)?);
        self.remaining -= 7;
        Some(v)
    }

    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit word writes")]
    pub(super) fn write_word(&mut self, p: Ptr, i: u64, v: u64) -> Option<()> {
        if self.remaining < 7 {
            return None;
        }
        let word = self.write_view(p)?.get_mut(usize::try_from(i).ok()?)?;
        *word = v.to_le_bytes();
        self.remaining -= 7;
        Some(())
    }
}

// Called only in a read-only speculation. The scalar continuation performs
// the matching iteration, or the final false header and miss, unchanged.
#[inline]
#[allow(dead_code, reason = "only exact first-match loops use this entry")]
pub(super) fn skip_misses(
    words: &[[u8; 8]],
    end: u64,
    key: u64,
    start: u64,
    fuel: &mut u64,
) -> u64 {
    // Each mismatch takes two header steps, ten inspection steps (including
    // the seven-step helper), an increment and a backedge.
    if start >= end || end - start > *fuel / 14 || end > words.len() as u64 {
        return start;
    }
    let scan = &words[start as usize..end as usize];
    // The full view is initialized and readable. Make the common miss a
    // single branch for eight independent comparisons, then resolve only
    // the first matching block in source order. Never debit a matching lane.
    let matches = |word: &[u8; 8]| u64::from_le_bytes(*word) == key;
    let mut skipped = 0usize;
    if scan.len() >= 64 {
        for block in scan.as_chunks::<8>().0 {
            if block.iter().fold(false, |hit, word| hit | matches(word)) {
                break;
            }
            skipped += 8;
        }
    }
    let rest = &scan[skipped..];
    let skip = (skipped + rest.iter().position(matches).unwrap_or(rest.len())) as u64;
    *fuel -= 14 * skip;
    start + skip
}

#[inline]
#[allow(dead_code, reason = "only exact minimum-frontier loops use this entry")]
pub(super) fn scan_frontier(
    distance: &[[u8; 8]],
    state: &[[u8; 8]],
    end: u64,
    start: u64,
    (mut found, mut best, mut dist): (bool, u64, u64),
    fuel: &mut u64,
) -> (u64, bool, u64, u64) {
    // Every inspected state costs 13, each candidate costs another 12.
    // The total guard proves the exact debit and both indices fit.
    if start >= end || end - start > *fuel / 25 || end > distance.len().min(state.len()) as u64 {
        return (start, found, best, dist);
    }
    let lo = start as usize;
    let hi = end as usize;
    let mut candidates = 0u64;
    // The guard covers both arrays for every absolute index. Test state
    // before loading distance. Under overflow checks the previous zip
    // materialized a pair of addresses on the stack on every iteration.
    for i in lo..hi {
        if u64::from_le_bytes(state[i]) != 1 {
            continue;
        }
        // Every candidate consumes one of the at most fuel / 25 slots.
        candidates += 1;
        let value = u64::from_le_bytes(distance[i]);
        if !found || value < dist {
            found = true;
            best = i as u64;
            dist = value;
        }
    }
    *fuel -= 13 * (end - start) + 12 * candidates;
    (end, found, best, dist)
}

// Check the decision itself as well as the externally visible fallback.
// A region reused by a later invocation can have narrower grants.
#[cfg(test)]
#[test]
fn mixed_grants_recheck_each_borrow_and_exclude_partial_words() {
    let source = [0x55; 16];
    let mut table = [0xa5; 23];
    let mut regions = [
        Region::input(&source, 1).unwrap(),
        Region::owned(&mut table, 8)
            .unwrap()
            .restrict(0..16, 0..16)
            .unwrap(),
    ];
    let stale = {
        let mut m = Machine::<false>::new(&mut regions, 21).unwrap();
        let byte_input = m.base(0).unwrap();
        let p = m.base(1).unwrap();
        assert!(m.word_view(byte_input).is_none());
        assert_eq!(m.word_view(p).unwrap().len(), 2);
        assert!(m.write_word(p, 2, 1).is_none());
        assert!(m.read_word(p, 2).is_none());
        assert_eq!(m.ticks(), 0);
        assert_eq!(m.write_word(p, 1, 23), Some(()));
        assert_eq!(m.read_word(p, 1), Some(23));
        assert_eq!(m.ticks(), 14);
        assert_eq!(&m.bytes(1).unwrap()[16..], &[0xa5; 7]);
        p
    };
    {
        let mut m = Machine::<true>::new(&mut regions, 21).unwrap();
        let p = m.base(1).unwrap();
        assert!(m.word_view(p).is_none());
        assert!(m.write_word(p, 1, 99).is_none());
        assert_eq!(m.ticks(), 0);
    }
    {
        let mut m = Machine::<false>::new(&mut regions, 21).unwrap();
        let p = m.base(1).unwrap();
        assert!(m.word_view(stale).is_none());
        assert!(m.write_word(stale, 1, 44).is_none());
        assert_eq!(m.read_word(p, 1), Some(23));
    }
    let [input, table] = regions;
    let mut restricted = [input, table.restrict(0..16, 0..15).unwrap()];
    let mut m = Machine::<false>::new(&mut restricted, 21).unwrap();
    let p = m.base(1).unwrap();
    assert!(m.write_view(p).is_none());
    assert!(m.word_view(p).is_none());
    assert!(m.write_word(p, 1, 77).is_none());
    assert_eq!(m.ticks(), 0);
    assert_eq!(&m.bytes(1).unwrap()[8..16], &23u64.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouped_search_stops_at_the_first_hit_and_charges_only_misses() {
        let key = 0xfe01_0055_1000_0099u64;
        for start in 0..8 {
            for len in (0..=17).chain(62..=81).chain([127, 128, 129]) {
                let end = start + len;
                for hit in start..=end {
                    let mut words = [(key ^ (1 << 32)).to_le_bytes(); 137];
                    words[hit] = key.to_le_bytes();
                    words[end] = key.to_le_bytes();
                    if hit < end {
                        words[hit + 1] = key.to_le_bytes();
                    }
                    let ticks = 14 * (end - start) as u64;
                    for budget in [ticks.saturating_sub(1), ticks, u64::MAX] {
                        let mut fuel = budget;
                        let cut = if budget < ticks { start } else { hit };
                        assert_eq!(
                            skip_misses(&words, end as u64, key, start as u64, &mut fuel),
                            cut as u64
                        );
                        assert_eq!(fuel, budget - 14 * (cut - start) as u64);
                    }
                }
            }
        }
        let mut fuel = u64::MAX;
        assert_eq!(skip_misses(&[[0; 8]; 8], 9, key, 1, &mut fuel), 1);
        assert_eq!(fuel, u64::MAX);
    }

    #[test]
    fn terminal_view_requires_the_intersection_of_both_permissions() {
        let mut bytes = [0x55; 32];
        let mut regions = [
            Region::input(&[1], 1).unwrap(),
            Region::owned(&mut bytes, 8)
                .unwrap()
                .restrict(8..31, 16..32)
                .unwrap(),
        ];
        let mut vm = Machine::<false>::new(&mut regions, 21).unwrap();
        let base = vm.base(1).unwrap();
        let read = vm.off(base, 8).unwrap();
        let write = vm.off(base, 16).unwrap();
        assert!(vm.read_span(base).is_none());
        assert_eq!(vm.read_span(read).unwrap().len(), 2);
        assert!(vm.commit_span(read).is_none());
        assert_eq!(vm.commit_span(write).unwrap().len(), 1);
        assert!(
            vm.commit_span(vm.off(base, 24).unwrap())
                .unwrap()
                .is_empty()
        );
        assert_eq!(vm.read_word(read, 0), None);
        assert_eq!(vm.write_word(write, 0, 0), None);
        assert_eq!(vm.ticks(), 0);
        assert_eq!(bytes, [0x55; 32]);
    }
}

#[cfg(test)]
#[test]
fn frontier_preserves_absolute_cursor_carries_and_rejects_weakened_bounds() {
    let distance = [0, u64::MAX, 4, 4, 1, 7].map(u64::to_le_bytes);
    let state = [1, 1, 1, 1, 2, 0].map(u64::to_le_bytes);
    let prior = (true, 17, 4);
    let mut fuel = 125;
    assert_eq!(
        scan_frontier(&distance, &state, 6, 1, prior, &mut fuel),
        (6, true, 17, 4)
    );
    assert_eq!(fuel, 125 - 5 * 13 - 3 * 12);
    let mut fuel = 125;
    assert_eq!(
        scan_frontier(&distance, &state, 6, 1, (false, 17, 0), &mut fuel),
        (6, true, 2, 4)
    );
    assert_eq!(fuel, 24);
    for (end, start, limit) in [
        (7, 1, u64::MAX),
        (6, 1, 124),
        (6, 6, 125),
        (3, 6, 125),
        (u64::MAX, 0, u64::MAX),
    ] {
        let mut fuel = limit;
        assert_eq!(
            scan_frontier(&distance, &state, end, start, prior, &mut fuel),
            (start, true, 17, 4)
        );
        assert_eq!(fuel, limit);
    }
}
