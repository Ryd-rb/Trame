//! Run the actual rebuilt compiler process against the complete development
//! corpus. Any change to a serialized result needs new retained evidence.
#![forbid(unsafe_code)]
use std::process::{Command, Stdio};

#[test]
fn the_two_generations_reproduce_the_pinned_batch() {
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
    let saved = include_bytes!("../evidence/batch.trc");
    assert!(result.stdout == saved, "different compiler observation");
}
