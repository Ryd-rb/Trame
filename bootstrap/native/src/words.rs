//! A word access is eligible only inside the checked, full region lifetime.
//! A declined probe leaves ticks and all caller state untouched.
use super::{Machine, Ptr, Region, Storage};

impl Region<'_> {
    #[inline(always)]
    pub(super) fn unrestricted_words(&self) -> bool {
        let all = 0..self.bytes().len();
        self.alignment >= 8
            && self.initialized.is_none()
            && self.read == all
            && (matches!(self.storage, Storage::Immutable(_)) || self.write == all)
    }
}

impl<const TRACE: bool> Machine<'_, '_, TRACE> {
    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit read-only word loops")]
    pub(super) fn word_view(&self, p: Ptr) -> Option<&[[u8; 8]]> {
        if TRACE || !self.words || p.run != self.run || p.offset != 0 {
            return None;
        }
        Some(self.regions.get(p.region)?.bytes().as_chunks::<8>().0)
    }

    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit terminal updates")]
    pub(super) fn write_view(&mut self, p: Ptr) -> Option<&mut [[u8; 8]]> {
        if TRACE || !self.words || p.run != self.run || p.offset != 0 {
            return None;
        }
        let Storage::Exclusive(data) = &mut self.regions.get_mut(p.region)?.storage else {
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
        let count = end.checked_sub(start)?;
        if count == 0 || count > (self.limit - self.ticks) / 24 {
            return None;
        }
        let range = usize::try_from(start).ok()?..usize::try_from(end).ok()?;
        let words = self.write_view(p)?.get_mut(range)?;
        let mut stores = 0u64;
        for word in words {
            let old = u64::from_le_bytes(*word);
            if old & bit != 0 {
                *word = (old | mask).to_le_bytes();
                stores += 1;
            }
        }
        self.ticks += count * 14 + stores * 10;
        Some(())
    }

    #[inline(always)]
    fn word_index(&self, p: Ptr, i: u64) -> Option<usize> {
        // If a complete word exists, i*8 is representable, its cast to
        // i128 is exact and the zero-based pointer addition is in range.
        if TRACE || !self.words || p.run != self.run || p.offset != 0 || self.limit - self.ticks < 7
        {
            return None;
        }
        usize::try_from(i).ok()
    }

    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit word reads")]
    pub(super) fn read_word(&mut self, p: Ptr, i: u64) -> Option<u64> {
        let i = self.word_index(p, i)?;
        let words = self.regions.get(p.region)?.bytes().as_chunks::<8>().0;
        let v = u64::from_le_bytes(*words.get(i)?);
        self.ticks += 7;
        Some(v)
    }

    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit word writes")]
    pub(super) fn write_word(&mut self, p: Ptr, i: u64, v: u64) -> Option<()> {
        let i = self.word_index(p, i)?;
        let Storage::Exclusive(target) = &mut self.regions.get_mut(p.region)?.storage else {
            return None;
        };
        let word = target.as_chunks_mut::<8>().0.get_mut(i)?;
        *word = v.to_le_bytes();
        self.ticks += 7;
        Some(())
    }
}
