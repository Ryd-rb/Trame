use std::{
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
use trame_inventory::{Artifact, Bindings, CIRCUIT, Disposition, FAULTS, STAGES};
fn fixture() -> (Bindings, [Vec<u8>; 7]) {
    let program = include_bytes!("../../checker-core/testdata/split.trame").to_vec();
    let hex = "554d3136010008000101000805020001100206000403010002040000120604030105010012050606";
    let binary = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    let raw = [
        include_bytes!("../../checker-core/testdata/contract.trc").to_vec(),
        include_bytes!("../../checker-core/testdata/independent.trc").to_vec(),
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
    stdin_bytes(&bytes, out)
}
fn stdin_bytes(bytes: &[u8], out: &Path) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_trame-inventory"))
        .arg("--stdin")
        .arg(out)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(bytes).unwrap();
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
    assert!(output.stdout.starts_with(b"!1 ("));
    let record: trame_checker_data::Value = trame_checker_data::from_slice(&output.stdout).unwrap();
    assert_eq!(record["format"], "trame.inventory-result/1");
    assert_eq!(record["status"], "checked");
    assert!(record.get("released").is_none());
    let expected: trame_checker_data::Value =
        trame_checker_data::from_slice(include_bytes!("../../checker-core/testdata/replay.trc"))
            .unwrap();
    assert_eq!(record["stages"], expected["stages"]);
    assert_eq!(
        std::fs::read(out.join("stage-results.trc")).unwrap(),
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
    let record: trame_checker_data::Value = trame_checker_data::from_slice(&output.stdout).unwrap();
    assert_eq!(record["diagnostics"][0]["code"], "binding.mismatch");
    assert!(!denied.exists());
}
#[test]
fn private_process_explicit_files_success() {
    let (b, raw) = fixture();
    let root = scratch("files");
    let metadata = root.join("bindings.trc");
    std::fs::write(&metadata, trame_checker_data::to_vec(&b).unwrap()).unwrap();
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

#[test]
fn private_process_preserves_unresolved_depth_without_creating_output() {
    let root = scratch("compact-negative");
    let out = root.join("depth");
    for (depth, expected_exit, status, code) in [
        (128, 4, "reject", "transport.bindings"),
        (129, 5, "unresolved", "transport.depth"),
    ] {
        let metadata = format!("!1 {}0{}", "[".repeat(depth), "]".repeat(depth));
        let mut frame = b"TRINV1\0\0".to_vec();
        frame.extend((metadata.len() as u32).to_le_bytes());
        frame.extend(metadata.bytes());
        frame.extend([0; 7 * 4]);
        let result = stdin_bytes(&frame, &out);
        assert_eq!(result.status.code(), Some(expected_exit));
        assert!(!out.exists());
        let record: trame_checker_data::Value =
            trame_checker_data::from_slice(&result.stdout).unwrap();
        assert_eq!(record["status"], status);
        assert_eq!(record["diagnostics"][0]["status"], status);
        assert_eq!(record["diagnostics"][0]["code"], code);
        assert_eq!(record["stages"], trame_checker_data::value!([]));
    }
}

#[test]
fn private_process_rejects_legacy_and_malformed_inner_records() {
    let (b, raw) = fixture();
    let root = scratch("compact-negative");
    let mut original = Vec::new();
    trame_inventory::transport::write_frame(&mut original, &b, &raw).unwrap();
    let n = u32::from_le_bytes(original[8..12].try_into().unwrap()) as usize;
    for (i, metadata) in [
        b"{}".as_slice(),
        b"!1 (a 1 a 2)",
        b"!1 () ()",
        b"!1 (a \xff)",
        b"!1 (",
    ]
    .iter()
    .enumerate()
    {
        let mut frame = b"TRINV1\0\0".to_vec();
        frame.extend((metadata.len() as u32).to_le_bytes());
        frame.extend(*metadata);
        frame.extend_from_slice(&original[12 + n..]);
        let out = root.join(format!("denied-{i}"));
        let result = stdin_bytes(&frame, &out);
        assert_eq!(result.status.code(), Some(4));
        assert!(!out.exists());
        assert!(result.stdout.starts_with(b"!1 ("));
        let record: trame_checker_data::Value =
            trame_checker_data::from_slice(&result.stdout).unwrap();
        assert_eq!(record["diagnostics"][0]["code"], "transport.bindings");
        assert_eq!(record["stages"], trame_checker_data::value!([]));
    }
}
