//! A closed word graph can keep the allocation in a Rust borrow. Guest
//! pointers then need only a word index. The caller has established the
//! identity, initialized contents, alignment and full rights for this loan.
#![allow(dead_code, reason = "a standalone module may have no eligible graph")]
use super::{Fault, Machine, Ptr, Region, Storage};

pub(super) struct Fuel {
    balance: u64,
    reserve: u64,
    #[cfg(debug_assertions)]
    pending: u64,
}

impl Fuel {
    // Keep the highest WINDOW values free for negative balances. The
    // generator checks its expansion limit against this constant. Between
    // payments the exact balance lies in [-WINDOW, CAP], so its unsigned
    // encoding is injective. Even u64::MAX loses no credit.
    pub(super) const WINDOW: u64 = 8192;
    const CAP: u64 = u64::MAX - Self::WINDOW;

    #[inline(always)]
    pub(super) fn new(remaining: u64) -> Self {
        let balance = remaining.min(Self::CAP);
        Self {
            balance,
            reserve: remaining - balance,
            #[cfg(debug_assertions)]
            pending: 0,
        }
    }

    #[inline(always)]
    pub(super) fn defer(&mut self, cost: u64) {
        #[cfg(debug_assertions)]
        {
            self.pending += cost;
            debug_assert!(self.pending <= Self::WINDOW);
        }
        self.balance = self.balance.wrapping_sub(cost);
    }

    #[inline(always)]
    pub(super) fn finish<T>(
        mut self,
        answer: Result<T, Fault>,
        remaining: &mut u64,
    ) -> Result<T, Fault> {
        let result = answer.and_then(|value| self.pay(0).map(|()| value));
        debug_assert!(self.balance <= Self::CAP);
        *remaining = self.balance + self.reserve;
        result
    }

    // On the common path a single slice check proves the entire slot
    // helper. Recover which instruction failed only when that check fails.
    #[cold]
    #[inline(never)]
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
    #[inline(never)]
    pub(super) fn fail(&mut self, completed: u64, fault: Fault) -> Fault {
        if self.pay(completed).is_err() || (self.balance | self.reserve) == 0 {
            Fault::Limit
        } else {
            fault
        }
    }

    // A strict in-bounds test proves both the offset and its immediately
    // following access. Only the exact endpoint gets past off and any
    // helper return before failing at the access. Negative offsets fail off.
    #[inline(always)]
    pub(super) fn access_at(
        &mut self,
        index: i128,
        len: usize,
        before: u64,
        until_access: u64,
    ) -> Result<usize, Fault> {
        if (index as u128) < len as u128 {
            Ok(index as usize)
        } else if index == len as i128 {
            Err(self.fail(before + until_access, Fault::Access))
        } else {
            Err(self.fail(before, Fault::Position))
        }
    }

    #[inline(always)]
    pub(super) fn pay(&mut self, cost: u64) -> Result<(), Fault> {
        self.defer(cost);
        #[cfg(debug_assertions)]
        {
            self.pending = 0;
        }
        if self.balance > Self::CAP {
            return self.settle_deficit();
        }
        Ok(())
    }

    // A group of stores may run only when every store can commit. A
    // deficit (including one coverable by the reserve) declines the group.
    #[inline(always)]
    pub(super) fn try_pay(&mut self, cost: u64) -> bool {
        let next = self.balance.wrapping_sub(cost);
        #[cfg(debug_assertions)]
        debug_assert!(self.pending + cost <= Self::WINDOW);
        if next > Self::CAP {
            return false;
        }
        self.balance = next;
        #[cfg(debug_assertions)]
        {
            self.pending = 0;
        }
        true
    }

    // A pure counted reduction can settle all completed iterations at
    // once. Retain the incoming balance until every load has succeeded.
    #[inline(always)]
    pub(super) fn counted<const COST: u64, T>(
        &mut self,
        trips: u64,
        read: impl FnOnce() -> Result<T, Fault>,
    ) -> Option<T> {
        if self.balance > Self::CAP || trips > self.balance / COST {
            return None;
        }
        let answer = read().ok()?;
        self.balance -= trips * COST;
        #[cfg(debug_assertions)]
        {
            self.pending = 0;
        }
        Some(answer)
    }

    #[cold]
    #[inline(never)]
    fn settle_deficit(&mut self) -> Result<(), Fault> {
        let deficit = self.balance.wrapping_neg();
        let reserve = std::mem::take(&mut self.reserve);
        self.balance = reserve.saturating_sub(deficit);
        if deficit > reserve {
            Err(Fault::Limit)
        } else {
            Ok(())
        }
    }

    // At most 64 removals, even for an arbitrary u64 rank. One entry,
    // six per removal, three for the final test and seventeen for the
    // low-zero mask, population helper and return. A zero word faults at
    // the subtraction at the very start of its test.
    #[inline(always)]
    pub(super) fn nth_set(&mut self, mut x: u64, k: u64) -> Result<(u64,), Fault> {
        self.pay(0)?;
        let mut removed = 0;
        while removed < k && x != 0 {
            x &= x - 1;
            removed += 1;
        }
        if x == 0 {
            return Err(self.fail(1 + 6 * removed, Fault::Integer));
        }
        self.pay(21 + 6 * removed)?;
        Ok((u64::from(x.trailing_zeros()),))
    }

    // Two header ticks, five for each checked helper (including call and
    // return), then load, comparison, increment and branch. No candidate
    // outside the actual extent or remaining budget can be inspected.
    #[inline]
    pub(super) fn skip_ring<const STRIDE: usize>(
        &mut self,
        words: &[[u8; 8]],
        capacity: u64,
        index: u64,
        bound: u64,
        cursor: u64,
    ) -> Result<(u64, u64), Fault> {
        let original = (index, cursor);
        if cursor >= bound || index >= capacity || bound - cursor > capacity {
            return Ok(original);
        }
        let rows = words.as_chunks::<STRIDE>().0;
        if capacity > rows.len() as u64 {
            return Ok(original);
        }
        self.pay(0)?;
        let count = bound - cursor;
        if count > self.balance / 16 {
            return Ok(original);
        }
        let rows = &rows[..capacity as usize];
        let start = index as usize + 1;
        let tail = (rows.len() - start).min(count as usize);
        let first = &rows[start..start + tail];
        let second = &rows[..count as usize - tail];
        let zero = |row: &[[u8; 8]; STRIDE]| row[0] == [0; 8];
        let skipped = first
            .iter()
            .position(zero)
            .unwrap_or_else(|| tail + second.iter().position(zero).unwrap_or(second.len()))
            as u64;
        self.balance -= 16 * skipped;
        let next = index + skipped;
        Ok((
            if next < capacity {
                next
            } else {
                next - capacity
            },
            cursor + skipped,
        ))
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
        if !self.word_grant
            && (!self.supports_alignment::<8>()
                || !matches!(self.storage, Storage::Immutable(_) | Storage::Exclusive(_))
                || self.read != (0..self.bytes().len()))
        {
            return None;
        }
        Some(self.bytes().as_chunks::<8>().0)
    }

    #[inline(always)]
    pub(super) fn exclusive_column(&mut self, reads: bool) -> Option<&mut [[u8; 8]]> {
        if !self.word_grant
            && (!self.supports_alignment::<8>()
                || self.write != (0..self.bytes().len())
                || (reads && self.read != self.write))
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
pub(super) fn position(base: usize, delta: i128) -> i128 {
    // The generator proves divisibility for every offset in this closure.
    // Scaling first leaves room for any host index, even at i128::MIN.
    debug_assert_eq!(delta & 7, 0);
    base as i128 + (delta >> 3)
}

#[inline(always)]
pub(super) fn offset(words: &[[u8; 8]], base: usize, delta: i128) -> Result<usize, Fault> {
    // One-past is legal here. A later load or store checks the strict end.
    let next = position(base, delta);
    if next as u128 > words.len() as u128 {
        return Err(Fault::Position);
    }
    Ok(next as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_offsets_include_one_past_and_preserve_byte_positions() {
        let bytes = [0; 40];
        let words = bytes.as_chunks::<8>().0;
        let mut regions = [Region::input(&bytes, 8).unwrap()];
        let machine = Machine::<false>::new(&mut regions, 0).unwrap();
        let origin = machine.base(0).unwrap();
        for i in 0..=words.len() {
            let ptr = machine.off(origin, i as i128 * 8).unwrap();
            for delta in (-7..=7).map(|d| d * 8).chain([i128::MIN, i128::MAX - 7]) {
                let expected = machine.off(ptr, delta).and_then(|p| machine.position(p));
                assert_eq!(offset(words, i, delta).map(|j| (j as u64) << 3), expected);
                for via in [1, 2] {
                    for limit in 0..=7 {
                        let mut fuel = Fuel::new(limit);
                        let access = fuel.access_at(position(i, delta), words.len(), 3, via);
                        let reached = expected.is_ok();
                        let prefix = if reached { 3 + via } else { 3 };
                        match expected {
                            Ok(at) if at < bytes.len() as u64 => {
                                assert_eq!(access, Ok((at / 8) as usize));
                            }
                            _ => {
                                let fault = if limit <= prefix {
                                    Fault::Limit
                                } else if reached {
                                    Fault::Access
                                } else {
                                    Fault::Position
                                };
                                assert_eq!(access, Err(fault));
                                assert_eq!(fuel.balance, limit.saturating_sub(prefix));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn reserved_credit_and_negative_balances_match_checked_subtraction() {
        let w = Fuel::WINDOW;
        for limit in [
            0,
            1,
            w - 1,
            w,
            w + 1,
            Fuel::CAP - 1,
            Fuel::CAP,
            Fuel::CAP + 1,
            u64::MAX,
        ] {
            let fuel = Fuel::new(limit);
            assert_eq!(fuel.balance + fuel.reserve, limit);
            for cost in [0, 1, w - 1, w] {
                let mut fuel = Fuel::new(limit);
                fuel.defer(cost / 2);
                let result = fuel.pay(cost - cost / 2);
                assert_eq!(result.is_ok(), limit >= cost);
                let mut left = 0;
                let result = fuel.finish(result, &mut left);
                assert_eq!(result.is_ok(), limit >= cost);
                assert_eq!(left, limit.saturating_sub(cost));
            }
        }
        // Model the last few ticks of a very long run without executing
        // u64::MAX steps. The extra bank must cover the exact deficit.
        for reserve in [0, 1, 2, w - 1, w] {
            for balance in [0, 1, w / 2, w] {
                for cost in [0, 1, 2, w / 2, w - 1, w] {
                    let mut fuel = Fuel::new(Fuel::CAP + reserve);
                    fuel.balance = balance;
                    let limit = reserve + balance;
                    let why = fuel.fail(cost, Fault::Integer);
                    assert_eq!(
                        why,
                        if limit <= cost {
                            Fault::Limit
                        } else {
                            Fault::Integer
                        }
                    );
                    assert_eq!(fuel.balance + fuel.reserve, limit.saturating_sub(cost));
                }
            }
        }
    }
}
