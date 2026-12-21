use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
use trame_inventory::{Artifact, Bindings, CIRCUIT, Disposition, FAULTS, STAGES};
fn fixture() -> (Bindings, [Vec<u8>; 7]) {
    let program = include_bytes!("../../../design/examples/split/split.trame").to_vec();
    let hex = "554d3136010008000101000805020001100206000403010002040000120604030105010012050606";
    let binary = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    let raw = [
        include_bytes!("../../../design/examples/split/contract.json").to_vec(),
        include_bytes!("../../../design/examples/exchange/independent.json").to_vec(),
        program.clone(),
        program.clone(),
        program.clone(),
        program,
        binary,
    ];
    let stages = STAGES
        .iter()
        .enumerate()
        .map(|(i, s)| Disposition {
            name: (*s).into(),
            artifact: Some(Artifact::of(s, &raw[i + 2]).unwrap()),
            exclusion: None,
        })
        .chain([
            Disposition {
                name: "circuit".into(),
                artifact: None,
                exclusion: Some(CIRCUIT.into()),
            },
            Disposition {
                name: "faults".into(),
                artifact: None,
                exclusion: Some(FAULTS.into()),
            },
        ])
        .collect();
    (
        Bindings {
            format: "trame.inventory-inputs/1".into(),
            run: "synthetic-cli".into(),
            model: "UM16/1".into(),
            contract: Artifact::of("contract", &raw[0]).unwrap(),
            independent: Artifact::of("independent", &raw[1]).unwrap(),
            stages,
        },
        raw,
    )
}
fn scratch(label: &str) -> PathBuf {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).unwrap();
    let p = base.join(format!(
        "{label}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&p).unwrap();
    p
}
fn stdin_run(b: &Bindings, raw: &[Vec<u8>; 7], out: &Path) -> std::process::Output {
    let mut bytes = Vec::new();
    trame_inventory::transport::write_frame(&mut bytes, b, raw).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_trame-inventory"))
        .arg("--stdin")
        .arg(out)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(&bytes).unwrap();
    drop(input);
    child.wait_with_output().unwrap()
}
fn check_success(output: &std::process::Output, out: &Path) {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["format"], "trame.inventory-result/1");
    assert_eq!(json["status"], "checked");
    assert!(json.get("released").is_none());
    let expected: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../design/examples/split/replay.json"))
            .unwrap();
    assert_eq!(json["stages"], expected["stages"]);
    assert_eq!(
        std::fs::read(out.join("stage-results.json")).unwrap(),
        output.stdout
    );
    for stage in STAGES {
        let bytes = std::fs::read(out.join(format!("{stage}-stream"))).unwrap();
        let a = Artifact::of(&format!("{stage}-stream"), &bytes).unwrap();
        assert_eq!(a.bytes, 1249282);
        assert_eq!(
            a.sha256,
            "0337230edb0fd851c077027f4146cd653f7deb364a5de3a98e3608ae2bba097f"
        );
    }
}
#[test]
fn private_process_framed_success_and_tamper_no_output() {
    let (b, raw) = fixture();
    let root = scratch("stdin");
    let out = root.join("checked");
    check_success(&stdin_run(&b, &raw, &out), &out);
    let original = std::fs::read(out.join("binary-stream")).unwrap();
    let conflict = stdin_run(&b, &raw, &out);
    assert_eq!(conflict.status.code(), Some(6));
    assert_eq!(std::fs::read(out.join("binary-stream")).unwrap(), original);
    let mut wrong = raw;
    wrong[6][9] = 2;
    let denied = root.join("denied");
    let output = stdin_run(&b, &wrong, &denied);
    assert_eq!(output.status.code(), Some(4));
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["diagnostics"][0]["code"], "binding.mismatch");
    assert!(!denied.exists());
}
#[test]
fn private_process_explicit_files_success() {
    let (b, raw) = fixture();
    let root = scratch("files");
    let metadata = root.join("bindings.json");
    std::fs::write(&metadata, serde_json::to_vec(&b).unwrap()).unwrap();
    let mut paths = Vec::new();
    for (i, bytes) in raw.iter().enumerate() {
        let p = root.join(format!("subject-{i}"));
        std::fs::write(&p, bytes).unwrap();
        paths.push(p)
    }
    let out = root.join("checked");
    let output = Command::new(env!("CARGO_BIN_EXE_trame-inventory"))
        .arg("--files")
        .arg(metadata)
        .args(paths)
        .arg(&out)
        .output()
        .unwrap();
    check_success(&output, &out);
}
