#![forbid(unsafe_code)]
use trame_interval_tree_checks as subject;
mod common;
use common::{
    LIMIT, Mode, machine, malformed,
    model::{self, Call, Engine, Op::*},
    values,
};
use std::collections::BTreeSet;
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Term},
    machine::Effect,
};

#[derive(Default)]
struct Checked(BTreeSet<(String, String, bool)>);
impl Engine for Checked {
    fn run(&mut self, call: Call, tree: &mut [u8], out: &mut [u8]) -> Vec<u64> {
        let mut m = machine(call, tree, out, Mode::Normal);
        m.run_isolated(LIMIT).unwrap();
        for ev in m.trace() {
            if let Effect::Branch(b) = ev.effect {
                self.0.insert((ev.function.clone(), ev.site.clone(), b));
            }
        }
        tree.copy_from_slice(m.allocation(1).unwrap().bytes());
        out.copy_from_slice(m.allocation(2).unwrap().bytes());
        values(&m)
    }
}

#[test]
fn ordered_results_structure_and_branch_inventory() {
    let mut e = Checked::default();
    model::examples(&mut e);
    malformed(|call| e.run(call, &mut [0xa5; 16], &mut [0; 16]));
    let bytes = subject::source("interval_tree");
    assert_eq!(bytes, include_bytes!("../../interval_tree.trame"));
    let module = Module::decode(bytes).unwrap();
    assert_eq!(module.entry, "put");
    let mut missing = Vec::new();
    for decl in module.decls {
        if let Decl::Function(f) = decl {
            for block in f.blocks {
                if matches!(block.term, Term::If(..)) {
                    for branch in [false, true] {
                        let edge = (f.name.clone(), block.site.clone(), branch);
                        if !e.0.contains(&edge) {
                            missing.push(edge);
                        }
                    }
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
    println!("{} observed conditional outcomes", e.0.len());
}

#[test]
fn malformed_metadata_has_no_memory_events() {
    malformed(|call| {
        let mut m = machine(call, &[0; 16], &[0; 16], Mode::Uninit);
        m.run_isolated(LIMIT).unwrap();
        assert!(
            m.trace()
                .iter()
                .all(|e| !matches!(e.effect, Effect::Load(..) | Effect::Store(..)))
        );
        values(&m)
    });
}

#[test]
fn grants_alignment_extent_initialization_and_budget() {
    let mut m = machine(
        Call(2, 0, 0, Put(2, 10, 7)),
        &[0xa5; 144],
        &[0; 40],
        Mode::Uninit,
    );
    m.run_isolated(LIMIT).unwrap();
    let b = m.allocation(1).unwrap().bytes();
    assert_eq!(&b[72..], &[0xa5; 72]);
    let get = Call(2, 1, 1, Get(2, 7));
    for (call, mode, expected) in [
        (get, Mode::NoRead, "contract.effect"),
        (get, Mode::Misaligned, "memory.alignment"),
        (get, Mode::Uninit, "memory.uninitialized"),
        (get, Mode::Budget(2), "unresolved.step-budget"),
        (
            Call(2, 1, 1, Put(2, 5, 7)),
            Mode::NoWrite,
            "contract.effect",
        ),
        (
            Call(2, 1, 1, Collect(1, 3, 1)),
            Mode::NoWrite,
            "contract.effect",
        ),
    ] {
        let mut m = machine(call, b, &[0; 40], mode);
        assert_eq!(m.run_isolated(mode.limit()).unwrap_err().0, expected);
    }
    let mut m = machine(get, &[0; 16], &[0; 16], Mode::Normal);
    assert_eq!(m.run_isolated(LIMIT).unwrap_err().0, "contract.effect");
    let mut m = machine(Call(2, 2, 2, Get(2, 7)), &[0; 72], &[0; 16], Mode::Normal);
    assert_eq!(m.run_isolated(LIMIT).unwrap_err().0, "memory.bounds");
}
