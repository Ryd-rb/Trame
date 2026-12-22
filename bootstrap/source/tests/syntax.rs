use trame_source::{encode, migrate, parse};

#[test]
fn exact_nested_values_and_names_survive_migration() {
    let legacy = b"!k1 (name mix entry run const (x [hex '80000000']) decls [[fn mix [a i32 b buf c bool] i32 [[if c [[put b 0 a]] [[put b 0 2]]] [ret a]]] [fn run [] void [[mix 1 2 +] [ret]]]])";
    let expected = trame_compact::parse(&[b"!1 ", &legacy[4..]].concat()).unwrap();
    let text = migrate(legacy).unwrap();
    assert_eq!(parse(text.as_bytes(), b'k').unwrap(), expected);
    assert!(!text.contains(['[', ']']));
    assert!(text.contains("fn mix i a b:m c:b :"));
    assert_eq!(encode(&expected, b'k').unwrap(), text);
}

#[test]
fn arbitrary_records_and_vectors_preserve_every_field() {
    for profile in b"kgab" {
        let legacy = format!(
            "!{}1 (name 'ret' data [[f4 f0 f1] [f4 [f2 f1] f0 f1]] nested (empty [] names [mix fn return vec4 f4]) bool + text 'literal [brackets]')",
            *profile as char
        );
        let expected = trame_compact::parse(&[b"!1 ", &legacy.as_bytes()[4..]].concat()).unwrap();
        let text = migrate(legacy.as_bytes()).unwrap();
        assert_eq!(parse(text.as_bytes(), *profile).unwrap(), expected);
    }
}

#[test]
fn malformed_or_legacy_source_fails_closed() {
    for text in [
        "!k1 (name old)",
        "!k2 (x [])",
        "!k2 (x :01 a)",
        "!k2 (x :2 a)",
        "!k2 (x 1 x 2)",
        "!k2 (x 1) extra",
        "!g2 (x 1)",
        "!k2 (x : a)",
        "!k2 (x :\na)",
        "!k2 (x :\n  a b\n)",
        "!k2 (x :\n  a\n   b\n)",
        "!k2 (x\t1)",
        "!k2 (x 'unterminated)",
        "!k2 (x :99999999999999999999999)",
        "!k2 (x :+1 a)",
        "!k2 (x :1 a)\x0c",
        "!k2 (x :\n  return add 1\n  2\n)",
        "!k2 (x 'bad\\q')",
        "!k2 (decls :\n  fn f i a: :0\n)",
    ] {
        assert!(parse(text.as_bytes(), b'k').is_err(), "accepted {text}");
    }
    assert!(parse(&[0xff], b'k').is_err());
    assert!(parse(b"!k2 :0", b's').is_err());
    let deep = format!("!k2 {}0", ":1 ".repeat(130));
    assert!(parse(deep.as_bytes(), b'k').is_err());
}

#[test]
fn forward_calls_remain_explicit_and_never_steal_a_scalar() {
    let legacy = b"!k1 (decls [[fn a [] i32 [[ret [b 1]]]] [fn b [x i32] i32 [[ret x]]]] entry a name x const ())";
    let v = trame_compact::parse(&[b"!1 ", &legacy[4..]].concat()).unwrap();
    let text = migrate(legacy).unwrap();
    assert_eq!(parse(text.as_bytes(), b'k').unwrap(), v);
}

#[test]
fn compact_arithmetic_and_float_forms_preserve_typed_names_and_spelling() {
    for (profile, body) in [
        (
            b'k',
            "(decls [[fn run [s view i i32] i32 [[ret [muldiv [addw [get s i] 1] [asr [shl 2 3] 1] 2]]]]] text 's.i' name zero)",
        ),
        (
            b'g',
            "(decls [[fn zero [] f4 [[ret [f4 f0 f1 f.5 f-0.25]]]] [fn one [] f4 [[ret [zero]]]]] literals [zero one f0 f1 f.5 f0.5 f-1.25] swizzle x.y)",
        ),
    ] {
        let old = format!("!{}1 {body}", profile as char);
        let v = trame_compact::parse(&[b"!1 ", &old.as_bytes()[4..]].concat()).unwrap();
        let new = migrate(old.as_bytes()).unwrap();
        assert_eq!(parse(new.as_bytes(), profile).unwrap(), v);
    }
}

#[test]
fn row_operations_enforce_exact_arity_without_renaming_labels() {
    for row in ["return", "ret 1", "otherwise + :0", "if + :0 :0"] {
        let source = format!("!k2 (decls :\n  fn run v ::\n    {row}\n)");
        let error = parse(source.as_bytes(), b'k').unwrap_err();
        assert!(error.contains("line 3"), "{error}");
    }
    let app = parse(b"!a2 (labels ::\n  return TITLE 16 bold\n)", b'a').unwrap();
    assert_eq!(app["labels"][0][0].as_str(), Some("return"));
    let malformed = b"!k1 (data [[ret 1 2] [if + [] [] []]])";
    assert!(migrate(malformed).is_ok());
}

#[test]
fn imported_call_arities_are_explicit_used_and_never_derived_from_data() {
    let source = b"!k2 uses yes:2\n(name sample entry run const () decls :\n  fn run b yes ::\n    return yes 'yes' 1\n)";
    let value = parse(source, b'k').unwrap();
    assert_eq!(value["decls"][0][4][0][1][0].as_str(), Some("yes"));
    let legacy =
        b"!k1 (name sample entry run const () decls [[fn run [x i32] i32 [[ret [add [foreign x] [add [foreign x] [foreign x]]]]]]])";
    let text = migrate(legacy).unwrap();
    assert!(text.starts_with("!k2 uses foreign:1\n"), "{text}");
    for input in [
        "!k2 uses f:1 (name unused)",
        "!k2 uses ret:0 (decls :1 fn run v :1 ret)",
        "!k2 uses muldiv:3 (decls :1 fn run i :1 return */ 1 1 1)",
        "!k2 uses bits:2 (decls :1 fn run i :1 return :3 bits 0 1)",
        "!k2 uses f:01 (name bad)",
        "!k2 uses f:1 f:1 (name duplicate)",
        "!k2 uses f:1 (decls :1 fn f i x :0)",
        "!k2 uses f:2 (decls :1 fn run i :1 return f 1)",
    ] {
        assert!(parse(input.as_bytes(), b'k').is_err(), "{input}");
    }
    let data = migrate(b"!k1 (data [[foreign 1] [foreign 1 2]])").unwrap();
    assert!(!data.contains("uses"));
    let rows =
        migrate(b"!k1 (decls [[fn run [] void [[foreign 1] [foreign 1] [foreign 1] [ret]]]])")
            .unwrap();
    assert!(!rows.contains("uses"));
    assert!(parse(data.as_bytes(), b'k').is_ok());
}

#[test]
fn fixed_vector_constructors_are_safe_inside_nonfinal_operands() {
    let legacy = b"!g1 (expr [mix [f3 f0 f1 f.5] [f3 f1 f0 f.25] f.5])";
    let text = migrate(legacy).unwrap();
    assert!(
        text.contains("mix v3 zero one .5 v3 one zero .25 .5"),
        "{text}"
    );
    assert!(parse(b"!g2 (x v3 zero one)", b'g').is_err());
}

#[test]
fn packed_rows_keep_one_line_indent_through_a_nested_branch() {
    let rows = (0..32)
        .map(|i| format!("let v{i} {i}"))
        .collect::<Vec<_>>()
        .join("; ");
    let text = format!(
        "!k2 (name packed entry run const () decls :\n  fn run i ::\n    {rows}; otherwise + ::\n      set v0 3\n    ::\n      set v1 4\n    return add v0 v1\n)"
    );
    let v = parse(text.as_bytes(), b'k').unwrap();
    let body = v["decls"][0][4].as_array().unwrap();
    assert_eq!(body.len(), 34);
    assert_eq!(body[32].as_array().unwrap().len(), 4);
}

#[test]
fn bits_tail_shortening_preserves_nonfinal_counts_names_and_truncation() {
    let legacy = b"!k1 (name flags entry run const (bits 3 mask [bits 0 2 7]) decls [[fn run [] i32 [[ret [add [bits 0 2] [bits bits 7]]]]]])";
    let expected = trame_compact::parse(&[b"!1 ", &legacy[4..]].concat()).unwrap();
    let text = migrate(legacy).unwrap();
    assert!(text.contains("mask bits 0 2 7"), "{text}");
    assert!(text.contains("add :3 bits 0 2 bits 'bits' 7"), "{text}");
    assert_eq!(parse(text.as_bytes(), b'k').unwrap(), expected);
    for bad in ["!k2 (x bits)", "!k2 (x add bits 0 1)", "!k2 (x :3 bits 0)"] {
        assert!(parse(bad.as_bytes(), b'k').is_err(), "{bad}");
    }
}

#[test]
fn every_encoder_caller_gets_the_roundtrip_and_depth_guards() {
    let incompatible = trame_compact::parse(b"!1 (decls [[fn run [x m] m [[ret x]]]])").unwrap();
    assert!(encode(&incompatible, b'k').is_err());
    let mut deep = trame_compact::Value::Number(0);
    for _ in 0..130 {
        deep = trame_compact::Value::Array(vec![deep]);
    }
    assert!(encode(&deep, b'k').is_err());
}
