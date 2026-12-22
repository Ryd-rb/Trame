//! Public UM16 byte tuples, independent of any optimizing compiler.
#![forbid(unsafe_code)]
use trame_isa_models::source::Program;

fn model(instructions: &[[u8; 4]]) -> Program {
    let mut image = b"UM16\x01\0".to_vec();
    image.extend_from_slice(&(instructions.len() as u16).to_le_bytes());
    image.extend_from_slice(instructions.as_flattened());
    Program::decode(&image).unwrap()
}

#[test]
fn wrapped_result_aliases_and_every_shift_distance() {
    for shift in 0..16 {
        let [lo, hi] = (1u16 << shift).to_le_bytes();
        let k = [1, 1, lo, hi];
        let ret = [18, 0, 1, 0];
        let mul = model(&[k, [12, 0, 0, 1], ret]);
        let shl = model(&[k, [11, 0, 0, shift as u8], ret]);
        for input in 0..=u16::MAX {
            let trace = mul.lockstep(&shl, input).unwrap();
            assert_eq!(trace.outputs, [input << shift, 1 << shift, input << shift]);
            assert_eq!(trace.steps, [(0, 0), (1, 0), (2, 4)]);
            assert_eq!(trace, shl.run(input));
            assert_eq!(trace, mul.run(input));
        }
    }
}

#[test]
fn never_hide_an_overwritten_or_dead_register() {
    let before = model(&[[1, 4, 0, 0], [1, 4, 9, 0], [18, 0, 4, 0]]);
    let after = model(&[[2, 4, 0, 0], [1, 4, 9, 0], [18, 0, 4, 0]]);
    before.lockstep(&after, 0).unwrap();
    assert_eq!(before.run(1), after.run(1));
    let err = before.lockstep(&after, 1).unwrap_err();
    assert_eq!(
        (err.code, err.input, err.offset),
        ("source-state", Some(1), Some(0))
    );
    assert_eq!(err.detail, "tick 1 r4 expected 0, found 1");
}

#[test]
fn control_decisions_labels_and_time_are_observable() {
    let ret = [18, 0, 1, 2];
    let yes = model(&[[16, 0, 1, 0], ret]);
    let other = model(&[[16, 1, 1, 0], ret]);
    yes.lockstep(&other, 0).unwrap();
    // Same successor, same final triple, distinct decision.
    let bad = yes.lockstep(&other, 1).unwrap_err();
    assert_eq!(
        (bad.code, bad.input, bad.offset),
        ("source-control", Some(1), Some(0))
    );
    let direct = model(&[ret]);
    let same_value = model(&[[18, 0, 2, 1]]);
    assert_eq!(direct.run(4), same_value.run(4));
    let padded = model(&[[2, 0, 0, 0], ret]);
    for right in [&same_value, &padded] {
        assert_eq!(
            direct.lockstep(right, 4).unwrap_err().code,
            "source-control"
        );
    }
    let short = model(&[[17, 0, 1, 0], ret]);
    let long = model(&[[17, 0, 2, 0], ret, ret]);
    assert_eq!(short.lockstep(&long, 4).unwrap_err().offset, Some(0));
    // Unexecuted suffixes are still an obligation of the inventory gate.
    direct.lockstep(&model(&[ret, ret]), 1).unwrap();
}

#[test]
fn compare_every_nonbranch_operation_on_an_alias() {
    for op in 1..=13 {
        let c = if op == 2 { 0 } else { 1 };
        let m = model(&[[1, 1, 1, 0], [op, 0, 0, c], [18, 0, 0, 1]]);
        for i in [0, 1, 2, 32767, 32768, 65534, 65535] {
            assert_eq!(m.lockstep(&m, i).unwrap(), m.run(i));
        }
    }
}
