//! A closed word graph can keep the allocation in a Rust borrow. Guest
//! pointers then need only a word index. The caller has established the
//! identity, initialized contents, alignment and full rights for this loan.
#![allow(dead_code, reason = "a standalone module may have no eligible graph")]
use super::{Fault, Machine, Ptr, Region, Storage};
mod indexed;
mod walks;

// Keep recovery out of inlined store groups and read-only reductions.
// The generator emits the original individual accesses on this path.
#[cold]
#[inline(never)]
pub(super) fn separate<T>(fallback: impl FnOnce() -> Result<T, Fault>) -> Result<T, Fault> {
    fallback()
}

// Numeric order of the high and low halves is strict lexicographic
// order, including when both keys or both identifiers are equal.
#[inline(always)]
pub(super) fn key_pair(key: u64, id: u64) -> u128 {
    (u128::from(key) << 64) | u128::from(id)
}

pub(super) struct Fuel {
    balance: u64,
    reserve: u64,
    #[cfg(debug_assertions)]
    pending: u64,
}

// A closed, acyclic, read-only column graph can finish in a local
// counter. The same helpers reached from a mutating graph must still
// use its live fuel. This interface cannot debit a store or backedge.
pub(super) trait ReadClock {
    fn defer(&mut self, cost: u64);
    fn fail(&mut self, completed: u64, fault: Fault) -> Fault;

    #[inline(always)]
    fn bad_slot(&mut self, prior: u64, index: u64, len: usize) -> Fault {
        if index > u64::MAX / 8 {
            self.fail(prior + 2, Fault::Integer)
        } else if index > len as u64 {
            self.fail(prior + 4, Fault::Position)
        } else {
            self.fail(prior + 6, Fault::Access)
        }
    }
}

impl ReadClock for Fuel {
    #[inline(always)]
    fn defer(&mut self, cost: u64) {
        Fuel::defer(self, cost);
    }

    #[inline(always)]
    fn fail(&mut self, completed: u64, fault: Fault) -> Fault {
        Fuel::fail(self, completed, fault)
    }
}

pub(super) struct Count(u64);

impl ReadClock for Count {
    #[inline(always)]
    fn defer(&mut self, cost: u64) {
        // The entire expanded graph is bounded by Fuel::WINDOW.
        self.0 = self.0.wrapping_add(cost);
        debug_assert!(self.0 <= Fuel::WINDOW);
    }

    #[inline(always)]
    fn fail(&mut self, completed: u64, fault: Fault) -> Fault {
        self.defer(completed);
        fault
    }
}

pub(super) struct Window {
    pub(super) base: usize,
    pub(super) capacity: u64,
    pub(super) index: u64,
    pub(super) count: u64,
    pub(super) current: Option<usize>,
}

pub(super) struct Sift {
    pub(super) size: u64,
    pub(super) degree: u64,
    pub(super) index: u64,
    pub(super) id: u64,
    pub(super) key: u64,
}

// All candidate rows have already passed extent, read and worst-case
// credit checks. Test four heads together so long occupied spans can
// advance with one branch. Identify the first empty slot in source order.
#[inline]
fn first_empty<const WIDTH: usize>(rows: &[[[u8; 8]; WIDTH]]) -> Option<usize> {
    let (groups, tail) = rows.as_chunks::<4>();
    let empty = |row: &[[u8; 8]; WIDTH]| row[0] == [0; 8];
    for (i, group) in groups.iter().enumerate() {
        let [a, b, c, d] = group;
        if empty(a) | empty(b) | empty(c) | empty(d) {
            return group.iter().position(empty).map(|j| 4 * i + j);
        }
    }
    tail.iter().position(empty).map(|i| 4 * groups.len() + i)
}

// Bit positions within one byte, in increasing order. Unused ranks
// cannot be selected by the prefix test below.
const BYTE_SELECT: [[u8; 8]; 256] = {
    let mut table = [[0; 8]; 256];
    let mut byte = 1;
    while byte < 256 {
        let mut bits = byte as u8;
        let mut rank = 0;
        while bits != 0 {
            table[byte][rank] = bits.trailing_zeros() as u8;
            bits &= bits - 1;
            rank += 1;
        }
        byte += 1;
    }
    table
};

#[inline(always)]
fn bit_position(x: u64, k: u64) -> Option<u64> {
    if k == 0 {
        return (x != 0).then(|| u64::from(x.trailing_zeros()));
    }
    // The byte prefixes use the same partial sums as population count.
    // No sum exceeds 64. Setting bit seven before subtracting k+1 keeps
    // every lane independent, with its high bit set iff it passes k.
    const ONES: u64 = 0x0101_0101_0101_0101;
    const HIGH: u64 = ONES << 7;
    let pairs = x - ((x >> 1) & 0x5555_5555_5555_5555);
    let mask = 0x3333_3333_3333_3333;
    let quads = (pairs & mask) + ((pairs >> 2) & mask);
    let bytes = (quads + (quads >> 4)) & 0x0f0f_0f0f_0f0f_0f0f;
    let prefix = bytes.wrapping_mul(ONES);
    if k >= prefix >> 56 {
        return None;
    }
    let hits = ((prefix | HIGH) - (k + 1) * ONES) & HIGH;
    let shift = hits.trailing_zeros() & !7;
    let before = ((prefix << 8) >> shift) & 0xff;
    let byte = (x >> shift) as u8;
    let bit = BYTE_SELECT[usize::from(byte)][(k - before) as usize];
    Some(u64::from(shift) + u64::from(bit))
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
        // Keep a wide successful return tuple in place across settlement.
        let short = answer.is_ok() && self.pay(0).is_err();
        debug_assert!(self.balance <= Self::CAP);
        *remaining = self.balance + self.reserve;
        if short { Err(Fault::Limit) } else { answer }
    }

    #[inline(always)]
    pub(super) fn query<T>(
        &mut self,
        run: impl FnOnce(&mut Count) -> Result<T, Fault>,
    ) -> Result<T, Fault> {
        let mut count = Count(0);
        match run(&mut count) {
            Ok(value) => {
                self.defer(count.0);
                Ok(value)
            }
            Err(fault) => Err(self.fail(count.0, fault)),
        }
    }

    // On the common path a single slice check proves the entire slot
    // helper. Recover which instruction failed only when that check fails.
    #[cold]
    #[inline(never)]
    pub(super) fn bad_slot(&mut self, prior: u64, index: u64, len: usize) -> Fault {
        ReadClock::bad_slot(self, prior, index, len)
    }

    // Include a final partial row exactly when its selected field exists.
    // A word view has at most isize::MAX / 8 entries, leaving ample room
    // for the constant padding even on hosts with a narrow usize.
    #[inline(always)]
    pub(super) fn field<const WIDTH: usize, const FIELD: usize>(
        &mut self,
        id: u64,
        len: usize,
        prior: u64,
    ) -> Result<usize, Fault> {
        const { assert!(FIELD < WIDTH && WIDTH <= 64) };
        let row = id.wrapping_sub(1);
        if row < ((len + (WIDTH - 1 - FIELD)) / WIDTH) as u64 {
            return Ok(row as usize * WIDTH + FIELD);
        }
        Err(self.bad_field(prior, id, len, WIDTH as u64, None, FIELD as u64))
    }

    #[inline(always)]
    pub(super) fn prefixed_field<const WIDTH: usize, const HEADER: usize, const FIELD: usize>(
        &mut self,
        id: u64,
        len: usize,
        prior: u64,
    ) -> Result<usize, Fault> {
        const { assert!(HEADER + FIELD < WIDTH && WIDTH <= 64) };
        let row = id.wrapping_sub(1);
        if row < ((len + (WIDTH - 1 - HEADER - FIELD)) / WIDTH) as u64 {
            return Ok(row as usize * WIDTH + HEADER + FIELD);
        }
        Err(self.bad_field(
            prior,
            id,
            len,
            WIDTH as u64,
            Some(HEADER as u64),
            FIELD as u64,
        ))
    }

    #[cold]
    #[inline(never)]
    fn bad_field(
        &mut self,
        mut prior: u64,
        id: u64,
        len: usize,
        width: u64,
        header: Option<u64>,
        field: u64,
    ) -> Fault {
        let Some(row) = id.checked_sub(1) else {
            return self.fail(prior + 2, Fault::Integer);
        };
        let Some(base) = row.checked_mul(width) else {
            return self.fail(prior + 3, Fault::Integer);
        };
        let base = if let Some(n) = header {
            let Some(first) = base.checked_add(n) else {
                return self.fail(prior + 4, Fault::Integer);
            };
            prior += 1;
            first
        } else {
            base
        };
        let Some(index) = base.checked_add(field) else {
            return self.fail(prior + 4, Fault::Integer);
        };
        self.bad_slot(prior + 6, index, len)
    }

    // A strict bound on the first word also proves the byte multiply,
    // optional one-based subtraction and pointer offset. Keep the final
    // partial record accessible. Every word after its first is checked
    // separately. An invalid index takes the original fault precedence.
    #[inline(always)]
    pub(super) fn record<const WORDS: usize, const ONE: bool>(
        &mut self,
        base: usize,
        index: u64,
        len: usize,
        prior: u64,
    ) -> Result<usize, Fault> {
        const { assert!(WORDS > 0 && WORDS <= 64) };
        let available = len - base;
        let raw = index.wrapping_sub(u64::from(ONE));
        if raw < available.div_ceil(WORDS) as u64 {
            // raw * WORDS < available, hence also fits usize on small hosts.
            return Ok(base + raw as usize * WORDS);
        }
        Err(self.bad_record(prior, index, available, WORDS as u64, ONE))
    }

    #[cold]
    #[inline(never)]
    fn bad_record(&mut self, prior: u64, index: u64, len: usize, words: u64, one: bool) -> Fault {
        let bias = u64::from(one);
        let Some(raw) = index.checked_sub(bias) else {
            return self.fail(prior + 1, Fault::Integer);
        };
        let mul = prior + 1 + bias;
        if raw > u64::MAX / (8 * words) {
            return self.fail(mul, Fault::Integer);
        }
        if raw * words > len as u64 {
            self.fail(mul + 2, Fault::Position)
        } else {
            self.fail(mul + 4, Fault::Access)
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

    // Two entry sites, eight pairs of two-site tests, seven pack steps
    // of seven sites each and a return cost 84. Each complete word adds
    // 18 to read it, 14 to count it and two to accumulate and continue.
    #[inline]
    pub(super) fn prefixes(
        &mut self,
        words: &[[u8; 8]],
        bits: u64,
        len: u64,
        block: u64,
    ) -> Result<Option<(u64, u64)>, Fault> {
        if block >= bits / 512 || block >= len / 8 {
            return Ok(None);
        }
        let rows = words.as_chunks::<8>().0;
        if block >= rows.len() as u64 {
            return Ok(None);
        }
        self.pay(0)?;
        self.pay(84 + 8 * 34)?;
        let [a, b, c, d, e, f, g, h] =
            rows[block as usize].map(|x| u64::from(u64::from_le_bytes(x).count_ones()));
        // Multiply by seven ones in base 512 to form seven inclusive
        // prefixes in parallel. Each is <= 448, so no carry can cross
        // a field. Remove bit 63, which belongs to the eighth digit.
        let digits = a | (b << 9) | (c << 18) | (d << 27) | (e << 36) | (f << 45) | (g << 54);
        let packed = digits.wrapping_mul(0x0040_2010_0804_0201) & (u64::MAX >> 1);
        Ok(Some(((packed >> 54) + h, packed)))
    }

    // A skipped full word costs 18 for the read, 14 for population,
    // two for the comparison and branch and three for the backedge.
    // Only settle after finding the right bit. Otherwise the ordinary
    // loop still handles the partial final word or any invalid directory.
    #[inline]
    pub(super) fn select_full(
        &mut self,
        words: &[[u8; 8]],
        bits: u64,
        start: u64,
        mut k: u64,
        ones: bool,
    ) -> Result<Option<u64>, Fault> {
        let end = (bits / 64).min(words.len() as u64);
        if start >= end {
            return Ok(None);
        }
        self.pay(0)?;
        let count = (end - start).min(self.balance / 37);
        let invert = if ones { 0 } else { u64::MAX };
        for (offset, bytes) in words[start as usize..(start + count) as usize]
            .iter()
            .enumerate()
        {
            let x = u64::from_le_bytes(*bytes) ^ invert;
            let weight = u64::from(x.count_ones());
            if k < weight {
                let offset = offset as u64;
                // With at most one hole, the rank is its own index until
                // the hole, then one less. All ones has a sentinel at 64.
                let bit = if weight >= 63 {
                    k + u64::from(k >= u64::from(x.trailing_ones()))
                } else {
                    bit_position(x, k).expect("rank below population")
                };
                self.balance -= offset * 37;
                // 34 through the test, then multiply, call, the
                // 21+6k selection, addition and return.
                self.pay(59 + 6 * k)?;
                return Ok(Some(64 * (start + offset) + bit));
            }
            k -= weight;
        }
        Ok(None)
    }

    // The first identifier and key cost eight each. The increment and
    // transfer, last header and return make 21 fixed steps. Each later
    // element adds 30. A bad key declines without changing the balance.
    #[inline(always)]
    pub(super) fn indirect_min(
        &mut self,
        ids: &[[u8; 8]],
        keys: &[[u8; 8]],
        start: u64,
        end: u64,
    ) -> Option<(u64, u64, u64)> {
        if start >= end || end > ids.len() as u64 || self.balance > Self::CAP {
            return None;
        }
        let more = end - start - 1;
        let available = self.balance.checked_sub(21)?;
        if more > available / 30 {
            return None;
        }
        let (winner, low) = indexed::minimum(&ids[start as usize..end as usize], keys, start)?;
        self.balance = available - more * 30;
        #[cfg(debug_assertions)]
        {
            self.pending = 0;
        }
        Some((winner, low as u64, (low >> 64) as u64))
    }

    // Both endpoints must fit one complete page. With at most 64 items,
    // midpoint arithmetic is exact and seven probes suffice even without
    // an ordering invariant. Unknown or partial pages use checked slots.
    #[inline(always)]
    pub(super) fn partition<const WIDTH: usize, const OFFSET: usize, const COST: u64>(
        &mut self,
        words: &[[u8; 8]],
        id: u64,
        key: u64,
        upper: u64,
        lo: u64,
        hi: u64,
    ) -> Result<Option<u64>, Fault> {
        const { assert!(OFFSET < WIDTH && WIDTH <= 64 && COST <= 32) };
        if lo >= hi {
            self.defer(3);
            return Ok(Some(lo));
        }
        let rows = words.as_chunks::<WIDTH>().0;
        let row = id.wrapping_sub(1);
        if row >= rows.len() as u64 || hi > (WIDTH - OFFSET) as u64 {
            return Ok(None);
        }
        self.pay(0)?;
        let items = &rows[row as usize][OFFSET..];
        let (mut a, mut b) = (lo as usize, hi as usize);
        let mut ticks = 3;
        while a < b {
            let mid = (a + b) / 2;
            let value = u64::from_le_bytes(items[mid]);
            let right = value < key || (upper == 1 && value == key);
            if right {
                a = mid + 1;
            } else {
                b = mid;
            }
            ticks += COST;
        }
        self.pay(ticks)?;
        Ok(Some(a as u64))
    }

    // Both cursors change a single bit per visit. A verified set walk
    // charges read, addw, write, increment, or, compare and branch, then
    // one final return. Reserve all 64 possible visits before writing.
    #[inline(always)]
    pub(super) fn set_low_walk(
        &mut self,
        words: &mut [[u8; 8]],
        limit: u64,
        index: u64,
        addend: u64,
    ) -> Result<bool, Fault> {
        if index >= limit || limit > words.len() as u64 {
            return Ok(false);
        }
        self.pay(0)?;
        if self.balance < 64 * 21 + 1 {
            return Ok(false);
        }
        let items = &mut words[..limit as usize];
        let mut i = index as usize;
        let mut ticks = 1;
        while i < items.len() {
            let word = &mut items[i];
            *word = u64::from_le_bytes(*word).wrapping_add(addend).to_le_bytes();
            i |= i + 1;
            ticks += 21;
        }
        self.balance -= ticks;
        Ok(true)
    }

    // Each clear visit pays for the header, decrement, read, addw,
    // mask and transfer. Include the last header and return even when
    // the initial cursor was zero. No write can precede a budget stop.
    #[inline(always)]
    pub(super) fn clear_low_walk(
        &mut self,
        words: &[[u8; 8]],
        end: u64,
        mut sum: u64,
    ) -> Result<Option<u64>, Fault> {
        if end > words.len() as u64 {
            return Ok(None);
        }
        self.pay(0)?;
        let mut i = end as usize;
        let mut ticks = 3;
        while i > 0 {
            sum = sum.wrapping_add(u64::from_le_bytes(words[i - 1]));
            i &= i - 1;
            ticks += 14;
        }
        self.pay(ticks)?;
        Ok(Some(sum))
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
    pub(super) fn nth_set(&mut self, x: u64, k: u64) -> Result<(u64,), Fault> {
        self.pay(0)?;
        let Some(index) = bit_position(x, k) else {
            return Err(self.fail(1 + 6 * u64::from(x.count_ones()), Fault::Integer));
        };
        self.pay(21 + 6 * k)?;
        Ok((index,))
    }

    // Two header ticks, decrement, six for circular addressing, five
    // for the slot, then offset, load, comparison and branch. An empty
    // tail pays another header. A kept row only owes its return.
    #[inline(always)]
    pub(super) fn reverse_rows<const WIDTH: usize, const FIELD: usize>(
        &mut self,
        words: &[[u8; 8]],
        capacity: u64,
        head: u64,
        count: u64,
        remove: impl Fn(u64) -> bool,
    ) -> Result<Option<u64>, Fault> {
        const { assert!(FIELD < WIDTH) };
        if count == 0 {
            self.defer(3);
            return Ok(Some(0));
        }
        if count > capacity || head >= capacity {
            return Ok(None);
        }
        let rows = words.as_chunks::<WIDTH>().0;
        if capacity > rows.len() as u64 {
            return Ok(None);
        }
        self.pay(0)?;
        if count > self.balance.saturating_sub(3) / 18 {
            return Ok(None);
        }
        let start = head as usize;
        let first = (capacity as usize - start).min(count as usize);
        let suffix = &rows[start..start + first];
        let prefix = &rows[..count as usize - first];
        let keep = |row: &[[u8; 8]; WIDTH]| !remove(u64::from_le_bytes(row[FIELD]));
        let left = match prefix.iter().rposition(&keep) {
            Some(i) => first + i + 1,
            None => suffix.iter().rposition(keep).map_or(0, |i| i + 1),
        } as u64;
        self.balance -= if left == 0 {
            18 * count + 3
        } else {
            18 * (count - left + 1) + 1
        };
        Ok(Some(left))
    }

    // When all stops return directly, also settle the final visit here.
    // The full scan plus one return bounds every path. Each visited row
    // is complete, including the field loaded only on a successful match.
    #[inline]
    pub(super) fn resolve_rows<const WIDTH: usize, const COST: u64, T>(
        &mut self,
        words: &[[u8; 8]],
        capacity: u64,
        index: u64,
        cursor: u64,
        exhausted: T,
        stop: impl Fn(&[[u8; 8]; WIDTH], u64, u64) -> Option<(T, u64)>,
    ) -> Result<Option<T>, Fault> {
        let rows = words.as_chunks::<WIDTH>().0;
        if capacity > rows.len() as u64 || index >= capacity || cursor >= capacity {
            return Ok(None);
        }
        self.pay(0)?;
        let count = capacity - cursor;
        // A saturated cost can never pass, even at the largest budget.
        if count.saturating_mul(COST) >= self.balance {
            return Ok(None);
        }
        let rows = &rows[..capacity as usize];
        let start = index as usize;
        let tail = (rows.len() - start).min(count as usize);
        let mut distance = cursor;
        for (base, span) in [
            (start, &rows[start..start + tail]),
            (0, &rows[..count as usize - tail]),
        ] {
            for (offset, row) in span.iter().enumerate() {
                if let Some((result, ticks)) = stop(row, (base + offset) as u64, distance) {
                    debug_assert!((1..=COST).contains(&ticks));
                    self.balance -= (distance - cursor) * COST + ticks;
                    return Ok(Some(result));
                }
                distance += 1;
            }
        }
        self.balance -= count * COST + 1;
        Ok(Some(exhausted))
    }

    // Only whole rows on the continuing path count. Leave the last row
    // to the original graph even if every predicate succeeds, since the
    // counter bound itself may choose a different exit there.
    #[inline]
    pub(super) fn test_rows<const WIDTH: usize, const COST: u64>(
        &mut self,
        words: &[[u8; 8]],
        capacity: u64,
        index: u64,
        cursor: u64,
        advance: impl Fn(&[[u8; 8]; WIDTH], u64) -> bool,
    ) -> Result<(u64, u64), Fault> {
        let original = (index, cursor);
        if index >= capacity || cursor >= capacity - 1 {
            return Ok(original);
        }
        let rows = words.as_chunks::<WIDTH>().0;
        if capacity > rows.len() as u64 {
            return Ok(original);
        }
        self.pay(0)?;
        let count = capacity - 1 - cursor;
        if count > self.balance / COST {
            return Ok(original);
        }
        let rows = &rows[..capacity as usize];
        let start = index as usize;
        let tail = (rows.len() - start).min(count as usize);
        let first = &rows[start..start + tail];
        let second = &rows[..count as usize - tail];
        let mut next = cursor;
        for row in first.iter().chain(second) {
            if !advance(row, next) {
                break;
            }
            next += 1;
        }
        let skipped = next - cursor;
        self.balance -= COST * skipped;
        let slot = index + skipped;
        Ok((
            if slot < capacity {
                slot
            } else {
                slot - capacity
            },
            next,
        ))
    }

    // Complete unit-stride writes via an indexed helper. Every iteration
    // costs twelve, including both calls and both returns. Keep the final
    // comparison on the original path, including partial iterations.
    #[inline]
    pub(super) fn bulk_fill(
        &mut self,
        words: &mut [[u8; 8]],
        start: u64,
        end: u64,
        word: u64,
    ) -> Result<u64, Fault> {
        if start >= end || end > words.len() as u64 {
            return Ok(start);
        }
        self.pay(0)?;
        let count = end - start;
        if count > self.balance / 12 {
            return Ok(start);
        }
        words[start as usize..end as usize].fill(word.to_le_bytes());
        self.balance -= count * 12;
        Ok(end)
    }

    // Two header ticks, five for the slot helper, then store, increment
    // and transfer. On decline no iteration has changed the allocation.
    #[inline]
    pub(super) fn fill_records<const WIDTH: usize>(
        &mut self,
        words: &mut [[u8; 8]],
        start: u64,
        end: u64,
        x: u64,
    ) -> Result<u64, Fault> {
        const { assert!(WIDTH > 0 && WIDTH <= 64) };
        if start >= end || end > words.len().div_ceil(WIDTH) as u64 {
            return Ok(start);
        }
        self.pay(0)?;
        let count = end - start;
        if count > self.balance / 10 {
            return Ok(start);
        }
        let last = words.len().min(end as usize * WIDTH);
        for row in words[start as usize * WIDTH..last].chunks_mut(WIDTH) {
            row[0] = x.to_le_bytes();
        }
        self.balance -= 10 * count;
        Ok(end)
    }

    // The generated step has no uncommitted stores on a declined path.
    // Reserve enough credit for the most expensive path on every row,
    // then charge only the paths that actually reached the backedge.
    #[inline]
    pub(super) fn update_rows<const WIDTH: usize, const MAX: u64, T: Copy>(
        &mut self,
        words: &mut [[u8; 8]],
        window: Window,
        initial: T,
        step: impl Fn(T, &mut [[u8; 8]; WIDTH], &[[u8; 8]; WIDTH]) -> Option<(T, u64)>,
    ) -> Result<(u64, u64, usize, T), Fault> {
        const { assert!(WIDTH != 0 && WIDTH <= 8 && MAX > 0) };
        let Window {
            base,
            capacity,
            index,
            count,
            current,
        } = window;
        let original = (index, count, current.unwrap_or(0), initial);
        if count == 0 || count > capacity || index >= capacity {
            return Ok(original);
        }
        let rows = words[base..].as_chunks_mut::<WIDTH>().0;
        if capacity > rows.len() as u64
            || current.is_some_and(|at| at != base + index as usize * WIDTH)
        {
            return Ok(original);
        }
        self.pay(0)?;
        if count.saturating_mul(MAX) > self.balance {
            return Ok(original);
        }
        let rows = &mut rows[..capacity as usize];
        let mut start = index as usize;
        let mut left = count;
        let mut carry = initial;
        let mut cost = 0;
        // The carried destination and its successor are distinct within
        // each contiguous span. A complete turn crosses the boundary at
        // most once. Only there can a one-row ring alias its successor.
        'walk: while left != 0 {
            let span = (rows.len() - 1 - start).min(left as usize);
            let (mut current, rest) = rows[start..=start + span].split_first_mut().unwrap();
            for ahead in rest {
                let Some((next, ticks)) = step(carry, current, ahead) else {
                    break 'walk;
                };
                debug_assert!((1..=MAX).contains(&ticks));
                cost += ticks;
                left -= 1;
                carry = next;
                current = ahead;
            }
            if left == 0 {
                break;
            }
            let ahead = rows[0];
            let Some((next, ticks)) = step(carry, rows.last_mut().unwrap(), &ahead) else {
                break;
            };
            debug_assert!((1..=MAX).contains(&ticks));
            cost += ticks;
            left -= 1;
            carry = next;
            start = 0;
        }
        self.balance -= cost;
        let end = index + (count - left);
        let i = if end < capacity { end } else { end - capacity };
        Ok((i, left, base + i as usize * WIDTH, carry))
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
    ) -> Result<Option<u64>, Fault> {
        if cursor >= bound {
            self.defer(3);
            return Ok(Some(0));
        }
        if index >= capacity || bound - cursor > capacity {
            return Ok(None);
        }
        let rows = words.as_chunks::<STRIDE>().0;
        if capacity > rows.len() as u64 {
            return Ok(None);
        }
        self.pay(0)?;
        let count = bound - cursor;
        if count > self.balance.saturating_sub(3) / 16 {
            return Ok(None);
        }
        let rows = &rows[..capacity as usize];
        let start = index as usize + 1;
        let tail = (rows.len() - start).min(count as usize);
        let first = &rows[start..start + tail];
        let second = &rows[..count as usize - tail];
        let skipped = first_empty(first)
            .unwrap_or_else(|| tail + first_empty(second).unwrap_or(second.len()))
            as u64;
        if skipped == count {
            // One final header and return after the last miss.
            self.balance -= 16 * count + 3;
            Ok(Some(0))
        } else {
            self.balance -= 16 * (skipped + 1) + 1;
            Ok(Some(cursor + skipped))
        }
    }
}

pub(super) const COLUMNS: usize = 6;
const READ: u16 = 1;
const WRITE: u16 = 2;

pub(super) struct Column<'a, 'b> {
    region: &'a mut Region<'b>,
    rights: u16,
}

impl Region<'_> {
    #[inline(always)]
    pub(super) fn column_bits(&self) -> u16 {
        u16::from(self.read_words) | (u16::from(self.write_words) << 1)
    }
}

impl<'b, const TRACE: bool> Machine<'_, 'b, TRACE> {
    #[inline(always)]
    pub(super) fn columns<const N: usize>(
        &mut self,
        bases: [Ptr; N],
    ) -> Option<[Column<'_, 'b>; N]> {
        const { assert!(N > 0 && N <= COLUMNS) };
        if TRACE || bases.iter().any(|p| p.run != self.run || p.offset != 0) {
            return None;
        }
        // The ordered prefix proves pairwise disjointness and bounds in
        // one slice operation. Other layouts keep the general check.
        if N >= 2 && bases.iter().enumerate().all(|(i, p)| p.region == i) {
            let mut prefix = self.column_rights;
            return Some(
                self.regions
                    .first_chunk_mut::<N>()?
                    .each_mut()
                    .map(|region| {
                        let rights = prefix & (READ | WRITE);
                        prefix >>= 2;
                        debug_assert_eq!(rights, region.column_bits());
                        Column { region, rights }
                    }),
            );
        }
        let regions = self
            .regions
            .get_disjoint_mut(bases.map(|p| p.region))
            .ok()?;
        Some(regions.map(|region| Column {
            rights: region.column_bits(),
            region,
        }))
    }
}

impl<'a> Column<'a, '_> {
    #[inline(always)]
    pub(super) fn shared_column(self) -> Option<&'a [[u8; 8]]> {
        if self.rights & READ == 0 {
            return None;
        }
        Some(self.region.bytes().as_chunks::<8>().0)
    }

    #[inline(always)]
    pub(super) fn exclusive_column(self, reads: bool) -> Option<&'a mut [[u8; 8]]> {
        let needed = if reads { READ | WRITE } else { WRITE };
        if self.rights & needed != needed {
            return None;
        }
        let Storage::Exclusive(bytes) = &mut self.region.storage else {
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
    fn scan_spans_charge_the_exact_exit_across_every_wrap() {
        for capacity in 1..=12_u64 {
            let mut rows = vec![[[0u8; 8]; 3]; capacity as usize];
            for (i, row) in rows.iter_mut().enumerate() {
                row[0] = (i as u64 + 1).to_le_bytes();
            }
            for start in 0..capacity {
                for cursor in 0..capacity {
                    let count = capacity - cursor;
                    for stop in 0..=count {
                        let at = (start + stop) % capacity;
                        if stop < count {
                            rows[at as usize][0] = [0; 8];
                        }
                        let words = rows.as_flattened();
                        let mut fuel = Fuel::new(1 + 16 * count);
                        let result = fuel
                            .resolve_rows::<3, 16, _>(
                                words,
                                capacity,
                                start,
                                cursor,
                                (u64::MAX, 0),
                                |row, slot, d| (row[0] == [0; 8]).then_some(((slot, d), 9)),
                            )
                            .unwrap();
                        if stop == count {
                            assert_eq!((result, fuel.balance), (Some((u64::MAX, 0)), 0));
                        } else {
                            assert_eq!(result, Some((at, cursor + stop)));
                            assert_eq!(fuel.balance, 16 * (count - stop) - 8);
                        }
                        let mut short = Fuel::new(16 * count);
                        assert_eq!(
                            short.resolve_rows::<3, 16, ()>(
                                words,
                                capacity,
                                start,
                                cursor,
                                (),
                                |_, _, _| unreachable!()
                            ),
                            Ok(None)
                        );
                        assert_eq!(short.balance, 16 * count);
                        let mut fuel = Fuel::new(3 + 16 * count);
                        let before = (start + capacity - 1) % capacity;
                        let found = fuel
                            .skip_ring::<3>(words, capacity, before, capacity, cursor)
                            .unwrap();
                        let (answer, left) = if stop < count {
                            (cursor + stop, 16 * (count - stop - 1) + 2)
                        } else {
                            (0, 0)
                        };
                        assert_eq!((found, fuel.balance), (Some(answer), left));
                        rows[at as usize][0] = (at + 1).to_le_bytes();
                    }
                }
            }
        }
        let mut rows = [[[1u8; 8]; 2]; 17];
        for i in (0..rows.len()).rev() {
            rows[i][0] = [0; 8];
            assert_eq!(first_empty(&rows), Some(i));
        }
    }

    #[test]
    fn adjacent_updates_keep_exact_prefix_and_original_successor_at_the_seam() {
        for capacity in 1..=9_u64 {
            for index in 0..capacity {
                for count in 1..=capacity {
                    for stop in 0..=count {
                        let mut words = (0..capacity * 2 + 2)
                            .map(u64::to_le_bytes)
                            .collect::<Vec<_>>();
                        let mut expected = words.clone();
                        let mut i = index;
                        let mut cost = 0;
                        for k in 0..stop {
                            let next = (i + 1) % capacity;
                            let j = 1 + 2 * i as usize;
                            let ahead = expected[1 + 2 * next as usize];
                            expected[j] = k.to_le_bytes();
                            expected[j + 1] = ahead;
                            i = next;
                            cost += 3 + k % 2;
                        }
                        let window = || Window {
                            base: 1,
                            capacity,
                            index,
                            count,
                            current: Some(1 + index as usize * 2),
                        };
                        let budget = 4 * count;
                        let mut short = Fuel::new(budget - 1);
                        let untouched = short
                            .update_rows::<2, 4, u64>(
                                &mut words,
                                window(),
                                0,
                                |_, _, _| unreachable!(),
                            )
                            .unwrap();
                        assert_eq!(untouched, (index, count, 1 + index as usize * 2, 0));
                        assert_eq!(short.balance, budget - 1);
                        let mut fuel = Fuel::new(budget);
                        let state = fuel
                            .update_rows::<2, 4, u64>(&mut words, window(), 0, |k, row, ahead| {
                                if k == stop {
                                    return None;
                                }
                                row[0] = k.to_le_bytes();
                                row[1] = ahead[0];
                                Some((k + 1, 3 + k % 2))
                            })
                            .unwrap();
                        assert_eq!(words, expected);
                        assert_eq!(state, (i, count - stop, 1 + i as usize * 2, stop));
                        assert_eq!(fuel.balance, budget - cost);
                    }
                }
            }
        }
    }

    #[test]
    fn ordered_and_permuted_columns_preserve_identity_and_decline_aliases() {
        let mut bytes = [[0u8; 8]; 6];
        let mut regions = bytes.each_mut().map(|b| Region::owned(b, 8).unwrap());
        let stale = Machine::<false>::new(&mut regions, 0)
            .unwrap()
            .base(1)
            .unwrap();
        let mut m = Machine::<false>::new(&mut regions, 0).unwrap();
        let bases = [0, 1, 2, 3, 4, 5].map(|i| m.base(i).unwrap());
        for (i, r) in m.columns(bases).unwrap().into_iter().enumerate() {
            r.exclusive_column(false).unwrap()[0] = (i as u64).to_le_bytes();
        }
        for mut order in [
            bases,
            [bases[5], bases[3], bases[1], bases[4], bases[0], bases[2]],
        ] {
            let actual = m
                .columns(order)
                .unwrap()
                .map(|r| u64::from_le_bytes(r.shared_column().unwrap()[0]));
            assert_eq!(actual, order.map(|p| p.region as u64));
            let last = order[5];
            for bad in [order[0], order[4], stale, m.off(last, 8).unwrap()] {
                order[5] = bad;
                assert!(m.columns(order).is_none());
            }
        }
        assert_eq!(m.ticks(), 0);
    }

    #[test]
    fn all_ordered_grants_and_permutations_preserve_read_write_separation() {
        let mut bytes = [[0; 8]; 7];
        for mask in 0..4096u16 {
            let mut slot = 0;
            let mut regions = bytes.each_mut().map(|b| {
                let bits = if slot < 6 {
                    (mask >> (slot * 2)) & 3
                } else {
                    2
                };
                slot += 1;
                let read = if bits & READ != 0 { 8 } else { 7 };
                let write = if bits & WRITE != 0 { 8 } else { 7 };
                Region::owned(b, 8)
                    .unwrap()
                    .restrict(0..read, 0..write)
                    .unwrap()
            });
            let mut m = Machine::<false>::new(&mut regions, 1).unwrap();
            assert_eq!(m.column_rights, mask);
            for order in [[0, 1, 2, 3, 4, 5], [5, 4, 3, 2, 1, 0], [6, 0, 1, 5, 4, 3]] {
                let p = order.map(|i| m.base(i).unwrap());
                let bits = order.map(|i| if i < 6 { (mask >> (i * 2)) & 3 } else { 2 });
                assert_eq!(
                    m.columns(p).unwrap().map(|r| r.shared_column().is_some()),
                    bits.map(|b| b & READ != 0)
                );
                assert_eq!(
                    m.columns(p)
                        .unwrap()
                        .map(|r| r.exclusive_column(false).is_some()),
                    bits.map(|b| b & WRITE != 0)
                );
                assert_eq!(
                    m.columns(p)
                        .unwrap()
                        .map(|r| r.exclusive_column(true).is_some()),
                    bits.map(|b| b == 3)
                );
            }
        }
    }

    #[test]
    fn select_dense_words_preserves_rank_and_payment() {
        for hole in 0..=65u32 {
            let x = match hole {
                65 => !((1u64 << 21) | (1u64 << 43)),
                _ => !1u64.checked_shl(hole).unwrap_or(0),
            };
            for ones in [false, true] {
                let mask = if ones { 0 } else { u64::MAX };
                let words = [mask.to_le_bytes(), (x ^ mask).to_le_bytes()];
                for (rank, bit) in (0..64u64).filter(|&i| x & (1u64 << i) != 0).enumerate() {
                    let k = rank as u64;
                    let cost = 37 + 59 + 6 * k;
                    for fuel in [cost - 1, cost, cost + 1] {
                        let mut f = Fuel::new(fuel);
                        let got = f.select_full(&words, 128, 0, k, ones);
                        let expected = if fuel < cost {
                            Err(Fault::Limit)
                        } else {
                            Ok(Some(64 + bit))
                        };
                        assert_eq!(got, expected);
                        assert_eq!(f.balance, fuel.saturating_sub(cost));
                    }
                }
            }
        }
    }

    #[test]
    fn nine_bit_prefixes_never_carry_and_the_eighth_count_stays_separate() {
        // Vary every lane independently, including 64 ones. Surround it
        // with both extreme populations to catch spills and reversed lanes.
        for fill in [0u64, u64::MAX] {
            for lane in 0..8 {
                for n in 0..=64 {
                    let mut row = [fill; 8];
                    row[lane] = if n == 64 { u64::MAX } else { (1u64 << n) - 1 };
                    let mut total = 0u64;
                    let mut packed = 0u64;
                    for (i, word) in row.iter().enumerate() {
                        total += u64::from(word.count_ones());
                        if i < 7 {
                            packed |= total << (i * 9);
                        }
                    }
                    let data = row.map(u64::to_le_bytes);
                    let mut fuel = Fuel::new(356);
                    assert_eq!(fuel.prefixes(&data, 512, 8, 0), Ok(Some((total, packed))));
                    assert_eq!(fuel.balance, 0);
                    let mut short = Fuel::new(355);
                    assert_eq!(short.prefixes(&data, 512, 8, 0), Err(Fault::Limit));
                }
            }
        }
    }

    #[test]
    fn byte_prefixes_select_in_every_lane_and_at_full_population() {
        for lane in 0..8 {
            let shift = lane * 8;
            let low = (1u64 << shift) - 1;
            for byte in 0..=255u64 {
                let part = byte << shift;
                let other = !(0xffu64 << shift);
                for x in [part, part | low, part | other] {
                    let mut rank = 0;
                    for bit in 0..64 {
                        if x & (1u64 << bit) != 0 {
                            assert_eq!(bit_position(x, rank), Some(bit));
                            rank += 1;
                        }
                    }
                    assert_eq!(bit_position(x, rank), None);
                    assert_eq!(bit_position(x, u64::MAX), None);
                }
            }
        }
    }

    #[test]
    fn column_permissions_are_recomputed_for_each_machine_and_each_direction() {
        for read in [0..0, 0..15, 0..16, 0..17, 8..17] {
            for write in [0..0, 0..15, 0..16, 0..17, 8..17] {
                let mut bytes = [0; 17];
                let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
                {
                    let mut m = Machine::<false>::new(&mut regions, 1).unwrap();
                    let p = m.base(0).unwrap();
                    assert!(m.write_view(p).is_some());
                }
                let [region] = regions;
                let mut regions = [region.restrict(read.clone(), write.clone()).unwrap()];
                let can_read = read.start == 0 && read.end >= 16;
                let can_write = write.start == 0 && write.end >= 16;
                {
                    let mut m = Machine::<false>::new(&mut regions, 1).unwrap();
                    let p = m.base(0).unwrap();
                    let [r] = m.columns([p]).unwrap();
                    assert_eq!(r.shared_column().is_some(), can_read);
                    let [r] = m.columns([p]).unwrap();
                    assert_eq!(r.exclusive_column(false).is_some(), can_write);
                    let [r] = m.columns([p]).unwrap();
                    assert_eq!(r.exclusive_column(true).is_some(), can_read && can_write);
                    assert_eq!(m.word_view(p).is_some(), can_read && can_write);
                    assert_eq!(m.write_view(p).is_some(), can_read && can_write);
                    assert_eq!(m.ticks(), 0);
                }
                let mut trace = Machine::<true>::new(&mut regions, 1).unwrap();
                let p = trace.base(0).unwrap();
                assert!(trace.columns([p]).is_none());
                assert_eq!(regions[0].column_bits(), 0);
            }
        }
    }

    #[test]
    fn first_word_uses_the_byte_machine_fault_order_even_for_incomplete_rows() {
        fn check<const WORDS: usize, const ONE: bool>() {
            let bytes = [0; 1056];
            let stride = WORDS as u64 * 8;
            let last = u64::MAX / stride;
            for len in [1, 2, 4, 7, 8, 63, 64, 65, 132] {
                let mut regions = [Region::input(&bytes[..len * 8], 8).unwrap()];
                let mut m = Machine::<false>::new(&mut regions, 0).unwrap();
                let root = m.base(0).unwrap();
                for base in [0, 1, len / 2, len] {
                    let p = m.off(root, (8 * base) as i128).unwrap();
                    for index in (0..=len as u64 + 2).chain([last, last + 1, last + 2, u64::MAX]) {
                        let before = 3;
                        let mut done = before + 1;
                        let expected = (|| {
                            let i = if ONE {
                                let i = index.checked_sub(1).ok_or(Fault::Integer)?;
                                done += 1;
                                i
                            } else {
                                index
                            };
                            let delta = i.checked_mul(stride).ok_or(Fault::Integer)?;
                            done += 2;
                            let q = m.off(p, i128::from(delta))?;
                            done += 2;
                            m.read::<8>(q)?;
                            Ok((m.position(q)? / 8) as usize)
                        })();
                        for limit in 0..=done + 1 {
                            let mut fuel = Fuel::new(limit);
                            let r = fuel.record::<WORDS, ONE>(base, index, len, before);
                            if expected.is_ok() {
                                assert_eq!(r, expected);
                                assert_eq!(fuel.balance, limit);
                            } else {
                                assert_eq!(
                                    r,
                                    if limit <= done {
                                        Err(Fault::Limit)
                                    } else {
                                        expected
                                    }
                                );
                                assert_eq!(fuel.balance, limit.saturating_sub(done));
                            }
                        }
                    }
                }
            }
        }
        check::<1, false>();
        check::<2, true>();
        check::<4, false>();
        check::<7, true>();
        check::<64, false>();
        check::<64, true>();
    }

    #[test]
    fn adjacent_header_additions_remain_distinct_on_overflow() {
        // The last complete multiplication by three yields u64::MAX.
        // Changing which addition has a nonzero operand shifts the fault.
        let last = u64::MAX / 3 + 1;
        for limit in 0..=10 {
            for (step, header) in [(7, true), (8, false)] {
                let mut fuel = Fuel::new(limit);
                let index = if header {
                    fuel.prefixed_field::<3, 1, 0>(last, 9, 3)
                } else {
                    fuel.prefixed_field::<3, 0, 1>(last, 9, 3)
                };
                assert_eq!(
                    index,
                    Err(if limit <= step {
                        Fault::Limit
                    } else {
                        Fault::Integer
                    })
                );
                assert_eq!(fuel.balance, limit.saturating_sub(step));
            }
        }
    }

    #[test]
    fn one_based_fields_check_each_arithmetic_and_memory_boundary_in_order() {
        fn check<const WIDTH: usize, const FIELD: usize>() {
            let bytes = [0; 1056];
            let width = WIDTH as u64;
            let last = u64::MAX / width;
            let byte = u64::MAX / (width * 8);
            for len in [8, 9, 15, 16, 40, 48, 56, 64, 65, 1031, 1056] {
                let mut regions = [Region::input(&bytes[..len], 8).unwrap()];
                let mut m = Machine::<false>::new(&mut regions, 0).unwrap();
                let p = m.base(0).unwrap();
                for id in (0..=len as u64 / 8 + 1).chain([
                    byte,
                    byte + 1,
                    byte + 2,
                    last,
                    last.saturating_add(1),
                    u64::MAX,
                ]) {
                    let prior = 3;
                    let mut done = prior + 2;
                    let expected = (|| {
                        let row = id.checked_sub(1).ok_or(Fault::Integer)?;
                        done += 1;
                        let base = row.checked_mul(width).ok_or(Fault::Integer)?;
                        done += 1;
                        let index = base.checked_add(FIELD as u64).ok_or(Fault::Integer)?;
                        done += 4;
                        let offset = index.checked_mul(8).ok_or(Fault::Integer)?;
                        done += 2;
                        let q = m.off(p, i128::from(offset))?;
                        done += 2;
                        m.read::<8>(q)?;
                        Ok(index as usize)
                    })();
                    for limit in 0..=done + 1 {
                        let mut fuel = Fuel::new(limit);
                        let actual = fuel.field::<WIDTH, FIELD>(id, len / 8, prior);
                        if expected.is_ok() {
                            assert_eq!(actual, expected);
                            assert_eq!(fuel.balance, limit);
                        } else {
                            assert_eq!(
                                actual,
                                if limit <= done {
                                    Err(Fault::Limit)
                                } else {
                                    expected
                                }
                            );
                            assert_eq!(fuel.balance, limit.saturating_sub(done));
                        }
                    }
                }
            }
        }
        check::<1, 0>();
        check::<6, 3>();
        check::<7, 6>();
        check::<8, 5>();
        check::<64, 63>();
    }

    #[test]
    fn repeating_an_id_can_exhaust_a_full_budget_with_other_changing_state() {
        let mut fuel = Fuel::new(u64::MAX);
        let cells = [[0; 8]; 6];
        let visits = std::cell::Cell::new(0);
        let stopped = fuel.walk_rows::<2, 38, 20, _, _>(
            &cells,
            (1u64, 0u64),
            |s| s.0,
            |_| (),
            |_, (id, prior)| {
                visits.set(visits.get() + 1);
                assert!(visits.get() <= 4);
                std::ops::ControlFlow::Continue((id % 3 + 1, prior + 1))
            },
        );
        assert_eq!(stopped, Err(Fault::Limit));
        assert_eq!((visits.get(), fuel.balance, fuel.reserve), (4, 0, 0));
    }

    #[test]
    fn complete_link_cycles_consume_the_reserve_without_an_unbounded_test() {
        let rows = [[0; 8]; 4];
        for width in 1..=4 {
            let mut fuel = Fuel::new(u64::MAX);
            let visited = std::cell::Cell::new(0u64);
            let result = fuel.follow::<1, true, 22>(&rows, 1, |_| {
                let count = visited.get() + 1;
                assert!(count <= 5);
                visited.set(count);
                Ok(Some(1 + count % width))
            });
            assert_eq!(result, Err(Fault::Limit));
            assert_eq!((fuel.balance, fuel.reserve), (0, 0));
        }
    }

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
