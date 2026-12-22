use sha2::{Digest, Sha256};
use std::{
    io::Write,
    process::{Command, Stdio},
};
use trame_checker_data::{Value, value};
fn contract(outputs: Value, ticks: u8) -> Vec<u8> {
    trame_checker_data::to_vec(&value!({"format":"um.contract/1","profile":"UM16","objective":"pair-public-control","revision":1,"input":"u16","outputs":outputs,"maxTicks":ticks,"effects":[]})).unwrap()
}
fn frame(a: &[u8], c: &[u8]) -> Vec<u8> {
    let mut b = b"TRPAIR1\0".to_vec();
    for record in [a, c] {
        b.extend((record.len() as u32).to_le_bytes());
        b.extend(record)
    }
    b
}
fn invoke(bytes: &[u8], args: &[&str]) -> (Value, i32) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_trame-pair"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(bytes).unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    let v: Value = trame_checker_data::from_slice(&output.stdout).unwrap();
    assert_eq!(trame_checker_data::to_vec(&v).unwrap(), output.stdout);
    let keys = v
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect::<Vec<_>>();
    assert_eq!(
        keys,
        [
            "author", "checked", "code", "critic", "detail", "format", "input", "status"
        ]
    );
    assert_eq!(v["format"], "trame.pair/1");
    (v, output.status.code().unwrap())
}
fn bound(v: &Value, a: &[u8], c: &[u8]) {
    assert_eq!(v["author"], format!("{:x}", Sha256::digest(a)));
    assert_eq!(v["critic"], format!("{:x}", Sha256::digest(c)));
}
#[test]
fn full_domain_agreement_preserves_exact_subject_digests() {
    let a = contract(value!(["k", 0, 1]), 16);
    let mut c = contract(value!([["add", "k", 0], 0, 1]), 16);
    c.extend(b" \n");
    let (v, exit) = invoke(&frame(&a, &c), &["--stdin"]);
    assert_eq!(exit, 0);
    assert_eq!(v["status"], "agreement");
    assert_eq!(v["checked"], 65536);
    assert_eq!(v["code"], "alignment.equal");
    assert!(v["input"].is_null());
    bound(&v, &a, &c);
    assert_ne!(v["author"], v["critic"]);
}
#[test]
fn result_disagreement_reports_earliest_input_and_raw_digests() {
    let a = contract(value!([["if", ["le", "k", 2048], 1, 0], 0, 0]), 16);
    let c = contract(value!([["if", ["lt", "k", 2048], 1, 0], 0, 0]), 16);
    let (v, exit) = invoke(&frame(&a, &c), &["--stdin"]);
    assert_eq!(exit, 4);
    assert_eq!(v["status"], "reject");
    assert_eq!(v["checked"], 0);
    assert_eq!(v["code"], "alignment.result");
    assert_eq!(v["input"], 2048);
    bound(&v, &a, &c);
}
#[test]
fn exact_bounds_and_other_constraints_reject() {
    let a = contract(value!([0, 0, 0]), 16);
    for key in ["maxTicks", "objective", "revision"] {
        let mut c: Value = trame_checker_data::from_slice(&a).unwrap();
        c[key] = match key {
            "maxTicks" => value!(17),
            "objective" => value!("other"),
            _ => value!(2),
        };
        let c = trame_checker_data::to_vec(&c).unwrap();
        let (v, exit) = invoke(&frame(&a, &c), &["--stdin"]);
        assert_eq!(exit, 4);
        assert_eq!(v["code"], "alignment.constraints");
        assert_eq!(v["checked"], 0);
        bound(&v, &a, &c);
    }
}
#[test]
fn invalid_and_unsupported_contract_diagnostics_are_preserved() {
    let a = contract(value!([0, 0, 0]), 16);
    for c in [
        b"!1 (broken".to_vec(),
        contract(value!([["add", "k", 1], 0, 0]), 16),
        contract(value!([["sub", 0, "k"], 0, 0]), 16),
    ] {
        let (v, exit) = invoke(&frame(&a, &c), &["--stdin"]);
        assert_eq!(exit, 4);
        assert_eq!(v["checked"], 0);
        bound(&v, &a, &c);
        assert!(!v["detail"].as_str().unwrap().is_empty());
        if c != b"!1 (broken" {
            assert!(v["input"].as_u64().is_some())
        }
    }
    let mut c: Value = trame_checker_data::from_slice(&a).unwrap();
    c["profile"] = value!("UM17");
    let c = trame_checker_data::to_vec(&c).unwrap();
    let (v, exit) = invoke(&frame(&a, &c), &["--stdin"]);
    assert_eq!(exit, 5);
    assert_eq!(v["code"], "contract.profile");
    assert_eq!(v["status"], "unresolved");
    bound(&v, &a, &c);
}
#[test]
fn malformed_frames_reject_without_claimed_identities() {
    let a = contract(value!([0, 0, 0]), 16);
    let good = frame(&a, &a);
    for n in [0, 7, 8, 11, good.len() - 1] {
        let (v, exit) = invoke(&good[..n], &["--stdin"]);
        assert_eq!(exit, 4);
        assert_eq!(v["checked"], 0);
        assert!(v["author"].is_null());
        assert!(v["critic"].is_null());
    }
    let mut bad = good.clone();
    bad[0] = 0;
    assert_eq!(invoke(&bad, &["--stdin"]).0["code"], "transport.magic");
    let mut bad = good;
    bad.push(0);
    assert_eq!(invoke(&bad, &["--stdin"]).0["code"], "transport.trailing");
    assert_eq!(invoke(&[], &[]).1, 4);
    let mut huge = b"TRPAIR1\0".to_vec();
    huge.extend((4u32 * 1024 * 1024 + 1).to_le_bytes());
    let (v, exit) = invoke(&huge, &["--stdin"]);
    assert_eq!(exit, 5);
    assert_eq!(v["code"], "transport.size");
}

#[test]
fn final_input_disagreement_is_not_sampling() {
    let a = contract(value!([0, 0, 0]), 16);
    let c = contract(value!([["if", ["eq", "k", 65535], 1, 0], 0, 0]), 16);
    let (v, exit) = invoke(&frame(&a, &c), &["--stdin"]);
    assert_eq!(exit, 4);
    assert_eq!(v["code"], "alignment.result");
    assert_eq!(v["input"], 65535);
    assert_eq!(v["checked"], 0);
    bound(&v, &a, &c);
}
#[test]
fn strict_contract_lexical_and_object_rules_cross_process() {
    let a = contract(value!([0, 0, 0]), 16);
    let duplicate = String::from_utf8(a.clone())
        .unwrap()
        .replacen('(', r"('\u{66}ormat' um.contract/1 ", 1)
        .into_bytes();
    for c in [
        Vec::new(),
        b"!1 []".to_vec(),
        br#"{"format":"um.contract/1","profile":"UM16","objective":"pair-public-control","revision":1,"input":"u16","outputs":[0,0,0],"maxTicks":16,"effects":[]}"#.to_vec(),
        duplicate,
        b"\xef\xbb\xbf!1 ()".to_vec(),
    ] {
        let (v, exit) = invoke(&frame(&a, &c), &["--stdin"]);
        assert_eq!(exit, 4);
        assert_eq!(v["checked"], 0);
        bound(&v, &a, &c);
    }
}

#[test]
fn compact_resource_limit_is_unresolved_for_either_subject() {
    let a = contract(value!([0, 0, 0]), 16);
    let deep = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
    for (x, y) in [
        (deep.as_bytes(), a.as_slice()),
        (a.as_slice(), deep.as_bytes()),
    ] {
        let (v, exit) = invoke(&frame(x, y), &["--stdin"]);
        assert_eq!(exit, 5);
        assert_eq!(v["status"], "unresolved");
        assert_eq!(v["code"], "transport.depth");
        assert_eq!(v["checked"], 0);
        bound(&v, x, y);
    }
}
