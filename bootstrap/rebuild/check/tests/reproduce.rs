//! Exercise the independent process boundary using exact pinned bytes.
#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn check(input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_trame-rebuild-check"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("standalone checker");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input)
        .expect("send complete batch");
    child.wait_with_output().expect("wait for checker")
}

#[test]
fn observed_packet_passes_and_mutations_never_publish() {
    let historical = include_bytes!("../../evidence/batch.trc").as_slice();
    let borrowed = include_bytes!("../../evidence/borrowed-words/batch.trc").as_slice();
    let (observed, receipt, other) = if cfg!(feature = "borrowed-words") {
        (
            borrowed,
            include_bytes!("../../evidence/borrowed-words/check.trc").as_slice(),
            historical,
        )
    } else {
        (
            historical,
            include_bytes!("../../evidence/check.trc").as_slice(),
            borrowed,
        )
    };
    let r = check(observed);
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    assert!(r.stderr.is_empty());
    assert_eq!(r.stdout, receipt);
    for (bytes, code) in [
        (other, 4),
        (&b""[..], 4),
        (&observed[..observed.len() - 1], 4),
        (&[0; 16 * 1024 + 1][..], 5),
    ] {
        let r = check(bytes);
        assert_eq!(r.status.code(), Some(code));
        assert!(r.stdout.is_empty());
        assert!(!r.stderr.is_empty());
    }
}
