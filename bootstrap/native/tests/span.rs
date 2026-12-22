#![forbid(unsafe_code)]
use trame_native_bootstrap::{Fault, Machine, Region, dense_graph, fenwick};
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Op, Term, Value},
};
#[path = "../lower.rs"]
mod lower;

fn generated(m: &Module) -> String {
    let mut s = String::new();
    lower::module(
        &mut s,
        "subject",
        m,
        &trame_graphs_checks::contracts("dense_graph"),
    );
    s
}

#[test]
fn validate_each_store_origin_and_back_edge() {
    let m = Module::decode(trame_graphs_checks::source("dense_graph")).unwrap();
    let code = generated(&m);
    assert_eq!(code.matches("ctx.conditional_or(").count(), 1);
    assert!(!code.contains("ctx.map_span"));
    assert_eq!(code.matches("ctx.bulk_fill(").count(), 1);
    for change in 0..9 {
        let mut m = m.clone();
        for d in &mut m.decls {
            let Decl::Function(f) = d else { continue };
            for b in &mut f.blocks {
                match (change, f.name.as_str(), b.name.as_str()) {
                    (0, "closure", "merge") => b.steps[1].args[1] = Value::Local("j".into()),
                    (1, "closure", "merge") => {
                        let Term::Go(e) = &mut b.term else {
                            unreachable!()
                        };
                        e.args[5] = Value::Local("i".into());
                    }
                    (2, "closure", "merge") => b.steps[0].op = Op::Simple("add".into()),
                    (3, "closure", "inspect") => b.steps[0].args[1] = Value::Local("k".into()),
                    (4, "init", "one") => b.steps[0].args[2] = Value::Local("i".into()),
                    (6, "closure", "merge") => b.steps[0].op = Op::Simple("xor".into()),
                    (7, "closure", "inspect") => b.steps[1].op = Op::Simple("subw".into()),
                    (8, "closure", "inspect") => b.steps[1].op = Op::Simple("sub".into()),
                    (5, "slot", "entry") => b.steps[0].op = Op::Simple("mulw".into()),
                    _ => {}
                }
            }
        }
        let code = generated(&m);
        assert_eq!(code.contains("ctx.conditional_or"), change == 4);
        assert_eq!(
            code.contains("ctx.map_span::<14,10>"),
            matches!(change, 6 | 7)
        );
        assert_eq!(code.contains("ctx.fill_indices("), change == 4);
        assert_eq!(code.contains("ctx.bulk_fill"), !matches!(change, 4 | 5));
    }
}

type State = (Result<(u16,), Fault>, u64, [u8; 40], [u8; 5]);
fn trial<const TRACE: bool>(mode: u8, fill: bool, limit: u64, seed: u8) -> State {
    let mut data = [0u8; 40];
    for (j, b) in data.iter_mut().enumerate() {
        *b = seed.wrapping_add((j as u8).wrapping_mul(13))
    }
    let mut marks = [0; 5];
    let mut other_region = [Region::input(&[0; 40], 8).unwrap()];
    let other = Machine::<false>::new(&mut other_region, 0).unwrap();
    let reg = match mode {
        1 => Region::input(&data, 8),
        2 => Region::owned(&mut data, 4),
        3 => Region::owned(&mut data, 8).unwrap().restrict(0..15, 0..40),
        4 => Region::owned(&mut data, 8).unwrap().restrict(0..40, 0..21),
        5 => Region::owned(&mut data, 8).unwrap().restrict(8..40, 8..40),
        6 => Region::uninitialized_packed(&mut data, &mut marks, 8),
        7 => Region::owned(&mut data, 8).unwrap().restrict(0..0, 0..40),
        _ => Region::owned(&mut data, 8),
    }
    .unwrap();
    let mut regs = [reg];
    let mut vm = Machine::<TRACE>::new(&mut regs, limit).unwrap();
    let p = vm.base(0).unwrap();
    let p = match mode {
        5 => vm.off(p, 8).unwrap(),
        8 => vm.off(p, 1).unwrap(),
        9 => other.base(0).unwrap(),
        _ => p,
    };
    let result = if fill {
        dense_graph::v_init(&mut vm, p, 4)
    } else {
        dense_graph::v_closure(&mut vm, p, 4)
    };
    (result, vm.ticks(), data, marks)
}

#[test]
fn all_fuel_cuts_preserve_effects_and_first_fault() {
    for mode in 0..10 {
        for seed in [0x00, 0x71, 0xff] {
            for fill in [true, false] {
                let (_, end, ..) = trial::<true>(mode, fill, u64::MAX, seed);
                for limit in (0..=end + 1).chain([u64::MAX]) {
                    assert_eq!(
                        trial::<true>(mode, fill, limit, seed),
                        trial::<false>(mode, fill, limit, seed),
                        "mode {mode}, fill {fill}, limit {limit}, seed {seed}"
                    );
                }
            }
        }
    }
}

#[test]
fn enormous_counts_decline_before_mutation_then_fail_at_original_step() {
    fn run<const TRACE: bool>(limit: u64) -> (Result<(u16, u64), Fault>, u64, [u8; 15]) {
        let mut data = [0xa5; 15];
        let mut regs = [Region::owned(&mut data, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regs, limit).unwrap();
        let p = m.base(0).unwrap();
        let result = fenwick::v_clear(&mut m, p, (1u64 << 61) - 1);
        (result, m.ticks(), data)
    }
    for limit in (0..=40).chain([u64::MAX]) {
        assert_eq!(run::<false>(limit), run::<true>(limit));
    }
    let (result, _, bytes) = run::<false>(u64::MAX);
    assert_eq!(result, Err(Fault::Access));
    assert_eq!(&bytes[..8], &[0; 8]);
    assert_eq!(&bytes[8..], &[0xa5; 7]);
}
