//! Source vectors from pinned encoder-01/tests/flow.rs. Run the same
//! cases through the installed pass, checking the typed control on failures.
use rivo_front::flow;
use trame_bootstrap::flow_frontend;
use trame_systems_ir_provisional::ir::{Contract, Contracts, Decl, Module};

fn check(raw: &str) -> u64 {
    let report = flow(raw.as_bytes(), 4096, 250_000).unwrap();
    if report.status != 0 {
        assert!(report.value <= raw.len() as u64);
        let control = Module::decode(raw.as_bytes()).and_then(|m| {
            let mut signatures = Contracts::new();
            for d in &m.decls {
                if let Decl::Function(f) = d {
                    signatures.insert(
                        f.contract.clone(),
                        Contract {
                            inputs: f.inputs.clone(),
                            outputs: f.outputs.clone(),
                            ..Default::default()
                        },
                    );
                }
            }
            m.validate(&signatures)
        });
        assert!(control.is_err(), "flow rejected but control accepted {raw}");
    }
    report.status.into()
}
fn function(ins: &str, outs: &str, body: &str) -> String {
    format!("!s1 (name M entry f decls [[fn f [{ins}] [{outs}] c [{body}]]])")
}

#[test]
fn function_entry_and_returns() {
    flow_frontend().unwrap();
    for (ins, outs, body, code) in [
        ("", "", "[b [] [] [r ret []]]", 0),
        ("bool", "bool", "[b [[x bool]] [] [r ret [x]]]", 0),
        ("bool", "", "[b [] [] [r ret []]]", 38),
        ("", "", "[b [[x u64]] [] [r ret []]]", 38),
        ("bool", "bool", "[b [[x u8]] [] [r ret [x]]]", 38),
        ("u64", "u64", "[b [[x u64]] [] [r ret []]]", 40),
        ("u64", "u32", "[b [[x u64]] [] [r ret [x]]]", 40),
        ("", "u16", "[b [] [] [r ret [[u16 '65535']]]]", 0),
        ("", "bool", "[b [] [] [r ret [[bool -]]]]", 0),
    ] {
        assert_eq!(check(&function(ins, outs, body)), code, "{body}");
    }
}

#[test]
fn scoped_use_before_bind_and_escaped_type_equality() {
    for (ins, outs, body, code) in [
        ("", "u8", "[b [] [] [r ret [unknown]]]", 35),
        ("", "u8", "[b [] [[s [[x u8]] [inv] [x]]] [r ret [x]]]", 35),
        (
            "",
            "u8",
            "[b [] [[s [[x u8]] [inv] [y]] [t [[y u8]] [inv] [x]]] [r ret [x]]]",
            35,
        ),
        (
            "u8",
            "u8",
            "[b [[x u8]] [[s [[y u8]] [inv] [x]]] [r ret [y]]]",
            0,
        ),
        (
            "u8",
            "u8",
            "[a [[x u8]] [] [s go [b []]]] [b [] [] [t ret [x]]]",
            35,
        ),
        (
            "u8",
            "u8",
            "[a [[x u8]] [] [s go [b [x]]]] [b [[x u8]] [] [t ret [x]]]",
            0,
        ),
        (
            "[task [[rx [[cell i8]]] [ticket D]]]",
            "[task [[rx [[cell i8]]] [ticket D]]]",
            "[b [[x ['task' [[rx [[cell 'i8']]] [ticket '\\u{44}']]]]] [] [r ret ['\\u{78}']]]",
            0,
        ),
        (
            "[ticket D]",
            "[ticket E]",
            "[b [[x [ticket D]]] [] [r ret [x]]]",
            40,
        ),
        (
            "[task [u8]]",
            "[task [u8 u8]]",
            "[b [[x [task [u8]]]] [] [r ret [x]]]",
            40,
        ),
    ] {
        assert_eq!(check(&function(ins, outs, body)), code, "{body}");
    }
}
#[test]
fn checks_every_arm_even_when_the_condition_is_constant() {
    let valid = "[a [] [] [s if [bool +] ['\\u{62}' [[u8 '2']]] [b [[u8 '3']]]]] [b [[y u8]] [] [r ret [y]]]";
    for (body, code) in [
        (valid.to_owned(), 0),
        (valid.replace("[bool +]", "[u8 '0']"), 41),
        (valid.replace("[b [[u8 '3']]]", "[missing [[u8 '3']]]"), 36),
        (valid.replace("[b [[u8 '3']]]", "[b []]"), 39),
        (valid.replace("[u8 '3']", "[u16 '3']"), 39),
        (valid.replace("[u8 '2']", "[u16 '2']"), 39),
        (valid.replace("[u8 '3']", "not_local"), 35),
        (valid.replace("[u8 '3']", "[u8 '256']"), 37),
    ] {
        assert_eq!(check(&function("", "u8", &body)), code, "{body}");
    }
    assert_eq!(
        check(&function(
            "",
            "",
            "[a [] [] [r ret []]] [b [] [] [q go [bad []]]]"
        )),
        36
    );
}
#[test]
fn implicit_results_are_only_bound_at_the_destination() {
    let raw = "!s1 (name M entry f decls [[import h pool c] [fn f [] [] c [
        [a [] [] [r try_alloc h [[u64 '8'] [u64 '1']] [b [[bool +]]] [c [[bool -]]]]]
        [b [[p ptr] [x bool]] [] [s ret []]]
        [c [[e u16] [x bool]] [] [t ret []]]
    ]]])";
    assert_eq!(check(raw), 0);
    for (old, new, code) in [
        ("h pool", "h procedure", 42),
        ("alloc h", "alloc wrong", 42),
        ("u64 '8'", "u32 '8'", 42),
        ("u64 '1'", "u16 '1'", 42),
        ("p ptr", "p u16", 39),
        ("e u16", "e ptr", 39),
        ("[e u16] [x bool]", "", 39),
        ("[bool -]", "[u16 '1']", 39),
        ("[bool +]", "p", 35),
    ] {
        assert_eq!(check(&raw.replace(old, new)), code, "{old} -> {new}");
    }
}
#[test]
fn exact_integer_text_and_range_without_host_conversion() {
    for (ty, ok, no) in [
        ("u8", "255", "256"),
        ("u16", "65535", "65536"),
        ("u32", "4294967295", "4294967296"),
        ("u64", "18446744073709551615", "18446744073709551616"),
        (
            "u128",
            "340282366920938463463374607431768211455",
            "340282366920938463463374607431768211456",
        ),
        ("i8", "-128", "-129"),
        ("i16", "32767", "32768"),
        ("i32", "-2147483648", "2147483648"),
        ("i64", "-9223372036854775808", "-9223372036854775809"),
        (
            "i128",
            "-170141183460469231731687303715884105728",
            "-170141183460469231731687303715884105729",
        ),
        (
            "i128",
            "170141183460469231731687303715884105727",
            "170141183460469231731687303715884105728",
        ),
    ] {
        for (x, status) in [(ok, 0), (no, 37)] {
            let body = format!("[a [] [] [r ret [[{ty} '{x}']]]]");
            assert_eq!(check(&function("", ty, &body)), status, "{ty} {x}");
        }
    }
    for (x, status) in [
        ("", 37),
        ("0", 0),
        ("-0", 37),
        ("-01", 37),
        ("-", 37),
        ("+1", 37),
        ("00", 37),
        (" 1", 37),
        ("١", 37),
        ("1.0", 37),
        ("1e2", 37),
        ("\\u{2d}\\u{31}", 0),
        ("1\\u{32}7", 0),
    ] {
        let body = format!("[a [] [] [r ret [[i8 '{x}']]]]");
        assert_eq!(check(&function("", "i8", &body)), status, "{x}");
    }
    assert_eq!(
        check(&function("", "u128", "[a [] [] [r ret [[u128 '-1']]]]")),
        37
    );
}
