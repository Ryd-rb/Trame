//! Preflighted specialization of the recognized scalar word-shift loop.
use super::{Machine, Ptr, Storage};

impl<const TRACE: bool> Machine<'_, '_, TRACE> {
    /// False leaves every guest byte and tick unchanged so the scalar graph
    /// retains its original fault order. The caller has proved the loop shape.
    #[allow(
        dead_code,
        reason = "a single-module build may contain no matching shift loop"
    )]
    #[inline]
    pub(super) fn shift_words(
        &mut self,
        pointers: &[Ptr],
        cursor: u64,
        bound: u64,
        down: bool,
    ) -> bool {
        if TRACE || pointers.is_empty() || pointers.len() > 2 {
            return false;
        }
        let Some(count) = (if down {
            cursor.checked_sub(bound)
        } else {
            bound.checked_sub(cursor)
        }) else {
            return false;
        };
        if count == 0 {
            return false;
        }
        // Header comparison + branch, update, backedge, and each read/write
        // call including its three-instruction body and four-instruction slot.
        let cost = 4 + 16 * pointers.len() as u64;
        let Some(ticks) = count
            .checked_mul(cost)
            .and_then(|n| self.ticks.checked_add(n))
        else {
            return false;
        };
        if ticks > self.limit {
            return false;
        }
        let low = if down { bound } else { cursor };
        let high = if down { cursor } else { bound };
        let Some(low_byte) = low.checked_mul(8) else {
            return false;
        };
        let Some(high_byte) = high.checked_mul(8) else {
            return false;
        };
        let Some(high_end) = high_byte.checked_add(8) else {
            return false;
        };
        let Some(low_next) = low_byte.checked_add(8) else {
            return false;
        };
        // A fixed stack plan avoids allocation and allows every region to be
        // probed before the first write (including the second map column).
        let mut plan = [(0usize, 0usize, 0usize); 2];
        for (i, &p) in pointers.iter().enumerate() {
            if pointers[..i].iter().any(|q| q.region == p.region) {
                return false;
            }
            let Ok(region) = self.region(p) else {
                return false;
            };
            if !matches!(&region.storage, Storage::Exclusive(_)) || region.initialized.is_some() {
                return false;
            }
            let Some(start) = p.offset.checked_add(low_byte) else {
                return false;
            };
            let Some(next) = p.offset.checked_add(low_next) else {
                return false;
            };
            let Some(end) = p.offset.checked_add(high_byte) else {
                return false;
            };
            let Some(last) = p.offset.checked_add(high_end) else {
                return false;
            };
            let (Ok(start), Ok(next), Ok(end), Ok(last)) = (
                usize::try_from(start),
                usize::try_from(next),
                usize::try_from(end),
                usize::try_from(last),
            ) else {
                return false;
            };
            if last > region.bytes().len() || region.alignment < 8 || !start.is_multiple_of(8) {
                return false;
            }
            let (read, write) = if down {
                (start..end, next..last)
            } else {
                (next..last, start..end)
            };
            if read.start < region.read.start
                || read.end > region.read.end
                || write.start < region.write.start
                || write.end > region.write.end
            {
                return false;
            }
            plan[i] = (read.start, read.end, write.start);
        }
        for (i, p) in pointers.iter().enumerate() {
            let (start, end, destination) = plan[i];
            // All identities, endpoints, permissions and overlaps were checked
            // above. Exclusive Rust regions cannot overlap each other.
            if let Storage::Exclusive(bytes) = &mut self.regions[p.region].storage {
                bytes.copy_within(start..end, destination);
            }
        }
        self.ticks = ticks;
        true
    }
}
