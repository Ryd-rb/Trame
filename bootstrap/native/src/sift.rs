//! Whole-function fast paths with an unchanged fallback on any failed guard.
use super::{Machine, Ptr};

// Machine invocation, full-word coverage and exclusive access are checked
// before charging or writing. The slice length bounds i+1, 2*i+1
// and 2*i+2 on each supported target. The level is floor(log2(i+1)).
// A move changes it by exactly one. Reserve the longest possible path
// before writing. A failed comparison costs no more than a move.
impl<const TRACE: bool> Machine<'_, '_, TRACE> {
    #[inline]
    #[allow(dead_code, reason = "only exact ascending sifts use this entry")]
    pub(super) fn sift_up(&mut self, p: Ptr, cursor: u64, x: u64) -> Option<()> {
        let budget = self.remaining;
        let mut i = usize::try_from(cursor).ok()?;
        let words = self.commit_span(p)?;
        if i >= words.len() {
            return None;
        }
        // Nonroot comparison and move cost 14 + 9. A root exit takes
        // two steps plus the nine-step terminal store and return.
        if budget < 64 * 23 + 11 && budget < 23 * u64::from((i + 1).ilog2()) + 11 {
            return None;
        }
        let mut cost = 9;
        loop {
            cost += 2;
            if i == 0 {
                break;
            }
            cost += 12;
            let j = (i - 1) / 2;
            let parent = words[j];
            if x >= u64::from_le_bytes(parent) {
                break;
            }
            words[i] = parent;
            cost += 9;
            i = j;
        }
        words[i] = x.to_le_bytes();
        self.remaining = budget - cost;
        Some(())
    }

    #[inline]
    #[allow(dead_code, reason = "only exact descending sifts use this entry")]
    pub(super) fn sift_down(&mut self, p: Ptr, n: u64, cursor: u64, x: u64) -> Option<()> {
        let budget = self.remaining;
        let mut i = usize::try_from(cursor).ok()?;
        let n = usize::try_from(n).ok()?;
        let words = self.commit_span(p)?;
        if i >= n || n > words.len() {
            return None;
        }
        // A two-child move costs 4+11+12+2+9. At a leaf the final
        // test and store cost 4+9. A one-child move omits the 12.
        if budget < 64 * 38 + 13 && budget < 38 * u64::from(n.ilog2() - (i + 1).ilog2()) + 13 {
            return None;
        }
        let mut cost = 9;
        loop {
            cost += 4;
            let left = 2 * i + 1;
            if left >= n {
                break;
            }
            cost += 13;
            let mut j = left;
            let mut child = words[left];
            let right = left + 1;
            if right < n {
                cost += 12;
                let other = words[right];
                if u64::from_le_bytes(other) < u64::from_le_bytes(child) {
                    child = other;
                    j = right;
                }
            }
            if u64::from_le_bytes(child) >= x {
                break;
            }
            words[i] = child;
            cost += 9;
            i = j;
        }
        words[i] = x.to_le_bytes();
        self.remaining = budget - cost;
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::Region;
    use super::*;

    #[test]
    fn preflight_never_partially_commits() {
        let mut bytes = [0u8; 40];
        bytes[8..16].copy_from_slice(&3u64.to_le_bytes());
        bytes[16..24].copy_from_slice(&4u64.to_le_bytes());
        let original = bytes;
        let mut regs = [Region::owned(&mut bytes, 8)
            .unwrap()
            .restrict(8..40, 8..40)
            .unwrap()];
        let mut m = Machine::<false>::new(&mut regs, 50).unwrap();
        let base = m.base(0).unwrap();
        let p = m.off(base, 8).unwrap();
        assert_eq!(m.sift_up(base, 1, 1), None);
        assert_eq!(m.sift_down(p, 5, 0, 9), None);
        assert_eq!(m.sift_down(p, 3, 0, 9), None);
        assert_eq!(m.sift_up(p, 3, 1), None);
        assert_eq!(m.ticks(), 0);
        assert_eq!(m.bytes(0).unwrap(), &original);
        assert_eq!(m.sift_up(p, 1, 1), Some(()));
        assert_eq!(m.ticks(), 34);
        assert_eq!(&m.bytes(0).unwrap()[8..16], &1u64.to_le_bytes());
        assert_eq!(&m.bytes(0).unwrap()[16..24], &3u64.to_le_bytes());
    }

    #[test]
    fn sufficient_credit_enables_exact_downward_path() {
        let mut bytes = [0u8; 24];
        let mut regs = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut regs, 51).unwrap();
        let p = m.base(0).unwrap();
        assert_eq!(m.sift_down(p, 3, 0, 9), Some(()));
        assert_eq!(m.ticks(), 51);
        assert_eq!(&m.bytes(0).unwrap()[8..16], &9u64.to_le_bytes());
        assert_eq!(&m.bytes(0).unwrap()[16..24], &0u64.to_le_bytes());
    }
}
