#![forbid(unsafe_code)]
#[path = "../lower/output.rs"]
mod output;

use output::Output;
use std::{fmt::Write, fs, path::PathBuf};

fn scratch(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("trame-output-{}-{label}", std::process::id()));
    fs::create_dir(&path).unwrap();
    path
}

#[test]
fn stream_is_byte_exact_across_buffer_boundaries() {
    let dir = scratch("bytes");
    let installed = dir.join("installed.rs");
    fs::write(&installed, b"previous").unwrap();
    let mut output = Output::create(&dir).unwrap();
    let mut reference = String::new();
    for len in [0, 1, 16383, 16384, 16385, 65537] {
        let body = "x".repeat(len);
        for i in 0..8 {
            writeln!(output, "// {i} {body}").unwrap();
            writeln!(reference, "// {i} {body}").unwrap();
            assert_eq!(output.buffer_capacity(), 16 * 1024);
        }
    }
    assert_eq!(fs::read(&installed).unwrap(), b"previous");
    output.finish().unwrap();
    assert_eq!(fs::read(&installed).unwrap(), reference.as_bytes());
    fs::remove_file(installed).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn partial_output_is_discarded_and_a_failed_install_is_reported() {
    let dir = scratch("abort");
    let installed = dir.join("installed.rs");
    fs::write(&installed, b"previous").unwrap();
    {
        let mut output = Output::create(&dir).unwrap();
        output.push_str(&"x".repeat(65537));
        assert!(Output::create(&dir).is_err());
    }
    assert_eq!(fs::read(&installed).unwrap(), b"previous");
    fs::remove_file(&installed).unwrap();
    fs::create_dir(&installed).unwrap();
    let mut output = Output::create(&dir).unwrap();
    output.push_str("cannot replace a directory");
    assert!(output.finish().is_err());
    fs::remove_dir(installed).unwrap();
    fs::remove_dir(dir).unwrap();
}
