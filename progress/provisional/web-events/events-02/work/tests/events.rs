use std::collections::BTreeSet;
use trame_web_events::*;

const CONTROL: &[u8] = include_bytes!("../fixtures/control.trame");
fn app() -> App {
    App::parse(CONTROL).unwrap()
}
fn runtime() -> Runtime {
    let mut r = Runtime::new(app(), 7, vec![true]).unwrap();
    r.initialize().unwrap();
    r.take_effects();
    r
}
fn edit(r: &mut Runtime, s: &str) {
    r.admit(0, Input::Text(s.into())).unwrap();
    r.drain().unwrap();
}
fn activate(r: &mut Runtime) {
    r.admit(1, Input::Null).unwrap();
    r.drain().unwrap();
}
#[test]
fn a59_numeric_port_has_no_coercions_or_state_effects() {
    let r = runtime();
    let before = r.snapshot();
    for v in [
        Input::Number(-1.0),
        Input::Number(65536.0),
        Input::Number(1.5),
        Input::Number(f64::NAN),
        Input::Number(f64::INFINITY),
        Input::Text("1".into()),
        Input::BoxedNumber(1.0),
        Input::Null,
        Input::Bool(true),
    ] {
        assert!(numeric_u16(&v).is_err());
    }
    assert_eq!(numeric_u16(&Input::Number(0.0)).unwrap(), 0);
    assert_eq!(numeric_u16(&Input::Number(65535.0)).unwrap(), 65535);
    assert_eq!(r.snapshot().state, before.state);
    assert_eq!(r.snapshot().external_ticks, before.external_ticks);
    for s in [
        "", " 1", "1 ", "+1", "-1", "01", "1.0", "1e2", "65536", "１２",
    ] {
        assert!(text_u16(s, false).is_err(), "{s}");
    }
    for s in ["F80", "0xF800", " F80", "Ｆ800", "G800", "F800\n"] {
        assert!(text_u16(s, true).is_err(), "{s}");
    }
    assert_eq!(text_u16("0", false).unwrap(), 0);
    assert_eq!(text_u16("65535", false).unwrap(), 65535);
    assert_eq!(text_u16("ffff", true).unwrap(), 65535);
}

#[test]
fn a62_cancellation_preserves_device_rights_until_completion_and_blocks_stale_effects() {
    let mut r = runtime();
    activate(&mut r);
    let old = r.pending_tickets()[0];
    let bytes = r.retained_request_bytes(old).unwrap().to_vec();
    r.cancel(old).unwrap();
    edit(&mut r, "65535");
    assert_eq!(r.retained_request_bytes(old).unwrap(), bytes);
    // Cancellation does not pretend the application has received completion.
    activate(&mut r);
    assert_eq!(r.pending_tickets(), vec![old]);
    let state = r.snapshot().state;
    r.complete(old, 0).unwrap();
    r.drain().unwrap();
    assert_eq!(r.snapshot().state, state);
    assert!(r.pending_tickets().is_empty());
    assert!(!r.complete(old, 0).unwrap());
    let mut wrong = old;
    wrong.instance = 8;
    assert!(!r.complete(wrong, 0).unwrap());
    wrong = old;
    wrong.generation = 2;
    assert!(!r.complete(wrong, 0).unwrap());
}

#[test]
fn a63_suspension_overflow_completion_capacity_denial_and_disposal() {
    let mut r = runtime();
    activate(&mut r);
    let t = r.pending_tickets()[0];
    r.take_effects();
    r.suspend().unwrap();
    for s in ["0", "65535", "2016", "31"] {
        r.admit(0, Input::Text(s.into())).unwrap();
    }
    assert!(r.admit(0, Input::Text("FFFF".into())).is_err());
    assert!(r.complete(t, 1).unwrap());
    assert!(!r.complete(t, 1).unwrap());
    assert_eq!(r.snapshot().state["packed"], Scalar::Word(42));
    r.resume().unwrap();
    let s = r.snapshot();
    assert_eq!(s.state["packed"], Scalar::Word(31));
    assert_eq!(s.state["busy"], Scalar::Bool(false));
    assert!(s.delivered.windows(2).all(|p| p[0] < p[1]));
    activate(&mut r);
    let delayed = r.pending_tickets()[0];
    r.dispose().unwrap();
    let state = r.snapshot().state;
    r.take_effects();
    assert!(!r.complete(delayed, 0).unwrap());
    assert!(r.admit(1, Input::Null).is_err());
    assert_eq!(r.snapshot().state, state);
    assert!(r.take_effects().is_empty());
    let mut denied = Runtime::new(app(), 99, vec![false]).unwrap();
    denied.initialize().unwrap();
    denied.take_effects();
    activate(&mut denied);
    assert_eq!(denied.snapshot().state["busy"], Scalar::Bool(false));
    assert!(denied.take_effects().iter().any(|e|matches!(e,Effect::Command(c) if c.destination=="feedback"&&c.value==Scalar::Text("Copy failed".into()))));
}

#[test]
fn a64_finite_traces_leave_all_infinite_obligations_open() {
    let Progress::Unresolved(v) = bounded_progress_report() else {
        panic!("must withhold")
    };
    assert_eq!(v.len(), 6);
}

#[test]
fn a65_repeating_input_starvation_requires_same_request_and_fair_cycle() {
    let states = vec![
        ProductState {
            pending_request: None,
            active: true,
        },
        ProductState {
            pending_request: Some(42),
            active: true,
        },
    ];
    let required = BTreeSet::from(["input-delivered".into(), "work-scheduled".into()]);
    let edges = vec![
        ProductEdge {
            from: 0,
            to: 1,
            fairness: BTreeSet::new(),
        },
        ProductEdge {
            from: 1,
            to: 1,
            fairness: required.clone(),
        },
    ];
    assert_eq!(
        check_starvation_witness(&states, &edges, &[0], &[1], &required).unwrap(),
        Progress::Counterexample {
            prefix: vec![0],
            cycle: vec![1]
        }
    );
    let mut unfair = edges.clone();
    unfair[1].fairness.clear();
    assert!(check_starvation_witness(&states, &unfair, &[0], &[1], &required).is_err());
    let mut paused = states;
    paused[1].active = false;
    assert!(check_starvation_witness(&paused, &edges, &[0], &[1], &required).is_err());
}

#[test]
fn strict_manifest_validation_checks_inactive_rules_and_decoded_duplicates() {
    let s = String::from_utf8(CONTROL.to_vec()).unwrap();
    for (old, new) in [
        (
            "abi web-mailbox/1",
            "abi web-mailbox/1 'a\u{62}i' web-mailbox/1",
        ),
        ("guard +", "guard [xor + -]"),
        ("packed arg", "packed missing"),
        ("parent ~", "parent word"),
        ("bad malformed", "bad ~"),
        ("scope 'committed decimal only'", "scope ''"),
        ("stale ignore", "stale apply"),
        ("commands 8", "unknown 0 commands 8"),
    ] {
        assert_ne!(s.replacen(old, new, 1), s, "mutation must apply");
        assert!(
            App::parse(s.replacen(old, new, 1).as_bytes()).is_err(),
            "{old} -> {new}"
        );
    }
    let duplicate = s.replacen(
        "abi web-mailbox/1",
        "abi web-mailbox/1 'a\u{62}i' web-mailbox/1",
        1,
    );
    assert!(
        App::parse(duplicate.as_bytes())
            .unwrap_err()
            .0
            .contains("duplicate")
    );
    assert!(App::parse(&[0xff]).is_err());
    assert!(App::parse(format!("{s} {{}}").as_bytes()).is_err());
}

#[test]
fn total_guard_check_and_batch_bounds_fail_visibly_before_state_commit() {
    let mut v: trame_compact::Value = trame_compact::from_slice(CONTROL).unwrap();
    v["logic"]["steps"][0]["guard"] = trame_compact::Value::Bool(false);
    let mut r = Runtime::new(
        App::parse(&trame_compact::to_vec(&v).unwrap()).unwrap(),
        1,
        vec![true],
    )
    .unwrap();
    r.initialize().unwrap();
    let state = r.snapshot().state;
    r.admit(0, Input::Text("65535".into())).unwrap();
    assert!(r.drain().is_err());
    assert_eq!(r.snapshot().phase, Phase::Failed);
    assert_eq!(r.snapshot().state, state);
    assert!(
        r.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Failure(_)))
    );
    v = trame_compact::from_slice(CONTROL).unwrap();
    v["bounds"]["commands"] = 1.into();
    let mut r = Runtime::new(
        App::parse(&trame_compact::to_vec(&v).unwrap()).unwrap(),
        1,
        vec![true],
    )
    .unwrap();
    assert!(r.initialize().is_err());
}

#[test]
fn mailbox_vectors_and_extra_malformed_records_are_rejected() {
    let app = app();
    let record = |tag: u32, p: &[u8]| {
        let mut b = tag.to_le_bytes().to_vec();
        b.extend((p.len() as u32).to_le_bytes());
        b.extend(p);
        b
    };
    for (tag, p) in [
        (1, vec![]),
        (256, vec![255, 255]),
        (257, vec![]),
        (258, vec![]),
        (65536, vec![1, 0, 0, 0, 5, 0]),
    ] {
        assert!(mailbox::decode(&app, tag, &record(tag, &p)).is_ok());
    }
    for (tag, p) in [
        (1, vec![0]),
        (256, vec![0]),
        (259, vec![]),
        (65536, vec![0, 0, 0, 0, 0, 0]),
        (65536, vec![1, 0, 0, 0, 6, 0]),
    ] {
        assert!(mailbox::decode(&app, tag, &record(tag, &p)).is_err());
    }
    assert!(mailbox::decode(&app, 1, &[1, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
    assert!(mailbox::decode(&app, 2, &[1, 0, 0, 0, 0, 0, 0, 0]).is_err());
}

#[test]
fn canceled_old_generation_cannot_overwrite_second_result_in_same_slot() {
    let mut v: trame_compact::Value = trame_compact::from_slice(CONTROL).unwrap();
    v["bounds"]["tickets"] = 2.into();
    v["logic"]["steps"][2]["guard"] = trame_compact::Value::Bool(true);
    v["logic"]["steps"].as_array_mut().unwrap().remove(3);
    let mut r = Runtime::new(
        App::parse(&trame_compact::to_vec(&v).unwrap()).unwrap(),
        4,
        vec![true],
    )
    .unwrap();
    r.initialize().unwrap();
    activate(&mut r);
    let old = r.pending_tickets()[0];
    r.cancel(old).unwrap();
    edit(&mut r, "31");
    activate(&mut r);
    let fresh = r.pending_tickets()[1];
    assert_ne!(fresh, old);
    r.complete(fresh, 0).unwrap();
    r.drain().unwrap();
    let state = r.snapshot().state;
    r.take_effects();
    r.complete(old, 1).unwrap();
    r.drain().unwrap();
    assert_eq!(r.snapshot().state, state);
    assert!(r.take_effects().is_empty());
    assert!(!r.complete(old, 0).unwrap());
}

#[test]
fn simultaneous_writes_and_resulting_state_emits() {
    let mut v: trame_compact::Value = trame_compact::from_slice(CONTROL).unwrap();
    v["logic"]["initial"]
        .as_array_mut()
        .unwrap()
        .push(trame_compact::value!(["other", 5]));
    v["logic"]["steps"][0]["writes"] =
        trame_compact::value!([["packed", "other"], ["other", "packed"]]);
    let mut r = Runtime::new(
        App::parse(&trame_compact::to_vec(&v).unwrap()).unwrap(),
        1,
        vec![true],
    )
    .unwrap();
    r.initialize().unwrap();
    r.take_effects();
    edit(&mut r, "65535");
    assert_eq!(r.snapshot().state["packed"], Scalar::Word(5));
    assert_eq!(r.snapshot().state["other"], Scalar::Word(42));
    assert!(r.take_effects().iter().any(
        |e| matches!(e,Effect::Command(c) if c.op=="value"&&c.value==Scalar::Text("5".into()))
    ));
}

#[test]
fn declared_waits_need_real_successors_and_deadlocks_have_prefixes() {
    let edges = vec![ProductEdge {
        from: 0,
        to: 1,
        fairness: BTreeSet::new(),
    }];
    assert_eq!(
        find_deadlock(2, &edges, &BTreeSet::new()).unwrap(),
        Some(vec![0])
    );
    assert_eq!(
        find_deadlock(2, &edges, &BTreeSet::from([1])).unwrap(),
        None
    );
    assert!(find_deadlock(1, &edges, &BTreeSet::new()).is_err());
}

#[test]
fn semantic_contract_and_render_do_not_need_a_source_decoder() {
    let a = App::from_rules(
        Bounds {
            pages: 1,
            queue: 1,
            input: 8,
            output: 64,
            commands: 1,
            tickets: 0,
        },
        vec![
            Node {
                id: "out".into(),
                kind: Kind::Output,
                parent: None,
                label: "Answer".into(),
                width: 0,
                height: 0,
            },
            Node {
                id: "button".into(),
                kind: Kind::Button,
                parent: None,
                label: "Keep answer".into(),
                width: 0,
                height: 0,
            },
        ],
        vec![Route {
            from: "button".into(),
            trigger: Trigger::Activate,
            ok: "keep".into(),
            bad: None,
        }],
        vec![],
        Logic::rules(
            vec![("value".into(), Expr::Constant(Scalar::Word(42)))],
            vec![Rule {
                on: "keep".into(),
                guard: Expr::Constant(Scalar::Bool(true)),
                writes: vec![],
                emit: vec![],
                redraw: false,
            }],
            vec![(
                "text".into(),
                "out".into(),
                Expr::Unary(Unary::Decimal, Box::new(Expr::Cell("value".into()))),
            )],
        ),
    );
    let mut r = Runtime::new(a.unwrap(), 1, vec![]).unwrap();
    r.initialize().unwrap();
    let before = r.snapshot();
    let commands = r.render().unwrap();
    assert_eq!(commands.len(), 1);
    assert_eq!(r.snapshot().state, before.state);
    assert_eq!(r.snapshot().effects, before.effects);
}

#[test]
fn all_declared_completion_statuses_have_explicit_application_responses() {
    for status in 0..=5 {
        let mut r = runtime();
        activate(&mut r);
        let t = r.pending_tickets()[0];
        r.take_effects();
        r.complete(t, status).unwrap();
        r.drain().unwrap();
        let expected = if status == 0 { "Copied" } else { "Copy failed" };
        assert!(r.take_effects().iter().any(|e|matches!(e,Effect::Command(c) if c.destination=="feedback"&&c.value==Scalar::Text(expected.into()))));
        assert!(r.pending_tickets().is_empty());
    }
    let mut r = runtime();
    activate(&mut r);
    let t = r.pending_tickets()[0];
    let state = r.snapshot().state;
    assert!(r.complete(t, 6).is_err());
    assert_eq!(r.snapshot().state, state);
    assert_eq!(r.pending_tickets(), vec![t]);
}

#[test]
fn typed_decimal_and_toggle_routes_admit_only_declared_payloads() {
    let node = |id: &str, kind| Node {
        id: id.into(),
        kind,
        parent: None,
        label: id.into(),
        width: 0,
        height: 0,
    };
    let cell = |s: &str| Expr::Cell(s.into());
    let boolean = |v| Expr::Constant(Scalar::Bool(v));
    let rule = |on: &str, writes| Rule {
        on: on.into(),
        guard: boolean(true),
        writes,
        emit: vec![],
        redraw: true,
    };
    let a = App::from_rules(
        Bounds {
            pages: 1,
            queue: 2,
            input: 128,
            output: 128,
            commands: 3,
            tickets: 0,
        },
        vec![node("number", Kind::Input), node("checkbox", Kind::Check)],
        vec![
            Route {
                from: "number".into(),
                trigger: Trigger::Decimal,
                ok: "setNumber".into(),
                bad: Some("badNumber".into()),
            },
            Route {
                from: "checkbox".into(),
                trigger: Trigger::Toggle,
                ok: "setCheck".into(),
                bad: None,
            },
        ],
        vec![],
        Logic::rules(
            vec![
                ("word".into(), Expr::Constant(Scalar::Word(0))),
                ("flag".into(), boolean(false)),
                ("bad".into(), boolean(false)),
            ],
            vec![
                rule(
                    "setNumber",
                    vec![("word".into(), cell("arg")), ("bad".into(), boolean(false))],
                ),
                rule("badNumber", vec![("bad".into(), boolean(true))]),
                rule("setCheck", vec![("flag".into(), cell("arg"))]),
            ],
            vec![
                (
                    "value".into(),
                    "number".into(),
                    Expr::Unary(Unary::Decimal, Box::new(cell("word"))),
                ),
                ("invalid".into(), "number".into(), cell("bad")),
                ("checked".into(), "checkbox".into(), cell("flag")),
            ],
        ),
    )
    .unwrap();
    let mut r = Runtime::new(a, 1, vec![]).unwrap();
    r.initialize().unwrap();
    for s in ["0", "65535"] {
        r.admit(0, Input::Text(s.into())).unwrap();
        r.drain().unwrap();
        assert_eq!(r.snapshot().tree[0].value, s);
    }
    r.admit(0, Input::Text("1.5".into())).unwrap();
    r.drain().unwrap();
    assert_eq!(r.snapshot().tree[0].value, "65535");
    assert!(r.snapshot().tree[0].invalid);
    for b in [true, false] {
        r.admit(1, Input::Bool(b)).unwrap();
        r.drain().unwrap();
        assert_eq!(r.snapshot().tree[1].checked, b);
    }
    let state = r.snapshot().state;
    assert!(r.admit(1, Input::Number(1.0)).is_err());
    assert!(r.admit(0, Input::Number(1.0)).is_err());
    assert_eq!(r.snapshot().state, state);
}
