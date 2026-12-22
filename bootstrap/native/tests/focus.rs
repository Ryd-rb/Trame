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

const BRANCH: &[u8]=br"!s1 (name A entry f decls [
 [import D device dc] [import W window wc] [import P pool pc]
 [static g u8 'ff'] [static unused u8 '00']
 [fn f [bool] [] c [
  [entry [[q bool]] [] [t if q [use [[u64 '0']]] [use [[u64 '1']]]]]
  ['u\u{73}e' [[n u64]] [[s [[p ptr]] [global g] []] [v [] [call h] [p]]] [a try_alloc P [n n] [ok []] [bad []]]]
  [ok [[p ptr]] [] [r ret []]]
  [bad [[e u16]] [] [x ret []]]
  [hidden [] [] [k go [use [[u64 '9']]]]]
 ]]
 [fn h [ptr] [] hc [[x [[p ptr]] [] [q ret []]]]]
])";

#[test]
fn block_context_keeps_complete_incident_transfers_and_selected_steps() {
    let bytes = context::block(BRANCH, "f", "use", BUDGET).unwrap();
    let ctx = parse(&bytes);
    let full = parse(BRANCH);
    let body = &full["decls"][5][5];
    assert_eq!(ctx["format"], "trame.block-context/1");
    assert!(trame_systems_ir_provisional::Module::decode(&bytes).is_err());
    assert_eq!(ctx["block"], body[1]);
    assert_eq!(
        ctx["function"],
        Value::Array(full["decls"][5].as_array().unwrap()[..5].to_vec())
    );
    assert_eq!(ctx["first"], "entry");
    assert_eq!(ctx["entry"], "f");
    assert_eq!(
        ctx["source"],
        parse(&compact::to_vec(&Artifact::from_bytes("source", BRANCH).unwrap()).unwrap())
    );
    assert_eq!(ctx["omittedBlocks"], 4);
    assert_eq!(ctx["omittedDecls"], 3);
    assert_eq!(ctx["incoming"].as_array().unwrap().len(), 2);
    assert_eq!(ctx["incoming"][0][1], body[0][3]);
    assert_eq!(ctx["incoming"][1][1], body[4][3]);
    assert_eq!(ctx["targets"].as_array().unwrap().len(), 2);
    assert_eq!(ctx["targets"][0][1], body[2][1]);
    assert_eq!(ctx["targets"][1][1], body[3][1]);
    assert_eq!(ctx["decls"].as_array().unwrap().len(), 3);
    assert_eq!(ctx["decls"][0], full["decls"][2]);
    assert_eq!(ctx["decls"][1][1], "g");
    assert_eq!(ctx["decls"][1][3], Value::Null);
    assert_eq!(ctx["decls"][2][1], "h");
    assert_eq!(ctx["decls"][2][5], Value::Null);
    let start = parse(&context::block(BRANCH, "f", "entry", BUDGET).unwrap());
    assert_eq!(start["targets"].as_array().unwrap().len(), 1);
    assert_eq!(start["block"][3], body[0][3]);
}

#[test]
fn block_context_binds_all_bytes_and_fails_on_unresolved_transfers() {
    let bytes = context::block(BRANCH, "f", "use", BUDGET).unwrap();
    let source = std::str::from_utf8(BRANCH).unwrap();
    let changed = source.replace("unused u8 '00'", "unused u8 '01'");
    let other = context::block(changed.as_bytes(), "f", "use", BUDGET).unwrap();
    assert_eq!(parse(&bytes)["block"], parse(&other)["block"]);
    assert!(verify(&bytes, &other).is_err());
    assert!(context::block(BRANCH, "f", "absent", BUDGET).is_err());
    assert!(context::block(BRANCH, "D", "use", BUDGET).is_err());
    assert!(context::block(BRANCH, "f", "use", 1).is_err());
    let query = trame_native_bootstrap::scan_headers::<false>(BRANCH, &mut [], BUDGET).unwrap();
    let flow = trame_native_bootstrap::scan_module::<false>(
        trame_native_bootstrap::ScanStage::Flow,
        BRANCH,
        &mut vec![0; 8 * query.value as usize],
        BUDGET,
    )
    .unwrap();
    let limit = query.ticks + flow.ticks;
    assert_eq!(context::block(BRANCH, "f", "use", limit).unwrap(), bytes);
    assert!(context::block(BRANCH, "f", "use", limit - 1).is_err());
    for bad in [
        source.replace("go [use", "go [missing"),
        source.replace("[bad [[e u16]]", "[bad [[e u8]]"),
        source.replace("call h", "call nope"),
        source.replace("[hidden []", "[ok []"),
        source.replace("[global g]", "[global absent]"),
    ] {
        assert!(context::block(bad.as_bytes(), "f", "use", BUDGET).is_err())
    }
}

#[test]
fn block_context_handles_ticket_references_and_cycles() {
    let src=b"!s1 (name M entry f decls [[import D device cd] [fn f [[task [[ticket D]]]] [] c [[b [[x [task [[ticket D]]]]] [] [t go [b [x]]]]]]])";
    let ctx = parse(&context::block(src, "f", "b", BUDGET).unwrap());
    assert_eq!(ctx["decls"][0][1], "D");
    assert_eq!(ctx["incoming"][0][0], "b");
    assert_eq!(ctx["targets"][0][0], "b");
    assert_eq!(ctx["omittedDecls"], 0);
    assert_eq!(ctx["omittedBlocks"], 0);
}
