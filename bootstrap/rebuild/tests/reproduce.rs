//! Run the actual rebuilt compiler process against the complete development
//! corpus. Any change to a serialized result needs new retained evidence.
#![forbid(unsafe_code)]
use std::process::{Command, Stdio};

fn observe() -> Vec<u8> {
    let result = Command::new(env!("CARGO_BIN_EXE_trame-rebuild"))
        .stdin(Stdio::null())
        .output()
        .expect("rebuilt compiler");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty());
    result.stdout
}

#[cfg(not(feature = "borrowed-words"))]
#[test]
fn the_two_generations_reproduce_the_pinned_batch() {
    let saved = include_bytes!("../evidence/batch.trc");
    assert!(observe() == saved, "different compiler observation");
}

// Both generations in this build use the current lowering. The build
// already compares their complete Rust bytes. Independently bind those
// actual bytes here, then require every other byte of the pinned packet.
#[cfg(feature = "borrowed-words")]
#[test]
fn borrowed_generations_preserve_the_complete_compiler_observation() {
    use sha2::{Digest, Sha256};
    use trame_rebuild::GENERATED_RUST;
    use trame_wire::compact::{parse, to_vec, value};

    let mut expected = parse(include_bytes!("../evidence/batch.trc")).unwrap();
    let hash = format!("{:x}", Sha256::digest(GENERATED_RUST));
    let identity = value!([GENERATED_RUST.len(), hash]);
    assert_ne!(
        expected["rust"], identity,
        "borrowed lowering was not exercised"
    );
    expected["rust"] = identity;
    let pinned = include_bytes!("../evidence/borrowed-words/batch.trc");
    assert_eq!(
        to_vec(&expected).unwrap(),
        pinned,
        "unexpected compiler identity or changed observations"
    );
    assert!(observe() == pinned, "different compiler observation");
}
