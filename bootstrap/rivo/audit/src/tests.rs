use super::*;
use store::Tree;
fn modules(parts: &[(&str, &str, &[u8])], main: &str, signatures: &str) -> Result<source::Source> {
    let mut files = Tree::new();
    let mut rows = vec![];
    for (module, file, data) in parts {
        rows.push(format!("[{module} {file} '{}']", sha(data)));
        files.insert(format!("frozen/{file}"), data.to_vec());
    }
    let manifest = format!(
        "!1 (format rivo.systems/1 main {main} modules [{}] signatures [{signatures}])",
        rows.join(" ")
    );
    files.insert("frozen/manifest.trc".into(), manifest.into_bytes());
    source::decode(&mut files)
}
#[test]
fn actual_opaque_sources() {
    // Only published declarations determine this contract table. The submitted
    // modules are subjects, never a source of checker logic or expected outputs.
    let scan = include_bytes!("../../../../stdlib/bytes/scan.trame");
    let encoder =
        include_bytes!("../../../../progress/provisional/self-host/encoder-01/work/encoder.trame");
    let sc = ("Scan", "scan.trame", scan.as_slice());
    let en = ("Um16Encoder", "encoder.trame", encoder.as_slice());
    let scan_sigs = "[byte_at_contract [ptr u64 u64] [u16]] [decimal16_contract [ptr u64 u64] [bool u64 u16]] [line_end_contract [ptr u64 u64] [bool u64]] [short_word_contract [ptr u64 u64] [u64 u64]] [skip_horizontal_contract [ptr u64 u64] [u64]]";
    let all = "[arguments_contract [ptr u64 u64 u8] [u8 u64 u32]] [byte_at_contract [ptr u64 u64] [u16]] [check_edges_contract [ptr u64] [u8 u64]] [compile_contract [ptr u64 ptr u64] [u8 u64]] [decimal16_contract [ptr u64 u64] [bool u64 u16]] [instruction_contract [ptr u64 u64] [u8 u64 u32]] [line_end_contract [ptr u64 u64] [bool u64]] [opcode_contract [u64] [u8]] [operand_contract [ptr u64 u64] [bool u64 u16]] [short_word_contract [ptr u64 u64] [u64 u64]] [skip_horizontal_contract [ptr u64 u64] [u64]] [word_at_contract [ptr u64] [ptr]]";
    assert_eq!(modules(&[sc], "Scan", scan_sigs).unwrap().outputs, ["u16"]);
    let good = modules(&[sc, en], "Um16Encoder", all).unwrap();
    assert_eq!(good.inputs, ["ptr", "u64", "ptr", "u64"]);
    assert_eq!(good.outputs, ["u8", "u64"]);
    assert!(good.frame.ends_with(encoder));
    assert_eq!(
        modules(&[en, sc], "Um16Encoder", all).err().unwrap().1,
        "import.order"
    );
    assert!(modules(&[en], "Um16Encoder", all).is_err());
}
#[test]
fn missing_ambiguous_cyclic_or_unused() {
    let a = b"!s1 (name A entry a decls [[fn a [] [] sig [[b [] [] [x ret []]]]]])";
    let b = b"!s1 (name B entry a decls [[fn a [] [] sig [[b [] [] [x ret []]]]]])";
    let c=b"!s1 (name C entry c decls [[import a procedure sig] [fn c [] [] sig [[b [] [] [x ret []]]]]])";
    let cycle=b"!s1 (name A entry a decls [[import c procedure sig] [fn a [] [] sig [[b [] [] [x ret []]]]]])";
    let a = ("A", "a.trame", a.as_slice());
    let b = ("B", "b.trame", b.as_slice());
    let c = ("C", "c.trame", c.as_slice());
    let sig = "[sig [] []]";
    assert!(modules(&[a, c], "C", sig).is_ok());
    assert_eq!(
        modules(&[a, b, c], "C", sig).err().unwrap().1,
        "import.ambiguous"
    );
    assert_eq!(
        modules(&[a, b], "B", sig).err().unwrap().1,
        "module.surplus"
    );
    assert_eq!(
        modules(&[("A", "a.trame", cycle), c], "C", sig)
            .err()
            .unwrap()
            .1,
        "import.order"
    );
}
#[test]
fn compact_and_budget_edges() {
    for x in [
        "!1 (a 1 '\\u{61}' 2)",
        "!1 01",
        "!1 18446744073709551616",
        "!1 () ()",
        "!1 (a 1b 2)",
        "!1 '\\u{D800}'",
        "{}",
    ] {
        assert!(parse(x.as_bytes()).is_err(), "{x}");
    }
    for name in [
        "..",
        "..\\x",
        "foo:stream",
        "CON",
        "com2.tmp",
        ".",
        "x/../../a",
        "a.",
    ] {
        assert!(store::component(name).is_err())
    }
    assert_eq!(
        parse(format!("!1 {}{}", "[".repeat(129), "]".repeat(129)).as_bytes())
            .unwrap_err()
            .0,
        5
    );
    assert_eq!(parse(&vec![0; store::LIMIT + 1]).unwrap_err().0, 5);
    for text in ["00", "+1", "-0", "-129", "128"] {
        assert!(source::decimal("i8", text).is_err())
    }
    assert!(source::decimal("i128", &i128::MIN.to_string()).is_ok());
    assert!(source::decimal("u128", &u128::MAX.to_string()).is_ok());
}

#[test]
fn exact_wrapper_names_and_monitor_faults() {
    let a = b"!s1 (name host entry ordinary decls [[fn ordinary [] [] sig [[b [] [] [entry ret []]]]]])";
    assert!(
        modules(
            &[("host", "host.trame", a.as_slice())],
            "host",
            "[sig [] []]"
        )
        .is_ok()
    );
    for reserved in ["entry", "fuel"] {
        let data = format!(
            "!s1 (name host entry host decls [[fn host [] [] sig [[b [] [] [{reserved} ret []]]]]])"
        );
        let e = modules(
            &[("host", "host.trame", data.as_bytes())],
            "host",
            "[sig [] []]",
        )
        .err()
        .unwrap();
        assert_eq!((e.0, e.1), (5, "wrapper.site"));
    }
}
