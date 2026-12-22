#![forbid(unsafe_code)]
use trame_native_bootstrap::{Fault, LinkStorage, link_modules};
use trame_systems_ir_provisional::Module;

const HELPER: &str =
    "!s1 (name A entry g decls [[fn g [u8] [u8] h [[x [[n u8]] [] [a ret [n]]]]]])";
const ROOT: &str = "!s1 (name B entry f decls [[import g procedure h] [fn f [u8] [u8] c [[b [[v u8]] [[s [[z u8]] [call g] [v]]] [r ret [z]]]]]])";

fn link<'a>(parts: impl IntoIterator<Item = &'a [u8]>, status: u8) -> Vec<u8> {
    let mut raw = Vec::new();
    let mut lengths = Vec::new();
    for p in parts {
        raw.extend_from_slice(p);
        lengths.extend_from_slice(&(p.len() as u64).to_le_bytes());
    }
    let mut scratch = vec![0xaa; 8 * (129 + 2 * raw.len())];
    let mut scratch_marks = vec![0xff; scratch.len().div_ceil(8)];
    let mut output = vec![0xaa; raw.len()];
    let mut output_marks = vec![0xff; output.len().div_ceil(8)];
    let result = link_modules::<false>(
        &raw,
        &lengths,
        LinkStorage {
            scratch: &mut scratch,
            scratch_marks: &mut scratch_marks,
            output: &mut output,
            output_marks: &mut output_marks,
        },
        2_000_000_000,
    )
    .unwrap();
    assert_eq!(
        result.status, status,
        "part {}, value {}",
        result.part, result.value
    );
    assert!(result.trace.is_empty());
    if status == 0 {
        let n = result.value as usize;
        assert_eq!(result.part as usize, lengths.len() / 8);
        for i in 0..output_marks.len() * 8 {
            assert_eq!(output_marks[i / 8] & (1 << (i % 8)) != 0, i < n, "byte {i}")
        }
        assert!(output[n..].iter().all(|v| *v == 0xaa));
        output.truncate(n);
        output
    } else {
        Vec::new()
    }
}
fn pair(a: &str, b: &str, code: u8) -> Vec<u8> {
    link([a.as_bytes(), b.as_bytes()], code)
}

#[test]
fn definitions_are_byte_preserving_and_the_last_module_supplies_the_envelope() {
    let expected = "!s1 (name B entry f decls [[fn g [u8] [u8] h [[x [[n u8]] [] [a ret [n]]]]] [fn f [u8] [u8] c [[b [[v u8]] [[s [[z u8]] [call g] [v]]] [r ret [z]]]]]])";
    let out = pair(HELPER, ROOT, 0);
    assert_eq!(out, expected.as_bytes());
    let m = Module::decode(&out).unwrap();
    assert_eq!(m.name, "B");
    assert_eq!(m.entry, "f");
    assert_eq!(m.decls.len(), 2);
    let helper = HELPER
        .replace("[fn g", "[fn   '\\u{67}'")
        .replace(" h ", " '\\u{68}' ");
    let expected = expected
        .replace("[fn g", "[fn   '\\u{67}'")
        .replace(" h ", " '\\u{68}' ");
    assert_eq!(pair(&helper, ROOT, 0), expected.as_bytes());
    let differently_ordered = ROOT
        .replace("(name B entry f decls", "(decls")
        .replace("])", "] entry f name B)");
    assert!(pair(HELPER, &differently_ordered, 0).ends_with(b" entry f name B)"));
    let reverse = pair(ROOT, HELPER, 0);
    assert!(reverse.starts_with(b"!s1 (name A entry g decls [[fn f "));
    assert_eq!(pair(HELPER, ROOT, 0), out);
}

#[test]
fn reject_binding_and_type_substitutions() {
    pair(HELPER, &ROOT.replace("procedure h", "procedure other"), 60);
    pair(&HELPER.replace("u8", "u16"), ROOT, 45);
    pair(HELPER, &ROOT.replace("[[z u8]]", "[[z i8]]"), 40);
    pair(HELPER, &ROOT.replace("[import g procedure h] ", ""), 46);
    pair(
        HELPER,
        &ROOT.replace("[import g", "[import x procedure new] [import g"),
        59,
    );
    pair(
        HELPER,
        &ROOT.replace("[import g", "[import d device device_c] [import g"),
        58,
    );
    pair(HELPER, HELPER, 21);
    pair(HELPER, &ROOT.replace("[call g]", "[spawn g]"), 46);
    pair(HELPER, &ROOT.replace("[call g]", "[call g extra]"), 44);
    pair(
        HELPER,
        &ROOT.replace("[import g", "[static data bool '02'] [import g"),
        55,
    );
    let front = HELPER.replace("[fn g", "[static tbl u16 'abcd'] [fn g");
    let out = pair(&front, ROOT, 0);
    assert!(
        std::str::from_utf8(&out)
            .unwrap()
            .contains("[static tbl u16 'abcd']")
    );
    let no_import = ROOT.replace("[import g procedure h] ", "");
    pair(HELPER, &no_import.replace("[call g]", "[call unknown]"), 46);
}

#[test]
fn long_escaped_binding_names_are_compared_in_full() {
    let key = "abcdefghijklmnopqrs";
    let a = HELPER.replace(" g ", " abcdefghijklmnopqrs ");
    let b = ROOT
        .replace("import g ", &format!("import {key} "))
        .replace("call g]", "call 'abcdefghijklmnopqr\\u{73}']");
    pair(&a, &b, 0);
    pair(&a.replace(key, "abcdefghijklmnopqrx"), &b, 46);
    let c = HELPER.replace(" h ", &format!(" {key} "));
    let d = ROOT.replace("procedure h]", "procedure abcdefghijklmnopqrx]");
    pair(&c, &d, 60);
}

#[test]
fn grants_and_partition_errors_stop_before_linking() {
    let n = ROOT.len();
    let length = (n as u64).to_le_bytes();
    let mut scratch = vec![0; 8 * (129 + 2 * n)];
    let mut marks = vec![0; scratch.len() / 8];
    let mut out = vec![0xc3; n];
    let mut flag = vec![0; out.len().div_ceil(8)];
    let mut run = |lengths: &[u8], marks: &mut [u8]| {
        link_modules::<false>(
            ROOT.as_bytes(),
            lengths,
            LinkStorage {
                scratch: &mut scratch,
                scratch_marks: marks,
                output: &mut out,
                output_marks: &mut flag,
            },
            2_000_000,
        )
    };
    assert_eq!(run(&length[..7], &mut marks).unwrap_err(), Fault::Alignment);
    assert_eq!(run(&length, &mut marks[1..]).unwrap_err(), Fault::Storage);
    assert_eq!(run(&[], &mut marks).unwrap().status, 56);
    assert_eq!(run(&u64::MAX.to_le_bytes(), &mut marks).unwrap().status, 56);
    assert!(out.iter().all(|x| *x == 0xc3));
}

#[test]
fn installed_batch_closes_all_imports_in_both_source_parsers() {
    let inputs = trame_bootstrap::CORE_MODULES;
    let out = link(inputs.iter().map(|(_, b)| *b), 0);
    let module = Module::decode(&out).unwrap();
    let total = inputs
        .iter()
        .map(|(_, raw)| {
            Module::decode(raw)
                .unwrap()
                .decls
                .iter()
                .filter(|d| !matches!(d, trame_systems_ir_provisional::ir::Decl::Import(..)))
                .count()
        })
        .sum::<usize>();
    assert_eq!(module.name, "CoreLinker");
    assert_eq!(module.entry, "link_core");
    assert_eq!(module.decls.len(), total);
    assert!(
        module
            .decls
            .iter()
            .all(|d| matches!(d, trame_systems_ir_provisional::ir::Decl::Function(_)))
    );
    assert_eq!(link([out.as_slice()], 0), out);
}
