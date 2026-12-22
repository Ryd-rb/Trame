//! Symbolic selection, fixed-width layout and fixups.
use super::*;
use isa::{Inst, Op::B};

pub(crate) struct Selected {
    pub symbolic: Vec<(u16, Inst)>,
    pub resolved: Vec<Inst>,
    pub spans: Vec<[usize; 3]>,
    pub fixups: Vec<[usize; 3]>,
    pub packed: bool,
    pub mask: u32,
}

pub(crate) fn emit(program: &[[u8; 4]], allow_fold: bool) -> Result<Selected> {
    let mut buffer = if allow_fold {
        guest::run("fold", program.as_flattened())?
    } else {
        Vec::new()
    };
    let packed = buffer.is_empty();
    if packed {
        buffer = guest::run("lower", program.as_flattened())?
    }
    let symbolic = buffer
        .as_chunks::<8>()
        .0
        .iter()
        .map(|b| Ok((u16::from_le_bytes([b[6], b[7]]), Inst::unpack(b)?)))
        .collect::<Result<Vec<_>>>()?;
    // The guest resolves symbolic labels. Cross-check with a first-occurrence
    // table derived while projecting spans, including the exclusive end.
    let linked = guest::run("resolve", &buffer)?;
    let mut labels = [None; 65];
    let mut spans: Vec<[usize; 3]> = Vec::new();
    for (i, &(pc, _)) in symbolic.iter().enumerate() {
        let pc = usize::from(pc);
        ensure(pc < program.len() || pc == 64, "map.pc")?;
        if pc < 64 {
            labels[pc].get_or_insert(i * 4);
        }
        if let Some(span) = spans.last_mut()
            && span[0] == pc
        {
            span[2] += 4
        } else {
            spans.push([pc, 4 * i, 4 * i + 4])
        }
    }
    labels[64] = Some(4 * symbolic.len());
    let mut resolved = Vec::new();
    let mut fixups = Vec::new();
    for (i, &(_, mut x)) in symbolic.iter().enumerate() {
        if x.op.branch() {
            let label = usize::from(x.imm);
            let dest = labels
                .get(label)
                .copied()
                .flatten()
                .ok_or_else(|| reject("label", label))?;
            isa::displacement(i as u64 * 4, dest as u64, if x.op == B { 26 } else { 19 })?;
            fixups.push([4 * i, label, dest]);
            x.imm = u16::try_from(dest).map_err(unresolved)?;
        }
        let guest_inst = Inst::unpack(&linked[i * 8..i * 8 + 8])?;
        ensure(guest_inst == x, "relocation")?;
        resolved.push(guest_inst);
    }
    let mask = isa::flow(&resolved)?;
    Ok(Selected {
        symbolic,
        resolved,
        spans,
        fixups,
        packed,
        mask,
    })
}
pub(crate) fn seal(plan: &Plan, selection: &Selected) -> Result<Vec<u8>> {
    let size = 4 * selection.resolved.len();
    u64::from_str_radix(&plan.base, 16)
        .map_err(|_| reject("base", "hex"))?
        .checked_add(size as u64)
        .ok_or_else(|| reject("base.overflow", size))?;
    let forms: Vec<_> = selection.resolved.iter().flat_map(|x| x.pack()).collect();
    let code = guest::run("assemble", &forms)?;
    ensure(code.len() == size, "layout")?;
    plan.check_pins(&code)?;
    Ok(code)
}
