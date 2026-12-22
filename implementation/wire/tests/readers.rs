use trame_compact::{Value, value};
use trame_wire::*;

const OBJECTIVE: &[u8] = include_bytes!("../vectors/objective.trc");
const CONTRACT: &[u8] = include_bytes!("../vectors/contract.trc");
const INDEPENDENT: &[u8] = include_bytes!("../vectors/independent.trc");
const PROGRAM: &[u8] = include_bytes!("../vectors/split.trame");
const REVIEW: &[u8] = include_bytes!("../vectors/review.trc");
const REQUEST: &[u8] = include_bytes!("../vectors/request.trc");
const VERDICT: &[u8] = include_bytes!("../vectors/verdict.trc");
const HISTORY: &[u8] = include_bytes!("../vectors/history.trc");
const TOOLS: &[u8] = include_bytes!("../vectors/tools.trc");
fn parse(kind: Kind, v: Value) -> Result<ParsedRecord, Diagnostic> {
    let bytes = trame_compact::to_vec(&v).map_err(|e| Diagnostic::new(e.code, "", e.detail))?;
    parse_record(kind, &bytes)
}
fn value(bytes: &[u8]) -> Value {
    trame_compact::from_slice(bytes).unwrap()
}
fn program(code: Value) -> Value {
    value!({"format":"um.program/1","profile":"UM16","code":code})
}
fn objective(text: &str) -> Value {
    value!({"format":"um.objective/1","id":"test-1","parent":null,"origin":"human","text":text})
}

#[test]
fn positional_record_coercions_are_not_protocol_objects() {
    let fields = value!(["critic", "/input", "proof", "all", "checked"]);
    let named = value!({"method":"proof","claim":"/input","witness":"all",
                       "finding":"checked","actor":"critic"});
    let bytes = |v: &Value| trame_compact::to_vec(v).unwrap();
    assert_eq!(parse_challenges(&bytes(&value!([named]))).unwrap().len(), 1);
    for bad in [
        value!([fields]),
        value!([named, fields]),
        fields.clone(),
        named.clone(),
        value!([{"claim":"x","witness":"","method":"replay","finding":"ok"}]),
        value!([{"actor":"critic","claim":"x","witness":"","method":"replay","finding":"ok","extra":0}]),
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
    assert!(parse_tools(&bytes(&value!(positional))).is_err());
    for name in names {
        let mut bad = tool.clone();
        let a = &tool[name];
        bad[name] = value!([a["name"], a["bytes"], a["sha256"]]);
        assert!(parse_tools(&bytes(&bad)).is_err());
        assert!(parse_history_refs(&bytes(&value!([bad[name]]))).is_err());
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
    for bytes in [
        br"!1 (format um.objective/1 id x '\u{69}d' x parent ~ origin human text x)".as_slice(),
        br"!1 (a ('\u{6e}ame' 1 name 2))".as_slice(),
    ] {
        let e = parse_attachment(bytes).unwrap_err();
        assert!(e.detail.contains("duplicate key"));
    }
}
#[test]
fn malformed_unicode_bom_trailing_and_truncated_records_are_rejected() {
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
        br"!1 '\u{d800}'",
        br"!1 '\u{dfff}'",
        br"!1 '\u{110000}'",
        b"!1 (x '\xff')",
        b"!1 ()()",
        b"!1 () x",
        b"!1 (",
        b"!1 '\\",
    ] {
        assert!(parse_attachment(bytes).is_err(), "{bytes:?}");
    }
    assert_eq!(parse_attachment(br"!1 '\u{1f600}'").unwrap(), "😀");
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
    ] {
        assert!(
            parse_attachment(format!("!1 [{token}]").as_bytes()).is_err(),
            "{token}"
        );
    }
    assert_eq!(
        parse_attachment(b"!1 [18446744073709551615]").unwrap()[0].as_u64(),
        Some(u64::MAX)
    );
    for token in ["NaN", "Infinity"] {
        let mut v = value(CONTRACT);
        v["revision"] = value!(token);
        assert!(parse(Kind::Contract, v).is_err());
    }
    let mut v = value(CONTRACT);
    v["revision"] = value!(2147483648u64);
    assert!(parse(Kind::Contract, v).is_err());
}
#[test]
fn depth_bound_is_checked_before_recursive_deserialization() {
    let nested = |n| format!("!1 {}0{}", "[".repeat(n), "]".repeat(n));
    assert!(parse_attachment(nested(128).as_bytes()).is_ok());
    assert_eq!(
        parse_attachment(nested(129).as_bytes()).unwrap_err().code,
        "transport.depth"
    );
    let string = value!({"text":"[".repeat(200)});
    assert!(parse_attachment(&trame_compact::to_vec(&string).unwrap()).is_ok());
}
#[test]
fn supported_transport_size_boundaries() {
    let mut bytes = trame_compact::to_vec(&objective("x")).unwrap();
    bytes.resize(1024 * 1024, b' ');
    assert!(parse_record(Kind::Objective, &bytes).is_ok());
    bytes.push(b' ');
    assert_eq!(
        parse_record(Kind::Objective, &bytes).unwrap_err().code,
        "transport.size"
    );
    let mut bytes = b"!1 ()".to_vec();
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
        v["extra"] = value!(null);
        assert!(parse(kind, v).is_err());
        let mut v = value(bytes);
        v["format"] = value!("um.program/2");
        assert_eq!(parse(kind, v).unwrap_err().code, "record.tag");
    }
    let mut v = value(REQUEST);
    v["stages"][0]["artifact"]["extra"] = value!(0);
    assert!(parse(Kind::Request, v).is_err());
}
#[test]
fn identifiers_digests_and_declared_field_ranges_are_strict() {
    for id in ["", "Bad", "a/b", "a\n", "é", "_bad"] {
        let mut v = objective("x");
        v["id"] = value!(id);
        assert!(parse(Kind::Objective, v).is_err());
    }
    assert!(parse(Kind::Objective, objective("😀")).is_ok());
    let mut v = value(REQUEST);
    v["objective"]["sha256"] = value!("A".repeat(64));
    assert!(parse(Kind::Request, v).is_err());
    let mut v = value(REVIEW);
    v["clauseMap"][0]["end"] = value!(1048577);
    assert!(parse(Kind::Review, v).is_err());
}
#[test]
fn all_sixteen_instruction_tuples_roundtrip() {
    let mut code = Vec::new();
    code.push(value!(["const", 15, 65535]));
    code.push(value!(["mov", 15, 0]));
    for op in [
        "addw", "subw", "ule", "eq", "and", "xor", "or", "shr", "shl", "mulw", "ult",
    ] {
        code.push(value!([op, 15, 0, 15]));
    }
    code.push(value!(["br0", 0, 15]));
    code.push(value!(["jmp", 15]));
    code.push(value!(["ret", 15, 0, 15]));
    let v = program(value!(code));
    let p = parse(Kind::Program, v.clone()).unwrap();
    let Record::Program(p) = p.record() else {
        panic!()
    };
    assert_eq!(trame_compact::to_value(p).unwrap(), v);
}
#[test]
fn malformed_operands_and_control_edges_fail_even_after_return() {
    for op in [
        value!(["mov", 16, 0]),
        value!(["const", 0, 65536]),
        value!(["shr", 0, 0, 16]),
        value!(["jmp", 0]),
        value!(["jmp", 3]),
        value!(["ret", 0, 0, 16]),
        value!(["bogus", 0]),
        value!(["mov", 0, 0, 0]),
        value!({"op":"ret","a":0}),
        value!(["ret", 0, 0]),
    ] {
        assert!(
            parse(
                Kind::Program,
                program(value!([["ret", 0, 0, 0], op, ["ret", 0, 0, 0]]))
            )
            .is_err()
        );
    }
    assert!(parse(Kind::Program, program(value!([["const", 0, 1]]))).is_err());
    assert!(parse(Kind::Program, program(value!([]))).is_err());
    assert!(
        parse(
            Kind::Program,
            program(value!(vec![value!(["ret", 0, 0, 0]); 65]))
        )
        .is_err()
    );
    assert!(
        parse(
            Kind::Program,
            program(value!([["br0", 0, 1], ["ret", 0, 0, 0]]))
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
    let mut huge = value!(65535);
    for _ in 0..3 {
        huge = value!(["mul", huge.clone(), huge]);
    }
    let mut v = value(CONTRACT);
    v["outputs"] = value!([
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
    v["outputs"] = value!([0, ["add", "k", 1], 0]);
    let e = parse(Kind::Contract, v).unwrap_err();
    assert_eq!(e.code, "contract.result");
    assert_eq!(e.input, Some(65535));
    assert_eq!(e.path, "/outputs/1");
}
#[test]
fn term_shape_depth_and_total_nodes_are_bounded_before_evaluation() {
    let mut term = value!(0);
    for _ in 0..31 {
        term = value!(["add", term, 0]);
    }
    let mut v = value(CONTRACT);
    v["outputs"] = value!([term.clone(), 0, 0]);
    assert!(parse(Kind::Contract, v.clone()).is_ok());
    v["outputs"][0] = value!(["add", term, 0]);
    assert_eq!(
        parse(Kind::Contract, v).unwrap_err().code,
        "contract.unsupported"
    );
    let mut term = value!(0);
    for _ in 0..7 {
        term = value!(["add", term.clone(), term]);
    }
    let mut v = value(CONTRACT);
    v["outputs"] = value!([term, 0, 0]);
    assert_eq!(
        parse(Kind::Contract, v).unwrap_err().code,
        "contract.unsupported"
    );
    let mut v = value(CONTRACT);
    v["outputs"][0] = value!(["add", true, 0]);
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
    v["maxTicks"] = value!(17);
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
    cv["objective"] = value!("test-1");
    let c = parse(Kind::Contract, cv).unwrap();
    let mut rv = value(REVIEW);
    rv["objective"] = trame_compact::to_value(o.artifact("objective").unwrap()).unwrap();
    rv["contract"] = trame_compact::to_value(c.artifact("contract").unwrap()).unwrap();
    rv["independent"] = rv["contract"].clone();
    rv["clauseMap"] = value!([{"start":0,"end":1,"claims":["/outputs"]}]);
    let r = parse(Kind::Review, rv).unwrap();
    let Record::Review(r) = r.record() else {
        panic!()
    };
    assert_eq!(r.bind_subjects(&o, &c, &c).unwrap_err().code, "review.span");
    let mut rv = value(REVIEW);
    rv["clauseMap"][0]["end"] = value!(0);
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
            3 => v["evidence"][0]["bytes"] = value!(0),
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
    v["status"] = value!("eligible");
    assert_eq!(
        parse(Kind::Verdict, v.clone()).unwrap_err().code,
        "verdict.eligibility"
    );
    v["diagnostics"] = value!([]);
    v["released"] = value(REQUEST)["stages"][4]["artifact"].clone();
    assert!(parse(Kind::Verdict, v.clone()).is_ok());
    v["stages"][4]["inputs"] = value!(65535);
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
    v["status"] = value!("unresolved");
    v["diagnostics"] =
        value!([{"code":"proof.open","detail":"remaining goal G; budget exhausted","input":null}]);
    v["stages"] = value!([]);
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
    v["origin"] = value!("human");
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
        parse_challenges(include_bytes!("../vectors/challenge-log.trc"))
            .unwrap()
            .len(),
        3
    );
    assert_eq!(parse_history_refs(HISTORY).unwrap().len(), 1);
    assert!(parse_history_refs(b"!1 []").is_err());
    let mut v = value(TOOLS);
    v["extra"] = value!(0);
    assert!(parse_tools(&trame_compact::to_vec(&v).unwrap()).is_err());
    assert!(parse_challenges(b"!1 [(actor a)]").is_err());
}
#[test]
fn history_rejects_repeated_or_mismatched_parent_records() {
    let o = parse_record(Kind::Objective, OBJECTIVE).unwrap();
    assert!(validate_history(&[o.clone(), o.clone()], &o).is_err());
    assert!(validate_history(&[], &o).is_err());
    let mut v = objective("clarified");
    v["parent"] = value!("other");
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
    let mut term = value!(0);
    for _ in 0..126 {
        term = value!(["add", term, 0]);
    }
    let mut v = value(CONTRACT);
    v["outputs"] = value!([term.clone(), 0, 0]);
    assert_eq!(
        parse(Kind::Contract, v.clone()).unwrap_err().code,
        "contract.unsupported"
    );
    v["outputs"][0] = value!(["add", term, 0]);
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
    v["stages"][5]["exclusion"] = value!("skip required physical validation");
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

#[test]
fn no_legacy_fallback_at_any_core_port() {
    for (kind, legacy) in [
        (
            Kind::Objective,
            include_bytes!("../../../design/examples/split/objective.json").as_slice(),
        ),
        (
            Kind::Contract,
            include_bytes!("../../../design/examples/split/contract.json").as_slice(),
        ),
        (
            Kind::Program,
            include_bytes!("../../../design/examples/split/split.trame").as_slice(),
        ),
        (
            Kind::Review,
            include_bytes!("../../../design/examples/exchange/review.json").as_slice(),
        ),
        (
            Kind::Request,
            include_bytes!("../../../design/examples/exchange/request.json").as_slice(),
        ),
        (
            Kind::Verdict,
            include_bytes!("../../../design/examples/exchange/verdict.json").as_slice(),
        ),
    ] {
        assert_eq!(
            parse_record(kind, legacy).unwrap_err().code,
            "transport.version"
        );
        let mut wrapped = b"!1 ".to_vec();
        wrapped.extend(legacy);
        assert!(parse_record(kind, &wrapped).is_err());
    }
    for raw in [
        b"{}",
        b"[]" as &[u8],
        b"true",
        b"1234",
        b"null",
        br#""hello""#,
    ] {
        assert!(parse_attachment(raw).is_err());
    }
}

#[test]
fn line_format_preserves_source_spelling_and_refuses_alternate_macros() {
    let p = parse_record(Kind::Program, PROGRAM).unwrap();
    let canonical = trame_compact::to_vec(p.value()).unwrap();
    assert_eq!(canonical, PROGRAM);
    let alternative = std::str::from_utf8(PROGRAM)
        .unwrap()
        .replace('\n', "\r\n")
        .replace("const 1", "const\t1");
    let other = parse_record(Kind::Program, alternative.as_bytes()).unwrap();
    assert_eq!(p.record(), other.record());
    assert_ne!(
        p.artifact("source").unwrap(),
        other.artifact("source").unwrap()
    );
    assert_eq!(other.raw_bytes(), alternative.as_bytes());
    for bytes in [
        b"!u1\nfoo 1 1 1\n".as_slice(),
        b"!u1\nret 0 0",
        b"!u1\nmov 1 0\n",
        b"!u1\nret 16 0 0",
        b"!u1\nbr0 1 0\nret 0 0 0",
        b"!1 (format um.program/1 profile UM16 code [[ret 0 0 0]])",
        b"!u1\nret 0 0 0\nignore",
        b"!s1 (code [[ret 0 0 0]])",
    ] {
        assert!(parse_record(Kind::Program, bytes).is_err());
    }
}
#[test]
fn successor_vectors_are_canonical_and_references_resolve() {
    let vectors = [
        ("contract", CONTRACT),
        ("objective", OBJECTIVE),
        ("history", HISTORY),
        ("source", PROGRAM),
        ("preopt", PROGRAM),
        ("postopt", PROGRAM),
        ("target", PROGRAM),
        ("review", REVIEW),
        ("request", REQUEST),
        ("verdict", VERDICT),
        ("tools", TOOLS),
        ("independent", INDEPENDENT),
        ("mutations", include_bytes!("../vectors/mutations.trc")),
        (
            "challenge-log",
            include_bytes!("../vectors/challenge-log.trc"),
        ),
        ("test-plan", include_bytes!("../vectors/test-plan.trc")),
        ("environment", include_bytes!("../vectors/environment.trc")),
        ("policy", include_bytes!("../vectors/policy.trc")),
        ("generator", include_bytes!("../vectors/generator.trc")),
        (
            "generation-log",
            include_bytes!("../vectors/generation-log.trc"),
        ),
        (
            "challenge-results",
            include_bytes!("../vectors/challenge-results.trc"),
        ),
    ];
    fn visit(v: &Value, rows: &[(&str, &[u8])]) {
        if let Some(fields) = v.as_object() {
            if fields.contains_key("sha256")
                && fields.contains_key("bytes")
                && fields.contains_key("name")
            {
                let r: Artifact = trame_compact::from_value(v.clone()).unwrap();
                if let Some((_, b)) = rows.iter().find(|(k, _)| *k == r.name) {
                    r.verify(b).unwrap();
                }
            }
            for child in fields.values() {
                visit(child, rows)
            }
        } else if let Some(items) = v.as_array() {
            for child in items {
                visit(child, rows)
            }
        }
    }
    for (role, b) in vectors {
        let v = parse_attachment(b).unwrap();
        assert_eq!(trame_compact::encode(&v).unwrap(), b, "{role}");
        visit(&v, &vectors)
    }
}
