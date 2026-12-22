use std::{fs, path::PathBuf, process::Command};
use trame_wire::{Artifact, compact};

fn owned_output() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(5)
        .unwrap()
        .to_path_buf();
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    root.join(".trame-build/select-02")
        .join(format!("cli-{}-{nonce}", std::process::id()))
}

#[test]
fn compact_cli_exports_bound_source_code_cuts_and_rejects_legacy() {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../../implementation/wire/vectors/split.trame");
    let output = owned_output();
    let run = Command::new(env!("CARGO_BIN_EXE_trame-rv64i"))
        .args([source.as_os_str(), output.as_os_str()])
        .output()
        .unwrap();
    assert!(run.status.success(), "{:?}", run.stderr);
    assert!(run.stderr.is_empty());
    let result = compact::parse(&run.stdout).unwrap();
    assert_eq!(result["purpose"], "candidate-only");
    assert_eq!(result["inputs"].as_u64(), Some(65536));
    assert_eq!(result["cuts"].as_u64(), Some(2));
    assert_eq!(
        fs::read(output.join("source.trame")).unwrap(),
        fs::read(&source).unwrap()
    );
    let bundle = compact::parse(&fs::read(output.join("bundle.trc")).unwrap()).unwrap();
    assert_eq!(bundle["purpose"], "candidate-only");
    for (name, identity) in bundle["subjects"].as_object().unwrap() {
        let raw = fs::read(output.join(name)).unwrap();
        assert_eq!(
            *identity,
            compact::to_value(Artifact::from_bytes(name, &raw).unwrap()).unwrap()
        );
        if name.ends_with(".trc") {
            assert!(raw.starts_with(b"!1 "));
            compact::parse(&raw).unwrap();
        }
    }
    let code = fs::read(output.join("code.bin")).unwrap();
    assert_eq!(
        Artifact::from_bytes("code.bin", &code).unwrap().sha256,
        "7f7d3d2c60b2f7cfe9c101afdb0c1db4ffa6585935a1a4fddf8337cec656b7d8"
    );
    let source_program = trame_vm::Program::from_source(&fs::read(&source).unwrap()).unwrap();
    let cuts: Vec<trame_rv64i::Cut> =
        compact::from_slice(&fs::read(output.join("cuts.trc")).unwrap()).unwrap();
    trame_rv64i::emit(&source_program, 0x10000, &[])
        .unwrap()
        .check(&source_program)
        .unwrap()
        .verify_cuts(&cuts)
        .unwrap();
    let legacy = source
        .parent()
        .unwrap()
        .join("../../../design/examples/split/split.trame");
    let rejected_output = owned_output();
    let rejected = Command::new(env!("CARGO_BIN_EXE_trame-rv64i"))
        .args([legacy.as_os_str(), rejected_output.as_os_str()])
        .output()
        .unwrap();
    assert!(!rejected.status.success());
    assert!(rejected.stderr.is_empty());
    let error = compact::parse(&rejected.stdout).unwrap();
    assert_eq!(error["status"], "rejected");
    assert!(
        error["diagnostic"]
            .as_str()
            .unwrap()
            .contains("invalid UM16 source")
    );
    assert!(!rejected_output.exists());
    let collision = Command::new(env!("CARGO_BIN_EXE_trame-rv64i"))
        .args([source.as_os_str(), output.as_os_str()])
        .output()
        .unwrap();
    assert!(!collision.status.success());
    assert_eq!(
        compact::parse(&collision.stdout).unwrap()["status"],
        "rejected"
    );
    assert_eq!(fs::read(output.join("code.bin")).unwrap(), code);
}
