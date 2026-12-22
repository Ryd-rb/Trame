use trame_synthesis::repair::partition;
use trame_synthesis::{preflight, synthesize};
use trame_wire::compact::{self, Value, value};
use trame_wire::{Kind, ParsedRecord, parse_record};

fn contract(outputs: Value, ticks: u8) -> ParsedRecord {
    let v = value!({"format":"um.contract/1","profile":"UM16","revision":1,"objective":"partition","input":"u16","outputs":outputs,"maxTicks":ticks,"effects":[]});
    parse_record(Kind::Contract, &compact::to_vec(&v).unwrap()).unwrap()
}
#[test]
fn wide_mathematical_choice_at_last_input_and_zero_split() {
    let p = value!(["lt", ["add", "k", 1], 2]);
    let c = contract(
        value!([["if", p, 91, 17], ["if", p, 0, 0], ["if", p, 0, 0]]),
        16,
    );
    let fail = synthesize(&c, &[]).unwrap_err();
    assert_eq!(fail.input, Some(65535));
    assert_eq!(fail.expected, Some([17, 0, 0]));
    assert_eq!(fail.observed, Some([91, 0, 0]));
    let source = partition(&c).unwrap();
    let candidate = preflight(&c, &source, &[]).unwrap();
    let vm = trame_vm::Program::from_image(candidate.binary()).unwrap();
    assert_eq!(vm.run(0).result, [91, 0, 0]);
    assert_eq!(vm.run(65535).result, [17, 0, 0]);
    assert_eq!(candidate.coverage().paths.len(), 2);
    assert_eq!(candidate.coverage().inputs, 65536);
}
#[test]
fn distinct_nested_predicates_negative_intermediates_and_repeated_values() {
    let a = value!([
        "if",
        ["lt", ["sub", "k", 37], 0],
        ["add", 2, "k"],
        ["sub", "k", 31]
    ]);
    let b = value!([
        "if",
        ["eq", ["mul", "k", "k"], 49],
        91,
        ["if", ["le", 65535, "k"], 8, 1]
    ]);
    let c = contract(
        value!([a, b, ["add", ["if", ["le", "k", 5], "k", 1], 11]]),
        32,
    );
    assert!(synthesize(&c, &[]).is_err());
    let bytes = partition(&c).unwrap();
    assert_eq!(bytes, partition(&c).unwrap());
    let candidate = preflight(&c, &bytes, &[]).unwrap();
    assert_eq!(candidate.coverage().inputs, 65536);
    assert_eq!(candidate.coverage().paths.len(), 6);
    let vm = trame_vm::Program::from_image(candidate.binary()).unwrap();
    assert_eq!(vm.run(7).result, [9, 91, 12]);
    assert_eq!(vm.run(65535).result, [65504, 8, 12]);
}
#[test]
fn reuse_a_dying_operand_after_fourteen_definitions() {
    let mut x = value!("k");
    for i in 1..=9 {
        x = value!(["add", x, i]);
    }
    let x = value!(["sub", x, 45]);
    let c = contract(value!([x, x, "k"]), 21);
    assert!(synthesize(&c, &[]).is_err());
    let bytes = partition(&c).unwrap();
    let ok = preflight(&c, &bytes, &[]).unwrap();
    assert_eq!(ok.coverage().max_ticks, 21);
    let tight = contract(value!([x, x, "k"]), 20);
    assert!(preflight(&tight, &partition(&tight).unwrap(), &[]).is_err());
}
#[test]
fn no_repair_by_erasing_domains_or_using_test_samples() {
    let mut many = value!(0);
    for j in 1..=10 {
        many = value!(["if", ["eq", "k", 2 * j], j, many]);
    }
    let c = contract(value!([many, 0, 1]), 64);
    assert_eq!(partition(&c).unwrap_err(), "partition limit");
    let constant = contract(
        value!([["sub", ["mul", "k", "k"], ["mul", "k", "k"]], "k", 0]),
        1,
    );
    let ok = preflight(&constant, &partition(&constant).unwrap(), &[]).unwrap();
    assert_eq!(ok.coverage().max_ticks, 1);
}
