// Capability boundary for the exact rebuilt modules only.
pub const LINKED_SOURCE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/core.trame"));
pub const GENERATED_RUST: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/installed.rs"));
pub const LINK_TICKS: u64 = include!(concat!(env!("OUT_DIR"), "/ticks.rs"));

/// Run only the installed UM16 encoder. On any failure discard the
/// destination. The input is never executable host source.
pub fn encode(
    source: &[u8],
    output: &mut [u8],
    marks: &mut [u8],
    budget: u64,
) -> Result<(u8, u64, u64), Fault> {
    if marks.len() != Region::packed_mark_bytes(output.len()) {
        return Err(Fault::Storage);
    }
    let n = source.len();
    let cap = output.len();
    // Even an empty destination has a live pointer. The spare byte is
    // inaccessible. No grant ever includes the header in its read range.
    let mut pad = [0];
    let mut flag = [0];
    let target = if cap == 0 {
        Region::uninitialized_packed(&mut pad, &mut flag, 8)?
    } else {
        Region::uninitialized_packed(output, marks, 8)?
    };
    let mut regions = [
        Region::input(if source.is_empty() { &[0] } else { source }, 1)?.restrict(0..n, 0..0)?,
        target.restrict(cap.min(8)..cap, 0..cap)?,
    ];
    let mut vm = Machine::<false>::new(&mut regions, budget)?;
    let (src, dst) = (vm.base(0)?, vm.base(1)?);
    let (status, value) = sealed::grammar::v_compile(&mut vm, src, n as u64, dst, cap as u64)?;
    Ok((status, value, vm.ticks()))
}
