//! Trusted installation. Both guests are closed. No supplied code is loaded.
use crate::isa::Inst;
use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts, Decl},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

struct Guest {
    module: Module,
    signatures: Contracts,
}
type Entry = (&'static str, &'static str, &'static str);
type Cache = OnceLock<Result<Guest, String>>;
static PACK: Cache = OnceLock::new();
static SELECT: Cache = OnceLock::new();

fn load(bytes: &[u8], name: &str, entry: &str, entries: &[Entry]) -> Result<Guest, String> {
    let module = Module::decode(bytes).map_err(|e| e.0)?;
    let types = |s: &str| {
        s.split_ascii_whitespace()
            .map(|t| match t {
                "ptr" => Type::Ptr,
                "bool" => Type::Bool,
                _ => Type::integer(t),
            })
            .collect()
    };
    let signatures: Contracts = entries
        .iter()
        .map(|&(n, i, o)| {
            (
                format!("{n}_contract"),
                Contract {
                    inputs: types(i),
                    outputs: types(o),
                    ..Contract::default()
                },
            )
        })
        .collect();
    if module.name != name
        || module.entry != entry
        || module.decls.len() != signatures.len()
        || module.decls.iter().any(|d| {
            !matches!(d,Decl::Function(f)
            if f.contract==format!("{}_contract",f.name) && signatures.contains_key(&f.contract))
        })
    {
        return Err("guest closure".into());
    }
    module.validate(&signatures).map_err(|e| e.0)?;
    Ok(Guest { module, signatures })
}
fn number(x: u64) -> Result<Data, String> {
    Data::integer("u64", x).map_err(|e| e.0)
}
fn run(
    g: &Guest,
    args: Vec<Data>,
    memory: BTreeMap<u64, Allocation>,
    effects: Effects,
) -> Result<Machine, String> {
    let mut m =
        Machine::new(g.module.clone(), &g.signatures, args, memory, effects).map_err(|e| e.0)?;
    m.run_isolated(1024).map_err(|e| e.0)?;
    Ok(m)
}
pub(super) fn pack(fields: [u64; 8]) -> Result<Vec<u8>, String> {
    let guest = PACK
        .get_or_init(|| {
            load(
                include_bytes!("../pack.trame"),
                "X64Pack",
                "pack",
                &[("pack", "u64 u64 u64 u64 u64 u64 u64 u64", "u64 u64")],
            )
        })
        .as_ref()
        .map_err(Clone::clone)?;
    let args = fields
        .into_iter()
        .map(number)
        .collect::<Result<Vec<_>, _>>()?;
    let m = run(guest, args, BTreeMap::new(), Effects::default())?;
    if let Some([Data::Int(_, bits), Data::Int(_, len)]) = m.result(0)
        && let (Some(x), Some(n @ 1..=8)) = (bits.to_u64(), len.to_usize())
    {
        return Ok(x.to_le_bytes()[..n].to_vec());
    }
    Err("pack result".into())
}

pub(super) fn select([op, a, b, c]: [u8; 4], last: bool) -> Result<Vec<Inst>, String> {
    let guest = SELECT
        .get_or_init(|| {
            load(
                include_bytes!("../select.trame"),
                "X64Select",
                "select_row",
                &[
                    ("x64_put", "ptr u64 u64 u64 u64 u64", "ptr"),
                    ("lane", "u64", "u64 u64"),
                    ("extract", "ptr u64 u64", "ptr"),
                    ("insert", "ptr u64", "ptr"),
                    ("select_row", "ptr u64 u64 u64 u64 bool", "ptr"),
                ],
            )
        })
        .as_ref()
        .map_err(Clone::clone)?;
    let mut args = vec![Data::Ptr(Pointer {
        allocation: 1,
        offset: 0,
    })];
    for x in [op, a, b, c] {
        args.push(number(x.into())?)
    }
    args.push(Data::Bool(last));
    let alloc = Allocation::owned(vec![0; 128], false, 8, 0).map_err(|e| e.0)?;
    let effects = Effects {
        reads: vec![],
        writes: vec![Range {
            allocation: 1,
            start: 0,
            end: 128,
        }],
    };
    let m = run(guest, args, BTreeMap::from([(1, alloc)]), effects)?;
    if let Some(
        [
            Data::Ptr(Pointer {
                allocation: 1,
                offset,
            }),
        ],
    ) = m.result(0)
        && (8..=128).contains(offset)
        && offset.is_multiple_of(8)
    {
        return m.allocation(1).ok_or("missing output")?.bytes()[..*offset as usize]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|w| Inst::from_guest(*w))
            .collect();
    }
    Err("selection result".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_is_closed() {
        assert!(
            load(
                include_bytes!("../pack.trame"),
                "X64Pack",
                "pack",
                &[("pack", "u64", "u64")]
            )
            .is_err()
        );
        let bad=b"!s1 (name Gap entry open decls [[fn open [] [] open_contract [[b [] [[s [] [open_file] []]] [t ret []]]]]])";
        assert!(load(bad, "Gap", "open", &[("open", "", "")]).is_err());
    }
}
