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
    let matched = class_prefix(&tail[..count], class) as u64;
    *fuel -= matched * COST;
    i + matched
}

// Keep short and immediately rejected inputs on the ordinary table path.
// The helper sees only bytes already admitted by the grant and fuel clamp.
#[inline(always)]
fn class_prefix(data: &[u8], class: &[bool; 256]) -> usize {
    if data.len() >= 64 && class[data[0] as usize] {
        return long_prefix(data, class);
    }
    data.iter()
        .position(|&b| !class[b as usize])
        .unwrap_or(data.len())
}

// Certify up to two symbols from the first octet against the real class.
// Equality tests within each admitted group are independent. If a third
// symbol occurs it may be valid. Restart the exact table at that group.
#[inline(never)]
fn long_prefix(data: &[u8], class: &[bool; 256]) -> usize {
    let a = data[0];
    let first = data.first_chunk::<8>().unwrap();
    let diff = u64::from_le_bytes(*first) ^ u64::from_le_bytes([a; 8]);
    // For eight identical symbols the shift count is 64. Use lane zero.
    let b = first[(diff.trailing_zeros() as usize / 8) & 7];
    let mut skipped = 0;
    if class[b as usize] {
        for block in data.as_chunks::<32>().0 {
            let mut ok = true;
            for &byte in block {
                ok &= (byte == a) | (byte == b);
            }
            if !ok {
                break;
            }
            skipped += 32;
        }
    }
    let rest = &data[skipped..];
    skipped
        + rest
            .iter()
            .position(|&b| !class[b as usize])
            .unwrap_or(rest.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subset_misses_resume_the_table_including_high_bytes_and_third_members() {
        for (a, b) in [(0u8, 255u8), (9, 32), (128, 128), (254, 1)] {
            let mut class = [false; 256];
            for byte in [a, b, 17] {
                class[byte as usize] = true;
            }
            for end in 0..=128 {
                for byte in 0..=255u8 {
                    let mut data: [u8; 129] =
                        std::array::from_fn(|i| if i % 2 == 0 { a } else { b });
                    data[end] = byte;
                    // Leave the rest of the block valid so that a single
                    // missed rejection cannot be masked by a second one.
                    if end + 32 < data.len() {
                        data[end + 32] = 39;
                    }
                    let expected = data.iter().take_while(|&&v| class[v as usize]).count();
                    assert_eq!(class_prefix(&data, &class), expected);
                }
            }
        }
    }

    #[test]
    fn prefix_never_bills_or_advances_past_the_shortest_bound() {
        let mut class = [false; 256];
        class[1] = true;
        for bytes in [31usize, 32, 63, 64, 65, 95, 96, 97, 128] {
            for len in [32, 37, 65, 98, u64::MAX] {
                for limit in 0..=1800 {
                    let mut fuel = limit;
                    let count = (limit / 14).min(len - 1).min(bytes as u64);
                    assert_eq!(
                        advance::<14>(&[1; 128][..bytes], len, 1, &class, &mut fuel),
                        1 + count
                    );
                    assert_eq!(fuel, limit - 14 * count);
                }
            }
        }
    }
}
