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
    // The range check proves offset+i is representable and readable, and
    // that advancing each matched index cannot overflow. The fuel clamp
    // prevents a small budget from authorizing a scan of the entire input.
    #[inline]
    #[allow(dead_code, reason = "a closed module may omit byte scans")]
    pub(super) fn scan_prefix<const COST: u64>(
        &mut self,
        p: Ptr,
        len: u64,
        i: u64,
        class: &[bool; 256],
    ) -> u64 {
        const { assert!(COST > 0) }
        if TRACE || i >= len {
            return i;
        }
        let Ok(r) = self.region(p) else { return i };
        if !matches!(r.storage, Storage::Immutable(_) | Storage::Exclusive(_)) {
            return i;
        }
        let Some(start) = p
            .offset
            .checked_add(i)
            .and_then(|v| usize::try_from(v).ok())
        else {
            return i;
        };
        if start < r.read.start || start >= r.read.end {
            return i;
        }
        let mut fuel = self.remaining;
        let next = advance::<COST>(&r.bytes()[start..r.read.end], len, i, class, &mut fuel);
        self.remaining = fuel;
        next
    }
}
// Slice and scalar probes share the same bounded scan. In a slice graph the
// fuel remains private until *all* enclosing calls return successfully.
#[inline]
#[allow(dead_code, reason = "a closed module may omit byte scans")]
pub(super) fn skip_prefix<const COST: u64>(
    view: &[u8],
    len: u64,
    i: u64,
    class: &[bool; 256],
    fuel: &mut u64,
) -> u64 {
    if i >= len {
        return i;
    }
    let Some(tail) = usize::try_from(i).ok().and_then(|at| view.get(at..)) else {
        return i;
    };
    advance::<COST>(tail, len, i, class, fuel)
}

#[inline]
fn advance<const COST: u64>(
    tail: &[u8],
    len: u64,
    i: u64,
    class: &[bool; 256],
    fuel: &mut u64,
) -> u64 {
    const { assert!(COST > 0) }
    let count = (len - i).min(*fuel / COST).min(tail.len() as u64) as usize;
    let matched = tail[..count]
        .iter()
        .position(|&b| !class[b as usize])
        .unwrap_or(count) as u64;
    *fuel -= matched * COST;
    i + matched
}
