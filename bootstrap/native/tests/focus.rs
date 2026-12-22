#![forbid(unsafe_code)]
#[path = "../examples/focus/context.rs"]
mod context;
use context::{BUDGET, focus, verify};
use trame_wire::{
    Artifact,
    compact::{self, Value},
};

const SOURCE: &[u8] = br"!s1 (entry run name M decls [
 [import port device port_c]
 [static data [array '2' u8] '00ff']
 [fn 'r\u{75}n' [] [] main_c [[b [] [[c [] [call go] []]] [r ret []]]]]
 [fn go [] [] call_c [[x [] [] [r ret []]]]]
 [fn dead [] [] other_c [[z [] [] [r ret []]]]]
])";
const BITSET: &[u8] = include_bytes!("../../../stdlib/collections/bitset.trame");

fn parse(bytes: &[u8]) -> Value {
    compact::parse(bytes).unwrap()
}

#[test]
fn outline_is_non_executable_and_keeps_order_signatures_and_contracts() {
    let source = parse(SOURCE);
    let output = focus(SOURCE, &[], false, BUDGET).unwrap();
    assert!(output.starts_with(b"!1 "));
    assert!(trame_systems_ir_provisional::Module::decode(&output).is_err());
    let ctx = parse(&output);
    assert_eq!(ctx["format"], "trame.context/1");
    assert_eq!(
        ctx["source"],
        parse(&compact::to_vec(&Artifact::from_bytes("source", SOURCE).unwrap()).unwrap())
    );
    assert_eq!(ctx["entry"], "run");
    assert_eq!(ctx["name"], "M");
    assert_eq!(ctx["omitted"], 0);
    let mut expected = source["decls"].clone();
    expected[1][3] = Value::Null;
    for i in 2..5 {
        expected[i][5] = Value::Null;
    }
    assert_eq!(ctx["decls"], expected);
}

#[test]
fn selection_decodes_escapes_keeps_calls_and_never_uses_user_order() {
    let a = focus(SOURCE, &["run".into(), "data".into()], true, BUDGET).unwrap();
    let b = focus(SOURCE, &["data".into(), "run".into()], true, BUDGET).unwrap();
    verify(&a, &b).unwrap();
    let ctx = parse(&a);
    let original = parse(SOURCE);
    assert_eq!(ctx["omitted"], 1);
    assert_eq!(ctx["decls"].as_array().unwrap().len(), 4);
    for i in 0..3 {
        assert_eq!(ctx["decls"][i], original["decls"][i]);
    }
    assert_eq!(ctx["decls"][3][1], "go");
    assert_eq!(ctx["decls"][3][5], Value::Null);
    let mut changed = a.clone();
    changed.push(b' ');
    assert!(verify(&changed, &a).is_err());
}

#[test]
fn identity_covers_trivia_and_unselected_bodies() {
    let a = focus(SOURCE, &["run".into()], true, BUDGET).unwrap();
    let text = std::str::from_utf8(SOURCE).unwrap();
    for changed in [format!("{text}\n"), text.replace("[z []", "[q []")] {
        let b = focus(changed.as_bytes(), &["run".into()], true, BUDGET).unwrap();
        assert_eq!(parse(&a)["decls"], parse(&b)["decls"]);
        assert_ne!(parse(&a)["source"]["sha256"], parse(&b)["source"]["sha256"]);
        assert!(verify(&a, &b).is_err());
    }
}

#[test]
fn reject_invalid_or_incomplete_contexts() {
    assert!(focus(SOURCE, &[], true, BUDGET).is_err());
    assert!(focus(SOURCE, &["f".into()], false, BUDGET).is_err());
    assert!(focus(SOURCE, &["go".into(), "go".into()], false, BUDGET).is_err());
    assert!(focus(SOURCE, &[], false, 0).is_err());
    let query = trame_native_bootstrap::scan_headers::<false>(SOURCE, &mut [], BUDGET).unwrap();
    assert!(focus(SOURCE, &[], false, query.ticks).is_err());
    let text = std::str::from_utf8(SOURCE).unwrap();
    for src in [
        String::from("!1 (name M)"),
        text.replace("dead", "go"),
        text.replace("[z [] [] [r ret []]]", "1"),
        text.replace("[call go]", "[call absent]"),
    ] {
        assert!(focus(src.as_bytes(), &["run".into()], true, BUDGET).is_err());
    }
    let mut oversized = SOURCE.to_vec();
    oversized.resize(compact::LIMIT + 1, b' ');
    assert!(focus(&oversized, &[], false, BUDGET).is_err());
}

#[test]
fn selected_source_value_is_intact_and_local_view_is_smaller() {
    let ctx = focus(BITSET, &["count".into()], true, BUDGET).unwrap();
    let full = parse(BITSET);
    let view = parse(&ctx);
    let find = |record: &Value| {
        record["decls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row[1] == "count")
            .unwrap()
            .clone()
    };
    assert_eq!(find(&view), find(&full));
    assert!(ctx.len() * 3 < BITSET.len());
}
