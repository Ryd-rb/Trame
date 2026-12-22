/// The full scratch and output loans are disposable on any failure.
/// Words are little endian and the last incomplete word is never accessible.
pub struct StorageLoan<'a> {
    pub scratch: &'a mut [u8],
    pub scratch_marks: &'a mut [u8],
    pub output: &'a mut [u8],
    pub output_marks: &'a mut [u8],
}

/// Run only the installed, typed Trame word emitter. Distinct borrowing
/// prevents source or scratch changes by the caller during the scan.
pub fn emit<const TRACE: bool>(
    source: &[u8],
    loan: StorageLoan<'_>,
    limit: u64,
) -> Result<(u8, u64, u64, Vec<Site>), Fault> {
    let words = loan.scratch.len() / 8;
    let capacity = loan.output.len() / 8;
    let (mut a, mut b, mut x, mut y) = ([0; 8], [0; 8], [0; 1], [0; 1]);
    fn dest<'a>(
        raw: &'a mut [u8],
        flags: &'a mut [u8],
        alt: &'a mut [u8; 8],
        spare: &'a mut [u8; 1],
    ) -> Result<Region<'a>, Fault> {
        if flags.len() != Region::packed_mark_bytes(raw.len()) {
            return Err(Fault::Storage);
        }
        let end = raw.len() / 8 * 8;
        let r = if raw.is_empty() {
            Region::uninitialized_packed(alt, spare, 8)?
        } else {
            Region::uninitialized_packed(raw, flags, 8)?
        };
        r.restrict(0..end, 0..end)
    }
    let mut regions = [
        Region::input(if source.is_empty() { &[0] } else { source }, 1)?
            .restrict(0..source.len(), 0..0)?,
        dest(loan.scratch, loan.scratch_marks, &mut a, &mut x)?,
        dest(loan.output, loan.output_marks, &mut b, &mut y)?,
    ];
    let mut vm = Machine::<TRACE>::new(&mut regions, limit)?;
    let (p, w, q) = (vm.base(0)?, vm.base(1)?, vm.base(2)?);
    let (status, value) = sealed::emit::v_emit_core(
        &mut vm,
        p,
        source.len() as u64,
        w,
        words as u64,
        q,
        capacity as u64,
    )?;
    if status == 0 {
        let len = value
            .checked_mul(8)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or(Fault::Storage)?;
        vm.checked_bytes(q, len)?;
    }
    let ticks = vm.ticks();
    Ok((
        status,
        value,
        ticks,
        match vm.trace {
            Log::Full(v) => v,
            Log::Window(..) => return Err(Fault::Storage),
        },
    ))
}
