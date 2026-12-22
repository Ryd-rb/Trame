use sha2::{Digest, Sha256};
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tempfile::TempDir;
use trame_process::{Error, Installed, Limits};

fn fixture() -> (TempDir, PathBuf, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(if cfg!(windows) {
        "trusted.exe"
    } else {
        "trusted"
    });
    fs::copy(env!("CARGO_BIN_EXE_process-test-child"), &path).unwrap();
    let digest = hash(&path);
    (dir, path, digest)
}
fn hash(path: &Path) -> String {
    format!("{:x}", Sha256::digest(fs::read(path).unwrap()))
}
fn limits() -> Limits {
    Limits {
        deadline: Duration::from_secs(5),
        max_input: 262144,
        max_stdout: 262144,
        max_stderr: 4096,
    }
}
fn args(mode: &str) -> [&OsStr; 1] {
    [OsStr::new(mode)]
}

#[test]
fn preserves_exact_bytes_waits_for_request_eof_and_collects_status() {
    let (_dir, path, digest) = fixture();
    let installed = Installed::open(&path, &digest).unwrap();
    assert_eq!(installed.digest(), digest);
    let input: Vec<u8> = (0..196608).map(|i| (i % 256) as u8).collect();
    let output = installed.run(&args("echo"), &input, limits()).unwrap();
    assert_eq!(output.code, 0);
    assert_eq!(output.stdout, input);
    assert_eq!(output.stderr, b"log\0\xff\n");
    let output = installed.run(&args("echo"), b"", limits()).unwrap();
    assert!(output.stdout.is_empty());
    assert_eq!(installed.run(&args("exit"), b"", limits()).unwrap().code, 7);
}

#[test]
fn sanitizes_environment_and_sets_protected_install_cwd() {
    let (_dir, path, digest) = fixture();
    let installed = Installed::open(&path, &digest).unwrap();
    assert_eq!(installed.run(&args("env"), b"", limits()).unwrap().code, 0);
}

#[test]
fn rejects_stale_path_and_changed_bytes_before_launch() {
    let (_dir, path, digest) = fixture();
    let installed = Installed::open(&path, &digest).unwrap();
    fs::write(&path, b"substituted bytes").unwrap();
    assert!(matches!(
        installed.run(&args("echo"), b"", limits()),
        Err(Error::DigestMismatch)
    ));
    fs::remove_file(&path).unwrap();
    assert!(installed.run(&args("echo"), b"", limits()).is_err());
}

#[test]
fn rejects_substitution_after_launch() {
    let (_dir, path, digest) = fixture();
    let installed = Installed::open(&path, &digest).unwrap();
    // Deliberately mutable test installation exercises post-invocation checking.
    assert!(matches!(
        installed.run(&args("replace"), b"", limits()),
        Err(Error::DigestMismatch)
    ));
    assert_eq!(fs::read(path).unwrap(), b"substituted after launch");
}

#[test]
fn rejects_invalid_digest_relative_path_directory_and_wrong_digest() {
    let (dir, path, digest) = fixture();
    assert!(matches!(
        Installed::open(&path, &digest.to_uppercase()),
        Err(Error::DigestFormat)
    ));
    assert!(matches!(
        Installed::open(Path::new("relative.exe"), &digest),
        Err(Error::Path)
    ));
    assert!(matches!(
        Installed::open(dir.path(), &digest),
        Err(Error::Path)
    ));
    assert!(matches!(
        Installed::open(&path, &"0".repeat(64)),
        Err(Error::DigestMismatch)
    ));
}

#[test]
fn rejects_oversized_input_and_aborts_overproducing_children() {
    let (_dir, path, digest) = fixture();
    let installed = Installed::open(&path, &digest).unwrap();
    assert!(matches!(
        installed.run(
            &args("hang"),
            b"x",
            Limits {
                max_input: 0,
                ..limits()
            }
        ),
        Err(Error::InputLimit)
    ));
    for mode in ["stdout", "stderr"] {
        let start = Instant::now();
        assert!(
            matches!(installed.run(&args(mode), b"", Limits { max_stdout: 0, max_stderr: 0, ..limits() }), Err(Error::OutputLimit(stream)) if stream == mode)
        );
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}

#[test]
fn aborts_hang_and_blocked_request_writer_at_deadline() {
    let (_dir, path, digest) = fixture();
    let installed = Installed::open(&path, &digest).unwrap();
    // More than a pipe buffer: child never reads, so the writer blocks until kill.
    let input = vec![0; 262144];
    let start = Instant::now();
    assert!(matches!(
        installed.run(
            &args("hang"),
            &input,
            Limits {
                deadline: Duration::from_millis(300),
                ..limits()
            }
        ),
        Err(Error::Deadline)
    ));
    assert!(start.elapsed() < Duration::from_secs(4));
    assert!(matches!(
        installed.run(
            &args("echo"),
            b"",
            Limits {
                deadline: Duration::ZERO,
                ..limits()
            }
        ),
        Err(Error::Deadline)
    ));
}

#[cfg(unix)]
#[test]
fn rejects_file_and_parent_symlinks() {
    use std::os::unix::fs::symlink;
    let (dir, path, digest) = fixture();
    let link = dir.path().join("link");
    symlink(&path, &link).unwrap();
    assert!(matches!(Installed::open(&link, &digest), Err(Error::Path)));
    let directory_link = dir.path().join("directory-link");
    symlink(dir.path(), &directory_link).unwrap();
    assert!(matches!(
        Installed::open(&directory_link.join(path.file_name().unwrap()), &digest),
        Err(Error::Path)
    ));
}
