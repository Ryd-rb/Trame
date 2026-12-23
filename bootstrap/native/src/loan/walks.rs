//! Complete and bounded walks over initialized, shared rows.
use super::{Fault, Fuel};

impl Fuel {
    // Header and guards cost six, the address and two reads cost
    // twenty-one, validation costs four and the match costs three.
    // A hit adds a return. A miss adds the empty header and a return.
    // Keep the entire debit speculative until a verified exit.
    #[inline]
    pub(crate) fn pair_chain(
        &mut self,
        words: &[[u8; 8]],
        [prefix, capacity, mut link, needle, limit, mut id, seen]: [u64; 7],
    ) -> Option<(u64, u64, u64, u64)> {
        if id == 0 {
            self.defer(3);
            return Some((0, 0, 0, seen));
        }
        let left = limit.checked_sub(seen)?;
        if prefix > words.len() as u64
            || id > capacity
            || left > capacity
            || self.balance > Self::CAP
            || left.saturating_mul(34).saturating_add(3) > self.balance
        {
            return None;
        }
        // Row zero occupies two words after the prefix. All possible
        // successor slots, including the final one, must exist.
        let rows = words[prefix as usize..].as_chunks::<2>().0;
        if capacity >= rows.len() as u64 {
            return None;
        }
        for index in 0..left {
            let [key, next] = rows[id as usize].map(u64::from_le_bytes);
            if key >= prefix || next > capacity {
                return None;
            }
            let hit = key == needle;
            if hit || next == 0 {
                let used = index + 1;
                self.balance -= used * 34 + if hit { 1 } else { 3 };
                #[cfg(debug_assertions)]
                {
                    self.pending = 0;
                }
                return Some((if hit { id } else { 0 }, link, next, seen + used));
            }
            link = prefix + id * 2 + 1;
            id = next;
        }
        None
    }

    // A read, equality test and branch cost ten. Checking the next
    // index and the decreasing counter adds five per continuing edge.
    // No fault or failed bound is charged here. Those paths resume at
    // the original header with the original arguments and balance.
    #[inline(always)]
    pub(crate) fn fixed_point(
        &mut self,
        words: &[[u8; 8]],
        limit: u64,
        mut x: u64,
        left: u64,
    ) -> Option<(u64, u64)> {
        if x >= limit
            || limit > words.len() as u64
            || left == 0
            || left > limit
            || self.balance > Self::CAP
            || left.saturating_mul(15) > self.balance
        {
            return None;
        }
        let table = &words[..limit as usize];
        for used in 0..left {
            let y = u64::from_le_bytes(table[x as usize]);
            if x == y {
                self.balance -= used * 15 + 10;
                #[cfg(debug_assertions)]
                {
                    self.pending = 0;
                }
                return Some((x, left - used));
            }
            if y >= limit {
                return None;
            }
            x = y;
        }
        None
    }

    // The generator proves full-row accesses and infallible expressions.
    // Only the ID, immutable words and invariant arguments affect stopping
    // and the next ID. The rest of the carried state is for the result.
    #[inline(always)]
    pub(crate) fn walk_rows<const WIDTH: usize, const STEP: u64, const HIT: u64, S: Copy, T>(
        &mut self,
        words: &[[u8; 8]],
        mut state: S,
        id: impl Fn(S) -> u64,
        miss: impl Fn(S) -> T,
        visit: impl Fn(&[[u8; 8]; WIDTH], S) -> std::ops::ControlFlow<T, S>,
    ) -> Result<Option<T>, Fault> {
        const { assert!(WIDTH > 0 && WIDTH <= 64 && STEP >= HIT && HIT >= 3) };
        let rows = words.as_chunks::<WIDTH>().0;
        self.pay(0)?;
        let bound = (self.balance / STEP).min(rows.len() as u64 + 1);
        for used in 0..bound {
            let current = id(state);
            if current == 0 {
                self.balance -= used * STEP + 3;
                return Ok(Some(miss(state)));
            }
            if current > rows.len() as u64 {
                return Ok(None);
            }
            match visit(&rows[current as usize - 1], state) {
                std::ops::ControlFlow::Continue(next) => state = next,
                std::ops::ControlFlow::Break(value) => {
                    self.balance -= used * STEP + HIT;
                    return Ok(Some(value));
                }
            }
        }
        // Every ID was in bounds and continued. An extra visit proves
        // an infinite walk, including with an initially maximal budget.
        if bound > rows.len() as u64 {
            self.balance = 0;
            self.reserve = 0;
            return Err(Fault::Limit);
        }
        // Only reads have run. Keep the original cursor and credit.
        Ok(None)
    }

    // A validated link changes only the record id. The optional offset
    // identifies a complete stopping record. Debit only the completed
    // transitions here, leaving the last header to the caller.
    // More completed visits than full records prove a cycle. The key,
    // input and remaining state are invariant, and the walk has no writes.
    #[inline]
    pub(crate) fn follow<const WIDTH: usize, const ONE: bool, const COST: u64>(
        &mut self,
        words: &[[u8; 8]],
        mut id: u64,
        next: impl Fn(&[[u8; 8]; WIDTH]) -> Result<Option<u64>, Fault>,
    ) -> Result<(u64, Option<usize>), Fault> {
        const { assert!(WIDTH > 0 && COST > 0) };
        let rows = words.as_chunks::<WIDTH>().0;
        self.pay(0)?;
        let visits = (self.balance / COST).min(rows.len() as u64 + 1);
        for used in 0..visits {
            let i = id.wrapping_sub(u64::from(ONE));
            if i >= rows.len() as u64 {
                self.balance -= used * COST;
                return Ok((id, None));
            }
            match next(&rows[i as usize]) {
                Ok(Some(child)) => id = child,
                stop => {
                    self.balance -= used * COST;
                    return Ok((id, stop.ok().map(|_| i as usize * WIDTH)));
                }
            }
        }
        if visits > rows.len() as u64 {
            self.balance = 0;
            self.reserve = 0;
            return Err(Fault::Limit);
        }
        self.balance -= visits * COST;
        Ok((id, None))
    }
}
