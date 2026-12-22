//! Borrow only the readable tail of an initialized allocation. A declined
//! view is never an error. The original guest path decides which fault wins.
use super::{Machine, Ptr, Storage};

impl<const TRACE: bool> Machine<'_, '_, TRACE> {
    #[inline(always)]
    #[allow(dead_code, reason = "a closed module may omit byte reads")]
    pub(super) fn byte_view(&self, p: Ptr) -> Option<&[u8]> {
        if TRACE {
            return None;
        }
        let r = self.region(p).ok()?;
        let first = usize::try_from(p.offset).ok()?;
        if !matches!(r.storage, Storage::Immutable(_) | Storage::Exclusive(_))
            || first < r.read.start
        {
            return None;
        }
        r.bytes().get(first..r.read.end)
    }
}
