//! All entry points consume a read-only vector and a disjoint, initially
//! uninitialized output grant. Nothing in an input directory is executable.
use super::*;
use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts},
    machine::{Allocation, Data, Effects, Machine, Pointer, Range},
};

pub(crate) const GUEST: &[u8] = include_bytes!("../arm.trame");
fn registry() -> Contracts {
    let parse = |s: &str| {
        s.split_ascii_whitespace()
            .map(|t| {
                if t == "ptr" {
                    Type::Ptr
                } else {
                    Type::integer(t)
                }
            })
            .collect()
    };
    [
        ("arm_slot", "ptr u64 u64", "ptr"),
        ("push", "ptr u64 u64 u64 u64 u64 u64 u64", "u64"),
        ("arm_extract", "ptr u64 u64 u64 u64", "u64"),
        ("arm_insert", "ptr u64 u64 u64", "u64"),
        ("one", "ptr u64 u64 u64 u64 u64 u64 u64", "u64"),
        ("lower", "ptr u64 ptr", "u64"),
        ("bits", "u64 u64 u64 u64 u64 u64", "u64"),
        ("arm_assemble", "ptr u64 ptr", "u64"),
        ("resolve", "ptr u64 ptr", "u64"),
        ("fields", "ptr u64", "u64 u64 u64 u64"),
        ("symbol", "ptr u64", "u64"),
        ("bind", "ptr u64 u64", ""),
        ("reset", "ptr", ""),
        ("walk", "ptr ptr u64 u64 u64", "u64"),
        ("materialize", "ptr u64 u64 u64 u64", "u64"),
        ("leaf", "ptr ptr ptr u64 u64 u64 u64", "u64"),
        ("fold", "ptr u64 ptr", "u64"),
    ]
    .into_iter()
    .map(|(name, args, result)| {
        (
            format!("{name}_contract"),
            Contract {
                inputs: parse(args),
                outputs: parse(result),
                ..Default::default()
            },
        )
    })
    .collect()
}
pub(crate) fn run(entry: &str, bytes: &[u8]) -> Result<Vec<u8>> {
    let (width, out, limit) = match entry {
        "lower" | "fold" => (4, 8, 64),
        "assemble" => (8, 4, 324),
        "resolve" => (8, 8, 324),
        _ => return Err(reject("module.entry", entry)),
    };
    let count = bytes.len() / width;
    ensure(
        count > 0 && count <= limit && bytes.len().is_multiple_of(width),
        "module.size",
    )?;
    let capacity = match entry {
        "lower" => 4 + 5 * count,
        "fold" => 26,
        "resolve" => count + 65,
        _ => count,
    };
    let contracts = registry();
    let mut module = Module::decode(GUEST).map_err(unresolved)?;
    ensure(
        module.entry == "lower" && module.name == "Arm" && module.decls.len() == contracts.len(),
        "module.identity",
    )?;
    module.entry = match entry {
        "assemble" => "arm_assemble",
        other => other,
    }
    .to_owned();
    module.validate(&contracts).map_err(unresolved)?;
    let ptr = |allocation| {
        Data::Ptr(Pointer {
            allocation,
            offset: 0,
        })
    };
    let mut reads = vec![Range {
        allocation: 1,
        start: 0,
        end: bytes.len() as u64,
    }];
    if entry == "fold" {
        reads.push(Range {
            allocation: 2,
            start: 80,
            end: 208,
        });
    }
    if entry == "resolve" {
        reads.push(Range {
            allocation: 2,
            start: bytes.len() as u64,
            end: (out * capacity) as u64,
        });
    }
    let mut m = Machine::new(
        module,
        &contracts,
        vec![
            ptr(1),
            Data::integer("u64", count).map_err(unresolved)?,
            ptr(2),
        ],
        BTreeMap::from([
            (
                1,
                Allocation::owned(bytes.to_vec(), true, 8, 0).map_err(unresolved)?,
            ),
            (
                2,
                Allocation::owned(vec![0; out * capacity], false, 8, 0).map_err(unresolved)?,
            ),
        ]),
        Effects {
            reads,
            writes: vec![Range {
                allocation: 2,
                start: 0,
                end: (out * capacity) as u64,
            }],
        },
    )
    .map_err(unresolved)?;
    m.run_isolated(250_000).map_err(unresolved)?;
    let Some([Data::Int(_, n)]) = m.result(0) else {
        return Err(unresolved("module result"));
    };
    let n = n
        .to_usize()
        .filter(|n| match entry {
            "fold" => matches!(*n, 0 | 10),
            "lower" => (1..=capacity).contains(n),
            _ => *n == count,
        })
        .ok_or_else(|| unresolved("module count"))?;
    Ok(m.allocation(2)
        .ok_or_else(|| unresolved("output grant"))?
        .bytes()[..n * out]
        .to_vec())
}
