use std::collections::BTreeSet;
use trame_web_events::*;

const PALETTE: &[u8] = include_bytes!("../../../../../../design/examples/web/palette.trame");
fn app() -> App {
    App::parse_legacy(PALETTE).unwrap()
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
fn text(c: &Command) -> String {
    match &c.value {
        Scalar::Text(s) => s.clone(),
        Scalar::Color([r, g, b]) => format!("#{r:02X}{g:02X}{b:02X}"),
        Scalar::Bool(b) => b.to_string(),
        _ => panic!("unexpected command"),
    }
}
fn descriptions(e: &[Effect]) -> Vec<String> {
    e.iter()
        .map(|e| match e {
            Effect::Command(c) => format!("{} {} {}", c.op, c.destination, text(c)),
            Effect::Request { bytes, .. } => {
                format!("copy clip {}", String::from_utf8_lossy(bytes))
            }
            Effect::Revoke(s) => format!("revoke {s}"),
            Effect::Unmount => "unmount".into(),
            _ => format!("{e:?}"),
        })
        .collect()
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
fn palette_semantic_trace_matches_frozen_data_without_images() {
    let reference: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../../../../design/examples/web/trace.json"
    ))
    .unwrap();
    let mut r = Runtime::new(app(), 7, vec![true]).unwrap();
    for row in reference["rows"].as_array().unwrap() {
        let event = &row[0];
        match event[0].as_str().unwrap() {
            "init" => r.initialize().unwrap(),
            "commitHex4" => edit(&mut r, event[1].as_str().unwrap()),
            "activate" => activate(&mut r),
            "suspend" => r.suspend().unwrap(),
            "resume" => r.resume().unwrap(),
            "dispose" => r.dispose().unwrap(),
            "result" => {
                let ticket = Ticket {
                    instance: 7,
                    generation: 1,
                    capability: 0,
                    number: event[1].as_u64().unwrap() as u32,
                };
                r.complete(ticket, event[2].as_u64().unwrap() as u16)
                    .unwrap();
                r.drain().unwrap();
            }
            _ => panic!("unknown fixture stimulus"),
        }
        let s = r.snapshot();
        assert_eq!(
            s.state["packed"],
            Scalar::Word(row[1].as_u64().unwrap() as u16)
        );
        assert_eq!(s.state["invalid"], Scalar::Bool(row[2].as_bool().unwrap()));
        assert_eq!(s.state["busy"], Scalar::Bool(row[3].as_bool().unwrap()));
        assert_eq!(
            format!("{:?}", s.phase).to_lowercase(),
            row[4].as_str().unwrap()
        );
        let expected: Vec<_> = row[5]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        assert_eq!(descriptions(&r.take_effects()), expected);
    }
}

#[test]
fn a62_cancellation_preserves_device_rights_until_completion_and_blocks_stale_effects() {
    let mut r = runtime();
    activate(&mut r);
    let old = r.pending_tickets()[0];
    let bytes = r.retained_request_bytes(old).unwrap().to_vec();
    r.cancel(old).unwrap();
    edit(&mut r, "F800");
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
    for s in ["0000", "F800", "07E0", "001F"] {
        r.admit(0, Input::Text(s.into())).unwrap();
    }
    assert!(r.admit(0, Input::Text("FFFF".into())).is_err());
    assert!(r.complete(t, 1).unwrap());
    assert!(!r.complete(t, 1).unwrap());
    assert_eq!(r.snapshot().state["packed"], Scalar::Word(17021));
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
    let s = String::from_utf8(PALETTE.to_vec()).unwrap();
    assert!(
        App::parse_legacy(
            s.replacen(
                "\"format\":",
                "\"fo\\u0072mat\":\"trame.web-app/1\",\"format\":",
                1
            )
            .as_bytes()
        )
        .is_err()
    );
    for (old, new) in [
        ("\"guard\":true", "\"guard\":[\"xor\",true,false]"),
        ("\"arg\"", "\"missing\""),
        ("\"parent\":null", "\"parent\":\"word\""),
        ("\"width\":64", "\"width\":0"),
        ("\"bad\":\"malformed\"", "\"bad\":null"),
        ("\"scope\":\"selected RGB hex only\"", "\"scope\":\"\""),
        ("\"stale\":\"ignore\"", "\"stale\":\"apply\""),
        ("\"commands\":8", "\"unknown\":0,\"commands\":8"),
    ] {
        assert!(
            App::parse_legacy(s.replacen(old, new, 1).as_bytes()).is_err(),
            "{old} -> {new}"
        );
    }
    assert!(App::parse_legacy(&[0xff]).is_err());
    assert!(App::parse_legacy(format!("{s} {{}}").as_bytes()).is_err());
}

#[test]
fn total_guard_check_and_batch_bounds_fail_visibly_before_state_commit() {
    let mut v: serde_json::Value = serde_json::from_slice(PALETTE).unwrap();
    v["logic"]["steps"][0]["guard"] = false.into();
    let mut r = Runtime::new(
        App::parse_legacy(&serde_json::to_vec(&v).unwrap()).unwrap(),
        1,
        vec![true],
    )
    .unwrap();
    r.initialize().unwrap();
    let state = r.snapshot().state;
    r.admit(0, Input::Text("F800".into())).unwrap();
    assert!(r.drain().is_err());
    assert_eq!(r.snapshot().phase, Phase::Failed);
    assert_eq!(r.snapshot().state, state);
    assert!(
        r.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Failure(_)))
    );
    v = serde_json::from_slice(PALETTE).unwrap();
    v["bounds"]["commands"] = 1.into();
    let mut r = Runtime::new(
        App::parse_legacy(&serde_json::to_vec(&v).unwrap()).unwrap(),
        1,
        vec![true],
    )
    .unwrap();
    assert!(r.initialize().is_err());
}

#[test]
fn mailbox_vectors_and_extra_malformed_records_are_rejected() {
    let app = app();
    let vectors: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../../../../design/examples/web/mailbox.json"
    ))
    .unwrap();
    let bytes = |s: &str| -> Vec<u8> {
        s.as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
            .collect()
    };
    // Output fill vector belongs to a different tag space and is not an input.
    for row in vectors["valid"].as_array().unwrap().iter().take(5) {
        let b = bytes(row[1].as_str().unwrap());
        let tag = u32::from_le_bytes(b[..4].try_into().unwrap());
        assert!(mailbox::decode(&app, tag, &b).is_ok(), "{}", row[0]);
    }
    for row in vectors["invalid"].as_array().unwrap() {
        let b = bytes(row[1].as_str().unwrap());
        let tag = u32::from_le_bytes(b[..4].try_into().unwrap());
        assert!(mailbox::decode(&app, tag, &b).is_err(), "{}", row[0]);
    }
    assert!(mailbox::decode(&app, 1, &[1, 0, 0, 0, 0, 0, 0, 0, 0]).is_err());
    assert!(mailbox::decode(&app, 2, &[1, 0, 0, 0, 0, 0, 0, 0]).is_err());
}

#[test]
fn rgb_contract_endpoints_and_public_values() {
    for (w, rgb) in [
        (0, [0, 0, 0]),
        (0xf800, [255, 0, 0]),
        (0x07e0, [0, 255, 0]),
        (0x001f, [0, 0, 255]),
        (0x427d, [66, 77, 239]),
        (0xffff, [255, 255, 255]),
    ] {
        assert_eq!(rgb565(w), rgb);
    }
}

#[test]
fn canceled_old_generation_cannot_overwrite_second_result_in_same_slot() {
    let mut v: serde_json::Value = serde_json::from_slice(PALETTE).unwrap();
    v["bounds"]["tickets"] = 2.into();
    v["logic"]["steps"][2]["guard"] = true.into();
    v["logic"]["steps"].as_array_mut().unwrap().remove(3);
    let mut r = Runtime::new(
        App::parse_legacy(&serde_json::to_vec(&v).unwrap()).unwrap(),
        4,
        vec![true],
    )
    .unwrap();
    r.initialize().unwrap();
    activate(&mut r);
    let old = r.pending_tickets()[0];
    r.cancel(old).unwrap();
    edit(&mut r, "001F");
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
    let mut v: serde_json::Value = serde_json::from_slice(PALETTE).unwrap();
    v["logic"]["initial"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!(["other", 5]));
    v["logic"]["steps"][0]["writes"] =
        serde_json::json!([["packed", "other"], ["other", "packed"]]);
    let mut r = Runtime::new(
        App::parse_legacy(&serde_json::to_vec(&v).unwrap()).unwrap(),
        1,
        vec![true],
    )
    .unwrap();
    r.initialize().unwrap();
    r.take_effects();
    edit(&mut r, "FFFF");
    assert_eq!(r.snapshot().state["packed"], Scalar::Word(5));
    assert_eq!(r.snapshot().state["other"], Scalar::Word(17021));
    assert!(r.take_effects().iter().any(
        |e| matches!(e,Effect::Command(c) if c.op=="value"&&c.value==Scalar::Text("0005".into()))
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
    assert_eq!(commands[0].value, Scalar::Text("42".into()));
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
fn semantic_tree_tracks_labels_values_invalid_focus_and_unmount() {
    let mut r = runtime();
    assert_eq!(r.snapshot().tree[0].label, "Four-digit RGB565 word");
    edit(&mut r, "F800");
    let s = r.snapshot();
    assert_eq!(s.tree[0].value, "F800");
    assert_eq!(s.tree[1].label, "Selected color");
    assert_eq!(s.tree[1].text, "#FF0000");
    assert!(!s.tree[0].invalid);
    edit(&mut r, "G800");
    let s = r.snapshot();
    assert_eq!(s.focus, Some("word".into()));
    assert!(s.tree[0].invalid);
    assert_eq!(s.tree[0].value, "F800");
    let state = s.state;
    let effects = s.effects;
    let commands = r.render().unwrap();
    assert_eq!(commands.len(), 4);
    assert_eq!(r.snapshot().state, state);
    assert_eq!(r.snapshot().effects, effects);
    r.dispose().unwrap();
    assert!(r.snapshot().tree.is_empty());
    assert!(r.snapshot().focus.is_none());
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
