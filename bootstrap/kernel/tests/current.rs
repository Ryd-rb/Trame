const SOURCE: &[u8] = include_bytes!("fixtures/scale.trame");
const LEGACY: &[u8] = include_bytes!("fixtures/legacy.txt");

#[test]
fn current_source_preserves_exact_pinned_lowering_and_checks_types() {
    let e = trame_kernel::expand(SOURCE).unwrap();
    assert_eq!(
        e.source.as_bytes(),
        include_bytes!("fixtures/expanded.trame")
    );
    trame_kernel::compile(SOURCE).unwrap();
    assert!(
        trame_kernel::expand(LEGACY)
            .err()
            .unwrap()
            .contains("revision 2")
    );
    assert!(trame_kernel::compile(LEGACY).is_err());
    let bad = String::from_utf8(SOURCE.to_vec())
        .unwrap()
        .replace("i a b c", "i a:b b c");
    assert!(trame_kernel::expand(bad.as_bytes()).is_err());
    assert!(trame_finite::source::Source::kernel(LEGACY).is_err());
    trame_finite::source::Source::kernel(SOURCE).unwrap();
}

#[test]
fn standalone_compiler_refuses_legacy_source() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_tramec-kernel"))
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/legacy.txt"
        ))
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(out.stdout.is_empty());
    assert!(String::from_utf8_lossy(&out.stderr).contains("migrate"));
}
