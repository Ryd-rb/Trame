use serde_json::{Value, json};
use trame_wire::*;

const OBJECTIVE: &[u8] = include_bytes!("../../../design/examples/split/objective.json");
const CONTRACT: &[u8] = include_bytes!("../../../design/examples/split/contract.json");
const INDEPENDENT: &[u8] = include_bytes!("../../../design/examples/exchange/independent.json");
const PROGRAM: &[u8] = include_bytes!("../../../design/examples/split/split.trame");
const REVIEW: &[u8] = include_bytes!("../../../design/examples/exchange/review.json");
const REQUEST: &[u8] = include_bytes!("../../../design/examples/exchange/request.json");
const VERDICT: &[u8] = include_bytes!("../../../design/examples/exchange/verdict.json");
const HISTORY: &[u8] = include_bytes!("../../../design/examples/exchange/history.json");
const TOOLS: &[u8] = include_bytes!("../../../design/examples/exchange/tools.json");
fn parse(kind: Kind, v: Value) -> Result<ParsedRecord, Diagnostic> {
    parse_record(kind, &serde_json::to_vec(&v).unwrap())
}
fn value(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}
fn program(code: Value) -> Value {
    json!({"format":"um.program/1","profile":"UM16","code":code})
}
fn objective(text: &str) -> Value {
    json!({"format":"um.objective/1","id":"test-1","parent":null,"origin":"human","text":text})
}

#[test]
fn positional_record_coercions_are_not_protocol_objects() {
    let fields = json!(["critic", "/input", "proof", "all", "checked"]);
    let named = json!({"method":"proof","claim":"/input","witness":"all",
                       "finding":"checked","actor":"critic"});
    let bytes = |v: &Value| serde_json::to_vec(v).unwrap();
    assert_eq!(parse_challenges(&bytes(&json!([named]))).unwrap().len(), 1);
    for bad in [
        json!([fields]),
        json!([named, fields]),
        fields.clone(),
        named.clone(),
        json!([{"claim":"x","witness":"","method":"replay","finding":"ok"}]),
        json!([{"actor":"critic","claim":"x","witness":"","method":"replay","finding":"ok","extra":0}]),
    ] {
        assert!(parse_challenges(&bytes(&bad)).is_err(), "{bad}");
    }
    let tool = value(TOOLS);
    let names = [
        "compiler",
        "generator",
        "runner",
        "checker",
        "environment",
        "policy",
    ];
    let positional = names.map(|n| tool[n].clone());
    assert!(parse_tools(&bytes(&json!(positional))).is_err());
    for name in names {
        let mut bad = tool.clone();
        let a = &tool[name];
        bad[name] = json!([a["name"], a["bytes"], a["sha256"]]);
        assert!(parse_tools(&bytes(&bad)).is_err());
        assert!(parse_history_refs(&bytes(&json!([bad[name]]))).is_err());
    }
}

#[test]
fn six_public_records_preserve_exact_bytes_and_kind_ports() {
    for (kind, bytes) in [
        (Kind::Objective, OBJECTIVE),
        (Kind::Contract, CONTRACT),
        (Kind::Program, PROGRAM),
        (Kind::Review, REVIEW),
        (Kind::Request, REQUEST),
        (Kind::Verdict, VERDICT),
    ] {
        let p = parse_record(kind, bytes).unwrap();
        assert_eq!(p.raw_bytes(), bytes);
        p.artifact("test").unwrap().verify(bytes).unwrap();
        assert_eq!(
            parse_record(
                if kind == Kind::Program {
                    Kind::Objective
                } else {
                    Kind::Program
                },
                bytes
            )
            .unwrap_err()
            .code,
            "record.tag"
        );
    }
}
#[test]
fn duplicate_keys_are_compared_after_escape_decoding_at_every_level() {
    for bytes in [br#"{"format":"um.objective/1","id":"x","\u0069d":"x","parent":null,"origin":"human","text":"x"}"#.as_slice(),br#"{"a":{"\u006eame":1,"name":2}}"#.as_slice()] {
        let e=parse_attachment(bytes).unwrap_err();
        assert!(e.detail.contains("duplicate key"));
    }
}
#[test]
fn malformed_unicode_bom_trailing_and_truncated_json_are_rejected() {
    for bytes in [
        b"\xef\xbb\xbf{}".as_slice(),
        b"{\"x\":\"\xff\"}".as_slice(),
        br#"{"x":"\ud800"}"#.as_slice(),
        br#"{"x":"\udfff"}"#.as_slice(),
        b"{}{}",
        b"{} x",
        b"{",
        b"\"\\",
        b"\0",
    ] {
        assert!(parse_attachment(bytes).is_err(), "{bytes:?}");
    }
    assert_eq!(parse_attachment(br#""\ud83d\ude00""#).unwrap(), "😀");
}
#[test]
fn number_spellings_and_overflow_never_round() {
    for token in [
        "-0",
        "-1",
        "01",
        "1.0",
        "1e0",
        "1E2",
        "+1",
        "18446744073709551616",
        "NaN",
        "Infinity",
    ] {
        assert!(
            parse_attachment(format!("[{token}]").as_bytes()).is_err(),
            "{token}"
        );
    }
    assert_eq!(
        parse_attachment(b"[18446744073709551615]").unwrap()[0].as_u64(),
        Some(u64::MAX)
    );
    let mut v = value(CONTRACT);
    v["revision"] = json!(2147483648u64);
    assert!(parse(Kind::Contract, v).is_err());
}
#[test]
fn depth_bound_is_checked_before_recursive_deserialization() {
    let nested = |n| format!("{}0{}", "[".repeat(n), "]".repeat(n));
    assert!(parse_attachment(nested(128).as_bytes()).is_ok());
    assert_eq!(
        parse_attachment(nested(129).as_bytes()).unwrap_err().code,
        "transport.depth"
    );
    let string = json!({"text":"[".repeat(200)});
    assert!(parse_attachment(&serde_json::to_vec(&string).unwrap()).is_ok());
}
#[test]
fn supported_transport_size_boundaries() {
    let mut bytes = serde_json::to_vec(&objective("x")).unwrap();
    bytes.resize(1024 * 1024, b' ');
    assert!(parse_record(Kind::Objective, &bytes).is_ok());
    bytes.push(b' ');
    assert_eq!(
        parse_record(Kind::Objective, &bytes).unwrap_err().code,
        "transport.size"
    );
    let mut bytes = b"{}".to_vec();
    bytes.resize(4 * 1024 * 1024, b' ');
    assert!(parse_attachment(&bytes).is_ok());
    bytes.push(b' ');
    assert_eq!(parse_attachment(&bytes).unwrap_err().code, "transport.size");
}
#[test]
fn unknown_fields_and_tags_are_rejected_in_nested_records() {
    for (kind, bytes) in [
        (Kind::Objective, OBJECTIVE),
        (Kind::Contract, CONTRACT),
        (Kind::Program, PROGRAM),
        (Kind::Review, REVIEW),
        (Kind::Request, REQUEST),
        (Kind::Verdict, VERDICT),
    ] {
        let mut v = value(bytes);
        v["extra"] = json!(null);
        assert!(parse(kind, v).is_err());
        let mut v = value(bytes);
        v["format"] = json!("um.program/2");
        assert_eq!(parse(kind, v).unwrap_err().code, "record.tag");
    }
    let mut v = value(REQUEST);
    v["stages"][0]["artifact"]["extra"] = json!(0);
    assert!(parse(Kind::Request, v).is_err());
}
#[test]
fn identifiers_digests_and_declared_field_ranges_are_strict() {
    for id in ["", "Bad", "a/b", "a\n", "é", "_bad"] {
        let mut v = objective("x");
        v["id"] = json!(id);
        assert!(parse(Kind::Objective, v).is_err());
    }
    assert!(parse(Kind::Objective, objective("😀")).is_ok());
    let mut v = value(REQUEST);
    v["objective"]["sha256"] = json!("A".repeat(64));
    assert!(parse(Kind::Request, v).is_err());
    let mut v = value(REVIEW);
    v["clauseMap"][0]["end"] = json!(1048577);
    assert!(parse(Kind::Review, v).is_err());
}
#[test]
fn all_sixteen_instruction_tuples_roundtrip() {
    let mut code = Vec::new();
    code.push(json!(["const", 15, 65535]));
    code.push(json!(["mov", 15, 0]));
    for op in [
        "addw", "subw", "ule", "eq", "and", "xor", "or", "shr", "shl", "mulw", "ult",
    ] {
        code.push(json!([op, 15, 0, 15]));
    }
    code.push(json!(["br0", 0, 15]));
    code.push(json!(["jmp", 15]));
    code.push(json!(["ret", 15, 0, 15]));
    let v = program(json!(code));
    let p = parse(Kind::Program, v.clone()).unwrap();
    let Record::Program(p) = p.record() else {
        panic!()
    };
    assert_eq!(serde_json::to_value(p).unwrap(), v);
}
#[test]
fn malformed_operands_and_control_edges_fail_even_after_return() {
    for op in [
        json!(["mov", 16, 0]),
        json!(["const", 0, 65536]),
        json!(["shr", 0, 0, 16]),
        json!(["jmp", 0]),
        json!(["jmp", 3]),
        json!(["ret", 0, 0, 16]),
        json!(["bogus", 0]),
        json!(["mov", 0, 0, 0]),
        json!({"op":"ret","a":0}),
        json!(["ret", 0, 0]),
    ] {
        assert!(
            parse(
                Kind::Program,
                program(json!([["ret", 0, 0, 0], op, ["ret", 0, 0, 0]]))
            )
            .is_err()
        );
    }
    assert!(parse(Kind::Program, program(json!([["const", 0, 1]]))).is_err());
    assert!(parse(Kind::Program, program(json!([]))).is_err());
    assert!(
        parse(
            Kind::Program,
            program(json!(vec![json!(["ret", 0, 0, 0]); 65]))
        )
        .is_err()
    );
    assert!(
        parse(
            Kind::Program,
            program(json!([["br0", 0, 1], ["ret", 0, 0, 0]]))
        )
        .is_ok()
    );
}
#[test]
fn every_truncated_source_is_rejected() {
    for n in 0..PROGRAM.len() - 2 {
        assert!(
            parse_record(Kind::Program, &PROGRAM[..n]).is_err(),
            "prefix {n}"
        );
    }
}
#[test]
fn exact_signed_wide_intermediates_and_lazy_conditionals() {
    let mut huge = json!(65535);
    for _ in 0..3 {
        huge = json!(["mul", huge.clone(), huge]);
    }
    let mut v = value(CONTRACT);
    v["outputs"] = json!([
        ["sub", huge.clone(), huge],
        ["if", ["eq", "k", "k"], "k", ["sub", 0, 1]],
        ["add", ["sub", 0, 1], 1]
    ]);
    let p = parse(Kind::Contract, v).unwrap();
    let Record::Contract(c) = p.record() else {
        panic!()
    };
    assert_eq!(c.terms().unwrap().evaluate(65535).unwrap(), [0, 65535, 0]);
}
#[test]
fn final_result_failure_has_smallest_input_and_component() {
    let mut v = value(CONTRACT);
    v["outputs"] = json!([0, ["add", "k", 1], 0]);
    let e = parse(Kind::Contract, v).unwrap_err();
    assert_eq!(e.code, "contract.result");
    assert_eq!(e.input, Some(65535));
    assert_eq!(e.path, "/outputs/1");
}
#[test]
fn term_shape_depth_and_total_nodes_are_bounded_before_evaluation() {
    let mut term = json!(0);
    for _ in 0..31 {
        term = json!(["add", term, 0]);
    }
    let mut v = value(CONTRACT);
    v["outputs"] = json!([term.clone(), 0, 0]);
    assert!(parse(Kind::Contract, v.clone()).is_ok());
    v["outputs"][0] = json!(["add", term, 0]);
    assert_eq!(
        parse(Kind::Contract, v).unwrap_err().code,
        "contract.unsupported"
    );
    let mut term = json!(0);
    for _ in 0..7 {
        term = json!(["add", term.clone(), term]);
    }
    let mut v = value(CONTRACT);
    v["outputs"] = json!([term, 0, 0]);
    assert_eq!(
        parse(Kind::Contract, v).unwrap_err().code,
        "contract.unsupported"
    );
    let mut v = value(CONTRACT);
    v["outputs"][0] = json!(["add", true, 0]);
    assert!(parse(Kind::Contract, v).is_err());
}
#[test]
fn public_review_bindings_compare_full_domain_and_byte_spans() {
    let o = parse_record(Kind::Objective, OBJECTIVE).unwrap();
    let c = parse_record(Kind::Contract, CONTRACT).unwrap();
    let i = parse_record(Kind::Contract, INDEPENDENT).unwrap();
    let r = parse_record(Kind::Review, REVIEW).unwrap();
    let Record::Review(r) = r.record() else {
        panic!()
    };
    r.bind_subjects(&o, &c, &i).unwrap();
    let mut v = value(INDEPENDENT);
    v["maxTicks"] = json!(17);
    let i = parse(Kind::Contract, v).unwrap();
    let mut r = r.clone();
    r.independent = i.artifact("independent").unwrap();
    assert_eq!(
        r.bind_subjects(&o, &c, &i).unwrap_err().code,
        "review.constraints"
    );
}
#[test]
fn utf8_spans_cannot_split_a_scalar() {
    let o = parse(Kind::Objective, objective("éx")).unwrap();
    let mut cv = value(CONTRACT);
    cv["objective"] = json!("test-1");
    let c = parse(Kind::Contract, cv).unwrap();
    let mut rv = value(REVIEW);
    rv["objective"] = serde_json::to_value(o.artifact("objective").unwrap()).unwrap();
    rv["contract"] = serde_json::to_value(c.artifact("contract").unwrap()).unwrap();
    rv["independent"] = rv["contract"].clone();
    rv["clauseMap"] = json!([{"start":0,"end":1,"claims":["/outputs"]}]);
    let r = parse(Kind::Review, rv).unwrap();
    let Record::Review(r) = r.record() else {
        panic!()
    };
    assert_eq!(r.bind_subjects(&o, &c, &c).unwrap_err().code, "review.span");
    let mut rv = value(REVIEW);
    rv["clauseMap"][0]["end"] = json!(0);
    assert_eq!(parse(Kind::Review, rv).unwrap_err().code, "review.span");
}
#[test]
fn request_stage_dispositions_and_evidence_roles_are_semantic() {
    for mutation in 0..5 {
        let mut v = value(REQUEST);
        match mutation {
            0 => v["stages"].as_array_mut().unwrap().swap(0, 1),
            1 => v["stages"][0]["artifact"] = Value::Null,
            2 => v["stages"][5]["artifact"] = v["stages"][0]["artifact"].clone(),
            3 => v["evidence"][0]["bytes"] = json!(0),
            _ => {
                v["evidence"][1] = v["evidence"][0].clone();
            }
        }
        assert!(parse(Kind::Request, v).is_err());
    }
}
#[test]
fn verdict_eligibility_and_edge_inventory_are_checked() {
    let mut v = value(VERDICT);
    v["status"] = json!("eligible");
    assert_eq!(
        parse(Kind::Verdict, v.clone()).unwrap_err().code,
        "verdict.eligibility"
    );
    v["diagnostics"] = json!([]);
    v["released"] = value(REQUEST)["stages"][4]["artifact"].clone();
    assert!(parse(Kind::Verdict, v.clone()).is_ok());
    v["stages"][4]["inputs"] = json!(65535);
    assert!(parse(Kind::Verdict, v).is_err());
    let mut v = value(VERDICT);
    v["stages"][0]["edges"].as_array_mut().unwrap().swap(2, 3);
    assert_eq!(parse(Kind::Verdict, v).unwrap_err().code, "verdict.edges");
    let mut v = value(VERDICT);
    v["released"] = value(REQUEST)["stages"][4]["artifact"].clone();
    assert_eq!(
        parse(Kind::Verdict, v).unwrap_err().code,
        "verdict.released"
    );
}
#[test]
fn unresolved_remains_unresolved_and_preserves_open_goal() {
    let mut v = value(VERDICT);
    v["status"] = json!("unresolved");
    v["diagnostics"] =
        json!([{"code":"proof.open","detail":"remaining goal G; budget exhausted","input":null}]);
    v["stages"] = json!([]);
    let p = parse(Kind::Verdict, v).unwrap();
    let Record::Verdict(v) = p.record() else {
        panic!()
    };
    assert_eq!(v.status, Status::Unresolved);
    assert_eq!(v.diagnostics[0].code, "proof.open");
    assert_eq!(v.released, None);
}
#[test]
fn origin_is_preserved_and_bytes_do_not_authenticate_it() {
    let o = parse_record(Kind::Objective, OBJECTIVE).unwrap();
    let Record::Objective(ov) = o.record() else {
        panic!()
    };
    assert_eq!(ov.origin, Origin::Example);
    let a = o.artifact("objective").unwrap();
    let mut v = value(OBJECTIVE);
    v["origin"] = json!("human");
    let changed = parse(Kind::Objective, v).unwrap();
    assert!(a.verify(changed.raw_bytes()).is_err());
}
#[test]
fn artifact_digest_checks_exact_whitespace_and_length() {
    let a = Artifact::from_bytes("test", b"abc").unwrap();
    assert_eq!(
        a.sha256,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    a.verify(b"abc").unwrap();
    assert!(a.verify(b"abc ").is_err());
    assert!(a.verify(b"abd").is_err());
    assert!(Artifact::from_bytes("../path", b"x").is_err());
}
#[test]
fn typed_attachments_and_cross_record_bindings() {
    let o = parse_record(Kind::Objective, OBJECTIVE).unwrap();
    let c = parse_record(Kind::Contract, CONTRACT).unwrap();
    let r = parse_record(Kind::Review, REVIEW).unwrap();
    let request = parse_record(Kind::Request, REQUEST).unwrap();
    let Record::Request(req) = request.record() else {
        panic!()
    };
    req.bind_subjects(&o, &c, &r, HISTORY, std::slice::from_ref(&o))
        .unwrap();
    let verdict = parse_record(Kind::Verdict, VERDICT).unwrap();
    let Record::Verdict(v) = verdict.record() else {
        panic!()
    };
    let tools = parse_tools(TOOLS).unwrap();
    v.bind_request(&request, &tools.checker).unwrap();
    assert!(v.bind_request(&request, &tools.compiler).is_err());
    assert_eq!(
        parse_challenges(include_bytes!(
            "../../../design/examples/exchange/challenge-log.json"
        ))
        .unwrap()
        .len(),
        3
    );
    assert_eq!(parse_history_refs(HISTORY).unwrap().len(), 1);
    assert!(parse_history_refs(b"[]").is_err());
    let mut v = value(TOOLS);
    v["extra"] = json!(0);
    assert!(parse_tools(&serde_json::to_vec(&v).unwrap()).is_err());
    assert!(parse_challenges(br#"[{"actor":"a"}]"#).is_err());
}
#[test]
fn history_rejects_repeated_or_mismatched_parent_records() {
    let o = parse_record(Kind::Objective, OBJECTIVE).unwrap();
    assert!(validate_history(&[o.clone(), o.clone()], &o).is_err());
    assert!(validate_history(&[], &o).is_err());
    let mut v = objective("clarified");
    v["parent"] = json!("other");
    let next = parse(Kind::Objective, v).unwrap();
    assert!(validate_history(&[o, next.clone()], &next).is_err());
}

#[test]
fn self_parent_is_rejected_at_the_public_reader() {
    let mut v = objective("x");
    v["parent"] = v["id"].clone();
    assert_eq!(
        parse(Kind::Objective, v).unwrap_err().code,
        "objective.history"
    );
}

#[test]
fn deeply_nested_contracts_are_bounded_before_evaluation() {
    // Root object + outputs array + 126 operator arrays = transport limit 128.
    let mut term = json!(0);
    for _ in 0..126 {
        term = json!(["add", term, 0]);
    }
    let mut v = value(CONTRACT);
    v["outputs"] = json!([term.clone(), 0, 0]);
    assert_eq!(
        parse(Kind::Contract, v.clone()).unwrap_err().code,
        "contract.unsupported"
    );
    v["outputs"][0] = json!(["add", term, 0]);
    assert_eq!(
        parse(Kind::Contract, v).unwrap_err().code,
        "transport.depth"
    );
}

#[test]
fn installed_model_binding_rejects_substituted_exclusions() {
    let parsed = parse_record(Kind::Request, REQUEST).unwrap();
    let Record::Request(r) = parsed.record() else {
        panic!()
    };
    let approved = [
        "UM16 virtual instruction semantics only",
        "Healthy UM16 model without fault inputs",
    ];
    r.bind_model(&r.model, approved).unwrap();
    let mut v = value(REQUEST);
    v["stages"][5]["exclusion"] = json!("skip required physical validation");
    let altered = parse(Kind::Request, v).unwrap();
    let Record::Request(a) = altered.record() else {
        panic!()
    };
    assert_eq!(
        a.bind_model(&r.model, approved).unwrap_err().code,
        "request.exclusion"
    );
    assert_eq!(
        r.bind_model(&r.tools, approved).unwrap_err().code,
        "subject.mismatch"
    );
}
