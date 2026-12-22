use trame_synthesis::*;
use trame_wire::compact::{self, Value, value};
use trame_wire::{Kind, ParsedRecord, parse_record};
fn contract(outputs: Value, ticks: u8) -> ParsedRecord {
    parse_record(Kind::Contract,&compact::to_vec(&value!({"format":"um.contract/1","profile":"UM16","revision":1,"objective":"synthetic","input":"u16","outputs":outputs,"maxTicks":ticks,"effects":[]})).unwrap()).unwrap()
}
fn piece(predicate: Value, yes: [Value; 3], no: [Value; 3]) -> Value {
    value!([
        ["if", predicate, yes[0], no[0]],
        ["if", predicate, yes[1], no[1]],
        ["if", predicate, yes[2], no[2]]
    ])
}
#[test]
fn novel_piecewise_full_domain_and_dominance() {
    let c = contract(
        piece(
            value!(["le", "k", 701]),
            [value!(["sub", 701, "k"]), value!("k"), value!(9)],
            [value!("k"), value!(0), value!(23)],
        ),
        64,
    );
    let a = synthesize(
        &c,
        &[
            Regression {
                input: 701,
                expected: [0, 701, 9],
            },
            Regression {
                input: 702,
                expected: [702, 0, 23],
            },
        ],
    )
    .unwrap();
    assert_eq!(a.coverage().inputs, 65536);
    assert_eq!(a.coverage().paths.len(), 2);
    assert_eq!(
        a.coverage().paths.values().map(|h| h.count).sum::<u32>(),
        65536
    );
    assert!(a.coverage().paths.values().any(|h| h.count == 702));
    let vm = trame_vm::Program::from_image(a.binary()).unwrap();
    assert_eq!(vm.run(65535).result, [65535, 0, 23]);
    assert_eq!(a.source(), synthesize(&c, &[]).unwrap().source());
    vm.verify_replay(a.stream()).unwrap();
    assert_eq!(a.contract(), &c.artifact("contract").unwrap());
}
#[test]
fn normative_square_and_singleton_equality() {
    let c = contract(
        piece(
            value!(["lt", "k", 256]),
            [
                value!(["mul", "k", "k"]),
                value!(["sub", 255, "k"]),
                value!(0),
            ],
            [value!(65535), value!(0), value!(1)],
        ),
        64,
    );
    let a = synthesize(&c, &[]).unwrap();
    assert!(a.coverage().paths.values().any(|h| h.count == 256));
    let c = contract(
        piece(
            value!(["eq", "k", 40017]),
            [value!(5), value!("k"), value!(11)],
            [value!(13), value!("k"), value!(17)],
        ),
        64,
    );
    let a = synthesize(&c, &[]).unwrap();
    assert!(
        a.coverage()
            .paths
            .values()
            .any(|h| h.count == 1 && h.first == 40017)
    );
}
#[test]
fn a71_has_exact_failing_observable_not_branch_count() {
    let c = contract(
        piece(
            value!(["lt", ["add", "k", 1], 2]),
            [value!(91), value!(0), value!(0)],
            [value!(17), value!(0), value!(0)],
        ),
        64,
    );
    let f = synthesize(&c, &[]).unwrap_err();
    assert_eq!(f.code, "contract.result");
    assert_eq!(f.input, Some(65535));
    assert_eq!(f.expected, Some([17, 0, 0]));
    assert_eq!(f.observed, Some([91, 0, 0]));
    assert!(f.pc.is_some());
    let subject = f.subject.unwrap();
    assert_eq!(subject.contract, c.artifact("contract").unwrap());
    assert_eq!(
        trame_vm::Program::from_source(&subject.source)
            .unwrap()
            .run(65535)
            .result,
        [91, 0, 0]
    );
}

#[test]
fn maximum_register_pool_is_reused_only_across_exclusive_arms() {
    let mut yes = value!("k");
    let mut no = value!("k");
    for n in 1..=4 {
        yes = value!(["sub", ["add", yes, n], n]);
    }
    for n in 5..=8 {
        no = value!(["sub", ["add", no, n], n]);
    }
    let c = contract(
        piece(
            value!(["lt", "k", 1000]),
            [yes, value!(0), value!(0)],
            [no, value!(0), value!(0)],
        ),
        64,
    );
    let candidate = synthesize(&c, &[]).unwrap();
    assert_eq!(candidate.coverage().max_ticks, 16);
    assert_eq!(candidate.coverage().paths.len(), 2);
}
#[test]
fn wide_and_negative_cancellation_cse_and_zero() {
    let term = value!(["sub", ["add", "k", 65535], 65535]);
    let c = contract(value!([term, term, ["add", ["sub", 0, "k"], "k"]]), 64);
    let a = synthesize(&c, &[]).unwrap();
    let vm = trame_vm::Program::from_source(a.source()).unwrap();
    assert_eq!(vm.run(65535).result, [65535, 65535, 0]);
    assert!(vm.instructions().len() < 12);
    let zero = synthesize(&contract(value!([0, 0, 0]), 1), &[]).unwrap();
    assert_eq!(zero.coverage().max_ticks, 1);
}
#[test]
fn dead_arm_requires_fresh_verified_repair() {
    let c = contract(
        piece(
            value!(["lt", "k", 0]),
            [value!(5), value!(6), value!(7)],
            [value!("k"), value!(0), value!(1)],
        ),
        64,
    );
    let failure = synthesize(&c, &[]).unwrap_err();
    assert_eq!(failure.code, "coverage.dead");
    let repair = compact::to_vec(
        &value!({"format":"um.program/1","profile":"UM16","code":[["const",1,1],["ret",0,15,1]]}),
    )
    .unwrap();
    let passed = preflight(&c, &repair, &[]).unwrap();
    assert_eq!(passed.coverage().paths.len(), 1);
    assert_eq!(passed.contract(), &c.artifact("contract").unwrap());
    let mut broken: Value = parse_record(Kind::Program, &repair)
        .unwrap()
        .value()
        .clone();
    broken["code"][0][2] = value!(2);
    assert!(preflight(&c, &compact::to_vec(&broken).unwrap(), &[]).is_err());
}
#[test]
fn limits_ticks_unsupported_and_regression_integrity() {
    let mut sum = value!("k");
    for n in 1..=15 {
        sum = value!(["sub", ["add", sum, n], n]);
    }
    let c = contract(value!([sum, 0, 0]), 64);
    assert_eq!(synthesize(&c, &[]).unwrap_err().code, "synthesis.resources");
    let c = contract(value!(["k", 1, 2]), 1);
    assert_eq!(synthesize(&c, &[]).unwrap_err().code, "ticks.exceeded");
    let c = contract(value!([["if", ["eq", "k", 0], 0, 1], 0, 0]), 64);
    assert_eq!(
        synthesize(&c, &[]).unwrap_err().code,
        "synthesis.unsupported"
    );
    let c = contract(value!(["k", 0, 0]), 64);
    let control = Regression {
        input: 65535,
        expected: [0, 0, 0],
    };
    let f = synthesize(&c, &[control]).unwrap_err();
    assert_eq!(f.code, "regression.contract");
    assert_eq!(f.input, Some(65535));
    assert!(parse_regressions(br#"!1 [(input 0 expected [0 0 0] waive +)]"#).is_err());
    assert!(parse_regressions(br#"!1 [(input 65536 expected [0 0 0])]"#).is_err());
    assert!(parse_regressions(br#"!1 [(input 0 input 1 expected [0 0 0])]"#).is_err());
}
#[test]
fn candidate_preflight_checks_dead_words_and_equal_destination_labels() {
    let c = contract(value!(["k", 0, 0]), 64);
    for code in [
        value!([["ret", 0, 15, 15], ["const", 16, 1]]),
        value!([["br0", 15, 1], ["ret", 0, 15, 15]]),
        value!([["jmp", 2], ["ret", 0, 15, 15], ["ret", 0, 15, 15]]),
    ] {
        let source =
            compact::to_vec(&value!({"format":"um.program/1","profile":"UM16","code":code}))
                .unwrap();
        assert!(preflight(&c, &source, &[]).is_err());
    }
}

#[test]
fn ordered_regressions_preserve_first_known_witness() {
    let c = contract(value!(["k", 0, 0]), 64);
    let source = compact::to_vec(
        &value!({"format":"um.program/1","profile":"UM16","code":[["ret",15,15,15]]}),
    )
    .unwrap();
    let controls = [
        Regression {
            input: 2,
            expected: [2, 0, 0],
        },
        Regression {
            input: 1,
            expected: [1, 0, 0],
        },
    ];
    let f = preflight(&c, &source, &controls).unwrap_err();
    assert_eq!(f.code, "regression.result");
    assert_eq!(f.input, Some(2));
    assert!(f.subject.is_some());
}

#[test]
fn public_compact_vector_cross_check_has_no_live_authority() {
    let contract = parse_record(
        Kind::Contract,
        include_bytes!("../../wire/vectors/contract.trc"),
    )
    .unwrap();
    let source = include_bytes!("../../wire/vectors/split.trame");
    let typed = parse_record(Kind::Program, source).unwrap();
    assert!(matches!(typed.record(), trame_wire::Record::Program(_)));
    let candidate = preflight(&contract, source, &[]).unwrap();
    assert_eq!(candidate.source(), source);
    let expected: Value =
        compact::from_slice(include_bytes!("../../wire/vectors/expected.trc")).unwrap();
    let hex = candidate
        .binary()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert_eq!(hex, expected["binaryHex"].as_str().unwrap());
    assert_eq!(candidate.coverage().inputs, 65536);
}
