use num_bigint::BigInt;
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module, Type,
    arithmetic::{Int, binary, shift},
    ir::*,
    machine::*,
    transport,
};
use trame_wire::compact::{Value, value};
const PUT: &[u8] = include_bytes!("../../../../../../implementation/wire/vectors/put.trame");
const VECTORS: &[u8] = include_bytes!("../fixtures/traces.trc");
fn registry() -> Contracts {
    BTreeMap::from([(
        "put_contract".into(),
        Contract {
            inputs: vec![Type::Ptr, Type::integer("u64"), Type::integer("u8")],
            outputs: vec![Type::integer("u16")],
            ..Contract::default()
        },
    )])
}
fn mutated(f: impl FnOnce(&mut Value)) -> Module {
    let mut j: Value = trame_wire::compact::from_slice(PUT).unwrap();
    f(&mut j);
    Module::decode(&trame_wire::compact::to_vec(&j).unwrap()).unwrap()
}
fn machine(m: Module, i: u64, x: u8) -> Machine {
    Machine::new(
        m,
        &registry(),
        vec![
            Data::Ptr(Pointer {
                allocation: 1,
                offset: 0,
            }),
            Data::integer("u64", i).unwrap(),
            Data::integer("u8", x).unwrap(),
        ],
        BTreeMap::from([(1, Allocation::owned(vec![0xa5; 2048], true, 1, 0).unwrap())]),
        Effects {
            reads: vec![],
            writes: vec![Range {
                allocation: 1,
                start: 0,
                end: 2048,
            }],
        },
    )
    .unwrap()
}
fn stores(m: &Machine) -> Vec<&Event> {
    m.trace()
        .iter()
        .filter(|e| matches!(e.effect, Effect::Store(..)))
        .collect()
}
#[test]
fn put_all_indices_and_byte_values() {
    let module = Module::decode(PUT).unwrap();
    module.validate(&registry()).unwrap();
    for i in 0..2048 {
        let mut m = machine(module.clone(), i, (i % 256) as u8);
        m.run_isolated(6).unwrap();
        assert_eq!(m.tick(), 6);
        let s = stores(&m);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].tick, 5);
        assert_eq!(
            m.allocation(1).unwrap().bytes()[i as usize],
            (i % 256) as u8
        );
        assert_eq!(m.result(0).unwrap(), [Data::integer("u16", 0).unwrap()]);
    }
    for i in [0, 2047, 2048, u64::MAX] {
        for x in 0..=255 {
            let mut m = machine(module.clone(), i, x);
            m.run_isolated(6).unwrap();
            assert_eq!(stores(&m).len(), usize::from(i < 2048));
            assert_eq!(m.tick(), if i < 2048 { 6 } else { 3 });
        }
    }
}
#[test]
fn frozen_vectors_exact_sites_ticks_and_effects() {
    let v: Value = trame_wire::compact::from_slice(VECTORS).unwrap();
    for row in v["vectors"].as_array().unwrap() {
        let i = row[0].as_str().unwrap().parse().unwrap();
        let x = row[1].as_str().unwrap().parse().unwrap();
        let mut m = machine(Module::decode(PUT).unwrap(), i, x);
        m.run_isolated(6).unwrap();
        let names: Vec<_> = m.trace().iter().map(|e| e.site.as_str()).collect();
        let key = if i < 2048 {
            "successSites"
        } else {
            "invalidSites"
        };
        assert_eq!(
            names,
            v[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|j| j.as_str().unwrap())
                .collect::<Vec<_>>()
        );
        let events = m
            .trace()
            .iter()
            .filter_map(|e| match &e.effect {
                Effect::Branch(b) => Some(value!([e.tick.to_string(), "if", b])),
                Effect::Store(p, bytes) => Some(value!([
                    e.tick.to_string(),
                    "store",
                    "A",
                    p.offset.to_string(),
                    bytes.len().to_string(),
                    format!("{:02x}", bytes[0])
                ])),
                Effect::Exit(v) => {
                    let Data::Int(_, n) = &v[0] else { panic!() };
                    Some(value!([e.tick.to_string(), "exit", n.to_string()]))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(events, *row[2].as_array().unwrap());
    }
}
#[test]
fn inclusive_mutation_at_one_past_rejected_without_committing() {
    let module = mutated(|j| j["decls"][0][5][0][2][0][2][0] = value!("le"));
    let mut m = machine(module, 2048, 17);
    assert_eq!(m.run_isolated(10).unwrap_err().0, "memory.bounds");
    assert_eq!(m.tick(), 4);
    assert!(stores(&m).is_empty());
    assert_eq!(m.allocation(1).unwrap().bytes(), vec![0xa5; 2048]);
    let mut valid = machine(Module::decode(PUT).unwrap(), 2048, 17);
    valid.run_isolated(6).unwrap();
    assert_eq!(valid.tick(), 3);
    assert_eq!(valid.result(0).unwrap(), [Data::integer("u16", 1).unwrap()]);
}
#[test]
fn split_positions_not_store_indices_and_original_wide_input() {
    let m = machine(Module::decode(PUT).unwrap(), 0, 0);
    let p = Pointer {
        allocation: 1,
        offset: 0,
    };
    assert_eq!(m.split_position(&p, &2048.into()).unwrap(), 2048);
    for k in [2049u64, 4097, u64::MAX] {
        assert_eq!(
            m.split_position(&p, &k.into()).unwrap_err().0,
            "InvalidSplit"
        );
    }
    assert!(m.split_position(&p, &(-1).into()).is_err());
}
#[test]
fn same_byte_stores_remain_observable() {
    let mut m = machine(Module::decode(PUT).unwrap(), 7, 0xa5);
    m.run_isolated(6).unwrap();
    assert_eq!(m.allocation(1).unwrap().bytes(), vec![0xa5; 2048]);
    assert_eq!(stores(&m).len(), 1);
}
#[test]
fn error_write_restore_is_effect_violation() {
    let mut m = machine(Module::decode(PUT).unwrap(), 2049, 18);
    m.run_isolated(6).unwrap();
    let expected = m.trace().to_vec();
    let mut changed = expected.clone();
    changed.insert(
        2,
        Event {
            tick: 3,
            actor: 0,
            function: "put".into(),
            site: "bad-store".into(),
            effect: Effect::Store(
                Pointer {
                    allocation: 1,
                    offset: 0,
                },
                vec![0xa5],
            ),
        },
    );
    let d = first_difference(&expected, &changed).unwrap();
    assert_eq!(d.index, 2);
    assert!(matches!(d.observed.unwrap().effect, Effect::Store(..)));
}
#[test]
fn ordered_io_first_difference() {
    let a = Event {
        tick: 1,
        actor: 0,
        function: "f".into(),
        site: "command".into(),
        effect: Effect::Io("A".into(), vec![]),
    };
    let b = Event {
        effect: Effect::Io("B".into(), vec![]),
        ..a.clone()
    };
    let d = first_difference(&[a.clone(), b.clone()], &[b, a]).unwrap();
    assert_eq!(d.index, 0);
    assert!(d.expected.is_some());
    assert!(first_difference(&[], &[]).is_none());
}
#[test]
fn strict_transport_controls() {
    for bytes in [
        br#"{"format":null,"\u0066ormat":null}"#.as_slice(),
        b"{} {}",
        b"\xef\xbb\xbf!s1 ()",
        br#"!s1 (x '\u{d800}')"#,
        b"!s1 (x 18446744073709551616)",
        b"!s1 (x 1.0)",
        br#"!s1 (name A 'n\u{61}me' B)"#,
        br#"!s1 (decls [(x ~ '\u{78}' +)])"#,
        b"!s1 () ()",
        b"!s1 (x [a,b])",
        b"!s1 (x [a+]) suffix",
        b"!s2 ()",
        b"!s1 (format trame.systems/1)",
        b"!s1 (profile UM-S)",
        b"!s1 []",
    ] {
        assert!(transport::systems(bytes).is_err(), "{bytes:?}");
    }
    assert!(transport::systems(&[0xff]).is_err());
    let deep = format!("!s1 (x {}~{})", "[".repeat(128), "]".repeat(128));
    assert_eq!(
        transport::systems(deep.as_bytes()).unwrap_err().0,
        "unsupported.transport-depth"
    );
    assert!(transport::record(b"!1 (nullable ~ bool + integer 1 text '1')").is_ok());
    let depth128 = format!("!1 {}~{}", "[".repeat(128), "]".repeat(128));
    assert!(transport::record(depth128.as_bytes()).is_ok());
    let depth129 = format!("!1 {}~{}", "[".repeat(129), "]".repeat(129));
    assert!(transport::record(depth129.as_bytes()).is_err());
}

#[test]
fn exact_integer_grammar_and_arithmetic() {
    for tag in ["u08", "i0256", "u0", "u256", "i128x"] {
        assert!(Int::parse(tag).is_none());
    }
    let t = Int::parse("u64").unwrap();
    for s in [
        "00",
        "+1",
        "-0",
        "1e3",
        "1.0",
        " 1",
        "-1",
        "18446744073709551616",
    ] {
        assert!(t.decimal(s).is_err(), "{s}");
    }
    assert_eq!(
        t.decimal("9007199254740993").unwrap().to_string(),
        "9007199254740993"
    );
    for name in [
        "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128",
    ] {
        let t = Int::parse(name).unwrap();
        assert!(binary("add", t, &t.max(), &1.into()).is_err());
        assert!(binary("sub", t, &t.min(), &1.into()).is_err());
        assert_eq!(binary("addw", t, &t.max(), &1.into()).unwrap(), t.min());
        assert_eq!(binary("subw", t, &t.min(), &1.into()).unwrap(), t.max());
        assert!(binary("div", t, &1.into(), &0.into()).is_err());
        assert!(shift("shl", t, &1.into(), &BigInt::from(t.width)).is_err());
    }
    let t = Int::parse("i128").unwrap();
    assert!(binary("rem", t, &t.min(), &(-1).into()).is_err());
    assert_eq!(
        binary("div", t, &(-7).into(), &3.into()).unwrap(),
        (-2).into()
    );
    assert_eq!(
        binary("rem", t, &(-7).into(), &3.into()).unwrap(),
        (-1).into()
    );
    assert_eq!(shift("lsr", t, &(-1).into(), &1.into()).unwrap(), t.max());
}
#[test]
fn abi_layout_padding_bool_and_overflow() {
    let l = Layout::Record(vec![
        ("a".into(), Layout::Scalar(Type::integer("u8"))),
        ("b".into(), Layout::Scalar(Type::integer("u32"))),
    ]);
    assert_eq!(
        l.abi().unwrap(),
        Abi {
            size: 8,
            align: 4,
            fields: vec![0, 4]
        }
    );
    l.check_image(&[1, 0, 0, 0, 2, 0, 0, 0]).unwrap();
    assert!(l.check_image(&[1, 1, 0, 0, 2, 0, 0, 0]).is_err());
    assert!(Layout::Scalar(Type::Bool).check_image(&[2]).is_err());
    assert!(
        Layout::Array(u64::MAX, Box::new(Layout::Scalar(Type::integer("u16"))))
            .abi()
            .is_err()
    );
    assert!(Layout::Record(vec![]).abi().is_err());
}
#[test]
fn edge_type_arity_unreachable_and_local_checks() {
    let changes: [fn(&mut Value); 8] = [
        |j| j["decls"][0][5][0][3][3][1] = value!(["p", "i"]),
        |j| j["decls"][0][5][0][3][4][1] = value!(["p"]),
        |j| j["decls"][0][5][1][2][0][3] = value!(["undefined"]),
        |j| j["decls"][0][5][0][2][0][1][0][0] = value!("i"),
        |j| j["decls"][0][5][2][3][2] = value!([["u8", "1"]]),
        |j| j["decls"][0][5][1][0] = value!("start"),
        |j| j["decls"][0][5][2][3][0] = value!("check"),
        |j| j["decls"][0][5][0][3][2] = value!("i"),
    ];
    for f in changes {
        assert!(mutated(f).validate(&registry()).is_err());
    }
}
fn tiny(decls: Value, entry: &str) -> Module {
    Module::decode(
        &trame_wire::compact::to_vec(
            &value!({"format":FORMAT,"profile":PROFILE,"name":"M","entry":entry,"decls":decls}),
        )
        .unwrap(),
    )
    .unwrap()
}
#[test]
fn linear_moves_and_both_alternative_arms() {
    let make = |args: Value| {
        tiny(
            value!([[
                "fn",
                "f",
                [["tx", []]],
                [],
                "c",
                [[
                    "a",
                    [["t", ["tx", []]]],
                    [["p", [], ["post"], args]],
                    ["r", "ret", []]
                ]]
            ]]),
            "f",
        )
    };
    let c = BTreeMap::from([(
        "c".into(),
        Contract {
            inputs: vec![Type::Tx(vec![])],
            ..Contract::default()
        },
    )]);
    make(value!(["t"])).validate(&c).unwrap();
    assert!(make(value!([])).validate(&c).is_err());
    let module = tiny(
        value!([[
            "fn",
            "f",
            [["tx", []]],
            [],
            "c",
            [[
                "a",
                [["t", ["tx", []]]],
                [["p", [], ["post"], ["t"]], ["q", [], ["post"], ["t"]]],
                ["r", "ret", []]
            ]]
        ]]),
        "f",
    );
    assert!(
        module
            .validate(&c)
            .unwrap_err()
            .0
            .contains("use-after-move")
    );
}
#[test]
fn call_continuations_and_simultaneous_edges() {
    let module = tiny(
        value!([
            [
                "fn",
                "f",
                [],
                ["u8"],
                "f_c",
                [[
                    "a",
                    [],
                    [[
                        "c",
                        [["x", "u8"]],
                        ["call", "g"],
                        [["u8", "7"], ["u8", "9"]]
                    ]],
                    ["r", "ret", ["x"]]
                ]]
            ],
            [
                "fn",
                "g",
                ["u8", "u8"],
                ["u8"],
                "g_c",
                [
                    [
                        "a",
                        [["x", "u8"], ["y", "u8"]],
                        [],
                        ["swap", "go", ["b", ["y", "x"]]]
                    ],
                    ["b", [["x", "u8"], ["y", "u8"]], [], ["r", "ret", ["x"]]]
                ]
            ]
        ]),
        "f",
    );
    let c = BTreeMap::from([
        (
            "f_c".into(),
            Contract {
                outputs: vec![Type::integer("u8")],
                ..Contract::default()
            },
        ),
        (
            "g_c".into(),
            Contract {
                inputs: vec![Type::integer("u8"); 2],
                outputs: vec![Type::integer("u8")],
                ..Contract::default()
            },
        ),
    ]);
    let mut m = Machine::new(module, &c, vec![], BTreeMap::new(), Effects::default()).unwrap();
    m.run_isolated(5).unwrap();
    assert_eq!(m.result(0).unwrap(), [Data::integer("u8", 9).unwrap()]);
    assert_eq!(m.tick(), 4);
}
#[test]
fn unsupported_services_fail_explicitly() {
    let module = tiny(
        value!([[
            "fn",
            "f",
            [],
            ["ptr"],
            "c",
            [[
                "a",
                [],
                [["s", [["p", "ptr"]], ["stack", "8"], [["u64", "16"]]]],
                ["r", "ret", ["p"]]
            ]]
        ]]),
        "f",
    );
    let c = BTreeMap::from([(
        "c".into(),
        Contract {
            outputs: vec![Type::Ptr],
            ..Contract::default()
        },
    )]);
    let mut m = Machine::new(module, &c, vec![], BTreeMap::new(), Effects::default()).unwrap();
    assert!(m.step(0).unwrap_err().0.starts_with("unsupported."));
    assert_eq!(m.tick(), 0);
}
#[test]
fn grants_do_not_follow_copied_pointers() {
    let a = Allocation::owned(vec![0; 2048], true, 1, 99).unwrap();
    assert!(
        Machine::new(
            Module::decode(PUT).unwrap(),
            &registry(),
            vec![
                Data::Ptr(Pointer {
                    allocation: 1,
                    offset: 0
                }),
                Data::integer("u64", 0).unwrap(),
                Data::integer("u8", 1).unwrap()
            ],
            BTreeMap::from([(1, a)]),
            Effects::default()
        )
        .is_err()
    );
    let mut m = machine(Module::decode(PUT).unwrap(), 0, 1);
    m.run_isolated(6).unwrap();
    assert!(
        m.transfer(
            0,
            0,
            &Pointer {
                allocation: 1,
                offset: 0
            },
            1
        )
        .unwrap_err()
        .0
        .starts_with("unsupported.")
    );
}
#[test]
fn shares_are_exact_and_canonical() {
    Share::new(1.into(), 1).unwrap();
    Share::new(0.into(), 0).unwrap();
    for (n, e) in [(2, 1), (0, 1), (3, 1), (-1, 0)] {
        assert!(Share::new(n.into(), e).is_err());
    }
}

#[test]
fn contract_replay_rejects_error_path_write_even_when_bytes_match() {
    let m = mutated(|j| {
        // Carry the pointer explicitly to the error block, then store its existing byte.
        j["decls"][0][5][0][3][4][1] = value!(["p"]);
        j["decls"][0][5][2][1] = value!([["p", "ptr"]]);
        j["decls"][0][5][2][2] = value!([["badwrite", [], ["store", "u8"], ["p", ["u8", "165"]]]]);
    });
    // Test the actual changed executable, with write effects instantiated for invalid i.
    let mut source: Value = trame_wire::compact::from_slice(PUT).unwrap();
    source["decls"][0][5][0][3][4][1] = value!(["p"]);
    source["decls"][0][5][2][1] = value!([["p", "ptr"]]);
    source["decls"][0][5][2][2] = value!([["badwrite", [], ["store", "u8"], ["p", ["u8", "165"]]]]);
    m.validate(&registry()).unwrap();
    let error = trame_systems_ir_provisional::put::replay(
        &trame_wire::compact::to_vec(&source).unwrap(),
        2049,
        18,
        vec![0xa5; 2048],
    )
    .err()
    .unwrap();
    assert_eq!(error.0, "contract.effect");
    for (i, x) in [(0, 0), (2047, 255), (2048, 17), (4097, 19), (u64::MAX, 128)] {
        trame_systems_ir_provisional::put::replay(PUT, i, x, vec![0x33; 2048]).unwrap();
    }
}

#[test]
fn concurrent_tasks_keep_their_own_call_continuations() {
    let module = tiny(
        value!([
            [
                "fn",
                "f",
                [],
                ["u8", "u8"],
                "f_c",
                [[
                    "a",
                    [],
                    [
                        ["spawn", [["task", ["task", ["u8"]]]], ["spawn", "g"], []],
                        ["call", [["own", "u8"]], ["call", "h"], [["u8", "7"]]],
                        ["join", [["child", "u8"]], ["join"], ["task"]]
                    ],
                    ["ret", "ret", ["own", "child"]]
                ]]
            ],
            [
                "fn",
                "g",
                [],
                ["u8"],
                "g_c",
                [[
                    "a",
                    [],
                    [["call", [["v", "u8"]], ["call", "h"], [["u8", "9"]]]],
                    ["ret", "ret", ["v"]]
                ]]
            ],
            [
                "fn",
                "h",
                ["u8"],
                ["u8"],
                "h_c",
                [["a", [["v", "u8"]], [], ["ret", "ret", ["v"]]]]
            ]
        ]),
        "f",
    );
    let c = BTreeMap::from([
        (
            "f_c".into(),
            Contract {
                outputs: vec![Type::integer("u8"); 2],
                ..Contract::default()
            },
        ),
        (
            "g_c".into(),
            Contract {
                outputs: vec![Type::integer("u8")],
                ..Contract::default()
            },
        ),
        (
            "h_c".into(),
            Contract {
                inputs: vec![Type::integer("u8")],
                outputs: vec![Type::integer("u8")],
                ..Contract::default()
            },
        ),
    ]);
    let mut m = Machine::new(module, &c, vec![], BTreeMap::new(), Effects::default()).unwrap();
    for actor in [0, 1, 0, 1, 0, 1, 0, 0] {
        m.step(actor).unwrap();
    }
    assert_eq!(
        m.result(0).unwrap(),
        [
            Data::integer("u8", 7).unwrap(),
            Data::integer("u8", 9).unwrap()
        ]
    );
    assert_eq!(m.tick(), 8);
    assert_eq!(
        m.trace()
            .iter()
            .filter(|e| matches!(e.effect, Effect::Return(_)))
            .count(),
        2
    );
}

#[test]
fn unauthorized_effect_and_uninitialized_load_fail_before_mutation() {
    let mut m = Machine::new(
        Module::decode(PUT).unwrap(),
        &registry(),
        vec![
            Data::Ptr(Pointer {
                allocation: 1,
                offset: 0,
            }),
            Data::integer("u64", 0).unwrap(),
            Data::integer("u8", 5).unwrap(),
        ],
        BTreeMap::from([(1, Allocation::owned(vec![0xa5; 2048], true, 1, 0).unwrap())]),
        Effects::default(),
    )
    .unwrap();
    assert_eq!(m.run_isolated(6).unwrap_err().0, "contract.effect");
    assert_eq!(m.tick(), 4);
    assert_eq!(m.allocation(1).unwrap().bytes(), vec![0xa5; 2048]);
    let module = tiny(
        value!([[
            "fn",
            "f",
            ["ptr"],
            ["u8"],
            "c",
            [[
                "a",
                [["p", "ptr"]],
                [["load", [["v", "u8"]], ["load", "u8"], ["p"]]],
                ["ret", "ret", ["v"]]
            ]]
        ]]),
        "f",
    );
    let c = BTreeMap::from([(
        "c".into(),
        Contract {
            inputs: vec![Type::Ptr],
            outputs: vec![Type::integer("u8")],
            ..Contract::default()
        },
    )]);
    let mut m = Machine::new(
        module,
        &c,
        vec![Data::Ptr(Pointer {
            allocation: 1,
            offset: 0,
        })],
        BTreeMap::from([(1, Allocation::owned(vec![0], false, 1, 0).unwrap())]),
        Effects {
            reads: vec![Range {
                allocation: 1,
                start: 0,
                end: 1,
            }],
            writes: vec![],
        },
    )
    .unwrap();
    assert_eq!(m.step(0).unwrap_err().0, "memory.uninitialized");
    assert_eq!(m.tick(), 0);
}

#[test]
fn malformed_unreachable_opcode_and_unknown_fields_are_rejected() {
    let mut j: Value = trame_wire::compact::from_slice(PUT).unwrap();
    j["decls"][0][5][2][2] = value!([["unknown", [], ["escape"], []]]);
    assert!(Module::decode(&trame_wire::compact::to_vec(&j).unwrap()).is_err());
    j = trame_wire::compact::from_slice(PUT).unwrap();
    j["extra"] = value!(true);
    assert!(Module::decode(&trame_wire::compact::to_vec(&j).unwrap()).is_err());
}

#[test]
fn alternatives_clone_linear_availability_but_each_edge_is_checked() {
    let mut source = value!({"format":FORMAT,"profile":PROFILE,"name":"M","entry":"f","decls":[
        ["fn","f",["bool",["tx",[]]],[],"c",[
            ["a",[["c","bool"],["t",["tx",[]]]],[],["branch","if","c",["b",["t"]],["b",["t"]]]],
            ["b",[["t",["tx",[]]]],[["post",[],["post"],["t"]]],["ret","ret",[]]]
        ]]
    ]});
    let c = BTreeMap::from([(
        "c".into(),
        Contract {
            inputs: vec![Type::Bool, Type::Tx(vec![])],
            ..Contract::default()
        },
    )]);
    Module::decode(&trame_wire::compact::to_vec(&source).unwrap())
        .unwrap()
        .validate(&c)
        .unwrap();
    source["decls"][0][5][0][3][4][1] = value!([]);
    assert!(
        Module::decode(&trame_wire::compact::to_vec(&source).unwrap())
            .unwrap()
            .validate(&c)
            .is_err()
    );
}

#[test]
fn compact_source_and_record_roles_do_not_mix() {
    assert!(PUT.starts_with(b"!s1 "));
    let source = trame_wire::compact::parse(PUT).unwrap();
    assert_eq!(transport::systems(PUT).unwrap(), source);
    assert!(transport::record(PUT).is_err());
    let body = &PUT[4..];
    let ordinary = [b"!1 ".as_slice(), body].concat();
    assert!(transport::record(&ordinary).is_ok());
    assert!(Module::decode(&ordinary).is_err());
    let web = [b"!w1 ".as_slice(), body].concat();
    assert!(Module::decode(&web).is_err());
    assert!(
        Module::decode(include_bytes!(
            "../../../../../../design/examples/systems/put.trame"
        ))
        .is_err()
    );
    let alternate = String::from_utf8(PUT.to_vec())
        .unwrap()
        .replace("name Buffer", "'n\\u{61}me' Buffer");
    let module = Module::decode(alternate.as_bytes()).unwrap();
    module.validate(&registry()).unwrap();
    assert_eq!(module.name, "Buffer");
    assert_eq!(source["format"], FORMAT);
    assert_eq!(source["profile"], PROFILE);
}

#[test]
fn nested_nulls_maps_and_mixed_scalar_types_are_not_coerced() {
    let changes: [fn(&mut Value); 17] = [
        |j| j["decls"] = Value::Null,
        |j| j["decls"][0] = Value::Null,
        |j| j["decls"][0][2] = Value::Null,
        |j| j["decls"][0][5] = Value::Null,
        |j| j["decls"][0][5][0][1] = Value::Null,
        |j| j["decls"][0][5][0][2] = Value::Null,
        |j| j["decls"][0][5][0][3] = Value::Null,
        |j| j["decls"][0][5][0][3][3][1] = Value::Null,
        |j| j["decls"][0][5][0][2][0][3][1][1] = value!(2048),
        |j| j["decls"][0][5][0][2][0][3][1][1] = value!(true),
        |j| j["decls"][0][5][0][2][0][3][1][1] = Value::Null,
        |j| j["decls"][0][5][0][2][0][3][1] = value!({"u64":"2048"}),
        |j| j["decls"][0][5][0][2][0][3][1] = value!(["bool", "true"]),
        |j| j["decls"][0][5][0][2][0][3][1] = value!(["bool", 1]),
        |j| j["decls"][0][5][0][2][0][3][1] = value!(["bool", null]),
        |j| j["decls"][0][5][2][3][2] = value!({}),
        |j| j["name"] = value!(17),
    ];
    for (index, change) in changes.into_iter().enumerate() {
        let mut source = trame_wire::compact::parse(PUT).unwrap();
        change(&mut source);
        let bytes = trame_wire::compact::encode(&source).unwrap();
        assert!(Module::decode(&bytes).is_err(), "mutation {index}");
    }
}

#[test]
fn exact_transport_size_boundary_and_complete_record() {
    let mut source = PUT.to_vec();
    source.resize(4 * 1024 * 1024, b' ');
    Module::decode(&source)
        .unwrap()
        .validate(&registry())
        .unwrap();
    source.push(b' ');
    assert_eq!(
        Module::decode(&source).unwrap_err().0,
        "unsupported.transport-size"
    );
    let mut suffix = PUT.to_vec();
    suffix.extend_from_slice(b" ()");
    assert!(Module::decode(&suffix).is_err());
}

#[test]
fn compact_public_contract_preserves_required_null_and_decimal_text() {
    let contract = transport::record(include_bytes!("../fixtures/contract.trc")).unwrap();
    assert_eq!(contract["format"], "trame.put-contract/1");
    assert_eq!(contract["cases"][1][3], Value::Null);
    assert_eq!(contract["buffer"]["bytes"], "2048");
    let vectors = transport::record(VECTORS).unwrap();
    assert_eq!(vectors["vectors"][6][0], "9007199254740993");
    assert_eq!(vectors["vectors"][7][0], "18446744073709551615");
    assert_eq!(
        trame_wire::compact::encode(&contract).unwrap(),
        include_bytes!("../fixtures/contract.trc")
    );
}
