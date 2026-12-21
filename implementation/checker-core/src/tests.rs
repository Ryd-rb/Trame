use super::*;
use crate::json::Value;
const CONTRACT: &[u8] = include_bytes!("../../../design/examples/split/contract.json");
const PROGRAM: &[u8] = include_bytes!("../../../design/examples/split/split.trame");
fn fixture(raw: &[u8]) -> Value {
    json::parse(raw).unwrap()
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
fn serialize(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.clone(),
        Value::String(s) => format!("{s:?}"),
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(serialize).collect::<Vec<_>>().join(",")
        ),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!("{k:?}:{}", serialize(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}
fn edited(edits: &[(usize, Value)]) -> CheckedCode {
    let mut v = fixture(PROGRAM);
    let Value::Object(ref mut o) = v else {
        panic!()
    };
    let Value::Array(a) = o.get_mut("code").unwrap() else {
        panic!()
    };
    for (i, t) in edits {
        a[*i] = t.clone()
    }
    parse_program(serialize(&v).as_bytes()).unwrap()
}
#[test]
fn isa_corpus() {
    let f = fixture(include_bytes!("../../../design/fixtures/isa.json"));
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
    let expected = fixture(include_bytes!("../../../design/examples/split/replay.json"));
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
    let f = fixture(include_bytes!("../../../design/fixtures/mutations.json"));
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
    format!(r#"{{"format":"um.contract/1","profile":"UM16","revision":1,"objective":"test","input":"u16","outputs":{outputs},"maxTicks":{max_ticks},"effects":[]}}"#).into_bytes()
}
#[test]
fn a71_mathematical_sum_failing_observable() {
    let c = parse_contract(&contract(r#"[["if",["lt",["add","k",1],2],1,0],0,0]"#, 64)).unwrap();
    let code=parse_program(br#"{"format":"um.program/1","profile":"UM16","code":[["const",1,1],["addw",2,0,1],["const",3,2],["ult",4,2,3],["ret",4,5,5]]}"#).unwrap();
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
        huge = format!(r#"["mul",{huge},{huge}]"#)
    }
    let c = parse_contract(&contract(
        &format!(
            r#"[["sub",{huge},{huge}],["add",["sub",0,1],1],["if",["eq","k","k"],"k",["sub",0,1]]]"#
        ),
        64,
    ))
    .unwrap();
    for k in [0, 1, 65535] {
        assert_eq!(evaluate(&c, k).unwrap(), [0, 0, k])
    }
    let c = parse_contract(&contract(r#"[["sub",0,"k"],0,0]"#, 64)).unwrap();
    assert_eq!(evaluate(&c, 1).unwrap_err().code, "contract.range");
    let c = parse_contract(&contract(r#"[["add",65535,"k"],0,0]"#, 64)).unwrap();
    assert_eq!(evaluate(&c, 1).unwrap_err().input, Some(1));
}
#[test]
fn strict_transport_and_record_shapes() {
    for raw in [br#"{"format":"um.program/1","\u0066ormat":"um.program/1","profile":"UM16","code":[["ret",0,0,0]]}"#.as_slice(),
 br#"{"format":"um.program/1","profile":"UM16","code":[["ret",16,0,0]]}"#,
 br#"{"format":"um.program/1","profile":"UM16","code":[["ret",0,0,0]],"extra":0}"#,
 br#"{"format":"um.program/1","profile":"UM16","code":[["const",0,65536],["ret",0,0,0]]}"#] {assert!(parse_program(raw).is_err())}
    for raw in [
        b"01".as_slice(),
        b"-1",
        b"1.0",
        b"1e0",
        b"1E2",
        b"+1",
        b"true false",
        b"[0,]",
        b"{\"x\":1,}",
        b"\xef\xbb\xbf{}",
        b"\xff",
        br#""\ud800""#,
        br#""\udc00""#,
        br#""\ud800\u0000""#,
    ] {
        assert!(json::parse(raw).is_err(), "{raw:?}")
    }
    assert_eq!(
        json::parse(br#""\ud83d\ude00""#).unwrap().string().unwrap(),
        "😀"
    );
    assert_eq!(
        json::parse("\"é😀\"".as_bytes()).unwrap().string().unwrap(),
        "é😀"
    );
    let ok = format!("{}0{}", "[".repeat(128), "]".repeat(128));
    assert!(json::parse(ok.as_bytes()).is_ok());
    let bad = format!("{}0{}", "[".repeat(129), "]".repeat(129));
    assert_eq!(
        json::parse(bad.as_bytes()).unwrap_err().status,
        Status::Unresolved
    );
    let oversized = vec![b' '; 4 * 1024 * 1024 + 1];
    assert_eq!(
        json::parse(&oversized).unwrap_err().status,
        Status::Unresolved
    );
    let big = format!("\"{}\"", "a".repeat(4 * 1024 * 1024 - 2));
    assert!(json::parse(big.as_bytes()).is_ok());
    for max in [0, 65] {
        assert!(parse_contract(&contract("[0,0,0]", max)).is_err())
    }
}
#[test]
fn expression_limits_and_invalid_shapes() {
    let mut e = "0".into();
    for _ in 0..31 {
        e = format!(r#"["add",{e},0]"#)
    }
    assert!(parse_contract(&contract(&format!("[{e},0,0]"), 64)).is_ok());
    e = format!(r#"["add",{e},0]"#);
    assert_eq!(
        parse_contract(&contract(&format!("[{e},0,0]"), 64))
            .unwrap_err()
            .status,
        Status::Unresolved
    );
    let mut e = "0".into();
    for _ in 0..7 {
        e = format!(r#"["add",{e},{e}]"#)
    }
    assert_eq!(
        parse_contract(&contract(&format!("[{e},0,0]"), 64))
            .unwrap_err()
            .status,
        Status::Unresolved
    );
    for outputs in [
        "[0,0]",
        r#"[["add",0],0,0]"#,
        r#"[["if",["le",0,1],0],0,0]"#,
        r#"[["if",["gt",0,1],0,0],0,0]"#,
        "[true,0,0]",
        "[65536,0,0]",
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
    let b = parse_contract(include_bytes!(
        "../../../design/examples/exchange/independent.json"
    ))
    .unwrap();
    compare_contracts(&a, &b).unwrap();
    let raw = String::from_utf8(CONTRACT.to_vec())
        .unwrap()
        .replace("\"maxTicks\": 16", "\"maxTicks\": 17");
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
        .replace("\"maxTicks\": 16", "\"maxTicks\": 5");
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
