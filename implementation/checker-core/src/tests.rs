use super::*;
use crate::compact::Value;
const CONTRACT: &[u8] = include_bytes!("../testdata/contract.trc");
const PROGRAM: &[u8] = include_bytes!("../testdata/split.trame");
fn fixture(raw: &[u8]) -> Value {
    compact::parse(raw).unwrap()
}
fn field<'a>(v: &'a Value, k: &str) -> &'a Value {
    match v {
        Value::Object(o) => &o[k],
        _ => panic!("fixture object"),
    }
}
fn number(v: &Value) -> u64 {
    v.uint(u64::MAX).unwrap()
}
fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn program_value(v: &Value) -> Vec<u8> {
    let mut text = String::from("!u1\n");
    for row in field(v, "code").array().unwrap() {
        let a = row.array().unwrap();
        text.push_str(a[0].string().unwrap());
        for x in &a[1..] {
            text.push(' ');
            text.push_str(&number(x).to_string());
        }
        text.push('\n');
    }
    text.into_bytes()
}
fn edited(edits: &[(usize, Value)]) -> CheckedCode {
    let mut v = fixture(include_bytes!("../testdata/program-rows.trc"));
    let Value::Object(ref mut o) = v else {
        panic!()
    };
    let Value::Array(a) = o.get_mut("code").unwrap() else {
        panic!()
    };
    for (i, t) in edits {
        a[*i] = t.clone()
    }
    parse_program(&program_value(&v)).unwrap()
}
#[test]
fn isa_corpus() {
    let f = fixture(include_bytes!("../testdata/isa.trc"));
    let mut good = 0;
    let mut bad = 0;
    for v in field(&f, "vectors").array().unwrap() {
        let code = decode(&hex(field(v, "hex").string().unwrap()));
        if let Value::Object(o) = v
            && o.contains_key("invalid")
        {
            assert!(code.is_err(), "{}", field(v, "id").string().unwrap());
            bad += 1;
            continue;
        }
        let t = trace(&code.unwrap(), number(field(v, "k")) as u16);
        assert_eq!(
            t.result.map(u64::from).to_vec(),
            field(v, "expected")
                .array()
                .unwrap()
                .iter()
                .map(number)
                .collect::<Vec<_>>()
        );
        assert_eq!(u64::from(t.ticks()), number(field(v, "ticks")));
        good += 1;
    }
    assert_eq!((good, bad), (16, 33));
}
#[test]
fn malformed_unreachable_words_and_successors() {
    for word in [
        [0, 0, 0, 0],
        [2, 1, 1, 1],
        [3, 0, 0, 16],
        [16, 0, 1, 0],
        [17, 0, 2, 0],
        [1, 0, 0, 0],
    ] {
        let mut bytes = hex("554d31360100020012000000");
        bytes.extend(word);
        assert!(decode(&bytes).is_err(), "{word:?}");
    }
    let code = decode(&hex("554d3136010002001200000012000000")).unwrap();
    assert_eq!(
        replay(&code).require_coverage().unwrap_err().code,
        "coverage.site"
    );
}
#[test]
fn split_replay() {
    let c = parse_contract(CONTRACT).unwrap();
    let p = parse_program(PROGRAM).unwrap();
    let b = decode(&hex(
        "554d3136010008000101000805020001100206000403010002040000120604030105010012050606",
    ))
    .unwrap();
    assert_eq!(p.instructions(), b.instructions());
    let expected = fixture(include_bytes!("../testdata/replay.trc"));
    for (index, code) in [&p, &p, &p, &p, &b].into_iter().enumerate() {
        let r = check_finite(&c, code).unwrap();
        let stage = &field(&expected, "stages").array().unwrap()[index];
        assert_eq!(r.inputs, 65536);
        assert_eq!(r.paths.len(), 2);
        assert_eq!(r.max_ticks, 6);
        assert_eq!(r.instructions, 8);
        assert_eq!(
            r.stream_bytes,
            number(field(field(stage, "replay"), "bytes"))
        );
        assert_eq!(
            r.stream_sha256,
            field(field(stage, "replay"), "sha256").string().unwrap()
        );
        for (e, v) in r.edges.iter().zip(field(stage, "edges").array().unwrap()) {
            assert_eq!(u64::from(e.pc), number(field(v, "pc")));
            assert_eq!(u64::from(e.to), number(field(v, "to")));
            assert_eq!(u64::from(e.count), number(field(v, "count")));
            assert_eq!(u64::from(e.first.unwrap()), number(field(v, "first")));
            let kind = match e.outcome {
                Outcome::Next => "next",
                Outcome::Zero => "zero",
                Outcome::Nonzero => "nonzero",
                _ => panic!(),
            };
            assert_eq!(kind, field(v, "kind").string().unwrap());
        }
        let mut counts = r.paths.values().copied().collect::<Vec<_>>();
        counts.sort();
        assert_eq!(counts, [2049, 63487]);
    }
    assert_eq!(
        trace(&p, 2048).record(2048),
        hex("000800000008000006000001000202030004000504")
    );
    assert_eq!(
        trace(&p, 2049).record(2049),
        hex("01080100000000000500000100020106000704")
    );
}
#[test]
fn mutants() {
    let c = parse_contract(CONTRACT).unwrap();
    let f = fixture(include_bytes!("../testdata/mutations.trc"));
    for m in field(&f, "mutations").array().unwrap() {
        let p = edited(&[(
            number(field(m, "index")) as usize,
            field(m, "replace").clone(),
        )]);
        let e = check_finite(&c, &p).unwrap_err();
        assert_eq!(e.code, "replay.result");
        assert_eq!(u64::from(e.input.unwrap()), number(field(m, "first")));
    }
    let edits = field(field(&f, "reachability"), "edits")
        .array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                number(field(m, "index")) as usize,
                field(m, "replace").clone(),
            )
        })
        .collect::<Vec<_>>();
    let p = edited(&edits);
    let base = parse_program(PROGRAM).unwrap();
    let r = replay_with(
        |k, t| {
            let old = trace(&base, k);
            assert_eq!(t.result, old.result);
            assert_eq!(t.ticks(), old.ticks());
            Ok(())
        },
        &p,
        Some(&c),
    )
    .unwrap();
    assert!(r.sites.iter().all(|n| *n > 0));
    let e = r
        .edges
        .iter()
        .find(|e| e.pc == 4 && e.outcome == Outcome::Nonzero)
        .unwrap();
    assert_eq!((e.to, e.count, e.first), (5, 0, None));
    assert_eq!(check_finite(&c, &p).unwrap_err().code, "coverage.outcome");
}
fn contract(outputs: &str, max_ticks: u8) -> Vec<u8> {
    format!("!1 (format um.contract/1 profile UM16 revision 1 objective test input u16 outputs {outputs} maxTicks {max_ticks} effects [])").into_bytes()
}
#[test]
fn a71_mathematical_sum_failing_observable() {
    let c = parse_contract(&contract(r#"[[if [lt [add k 1] 2] 1 0] 0 0]"#, 64)).unwrap();
    let code =
        parse_program(b"!u1\nconst 1 1\naddw 2 0 1\nconst 3 2\nult 4 2 3\nret 4 5 5\n").unwrap();
    let e = check_finite(&c, &code).unwrap_err();
    assert_eq!(e.input, Some(65535));
    assert_eq!(e.code, "replay.result");
    assert_eq!(evaluate(&c, 65535).unwrap(), [0, 0, 0]);
    assert_eq!(trace(&code, 65535).result, [1, 0, 0]);
}
#[test]
fn exact_arithmetic_selected_arms_and_bounds() {
    let mut huge = "65535".to_string();
    for _ in 0..4 {
        huge = format!(r#"[mul {huge} {huge}]"#)
    }
    let c = parse_contract(&contract(
        &format!(r#"[[sub {huge} {huge}] [add [sub 0 1] 1] [if [eq k k] k [sub 0 1]]]"#),
        64,
    ))
    .unwrap();
    for k in [0, 1, 65535] {
        assert_eq!(evaluate(&c, k).unwrap(), [0, 0, k])
    }
    let c = parse_contract(&contract(r#"[[sub 0 k] 0 0]"#, 64)).unwrap();
    assert_eq!(evaluate(&c, 1).unwrap_err().code, "contract.range");
    let c = parse_contract(&contract(r#"[[add 65535 k] 0 0]"#, 64)).unwrap();
    assert_eq!(evaluate(&c, 1).unwrap_err().input, Some(1));
}
#[test]
fn expression_limits_and_invalid_shapes() {
    let mut e = "0".into();
    for _ in 0..31 {
        e = format!(r#"[add {e} 0]"#)
    }
    assert!(parse_contract(&contract(&format!("[{e} 0 0]"), 64)).is_ok());
    e = format!(r#"[add {e} 0]"#);
    assert_eq!(
        parse_contract(&contract(&format!("[{e} 0 0]"), 64))
            .unwrap_err()
            .status,
        Status::Unresolved
    );
    let mut e = "0".into();
    for _ in 0..7 {
        e = format!(r#"[add {e} {e}]"#)
    }
    assert_eq!(
        parse_contract(&contract(&format!("[{e} 0 0]"), 64))
            .unwrap_err()
            .status,
        Status::Unresolved
    );
    for outputs in [
        "[0 0]",
        r#"[[add 0] 0 0]"#,
        r#"[[if [le 0 1] 0] 0 0]"#,
        r#"[[if [gt 0 1] 0 0] 0 0]"#,
        "[+ 0 0]",
        "[65536 0 0]",
    ] {
        assert!(parse_contract(&contract(outputs, 64)).is_err())
    }
}
#[test]
fn evidence_tamper_stream() {
    let c = parse_contract(CONTRACT).unwrap();
    let p = parse_program(PROGRAM).unwrap();
    let mut bytes = Vec::new();
    replay_with(
        |k, t| {
            bytes.extend(t.record(k));
            Ok(())
        },
        &p,
        Some(&c),
    )
    .unwrap();
    assert_eq!(check_stream(&c, &p, &bytes).unwrap().inputs, 65536);
    // Replace k=2048 by a second k=2047 of equal row width.
    let mut duplicate = bytes.clone();
    let prev = duplicate[2047 * 21..2048 * 21].to_vec();
    duplicate[2048 * 21..2049 * 21].copy_from_slice(&prev);
    assert_eq!(
        check_stream(&c, &p, &duplicate).unwrap_err().input,
        Some(2048)
    );
    assert!(check_stream(&c, &p, &bytes[..bytes.len() - 1]).is_err());
    let mut tag = bytes.clone();
    tag[10] = 4;
    assert_eq!(check_stream(&c, &p, &tag).unwrap_err().input, Some(0));
    let mut extra = bytes;
    extra.push(0);
    assert_eq!(
        check_stream(&c, &p, &extra).unwrap_err().code,
        "stream.trailing"
    );
}
#[test]
fn alignment_constraints_and_all_input_equality() {
    let a = parse_contract(CONTRACT).unwrap();
    let b = parse_contract(include_bytes!("../testdata/independent.trc")).unwrap();
    compare_contracts(&a, &b).unwrap();
    let raw = String::from_utf8(CONTRACT.to_vec())
        .unwrap()
        .replace("maxTicks 16", "maxTicks 17");
    let b = parse_contract(raw.as_bytes()).unwrap();
    assert_eq!(
        compare_contracts(&a, &b).unwrap_err().code,
        "alignment.constraints"
    );
}
#[test]
fn tick_bound_and_trace_bound() {
    let p = parse_program(PROGRAM).unwrap();
    let text = String::from_utf8(CONTRACT.to_vec())
        .unwrap()
        .replace("maxTicks 16", "maxTicks 5");
    assert_eq!(
        check_finite(&parse_contract(text.as_bytes()).unwrap(), &p)
            .unwrap_err()
            .code,
        "replay.ticks"
    );
    let mut image = hex("554d313601004000");
    for _ in 0..63 {
        image.extend([2, 0, 0, 0])
    }
    image.extend([18, 0, 0, 0]);
    assert_eq!(trace(&decode(&image).unwrap(), 65535).ticks(), 64);
}

#[test]
fn a04_unknown_or_budget_exhaustion_preserves_remaining_goal() {
    let p = parse_program(PROGRAM).unwrap();
    let error = replay_with(
        |k, _| {
            if k == 9 {
                Err(unresolved("proof.budget", "remaining goal: evaluate inputs 9..65535").at(k))
            } else {
                Ok(())
            }
        },
        &p,
        None,
    )
    .unwrap_err();
    assert_eq!(error.status, Status::Unresolved);
    assert!(error.detail.contains("9..65535"));
    let future = String::from_utf8(CONTRACT.to_vec())
        .unwrap()
        .replace("UM16", "UM17");
    assert_eq!(
        parse_contract(future.as_bytes()).unwrap_err().status,
        Status::Unresolved
    );
    assert_eq!(
        decode(&hex("554d31360100010000000000")).unwrap_err().status,
        Status::Reject
    );
}

const ONE: &[u8] = b"UM16\x01\x00\x01\x00\x12\x00\x0f\x01";
#[test]
fn accepts_correct_framing() {
    let mut words = frame(ONE).unwrap();
    assert_eq!(words.len(), 1);
    assert_eq!(words.next(), Some([18, 0, 15, 1].as_slice()));
    let mut largest = b"UM16\x01\x00\x40\x00".to_vec();
    largest.resize(8 + 4 * 64, 0);
    // Framing accepts full words even when the opcode is invalid.
    assert_eq!(frame(&largest).unwrap().len(), 64);
}
#[test]
fn rejects_bad_header_fields() {
    use FrameError::*;
    for (index, bad, error) in [
        (0, 0, Header),
        (4, 2, Version),
        (5, 1, Reserved),
        (6, 0, Count),
        (6, 65, Count),
        (7, 1, Count),
    ] {
        let mut changed = ONE.to_vec();
        changed[index] = bad;
        assert_eq!(frame(&changed).unwrap_err(), error);
    }
}
#[test]
fn rejects_truncation_and_trailing_data() {
    for i in 0..ONE.len() {
        assert!(frame(&ONE[..i]).is_err());
    }
    let mut changed = ONE.to_vec();
    changed.push(0);
    assert_eq!(frame(&changed).unwrap_err(), FrameError::Length);
}

#[test]
fn compact_grammar_boundaries() {
    for body in [
        "0",
        "18446744073709551615",
        "+",
        "-",
        "~",
        "true",
        "null",
        "_",
        ".",
        "$",
        "/",
        "@",
        "a:+-09",
        "[]",
        "()",
        "[ 0\t+\r\n- ~ [] () ]",
        "( '0' 1 x [] )",
        "''",
        "'é😀'",
        "'\\u{1f600}'",
        "'\\u{000041}'",
        "'\\n\\t\\r\\\\\\\''",
    ] {
        let raw = format!("!1 {body}");
        let v = compact::parse(raw.as_bytes()).unwrap_or_else(|e| panic!("{raw:?}: {e}"));
        assert_eq!(compact::parse(&compact::encode(&v).unwrap()).unwrap(), v);
    }
    for body in [
        "",
        "01",
        "00",
        "18446744073709551616",
        "-1",
        "+1",
        "1.0",
        "1e0",
        "[0,1]",
        "[0[]]",
        "[[]()]",
        "[+-]",
        "(a 0 b)",
        "(0 x)",
        "(a[0])",
        "(a 0b 1)",
        "[a'b']",
        "{}",
        "\"x\"",
        "[] []",
        "// comment",
        "'\\u{}'",
        "'\\u{1234567}'",
        "'\\u{d800}'",
        "'\\u{dfff}'",
        "'\\u{110000}'",
        "'\\u0041'",
        "'\\b'",
        "'\\f'",
        "'\\/'",
        "'\\\"'",
        "'\\x41'",
        "'a\x7f'",
        "'a\0'",
        "'a\n'",
        "[0\x0b1]",
        "'unterminated",
    ] {
        let raw = format!("!1 {body}");
        assert!(compact::parse(raw.as_bytes()).is_err(), "{raw:?}");
    }
    for raw in [
        b"!1\t0".as_slice(),
        b" !1 0",
        b"!2 0",
        b"!u1\nret 0 0 0\n",
        b"\xef\xbb\xbf!1 0",
        b"!1 '\xff'",
        b"{}",
        b"null",
        b"[]",
    ] {
        assert!(compact::parse(raw).is_err(), "{raw:?}");
    }
    for body in [
        "(a 1 a 2)",
        "(a 1 '\\u{61}' 2)",
        "[ (é 1) ]",
        "(x (a 1 'a' 2))",
        "('😀' 0 '\\u{1F600}' 1)",
    ] {
        assert!(compact::parse(format!("!1 {body}").as_bytes()).is_err());
    }
    // Keys are scalar sequences with no normalization.
    let v = compact::parse("!1 ('é' 0 'é' 1)".as_bytes()).unwrap();
    assert!(matches!(v,Value::Object(o) if o.len()==2));
    assert_eq!(
        compact::parse(b"!1 [true false null]").unwrap(),
        Value::Array(vec![
            Value::String("true".into()),
            Value::String("false".into()),
            Value::String("null".into())
        ])
    );
}

#[test]
fn compact_writer_exact_and_limits() {
    let v = compact::parse(
        br"!1 (z + 'a' '\u{0}\u{7F}\n\r\t\\\'' x 'abc' n '123' zero '' un '\u{1f600}' slash '/')",
    )
    .unwrap();
    assert_eq!(
        compact::encode(&v).unwrap(),
        "!1 (a '\\u{0}\\u{7f}\\n\\r\\t\\\\\\\'' n '123' slash / un '😀' x abc z + zero '')"
            .as_bytes()
    );
    for n in ["", "01", "-1", "1.0", "18446744073709551616"] {
        assert!(compact::encode(&Value::Number(n.into())).is_err());
    }
    for containers in [128, 129] {
        let raw = format!("!1 {}0{}", "[".repeat(containers), "]".repeat(containers));
        let parsed = compact::parse(raw.as_bytes());
        if containers == 128 {
            assert!(parsed.is_ok());
        } else {
            assert_eq!(parsed.unwrap_err().status, Status::Unresolved);
        }
        let mut v = Value::Null;
        for _ in 0..containers {
            v = Value::Array(vec![v]);
        }
        assert_eq!(compact::encode(&v).is_ok(), containers == 128);
    }
    let raw = format!("!1 '{}'", "a".repeat(compact::MAX_BYTES - 5));
    assert_eq!(raw.len(), compact::MAX_BYTES);
    assert!(compact::parse(raw.as_bytes()).is_ok());
    assert_eq!(
        compact::parse(format!("{raw} ").as_bytes())
            .unwrap_err()
            .status,
        Status::Unresolved
    );
    let objective = format!("!1 '{}'", "x".repeat(1024 * 1024 - 5));
    assert!(compact::parse_with_limit(objective.as_bytes(), 1024 * 1024).is_ok());
    assert_eq!(
        compact::parse_with_limit(format!("{objective} ").as_bytes(), 1024 * 1024)
            .unwrap_err()
            .status,
        Status::Unresolved
    );
}

#[test]
fn compact_source_strictness_and_identity() {
    for raw in [
        "!u1",
        "!u1\n",
        "!u1\n\nret 0 0 0",
        "!u1\nret 0 0 0\n\n",
        "!u1\nret 0 0 0\r",
        "!u1\nRET 0 0 0",
        "!u1\nret 0,0,0",
        "!u1\nret 0 0 0 #x",
        "!u1\nret 0 0",
        "!u1\nret 0 0 0 0",
        "!u1\nret 16 0 0",
        "!u1\nret 01 0 0",
        "!u1\nret +1 0 0",
        "!u1\nret 0 0 18446744073709551616",
        "!u1\nconst 0 65536\nret 0 0 0",
        "!u1\njmp 0",
        "!u1\nmov 0 0",
        "!u1\nret 0 0 0\nnope 0",
        "!u1\nshr 0 0 16\nret 0 0 0",
        "!u1\nbr0 0 2\nret 0 0 0",
        "!u1\nret 0 0 0\n ",
        " !u1\nret 0 0 0",
        "!1 (format um.program/1 profile UM16 code [[ret 0 0 0]])",
    ] {
        assert!(parse_program(raw.as_bytes()).is_err(), "{raw:?}");
    }
    assert!(parse_program(include_bytes!("../../../design/examples/split/split.trame")).is_err());
    assert!(
        parse_contract(include_bytes!(
            "../../../design/examples/split/contract.json"
        ))
        .is_err()
    );
    let variant = b"!u1\r\n \tret\t0  0 0 \t\r\n";
    let p = parse_program(variant).unwrap();
    assert_eq!(p.raw(), variant);
    assert_eq!(encode_program(&p), b"!u1\nret 0 0 0\n");
    let base = parse_contract(CONTRACT).unwrap();
    let raw = String::from_utf8(CONTRACT.to_vec())
        .unwrap()
        .replace("split-v1", "'split-v1'")
        + "\n";
    let alt = parse_contract(raw.as_bytes()).unwrap();
    compare_contracts(&base, &alt).unwrap();
    assert_eq!(alt.raw(), raw.as_bytes());
    assert_ne!(base.raw(), alt.raw());
    let raw = raw.replace("split-v1", "other-id");
    assert_eq!(
        compare_contracts(&base, &parse_contract(raw.as_bytes()).unwrap())
            .unwrap_err()
            .code,
        "alignment.constraints"
    );
    let substituted = parse_program(b"!u1\nret 0 0 0\n").unwrap();
    assert_eq!(
        check_finite(&base, &substituted).unwrap_err().code,
        "replay.result"
    );
    let raw = format!("!u1\n{}", "ret 0 0 0\n".repeat(65));
    assert!(parse_program(raw.as_bytes()).is_err());
}

#[test]
fn every_valid_isa_vector_source_roundtrip() {
    let f = fixture(include_bytes!("../testdata/isa.trc"));
    let mut count = 0;
    for v in field(&f, "vectors").array().unwrap() {
        if let Ok(code) = decode(&hex(field(v, "hex").string().unwrap())) {
            let raw = encode_program(&code);
            let parsed = parse_program(&raw).unwrap();
            assert_eq!(parsed.instructions(), code.instructions());
            assert_eq!(parsed.raw(), raw);
            assert_eq!(encode_program(&parsed), raw);
            count += 1;
        }
    }
    assert_eq!(count, 16);
}

#[test]
fn compact_record_fields_and_schema_limits() {
    for max in [0, 65] {
        assert!(parse_contract(&contract("[0 0 0]", max)).is_err());
    }
    let good = String::from_utf8(CONTRACT.to_vec()).unwrap();
    for raw in [
        good.replace("effects []", "effects [x]"),
        good.replace("effects []", "effects ()"),
        good.replace("revision 1", "revision 0"),
        good.replace("revision 1", "revision 2147483648"),
        good.replace("objective split-v1", "objective 'bad id'"),
        good.replace("revision 1", "revision '1'"),
        good.replace("effects []", "extra 0 effects []"),
        good.replace("effects []", ""),
        good.replace("effects []", "effects [] effects []"),
    ] {
        assert!(parse_contract(raw.as_bytes()).is_err(), "{raw}");
    }
    let nested = format!("!1 {}0{}", "(x ".repeat(128), ")".repeat(128));
    assert!(compact::parse(nested.as_bytes()).is_ok());
    let nested = format!("!1 {}0{}", "(x ".repeat(129), ")".repeat(129));
    assert_eq!(
        compact::parse(nested.as_bytes()).unwrap_err().status,
        Status::Unresolved
    );
    // Historical object, tuple arrays and alternative source versions cannot enter the source port.
    for raw in [
        "!u2\nret 0 0 0\n",
        "!s1 (code [])",
        "!w1 (code [])",
        "!1 [[ret 0 0 0]]",
    ] {
        assert!(parse_program(raw.as_bytes()).is_err());
    }
}

#[test]
fn compact_maximum_program_and_boundary_literals() {
    let source = format!("!u1\n{}ret 15 0 15\n", "const 15 65535\n".repeat(63));
    let p = parse_program(source.as_bytes()).unwrap();
    assert_eq!(p.instructions().len(), 64);
    assert_eq!(trace(&p, 9).result, [65535, 9, 65535]);
    assert_eq!(trace(&p, 9).ticks(), 64);
    for operand in [
        "1e0",
        "1.0",
        "-1",
        "0x1",
        "+1",
        "01",
        "18446744073709551616",
    ] {
        let source = format!("!u1\nconst 0 {operand}\nret 0 0 0");
        assert!(parse_program(source.as_bytes()).is_err());
        assert!(Value::Number(operand.into()).uint(u64::MAX).is_err());
    }
}

#[test]
fn ordinary_roots_cannot_impersonate_dedicated_sources() {
    use std::collections::BTreeMap;
    for format in ["um.program/1", "trame.systems/1", "trame.web-app/1"] {
        for key in ["format", "'format'", "'\\u{66}ormat'"] {
            for spelling in [format.to_string(), format!("'{format}'")] {
                let raw = format!("!1 ({key} {spelling} code [])");
                assert_eq!(
                    compact::parse(raw.as_bytes()).unwrap_err().code,
                    "transport.source"
                );
                assert_eq!(
                    compact::parse_with_limit(raw.as_bytes(), 1024 * 1024)
                        .unwrap_err()
                        .code,
                    "transport.source"
                );
            }
        }
        let root = Value::Object(BTreeMap::from([
            ("format".into(), Value::String(format.into())),
            ("code".into(), Value::Array(vec![])),
        ]));
        assert_eq!(compact::encode(&root).unwrap_err().code, "transport.source");
        // A nested descriptor/reference is data and cannot enter a dedicated source port.
        for nested in [
            Value::Array(vec![root.clone()]),
            Value::Object(BTreeMap::from([("subject".into(), root.clone())])),
        ] {
            let raw = compact::encode(&nested).unwrap();
            assert_eq!(compact::parse(&raw).unwrap(), nested);
            assert!(parse_program(&raw).is_err());
        }
    }
}
