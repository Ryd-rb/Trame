//! The caller owns all variable-size storage, including readiness marks.
//! Failure never publishes a candidate. The bytes and marks are disposable.
use super::{Fault, Machine, Region, Site, sealed};

pub struct LinkStorage<'a> {
    pub scratch: &'a mut [u8],
    pub scratch_marks: &'a mut [u8],
    pub output: &'a mut [u8],
    pub output_marks: &'a mut [u8],
}

#[derive(Debug)]
pub struct LinkResult {
    pub status: u8,
    /// Zero-based input or the number of inputs for a combined result.
    pub part: u64,
    /// Number of initialized output bytes on success.
    pub value: u64,
    pub ticks: u64,
    pub trace: Vec<Site>,
}

fn input(bytes: &[u8], alignment: usize) -> Result<Region<'_>, Fault> {
    Region::input(if bytes.is_empty() { &[0; 8] } else { bytes }, alignment)?
        .restrict(0..bytes.len(), 0..0)
}

fn destination<'a>(
    bytes: &'a mut [u8],
    marks: &'a mut [u8],
    alignment: usize,
    pad: &'a mut [u8; 8],
    mask: &'a mut [u8; 1],
) -> Result<Region<'a>, Fault> {
    if marks.len() != Region::packed_mark_bytes(bytes.len()) {
        return Err(Fault::Storage);
    }
    let end = bytes.len() / alignment * alignment;
    let region = if bytes.is_empty() {
        Region::uninitialized_packed(pad, mask, alignment)?
    } else {
        Region::uninitialized_packed(bytes, marks, alignment)?
    };
    region.restrict(0..end, 0..end)
}

/// The lengths are contiguous little-endian u64 words covering exactly
/// `source`. The last module supplies the root name, entry and envelope.
/// Only status zero makes a linked candidate. Complete independent validation
/// of the original subjects and the resulting candidate is still required.
pub fn link_modules<const TRACE: bool>(
    source: &[u8],
    lengths: &[u8],
    storage: LinkStorage<'_>,
    budget: u64,
) -> Result<LinkResult, Fault> {
    if !lengths.len().is_multiple_of(8) {
        return Err(Fault::Alignment);
    }
    let count = (lengths.len() / 8) as u64;
    let words = (storage.scratch.len() / 8) as u64;
    let limit = storage.output.len() as u64;
    let mut pad = [0; 8];
    let mut mask = [0; 1];
    let mut spare = [0; 8];
    let mut used = [0; 1];
    let mut regions = [
        input(source, 1)?,
        input(lengths, 8)?,
        destination(
            storage.scratch,
            storage.scratch_marks,
            8,
            &mut pad,
            &mut mask,
        )?,
        destination(
            storage.output,
            storage.output_marks,
            1,
            &mut spare,
            &mut used,
        )?,
    ];
    let mut vm = Machine::<TRACE>::new(&mut regions, budget)?;
    let (src, len, w, dst) = (vm.base(0)?, vm.base(1)?, vm.base(2)?, vm.base(3)?);
    let (status, part, value) = sealed::grammar::v_link_core(
        &mut vm,
        src,
        source.len() as u64,
        len,
        count,
        w,
        words,
        dst,
        limit,
    )?;
    let ticks = vm.ticks();
    if status == 0 {
        let size = usize::try_from(value).map_err(|_| Fault::Storage)?;
        vm.checked_bytes(dst, size)?;
    }
    let trace = vm.trace.finish(ticks)?;
    Ok(LinkResult {
        status,
        part,
        value,
        ticks,
        trace,
    })
}
