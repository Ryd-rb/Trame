const SOURCE: &[u8] = include_bytes!("fixtures/simple.trame");
const LEGACY: &[u8] = include_bytes!("fixtures/legacy.txt");

#[test]
fn current_source_preserves_exact_pinned_spirv_and_independent_checks() {
    let module = trame_gpu::compile(SOURCE).unwrap();
    assert_eq!(
        module.bytes().as_slice(),
        include_bytes!("fixtures/module.spv").as_slice()
    );
    trame_gpu::audit::translation(SOURCE, &module.words).unwrap();
    assert!(trame_gpu::compile(LEGACY).is_err());
    assert!(trame_gpu::audit::translation(LEGACY, &module.words).is_err());
    let bad = String::from_utf8(SOURCE.to_vec())
        .unwrap()
        .replace("p:f2", "p:buf");
    assert!(trame_gpu::compile(bad.as_bytes()).is_err());
}

#[test]
fn standalone_compiler_refuses_legacy_source_before_writing() {
    let output = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.trame-build/refused-legacy.spv"
    ));
    assert!(!output.exists());
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_tramec-gpu"))
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/legacy.txt"
        ))
        .arg(output)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(!output.exists());
    assert!(String::from_utf8_lossy(&out.stderr).contains("migrate"));
}
