//! Concrete checking of the frozen guarded-write development contract, never a proof.
use crate::{
    Module, Result, Type, fail,
    ir::{Contract, Contracts},
    machine::*,
};
use std::collections::BTreeMap;

/// Replay one concrete contract input. Effects are instantiated from the original u64,
/// before any program conversion. Initial bytes may be arbitrary initialized data.
pub fn replay(source: &[u8], index: u64, value: u8, initial: Vec<u8>) -> Result<Machine> {
    if initial.len() != 2048 {
        return fail("put.entry-length");
    }
    let module = Module::decode(source)?;
    if module.name != "Buffer" || module.entry != "put" {
        return fail("put.contract-binding");
    }
    let contracts: Contracts = BTreeMap::from([(
        "put_contract".into(),
        Contract {
            inputs: vec![Type::Ptr, Type::integer("u64"), Type::integer("u8")],
            outputs: vec![Type::integer("u16")],
            ..Contract::default()
        },
    )]);
    let writes = if index < 2048 {
        vec![Range {
            allocation: 1,
            start: index,
            end: index + 1,
        }]
    } else {
        vec![]
    };
    let mut machine = Machine::new(
        module,
        &contracts,
        vec![
            Data::Ptr(Pointer {
                allocation: 1,
                offset: 0,
            }),
            Data::integer("u64", index)?,
            Data::integer("u8", value)?,
        ],
        BTreeMap::from([(1, Allocation::owned(initial, true, 1, 0)?)]),
        Effects {
            reads: vec![],
            writes,
        },
    )?;
    machine.run_isolated(64)?;
    let valid = index < 2048;
    let status = Data::integer("u16", u16::from(!valid))?;
    if machine.result(0) != Some([status.clone()].as_slice())
        || machine.tick() != if valid { 6 } else { 3 }
    {
        return fail("put.contract-result-or-time");
    }
    let expected = if valid {
        vec![
            (2, Effect::Branch(true)),
            (
                5,
                Effect::Store(
                    Pointer {
                        allocation: 1,
                        offset: index,
                    },
                    vec![value],
                ),
            ),
            (6, Effect::Exit(vec![status])),
        ]
    } else {
        vec![(2, Effect::Branch(false)), (3, Effect::Exit(vec![status]))]
    };
    let actual = machine
        .trace()
        .iter()
        .filter(|e| e.effect != Effect::None)
        .map(|e| (e.tick, e.effect.clone()))
        .collect::<Vec<_>>();
    if actual != expected {
        return fail("put.contract-trace");
    }
    Ok(machine)
}
