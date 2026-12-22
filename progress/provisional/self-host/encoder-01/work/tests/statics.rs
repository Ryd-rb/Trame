use num_traits::ToPrimitive;
use trame_bootstrap::{statics_frontend, statics_model};
use trame_systems_ir_provisional::{
    Module,
    ir::{Contract, Contracts},
    machine::Data,
};

fn program(decls: &str) -> String {
    format!("!s1 (name M entry f decls [{decls} [fn f [] [] c [[b [] [] [r ret []]]]]])")
}

fn run(raw: &str, words: usize) -> [u64; 2] {
    let m = statics_model(raw.as_bytes(), words, 250_000).unwrap_or_else(|e| panic!("{e:?} {raw}"));
    let result = m.result(0).expect("reader terminated");
    assert_eq!(m.allocation(1).unwrap().bytes(), raw.as_bytes());
    std::array::from_fn(|i| match &result[i] {
        Data::Int(_, n) => n.to_u64().unwrap(),
        _ => panic!(),
    })
}

fn check(decls: &str, status: u64) {
    let raw = program(decls);
    let [s, n] = run(&raw, 129 + 2 * raw.len());
    assert_eq!(s, status, "{raw} at {n}");
    if s == 0 {
        assert_eq!(n, 2)
    } else {
        assert!(n <= raw.len() as u64)
    }
    let contracts = Contracts::from([("c".into(), Contract::default())]);
    let independent = Module::decode(raw.as_bytes()).and_then(|x| x.validate(&contracts));
    assert_eq!(independent.is_ok(), s == 0, "{raw}: {independent:?}");
}
fn field(layout: &str, hex: &str, code: u64) {
    check(&format!("[static v {layout} '{hex}']"), code)
}

#[test]
fn scalar_sizes_and_decoded_spelling() {
    statics_frontend().unwrap();
    for size in [8, 16, 32, 64, 128] {
        for sign in ["i", "u"] {
            field(&format!("{sign}{size}"), &"ff".repeat(size / 8), 0)
        }
    }
    for (ty, hex, status) in [
        ("bool", "00", 0),
        ("bool", "01", 0),
        ("bool", "02", 55),
        ("bool", "10", 55),
        ("bool", "0\\u{31}", 0),
        ("u8", "ff00", 54),
        ("i16", "ff", 54),
        ("[pad '1']", "00", 0),
        ("[pad '2']", "0001", 55),
        ("[pad '1']", "00ff", 54),
        ("[array '2' bool]", "0100", 0),
        ("[array '2' bool]", "0102", 55),
        ("[array '2' [array '2' bool]]", "00010001", 0),
        ("[array '2' [array '2' bool]]", "00010002", 55),
    ] {
        field(ty, hex, status)
    }
}

#[test]
fn alignment_checks_inner_and_trailing_padding_each_time() {
    let layout = "[record [[a u8] [b u32] [c bool]]]";
    let bytes = "ab0000001122334401000000";
    field(layout, bytes, 0);
    for corrupt in [
        "ab0100001122334401000000",
        "ab0000001122334401000001",
        "ab0000001122334402000000",
    ] {
        field(layout, corrupt, 55)
    }
    field(layout, "ab0000001122334401", 54);
    field(&format!("[array '2' {layout}]"), &bytes.repeat(2), 0);
    field(
        &format!("[array '2' {layout}]"),
        &format!("{bytes}ab0000001122334401000001"),
        55,
    );
    let nested = "[record [[x [record [[x bool] [y u16]]]] [y [array '2' u8]]]]";
    field(nested, "0100ffffffaa", 0);
    field(nested, "0101ffffffaa", 55);
    field("[record [[x bool] [b [pad '2']] [a u8]]]", "010000ff", 0);
    field("[record [[x bool] [b [pad '2']] [a u8]]]", "010001ff", 55);
    field(
        "[record [[x bool] [b u128]]]",
        "01000000000000000000000000000000ffffffffffffffffffffffffffffffff",
        0,
    );
}

#[test]
fn invalid_nested_layouts_never_turn_into_a_prefix() {
    for layout in [
        "[pad '0']",
        "[pad 1]",
        "[pad '01']",
        "[pad '1' u8]",
        "[array '1']",
        "[array '1' u8 u8]",
        "[array '0' u8]",
        "[array '1' ptr]",
        "[foo u8]",
        "[record []]",
        "[record [x u8]]",
        "[record [[x u8]] u8]",
        "[record [[x bool u8]]]",
        "[record [['1' u8]]]",
        "[array '18446744073709551616' u8]",
    ] {
        field(layout, "00", 51)
    }
    field("[record [[x u8] ['\\u{78}' u8]]]", "0000", 52);
    for layout in [
        "[array '18446744073709551615' u128]",
        "[pad '2097153']",
        "[array '2097152' u16]",
        "[record [[x [pad '2097152']] [y u8]]]",
    ] {
        field(layout, "00", 53)
    }
}

#[test]
fn multiple_statics_reuse_caller_scratch() {
    let decls = "[static g [record [[x u8]]] 'ff'] [static h [record [[x bool]]] '01']";
    check(decls, 0);
    check(&decls.replace("'01'", "'02'"), 55);
    let raw = program(decls);
    let query = run(&raw, 0);
    assert_eq!(query[0], 15);
    let words = query[1] as usize;
    assert_eq!(run(&raw, words - 1), query);
    assert_eq!(run(&raw, words), [0, 2]);
}
