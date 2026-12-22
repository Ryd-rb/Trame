use std::{fs, path::PathBuf, process::Command};
use trame_checker_core::compact::{self, Value};
fn fixture(name: &str, bytes: &[u8]) -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for _ in 0..5 {
        path.pop();
    }
    path.push(".trame-build/audit-01");
    path.push(format!("cli-fixtures-{}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path.push(name);
    fs::write(&path, bytes).unwrap();
    path
}
fn run(args: &[&std::ffi::OsStr], expected: i32, status: &str) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_trame-bootstrap-audit"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(expected),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    assert!(output.stdout.ends_with(b"\n"));
    let parsed = compact::parse(&output.stdout[..output.stdout.len() - 1]).unwrap();
    let Value::Object(ref fields) = parsed else {
        panic!("record expected")
    };
    assert_eq!(fields["status"], Value::String(status.into()));
    parsed
}
#[test]
fn cli_checks_image_refusal_missing_io_unsupported_and_usage() {
    let source = fixture("valid.trame", b"!u1\nret 0 0 0\n");
    let image = fixture("valid.um16", b"UM16\x01\0\x01\0\x12\0\0\0");
    let bad = fixture("bad.um16", b"UM16\x01\0\x01\0\x12\x01\0\0");
    run(&[source.as_os_str(), image.as_os_str()], 0, "pass");
    run(&[source.as_os_str(), bad.as_os_str()], 4, "fail");
    run(&[source.as_os_str(), "--rejected".as_ref()], 4, "fail");
    let invalid = fixture("invalid.trame", b"!u1\nret 16 0 0\n");
    run(&[invalid.as_os_str(), "--rejected".as_ref()], 0, "pass");
    let unsupported = fixture("unsupported.trame", b"!s1 ()");
    run(
        &[unsupported.as_os_str(), "--rejected".as_ref()],
        5,
        "unresolved",
    );
    run(
        &[
            source.as_os_str(),
            source.with_extension("missing").as_os_str(),
        ],
        6,
        "unresolved",
    );
    run(&[], 5, "unresolved");
    let excessive = fixture("oversized.trame", &vec![b' '; 4 * 1024 * 1024 + 1]);
    run(
        &[excessive.as_os_str(), "--rejected".as_ref()],
        5,
        "unresolved",
    );
}
