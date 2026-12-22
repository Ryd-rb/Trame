use trame_compact::{DEPTH, LIMIT, Value, encode, from_slice, parse, to_vec, value};

#[test]
fn all_values_are_injective_and_canonical() {
    let v = value!({"é":true,"a":[0,18446744073709551615u64,"0","01","null",false,null,"a:b-c+5","$ref","/x/~","x\ty\nz\r'\\\x7f\0😀"],"empty":{}});
    let raw = encode(&v).unwrap();
    assert_eq!(parse(&raw).unwrap(), v);
    assert_eq!(encode(&parse(&raw).unwrap()).unwrap(), raw);
    assert_eq!(
        std::str::from_utf8(&raw).unwrap(),
        "!1 (a [0 18446744073709551615 '0' '01' null - ~ a:b-c+5 $ref '/x/~' 'x\\ty\\nz\\r\\'\\\\\\u{7f}\\u{0}😀'] empty () 'é' +)"
    );
    assert_eq!(
        parse(b"!1  (\n'x' '\\u{1F600}'  s  'a\\'b' )\t").unwrap(),
        value!({"s":"a'b","x":"😀"})
    );
    assert_ne!(parse(b"!1 'true'").unwrap(), Value::Bool(true));
}
#[test]
fn malformed_grammar_never_falls_back() {
    for s in [
        "true",
        "1",
        "[]",
        "{}",
        "{\"format\":\"um.program/1\"}",
        "!1 {\"a\":1}",
        "!1(hi 1)",
        "!2 x",
        " !1 ~",
        "!1 ",
        "!1 \u{feff}x",
        "!1 1 2",
        "!1 ('a' 0 a 1)",
        "!1 (x 1 '\\u{78}' 2)",
        "!1 [+~]",
        "!1 [[a][]]",
        "!1 [1,2]",
        "!1 [a [b]x]",
        "!1 [a",
        "!1 (x)",
        "!1 (1 value)",
        "!1 (a + z)",
        "!1 (a 1 a 1)",
        "!1 'a'X",
        "!1 'a\n'",
        "!1 'a\\b'",
        "!1 '\\u{d800}'",
        "!1 '\\u{0fff111}'",
        "!1 '\\u{110000}'",
        "!1 '\\u{}'",
        "!1 \"1\"",
        "!1 00",
        "!1 0.1",
        "!1 1e1",
        "!1 +1",
        "!1 -1",
        "!1 18446744073709551616",
        "!1 (format um.program/1 profile UM16 code [[ret 0 0 0]])",
        "!1 (format trame.systems/1)",
        "!1 (format trame.web-app/1)",
        "!s1 (format trame.systems/1)",
        "!w1 (profile web-app/1)",
        "!s1 []",
        "!w1 ()x",
    ] {
        assert!(parse(s.as_bytes()).is_err(), "accepted {s:?}");
    }
    assert!(parse(b"!1 '\xff'").is_err());
}
#[test]
fn dedicated_source_forms_preserve_typed_operands() {
    let v = parse(b"!u1\r\n  const  1\t65535\r\nret 1 1 1\t").unwrap();
    assert_eq!(
        v,
        value!({"format":"um.program/1","profile":"UM16","code":[["const",1,65535],["ret",1,1,1]]})
    );
    assert_eq!(to_vec(&v).unwrap(), b"!u1\nconst 1 65535\nret 1 1 1\n");
    for s in [
        "!u1",
        "!u1\n",
        "!u1 \nret 1 1 1",
        "!u1\nret 1 1 1\n\n",
        "!u1\nret 1 1 1\r",
        "!u1\nret 1 1 1\r\r\n",
        "!u1\nret 1 1 01",
        "!u1\nret 1 1 '1'",
        "!u1\nret 1 1 1 #",
        "!u1\nret 1\n\nret 1 1 1",
        "!u1\nret 1.0 1 1",
        "!u1\nRET 1 1 1",
    ] {
        assert!(parse(s.as_bytes()).is_err(), "accepted {s:?}");
    }
    for (header, format, profile) in [
        ("!s1", "trame.systems/1", "UM-S"),
        ("!w1", "trame.web-app/1", "web-app/1"),
    ] {
        let text = format!("{header} (name f parameters [[i u64] [lit '123']])");
        let v = parse(text.as_bytes()).unwrap();
        assert_eq!(v["format"], format);
        assert_eq!(v["profile"], profile);
        assert_eq!(v["parameters"][1][1], "123");
        assert_eq!(encode(&v).unwrap(), text.as_bytes());
    }
}
#[test]
fn parse_and_emit_limits_agree() {
    let good = format!("!1 {}0{}", "[".repeat(DEPTH), "]".repeat(DEPTH));
    let v = parse(good.as_bytes()).unwrap();
    assert_eq!(encode(&v).unwrap(), good.as_bytes());
    let bad = Value::Array(vec![v]);
    assert!(encode(&bad).is_err());
    let mut raw = b"!1 ~".to_vec();
    raw.resize(LIMIT, b' ');
    assert_eq!(parse(&raw).unwrap(), Value::Null);
    raw.push(b' ');
    assert_eq!(parse(&raw).unwrap_err().code, "transport.size");
    assert!(from_slice::<u8>(b"!1 '1'").is_err());
    assert!(from_slice::<u8>(b"!1 +").is_err());
}
