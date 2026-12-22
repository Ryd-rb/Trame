//! The source cursor comes from the guest's block index, never a text search.
use crate::{Limits, Result, reject, unresolved, vm};
use trame_systems_ir_provisional::Module;

pub struct Flow {
    pub status: u8,
    pub value: u64,
    pub ticks: u64,
    pub offsets: Vec<u32>,
}
/// Run the original closed check_flow on an immutable slice. Status 15 reports
/// the exact word requirement. A failed run never exports scratch.
pub fn flow(raw: &[u8], words: usize, fuel: u64) -> Result<Flow> {
    if raw.len() > trame_wire::compact::LIMIT || words > Limits::default().words {
        return Err(unresolved("flow.limit", "source or scratch"));
    }
    let bytes = words * 8;
    let mut memory = vec![0xa5; bytes.max(8)];
    let mut initialized = vec![false; bytes.max(8)];
    let mut regions = [
        vm::Region::input(if raw.is_empty() { &[0] } else { raw }, 1)?
            .restrict(0..raw.len(), 0..0)?,
        vm::Region::uninitialized(&mut memory, &mut initialized, 8)?
            .restrict(0..bytes, 0..bytes)?,
    ];
    let mut vm = vm::Machine::<false>::new(&mut regions, fuel)?;
    let (src, work) = (vm.base(0)?, vm.base(1)?);
    let (status, value) =
        vm::flow::v_check_flow(&mut vm, src, raw.len() as u64, work, words as u64)?;
    let mut offsets = vec![];
    if status == 0 {
        let data = vm.bytes(1)?.as_chunks::<8>().0;
        let word = |i: usize| {
            data.get(i)
                .copied()
                .map(u64::from_le_bytes)
                .ok_or_else(|| unresolved("flow.index", "out of range"))
        };
        let (start, end) = (word(6)? as usize, word(5)? as usize);
        if end > words || end.checked_sub(start) != Some(value as usize) {
            return Err(unresolved("flow.index", "wrong body length"));
        }
        for i in start..end {
            let item = word(i)?;
            if matches!(item >> 32, 3 | 5) {
                let at = item as u32;
                if raw.get(at as usize) != Some(&b'[') {
                    return Err(unresolved("flow.index", "invalid source position"));
                }
                offsets.push(at);
            }
        }
    }
    Ok(Flow {
        status,
        value,
        ticks: vm.ticks(),
        offsets,
    })
}

pub(crate) struct Source {
    pub ir: Module,
    pub offsets: Vec<u32>,
}

pub(crate) fn read(name: &str, raw: &[u8], limit: &mut Limits) -> Result<Source> {
    // One word pair per possible value is a conservative bound before parsing.
    let words = (129 + 2 * raw.len()).min(limit.words);
    let scan = flow(raw, words, limit.fuel)?;
    limit.fuel -= scan.ticks;
    let detail = || format!("{name} flow {} at {}", scan.status, scan.value);
    match scan.status {
        0 => (),
        13 | 15 | 18 => return Err(unresolved("flow.capacity", detail())),
        _ => return Err(reject("flow.invalid", detail())),
    }
    let ir = Module::decode(raw).map_err(|e| {
        let d = format!("{name} {e}");
        if e.0.starts_with("unsupported.") {
            unresolved("decode.limit", d)
        } else {
            reject("decode.invalid", d)
        }
    })?;
    if ir.name != name {
        return Err(reject("module.name", name));
    }
    Ok(Source {
        ir,
        offsets: scan.offsets,
    })
}
