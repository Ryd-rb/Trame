//! Private capability boundary. The installed guest has no imports or external effects.
use super::{Fixup, Inst, MAX, Result, Sealed, bad, check_pins, decode};
use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts, Decl},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};
use trame_vm::Program;

const MODULE: &[u8] = include_bytes!("../rv.trame");
const SIGNATURES: &[(&str, &str, &str)] = &[
    ("word", "ptr u32", "ptr"),
    ("rv_get", "ptr u32", "u32"),
    ("set", "ptr u32 u32", ""),
    ("rv_put", "ptr u32 u32 u32 u32 u32", "u32"),
    ("rv_lane", "u32", "u32 u32"),
    ("rv_extract", "ptr u32 u32 u32", "u32"),
    ("merge", "ptr u32 u32", "u32"),
    ("constant", "ptr u32 u32", "u32"),
    ("product", "ptr u32", "u32"),
    ("binary", "ptr u32 u32", "u32"),
    ("rv_lower", "ptr u32 u32 bool u32", "u32"),
    ("select_rows", "ptr u32 ptr ptr", "u32"),
    ("bword", "u32 u32 u32 u32", "u32"),
    ("jword", "u32", "u32"),
    ("immediate", "u32", "u32"),
    ("registers", "u32", "u32"),
    ("encode", "u32 u32 u32 u32", "u32"),
    ("relocate", "ptr ptr u32", "u32"),
    ("assemble", "ptr u32 ptr ptr ptr bool", "u32"),
];
fn installed(raw: &[u8]) -> Result<(Module, Contracts)> {
    let module = Module::decode(raw)?;
    let types = |s: &str| {
        s.split_ascii_whitespace()
            .map(|t| match t {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(t),
            })
            .collect::<Vec<_>>()
    };
    let mut registry = Contracts::new();
    if module.name != "RivoRV"
        || module.entry != "assemble"
        || module.decls.len() != SIGNATURES.len()
    {
        return Err(bad("module", "unexpected closure"));
    }
    for (decl, &(name, ins, outs)) in module.decls.iter().zip(SIGNATURES) {
        let key = format!("{name}_contract");
        if !matches!(decl,Decl::Function(f) if f.name==name && f.contract==key) {
            return Err(bad("module", name));
        }
        registry.insert(
            key,
            Contract {
                inputs: types(ins),
                outputs: types(outs),
                ..Contract::default()
            },
        );
    }
    module.validate(&registry)?;
    Ok((module, registry))
}
pub(super) struct Output {
    pub(super) image: Vec<u8>,
    code: Vec<Inst>,
    labels: Vec<usize>,
    fixups: Vec<Fixup>,
    ticks: u64,
}
fn word(bytes: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().expect("bounded word"))
}
pub(super) fn run(src: &[u8], assembly: &[Inst]) -> Result<Output> {
    let manual = src.is_empty();
    let n = if manual {
        assembly.len()
    } else {
        src.len() / 4
    };
    let cap = if manual { n } else { 4 + n * 112 };
    if n == 0 || cap > MAX || (!manual && (n > 64 || !src.len().is_multiple_of(4))) {
        return Err(bad("layout", "invalid row count"));
    }
    let (module, registry) = installed(MODULE)?;
    let mut tape = vec![0; cap * 8];
    for (slot, op) in tape.as_chunks_mut::<8>().0.iter_mut().zip(assembly) {
        let (k, x, y, z) = op.fields();
        Inst::checked(k, x, y, z)?;
        slot[..4].copy_from_slice(&[k, x, y, 0]);
        slot[4..].copy_from_slice(&z.to_le_bytes());
    }
    let input = if manual { vec![0; 4] } else { src.to_vec() };
    let label_bytes = if manual { 4 } else { (n + 1) * 4 };
    let alloc = BTreeMap::from([
        (1, Allocation::owned(input, true, 4, 0)?),
        (2, Allocation::owned(tape, manual, 4, 0)?),
        (3, Allocation::owned(vec![0; label_bytes], false, 4, 0)?),
        (4, Allocation::owned(vec![0; cap * 4], false, 4, 0)?),
    ]);
    let range = |allocation, end: usize| Range {
        allocation,
        start: 0,
        end: end as u64,
    };
    let mut reads = vec![range(2, cap * 8)];
    let mut writes = vec![range(4, cap * 4)];
    if !manual {
        reads.extend([range(1, src.len()), range(3, label_bytes)]);
        writes.extend([range(2, cap * 8), range(3, label_bytes)])
    }
    let ptr = |allocation| {
        Data::Ptr(Pointer {
            allocation,
            offset: 0,
        })
    };
    let mut vm = Machine::new(
        module,
        &registry,
        vec![
            ptr(1),
            Data::integer("u32", n as u32)?,
            ptr(2),
            ptr(3),
            ptr(4),
            Data::Bool(manual),
        ],
        alloc,
        Effects { reads, writes },
    )?;
    vm.run_isolated(2_000_000)?;
    let Some([Data::Int(_, count)]) = vm.result(0) else {
        return Err(bad("machine", "no length"));
    };
    let count = count
        .to_usize()
        .filter(|v| (1..=cap).contains(v))
        .ok_or_else(|| bad("machine", "guest count"))?;
    let image = vm.allocation(4).expect("output").bytes()[..count * 4].to_vec();
    let labels = if manual {
        vec![]
    } else {
        let raw = vm.allocation(3).expect("offsets").bytes();
        let labels = (0..=n)
            .map(|p| word(raw, p) as usize * 4)
            .collect::<Vec<_>>();
        if labels[0] != 16 || labels[n] != image.len() || labels.windows(2).any(|p| p[0] >= p[1]) {
            return Err(bad("labels", "invalid partition"));
        }
        labels
    };
    let tape = vm.allocation(2).expect("tape").bytes();
    let mut code = Vec::with_capacity(count);
    let mut fixups = Vec::new();
    for i in 0..count {
        let [k, x, y, reserved] = word(tape, 2 * i).to_le_bytes();
        if reserved != 0 {
            return Err(bad("symbol", "reserved bits"));
        }
        let z = word(tape, 2 * i + 1);
        let at = i * 4;
        let (op, label) = if k == 18 {
            // Check the emitted relocation against the original symbolic label.
            let dest = *labels.get(z as usize).ok_or_else(|| bad("label", z))?;
            let offset = dest
                .checked_sub(at)
                .ok_or_else(|| bad("label", "back edge"))?;
            (Inst::checked(17, x, y, offset as u32)?, Some(z as usize))
        } else {
            (Inst::checked(k, x, y, z)?, None)
        };
        if let Some(delta) = op.edge()
            && delta > 0
        {
            fixups.push(Fixup {
                at,
                label,
                target: at + delta as usize,
                displacement: delta as u32,
            });
        }
        code.push(op);
    }
    if manual && code != assembly {
        return Err(bad("symbol", "changed assembly"));
    }
    Ok(Output {
        image,
        code,
        labels,
        fixups,
        ticks: vm.tick(),
    })
}
pub(super) fn build(
    src: &[u8],
    source: Option<&Program>,
    assembly: &[Inst],
    base: u64,
    pins: &[super::Pin],
) -> Result<Sealed> {
    if !base.is_multiple_of(4) {
        return Err(bad("base.alignment", "four-byte alignment required"));
    }
    let Output {
        image,
        code,
        labels,
        fixups,
        ticks,
    } = run(src, assembly)?;
    base.checked_add(image.len() as u64)
        .ok_or_else(|| bad("base.overflow", "unrepresentable exclusive end"))?;
    check_pins(&image, pins)?;
    if decode(&image)? != code {
        return Err(bad(
            "correspondence",
            "typed operands differ from decoded bytes",
        ));
    }
    Ok(Sealed {
        image,
        base,
        pins: pins.to_vec(),
        code,
        labels,
        fixups,
        source: source.cloned(),
        ticks,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_is_closed() {
        installed(MODULE).unwrap();
        let s = std::str::from_utf8(MODULE).unwrap();
        for changed in [
            s.replacen("[s1 [[n u32]] [shl] [i [u8 '2']]]", "[io [] [open] []]", 1),
            s.replacen("word_contract", "other_contract", 1),
            s.replacen("entry assemble", "entry rv_get", 1),
            s.replacen("fn rv_get [ptr u32]", "fn rv_get [ptr u64]", 1),
        ] {
            assert!(installed(changed.as_bytes()).is_err())
        }
    }
}
