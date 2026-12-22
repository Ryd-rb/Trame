//! A closed word graph can keep the allocation in a Rust borrow. Guest
//! pointers then need only a byte position. The caller has established the
//! identity, initialized contents, alignment and full rights for this loan.
#![allow(dead_code, reason = "a standalone module may have no eligible graph")]
use super::{Fault, Machine, Ptr, Region, Storage};

pub(super) struct Fuel {
    remaining: u64,
    pending: u64,
}

impl Fuel {
    #[inline(always)]
    pub(super) fn new(remaining: u64) -> Self {
        Self {
            remaining,
            pending: 0,
        }
    }

    #[inline(always)]
    pub(super) fn defer(&mut self, cost: u64) {
        // The generator bounds all expanded sites between backedges,
        // including both arms, at 8192. No wrapping is reachable.
        debug_assert!(self.pending + cost <= 8192);
        self.pending = self.pending.wrapping_add(cost);
    }

    #[inline(always)]
    pub(super) fn finish<T>(
        mut self,
        answer: Result<T, Fault>,
        remaining: &mut u64,
    ) -> Result<T, Fault> {
        let result = answer.and_then(|value| self.pay(0).map(|()| value));
        debug_assert_eq!(self.pending, 0);
        *remaining = self.remaining;
        result
    }

    // On the common path a single slice check proves the entire slot
    // helper. Recover which instruction failed only when that check fails.
    #[cold]
    pub(super) fn bad_slot(&mut self, prior: u64, index: u64, len: usize) -> Fault {
        if index > u64::MAX / 8 {
            self.fail(prior + 2, Fault::Integer)
        } else if index > len as u64 {
            self.fail(prior + 4, Fault::Position)
        } else {
            self.fail(prior + 6, Fault::Access)
        }
    }

    // The failed instruction needs one more tick than its completed prefix.
    // A prior fuel stop always wins, even if a pure expression was evaluated
    // speculatively. No store can cross such a pending debit.
    #[cold]
    pub(super) fn fail(&mut self, completed: u64, fault: Fault) -> Fault {
        self.defer(completed);
        let completed = std::mem::take(&mut self.pending);
        if self.remaining <= completed {
            self.remaining = 0;
            Fault::Limit
        } else {
            self.remaining -= completed;
            fault
        }
    }

    #[inline(always)]
    pub(super) fn pay(&mut self, cost: u64) -> Result<(), Fault> {
        self.defer(cost);
        let Some(left) = self
            .remaining
            .checked_sub(std::mem::take(&mut self.pending))
        else {
            self.remaining = 0;
            return Err(Fault::Limit);
        };
        self.remaining = left;
        Ok(())
    }
}

impl<'b, const TRACE: bool> Machine<'_, 'b, TRACE> {
    #[inline(always)]
    pub(super) fn columns<const N: usize>(
        &mut self,
        bases: [Ptr; N],
    ) -> Option<[&mut Region<'b>; N]> {
        if TRACE || bases.iter().any(|p| p.run != self.run || p.offset != 0) {
            return None;
        }
        self.regions.get_disjoint_mut(bases.map(|p| p.region)).ok()
    }
}

impl Region<'_> {
    #[inline(always)]
    pub(super) fn shared_column(&self) -> Option<&[[u8; 8]]> {
        if !self.supports_alignment::<8>()
            || !matches!(self.storage, Storage::Immutable(_) | Storage::Exclusive(_))
            || self.read != (0..self.bytes().len())
        {
            return None;
        }
        Some(self.bytes().as_chunks::<8>().0)
    }

    #[inline(always)]
    pub(super) fn exclusive_column(&mut self, reads: bool) -> Option<&mut [[u8; 8]]> {
        if !self.supports_alignment::<8>()
            || self.write != (0..self.bytes().len())
            || (reads && self.read != self.write)
        {
            return None;
        }
        let Storage::Exclusive(bytes) = &mut self.storage else {
            return None;
        };
        Some(bytes.as_chunks_mut::<8>().0)
    }
}

#[inline(always)]
pub(super) fn offset(words: &[[u8; 8]], base: u64, delta: i128) -> Result<u64, Fault> {
    let next = i128::from(base)
        .checked_add(delta)
        .and_then(|n| u64::try_from(n).ok())
        .ok_or(Fault::Position)?;
    if next > words.len() as u64 * 8 {
        return Err(Fault::Position);
    }
    Ok(next)
}

#[inline(always)]
pub(super) fn index(words: &[[u8; 8]], pos: u64) -> Result<usize, Fault> {
    // Only whole allocations qualify. A one-past pointer is valid for off,
    // but even a misaligned access past the end must report Access first.
    if pos
        .checked_add(8)
        .is_none_or(|end| end > words.len() as u64 * 8)
    {
        return Err(Fault::Access);
    }
    if !pos.is_multiple_of(8) {
        return Err(Fault::Alignment);
    }
    Ok((pos / 8) as usize)
}
