use std::io::Write;
use std::process::{Command, Stdio};
use trame_adversary::{Status, transport};
use trame_checker_data::{Value, value};
const CONTRACT: &[u8] = include_bytes!("../fixtures/contract.trc");
const SOURCE: &[u8] = include_bytes!("../fixtures/split.trame");
fn image() -> Vec<u8> {
    let c = trame_checker_core::parse_program(SOURCE).unwrap();
    let mut image = b"UM16\x01\x00".to_vec();
    image.extend((c.instructions().len() as u16).to_le_bytes());
    for i in c.instructions() {
        image.extend(i.fields());
    }
    image
}
fn invoke(frame: &[u8]) -> (i32, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_trame-adversary"))
        .arg("--stdin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(frame).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.stderr.is_empty());
    (
        output.status.code().unwrap(),
        trame_checker_data::from_slice(&output.stdout).unwrap(),
    )
}
fn framed(contract: &[u8], source: &[u8], image: &[u8]) -> Vec<u8> {
    let mut frame = Vec::new();
    transport::write_frame(&mut frame, [contract, source, image]).unwrap();
    frame
}
#[test]
fn protected_process_positive_and_negative_arbitrary_candidates() {
    let (exit, result) = invoke(&framed(CONTRACT, SOURCE, &image()));
    assert_eq!(exit, 0);
    assert_eq!(result["status"], "checked");
    assert_eq!(result["inputs"].as_array().unwrap().len(), 3);
    assert_eq!(result["value"]["stages"].as_array().unwrap().len(), 2);
    assert_eq!(result["value"]["stages"][0]["inputs"], 65536);
    let mut c: Value = trame_checker_data::from_slice(CONTRACT).unwrap();

    c["objective"] = value!("arbitrary-control");
    c["outputs"] = value!(["k", 0, 0]);
    c["maxTicks"] = value!(1);
    let contract = trame_checker_data::to_vec(&c).unwrap();
    let source = b"!u1\nret 0 15 15\n";
    let image = b"UM16\x01\x00\x01\x00\x12\x00\x0f\x0f";
    let (exit, other) = invoke(&framed(&contract, source, image));
    assert_eq!(exit, 0);
    assert_ne!(other["inputs"][1], result["inputs"][1]);
    assert_ne!(
        other["value"]["stages"][0]["replay"],
        result["value"]["stages"][0]["replay"]
    );
    c["outputs"] = value!([0, 0, 0]);
    let (exit, rejected) = invoke(&framed(
        &trame_checker_data::to_vec(&c).unwrap(),
        source,
        image,
    ));
    assert_eq!(exit, 4);
    assert_eq!(rejected["status"], "reject");
    assert!(rejected["value"].is_null());
    assert_eq!(rejected["inputs"].as_array().unwrap().len(), 3);
    assert_eq!(rejected["diagnostics"][0]["code"], "replay.result");
    assert_eq!(rejected["diagnostics"][0]["input"], 1);
    assert_eq!(rejected["diagnostics"].as_array().unwrap().len(), 1);
}
#[test]
fn bounded_frame_rejects_bad_magic_truncation_trailing_and_oversize() {
    let good = framed(CONTRACT, SOURCE, &image());
    assert_eq!(
        transport::read_frame(&good[..]).unwrap(),
        [CONTRACT.to_vec(), SOURCE.to_vec(), image()]
    );
    for n in [0, 7, 8, 11, good.len() - 1] {
        assert_eq!(
            transport::read_frame(&good[..n]).unwrap_err().code,
            "transport.truncated"
        );
    }
    let mut bad = good.clone();
    bad[0] = 0;
    assert_eq!(
        transport::read_frame(&bad[..]).unwrap_err().code,
        "transport.magic"
    );
    let mut extra = good.clone();
    extra.push(0);
    let (exit, result) = invoke(&extra);
    assert_eq!(exit, 4);
    assert_eq!(result["diagnostics"][0]["code"], "transport.trailing");
    assert!(result["inputs"].is_null());
    let mut huge = transport::MAGIC.to_vec();
    huge.extend(((transport::LIMIT + 1) as u32).to_le_bytes());
    let f = transport::read_frame(&huge[..]).unwrap_err();
    assert_eq!(
        (f.status, f.code.as_str()),
        (Status::Unresolved, "transport.limit")
    );
    let (exit, result) = invoke(&huge);
    assert_eq!(exit, 5);
    assert_eq!(result["status"], "unresolved");
}

#[test]
fn compact_only_process_binds_rejected_raw_subjects() {
    for source in [
        br#"{"format":"um.program/1","profile":"UM16","code":[["ret",0,0,0]]}"#.as_slice(),
        b"!1 (format um.program/1 profile UM16 code [[ret 0 0 0]])",
        b"!u2\nret 0 0 0\n",
        b"!u1\nret 0, 0 0\n",
        b"!u1\nret 0 0 0\n\n",
    ] {
        let (exit, result) = invoke(&framed(CONTRACT, source, &image()));
        assert_eq!(exit, 4);
        assert_eq!(result["status"], "reject");
        assert!(result["value"].is_null());
        let expected = trame_adversary::Artifact::of("source", source).unwrap();
        assert_eq!(
            result["inputs"][1],
            trame_checker_data::to_value(expected).unwrap()
        );
        assert_eq!(result["diagnostics"].as_array().unwrap().len(), 1);
        assert!(result["diagnostics"][0]["detail"].as_str().unwrap().len() <= 16384);
    }
    let (exit, result) = invoke(&framed(br#"{"format":"um.contract/1"}"#, SOURCE, &image()));
    assert_eq!(exit, 4);
    assert_eq!(
        result["inputs"][0],
        trame_checker_data::to_value(
            trame_adversary::Artifact::of("contract", br#"{"format":"um.contract/1"}"#).unwrap()
        )
        .unwrap()
    );
}
