//! Borrowed storage with separate read/write grants and byte readiness.
//! There is no allocator, raw guest address, hidden spill area or I/O.
use super::{Fault, Observation, Slot, scalar::bytes};
use std::ops::Range;
type Result<T> = std::result::Result<T, Fault>;

enum Storage<'a> {
    Shared(&'a [u8]),
    Private(&'a mut [u8], &'a mut [u8]),
}
pub(crate) struct Region<'a> {
    storage: Storage<'a>,
    align: usize,
    read: Range<usize>,
    write: Range<usize>,
}
impl<'a> Region<'a> {
    pub(crate) fn input(raw: &'a [u8], align: usize) -> Self {
        Self {
            storage: Storage::Shared(raw),
            align,
            read: 0..raw.len(),
            write: 0..0,
        }
    }
    pub(crate) fn fresh(
        raw: &'a mut [u8],
        marks: &'a mut [u8],
        align: usize,
        read: Range<usize>,
        write: Range<usize>,
    ) -> Result<Self> {
        if marks.len() != raw.len().div_ceil(8)
            || !align.is_power_of_two()
            || read.start > read.end
            || read.end > raw.len()
            || write.start > write.end
            || write.end > raw.len()
        {
            return Err(Fault::Storage);
        }
        marks.fill(0);
        Ok(Self {
            storage: Storage::Private(raw, marks),
            align,
            read,
            write,
        })
    }
    fn raw(&self) -> &[u8] {
        match &self.storage {
            Storage::Shared(v) => v,
            Storage::Private(v, _) => v,
        }
    }
    fn check(&self, start: u64, n: usize, store: bool) -> Result<Range<usize>> {
        let at = usize::try_from(start).map_err(|_| Fault::Access)?;
        let end = at.checked_add(n).ok_or(Fault::Access)?;
        if end > self.raw().len() {
            return Err(Fault::Access);
        }
        if self.align < n || !at.is_multiple_of(n) {
            return Err(Fault::Alignment);
        }
        if !store
            && let Storage::Private(_, marks) = &self.storage
            && (at..end).any(|i| marks[i / 8] & (1 << (i % 8)) == 0)
        {
            return Err(Fault::Uninitialized);
        }
        let allowed = if store { &self.write } else { &self.read };
        if at < allowed.start || end > allowed.end {
            return Err(Fault::Access);
        }
        Ok(at..end)
    }
    pub(crate) fn initialized(&self, len: usize) -> Result<()> {
        if len > self.raw().len() {
            return Err(Fault::Storage);
        }
        if let Storage::Private(_, marks) = &self.storage
            && (0..len).any(|i| marks[i / 8] & (1 << (i % 8)) == 0)
        {
            return Err(Fault::Uninitialized);
        }
        Ok(())
    }
}

pub(crate) fn operate(
    regions: &mut [Region<'_>],
    op: u8,
    ty: u8,
    args: &[Slot],
) -> Result<(Option<Slot>, Observation)> {
    let ptr = args.first().ok_or(Fault::Type)?;
    let (id, offset) = ptr.location()?;
    let region = regions.get_mut(id).ok_or(Fault::Identity)?;
    match op {
        27 => {
            let delta = args.get(1).ok_or(Fault::Type)?.as_signed()?;
            let at = i128::from(offset)
                .checked_add(delta)
                .and_then(|v| u64::try_from(v).ok())
                .ok_or(Fault::Position)?;
            if at > region.raw().len() as u64 {
                return Err(Fault::Position);
            }
            Ok((Some(Slot::pointer(id, at)), Observation::Step))
        }
        28 => {
            if offset > region.raw().len() as u64 {
                return Err(Fault::Position);
            }
            Ok((Some(Slot::word(offset)), Observation::Step))
        }
        31 => {
            let n = bytes(ty)?;
            let range = region.check(offset, n, false)?;
            let mut raw = [0; 16];
            raw[..n].copy_from_slice(&region.raw()[range]);
            let bits = u128::from_le_bytes(raw);
            let value = Slot::number(ty, bits)?;
            Ok((Some(value), Observation::Load(id, offset, n, bits)))
        }
        32 => {
            let n = bytes(ty)?;
            let value = args.get(1).ok_or(Fault::Type)?;
            if value.ty != ty {
                return Err(Fault::Type);
            }
            let range = region.check(offset, n, true)?;
            let Storage::Private(raw, marks) = &mut region.storage else {
                return Err(Fault::Access);
            };
            raw[range.clone()].copy_from_slice(&value.bits.to_le_bytes()[..n]);
            for i in range {
                marks[i / 8] |= 1 << (i % 8)
            }
            Ok((None, Observation::Store(id, offset, n, value.bits)))
        }
        _ => Err(Fault::Type),
    }
}
