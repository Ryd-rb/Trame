//! Source-bound access to the compact declaration index. Never deserialize an
//! index from the caller: produce it here, then lend both buffers immutably.
use super::{Fault, scan_headers};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeaderError {
    Fault(Fault),
    /// The scanner's original status/value, including 15 for capacity in words.
    Scan {
        status: u8,
        value: u64,
    },
    /// A successful scanner produced an inconsistent physical index.
    InvalidIndex,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeclarationKind {
    Function,
    Import,
    Static,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Declaration<'a> {
    pub kind: DeclarationKind,
    /// Unquoted source spelling. Escapes are retained. Never use as a decoded key.
    pub spelling: &'a [u8],
    /// From the opening bracket through the closing bracket, inclusive.
    pub source: &'a [u8],
}

/// A view of one successful header scan. This grants no body or type approval.
#[derive(Debug)]
pub struct HeaderIndex<'a> {
    source: &'a [u8],
    table: &'a [[u8; 32]],
    entry: usize,
    ticks: u64,
}

impl<'a> HeaderIndex<'a> {
    pub fn len(&self) -> usize {
        self.table.len()
    }
    pub fn is_empty(&self) -> bool {
        self.table.is_empty()
    }
    pub fn entry_ordinal(&self) -> usize {
        self.entry
    }
    pub fn ticks(&self) -> u64 {
        self.ticks
    }
    /// Constant-time access. The ordinal is zero based in source order.
    pub fn get(&self, ordinal: usize) -> Option<Declaration<'a>> {
        decode(self.source, self.table.get(ordinal)?).map(|(_, item)| item)
    }
}

fn word(bytes: &[u8], i: usize) -> Option<u64> {
    let start = i.checked_mul(8)?;
    Some(u64::from_le_bytes(
        bytes.get(start..)?.get(..8)?.try_into().ok()?,
    ))
}

fn decode<'a>(
    src: &'a [u8],
    record: &[u8; 32],
) -> Option<(std::ops::Range<usize>, Declaration<'a>)> {
    let kind = match word(record, 0)? {
        1 => DeclarationKind::Function,
        2 => DeclarationKind::Import,
        3 => DeclarationKind::Static,
        _ => return None,
    };
    let span = word(record, 1)?;
    let lo = usize::try_from(span & 0xffff_ffff).ok()?;
    let hi = usize::try_from(span >> 32).ok()?;
    let start = usize::try_from(word(record, 2)?).ok()?;
    let end = usize::try_from(word(record, 3)?).ok()?;
    if !(start < lo && lo < hi && hi < end) {
        return None;
    }
    let source = src.get(start..end)?;
    if source.first() != Some(&b'[') || source.last() != Some(&b']') {
        return None;
    }
    let spelling = src.get(lo..hi)?;
    Some((
        start..end,
        Declaration {
            kind,
            spelling,
            source,
        },
    ))
}

fn bind<'a>(
    source: &'a [u8],
    scratch: &'a [u8],
    count: u64,
    ticks: u64,
) -> Option<HeaderIndex<'a>> {
    let entry = usize::try_from(word(scratch, 2)?).ok()?;
    let offset = usize::try_from(word(scratch, 3)?).ok()?;
    let len = usize::try_from(count).ok()?;
    if offset < 5 || word(scratch, 4)? != count || entry >= len {
        return None;
    }
    let records = scratch.get(offset.checked_mul(8)?..)?.as_chunks::<32>().0;
    let table = records.get(..len)?;
    let mut previous = 0;
    for (i, record) in table.iter().enumerate() {
        let (range, decl) = decode(source, record)?;
        if previous > range.start || (i == entry && decl.kind != DeclarationKind::Function) {
            return None;
        }
        previous = range.end;
    }
    Some(HeaderIndex {
        source,
        table,
        entry,
        ticks,
    })
}

/// Scan once and borrow the original declaration bytes with no extra allocation.
/// Only the scanner can construct an index. Scratch cannot be reused while a
/// live index is still needed. A failing scan never exposes a partial table.
///
/// ```compile_fail,E0499
/// use trame_native_bootstrap::index_headers;
/// fn overwrite(source: &[u8], scratch: &mut [u8]) {
///     let index = index_headers(source, scratch, u64::MAX).unwrap();
///     scratch.fill(0);
///     let _ = index.get(0);
/// }
/// ```
pub fn index_headers<'a>(
    source: &'a [u8],
    scratch: &'a mut [u8],
    budget: u64,
) -> Result<HeaderIndex<'a>, HeaderError> {
    let scan = scan_headers::<false>(source, scratch, budget).map_err(HeaderError::Fault)?;
    if scan.status != 0 {
        return Err(HeaderError::Scan {
            status: scan.status,
            value: scan.value,
        });
    }
    bind(source, scratch, scan.value, scan.ticks).ok_or(HeaderError::InvalidIndex)
}

#[cfg(test)]
mod tests {
    use super::*;
    const MODULE: &[u8] = b"!s1 (name m entry '\\u{66}' decls [[import x procedure C] [fn f [] [] c [[b [] [] [r ret []]]]]])";

    #[test]
    fn only_complete_indices_can_lend_source() {
        let mut scratch = [0xa5; 2049];
        let index = index_headers(MODULE, &mut scratch, u64::MAX).unwrap();
        assert_eq!((index.len(), index.entry_ordinal()), (2, 1));
        assert_eq!(index.get(0).unwrap().kind, DeclarationKind::Import);
        let entry = index.get(index.entry_ordinal()).unwrap();
        assert_eq!(entry.spelling, b"f");
        assert_eq!(entry.source, b"[fn f [] [] c [[b [] [] [r ret []]]]]");
        assert_eq!(index.get(usize::MAX), None);
        let ticks = index.ticks();
        assert_eq!(scratch[2048], 0xa5);
        let base = word(&scratch, 3).unwrap() as usize;
        for i in [
            2,
            3,
            4,
            base,
            base + 1,
            base + 2,
            base + 3,
            base + 5,
            base + 6,
            base + 7,
        ] {
            let mut damaged = scratch;
            damaged[8 * i..8 * i + 8].fill(0xff);
            assert!(bind(MODULE, &damaged, 2, ticks).is_none());
        }
        assert!(bind(MODULE, &scratch[..(base + 8) * 8 - 1], 2, ticks).is_none());
        assert_eq!(
            index_headers(MODULE, &mut scratch, ticks - 1).unwrap_err(),
            HeaderError::Fault(Fault::Limit)
        );
        assert!(matches!(
            index_headers(MODULE, &mut [], u64::MAX),
            Err(HeaderError::Scan { status: 15, .. })
        ));
        assert!(matches!(
            index_headers(b"!s1 (name m)", &mut scratch, u64::MAX),
            Err(HeaderError::Scan { .. })
        ));
    }
}
