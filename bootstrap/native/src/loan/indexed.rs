//! Fully checked d-ary repairs. All three views are disjoint. A stopped
//! iteration has made no writes and can re-enter the regular graph.
use super::{Fuel, Sift, key_pair};

type Word = [u8; 8];

#[inline(always)]
fn pair(word: Word, keys: &[Word]) -> Option<u128> {
    let id = u64::from_le_bytes(word);
    let key = u64::from_le_bytes(*keys.get(usize::try_from(id).ok()?)?);
    Some(key_pair(key, id))
}

#[inline(always)]
pub(super) fn minimum(ids: &[Word], keys: &[Word], start: u64) -> Option<(u64, u128)> {
    let (first, tail) = ids.split_first()?;
    let mut low = pair(*first, keys)?;
    let mut winner = start;
    for (i, &word) in tail.iter().enumerate() {
        let candidate = pair(word, keys)?;
        if candidate < low {
            winner = start + i as u64 + 1;
            low = candidate;
        }
    }
    Some((winner, low))
}

#[inline(always)]
fn place(ids: &mut [Word], positions: &mut [Word], at: u64, id: u64) {
    ids[at as usize] = id.to_le_bytes();
    positions[id as usize] = (at + 1).to_le_bytes();
}

impl Fuel {
    // At arity >= 2 a descent more than doubles the hole index, and a
    // rise at least halves it. A u64 heap thus has at most 64 moves.
    // Each move and each final placement cost 20 including the transfer.
    // The test costs two. A parent costs another 26. A group of k children
    // costs 6 for its bounds, 22+30*(k-1) for the indirect reduction, and
    // 8 for the comparison and branch. No speculative stores are needed.
    #[inline(always)]
    pub(crate) fn indexed_sift<const DOWN: bool>(
        &mut self,
        ids: &mut [Word],
        positions: &mut [Word],
        keys: &[Word],
        args: Sift,
    ) -> Option<u64> {
        let Sift {
            size,
            degree,
            index,
            id,
            key,
        } = args;
        if degree < 2
            || index >= ids.len() as u64
            || (DOWN && size > ids.len() as u64)
            || id >= positions.len() as u64
            || keys.len() > positions.len()
            || self.balance > Self::CAP
        {
            return Some(index);
        }
        // A saturated upper bound exceeds even the largest live balance.
        let upper = if DOWN {
            degree
                .min(size)
                .saturating_mul(64 * 30)
                .saturating_add(64 * 28 + 27)
        } else {
            64 * 48 + 22
        };
        if self.balance < upper {
            return Some(index);
        }
        #[cfg(debug_assertions)]
        {
            self.pending = 0;
        }
        let parent = |x: u64| {
            if degree.is_power_of_two() {
                x >> degree.trailing_zeros()
            } else {
                x / degree
            }
        };
        let bounded = DOWN && size >= 2;
        let last = if bounded { parent(size - 2) } else { 0 };
        let target = key_pair(key, id);
        let mut at = index;
        let mut cost = 0;
        loop {
            let end = if DOWN { !bounded || at > last } else { at == 0 };
            if end {
                cost += 22;
                break;
            }
            let (candidate, ticks) = if DOWN {
                // at <= (size - 2) / degree proves the multiplication,
                // increment and nonempty child slice up to size.
                let first = degree * at + 1;
                let count = degree.min(size - first);
                let group = &ids[first as usize..(first + count) as usize];
                (minimum(group, keys, first), 28 + 30 * count)
            } else {
                let j = parent(at - 1);
                (pair(ids[j as usize], keys).map(|p| (j, p)), 48)
            };
            let Some((j, other)) = candidate else {
                // Charge only the completed moves. The entry and bound
                // are pure functions of size and degree, so the restart
                // can pay their five ticks once at the original sites.
                self.balance -= cost;
                return Some(at);
            };
            cost += ticks;
            let moves = if DOWN { other < target } else { target < other };
            if !moves {
                break;
            }
            // Every candidate ID indexed keys, which also proves the
            // inverse store. No write can fail after its partner commits.
            place(ids, positions, at, other as u64);
            at = j;
        }
        place(ids, positions, at, id);
        if bounded {
            cost += 5;
        }
        debug_assert!(cost <= upper);
        self.balance -= cost;
        None
    }
}
