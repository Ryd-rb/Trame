//! Direct-child supervision for installed, trusted verification executables.
//!
//! This is not a sandbox. See INTERFACE.md for mandatory host premises, including
//! immutable executable installation and no descendants retaining pipe handles.
#![forbid(unsafe_code)]

use sha2::{Digest, Sha256};
use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("executable path must be absolute, normalized, regular and link-free")]
    Path,
    #[error("expected SHA-256 must be 64 lowercase hexadecimal digits")]
    DigestFormat,
    #[error("installed executable SHA-256 mismatch")]
    DigestMismatch,
    #[error("input exceeds configured byte limit")]
    InputLimit,
    #[error("{0} exceeds configured byte limit")]
    OutputLimit(&'static str),
    #[error("subprocess deadline expired; any launched direct child was aborted and reaped")]
    Deadline,
    #[error("subprocess terminated without a numeric exit code")]
    NoExitCode,
    #[error("subprocess I/O worker failed")]
    Worker,
    #[error("host I/O failure: {0}")]
    Io(#[from] io::Error),
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub deadline: Duration,
    pub max_input: usize,
    pub max_stdout: usize,
    pub max_stderr: usize,
}

#[derive(Debug)]
pub struct Output {
    pub code: i32,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

#[derive(Debug)]
pub struct Installed {
    path: PathBuf,
    digest: String,
}

impl Installed {
    pub fn open(path: &Path, sha256: &str) -> Result<Self, Error> {
        if sha256.len() != 64
            || !sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Error::DigestFormat);
        }
        let installed = Self {
            path: path.into(),
            digest: sha256.into(),
        };
        installed.verify()?;
        Ok(installed)
    }

    pub fn digest(&self) -> &str {
        &self.digest
    }

    fn verify(&self) -> Result<(), Error> {
        check_path(&self.path)?;
        let mut file = File::open(&self.path)?;
        if !file.metadata()?.is_file() {
            return Err(Error::Path);
        }
        let mut hash = Sha256::new();
        let mut buffer = [0; 65536];
        loop {
            let count = file.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            hash.update(&buffer[..count]);
        }
        if format!("{:x}", hash.finalize()) != self.digest {
            return Err(Error::DigestMismatch);
        }
        check_path(&self.path)?;
        Ok(())
    }

    pub fn run(&self, args: &[&OsStr], input: &[u8], limits: Limits) -> Result<Output, Error> {
        let start = Instant::now();
        if input.len() > limits.max_input {
            return Err(Error::InputLimit);
        }
        self.verify()?;
        if start.elapsed() >= limits.deadline {
            return Err(Error::Deadline);
        }
        let child = Command::new(&self.path)
            .args(args)
            .env_clear()
            .current_dir(self.path.parent().ok_or(Error::Path)?)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut child = Reap(child);
        let stdin = child.0.stdin.take().ok_or(Error::Worker)?;
        let stdout = child.0.stdout.take().ok_or(Error::Worker)?;
        let stderr = child.0.stderr.take().ok_or(Error::Worker)?;

        let result = thread::scope(|scope| {
            let (send, receive) = mpsc::channel();
            // Scoped workers never outlive this call. On every error, terminate
            // the direct child before scope joins workers blocked on its pipes.
            let spawn_result = (|| -> Result<(), Error> {
                let writer_send = send.clone();
                thread::Builder::new()
                    .name("trame-stdin".into())
                    .spawn_scoped(scope, move || {
                        let mut stdin = stdin;
                        let result = stdin.write_all(input).and_then(|()| stdin.flush());
                        drop(stdin); // Request EOF is required even on an empty input.
                        let _ = writer_send.send(Event::Input(result));
                    })?;
                let out_send = send.clone();
                thread::Builder::new()
                    .name("trame-stdout".into())
                    .spawn_scoped(scope, move || {
                        let _ = out_send.send(Event::Stdout(read_bounded(
                            stdout,
                            limits.max_stdout,
                            "stdout",
                        )));
                    })?;
                thread::Builder::new()
                    .name("trame-stderr".into())
                    .spawn_scoped(scope, move || {
                        let _ = send.send(Event::Stderr(read_bounded(
                            stderr,
                            limits.max_stderr,
                            "stderr",
                        )));
                    })?;
                Ok(())
            })();
            let mut input_done = false;
            let mut out = None;
            let mut err = None;
            let mut status = None;
            let result = spawn_result.and_then(|()| {
                loop {
                    // Deadline includes child completion AND EOF on both channels.
                    if start.elapsed() >= limits.deadline {
                        break Err(Error::Deadline);
                    }
                    if status.is_none() {
                        status = child.0.try_wait()?;
                    }
                    if input_done && out.is_some() && err.is_some() && status.is_some() {
                        break Ok(Output {
                            code: status.and_then(|s| s.code()).ok_or(Error::NoExitCode)?,
                            stdout: out.take().ok_or(Error::Worker)?,
                            stderr: err.take().ok_or(Error::Worker)?,
                        });
                    }
                    let wait = limits
                        .deadline
                        .saturating_sub(start.elapsed())
                        .min(Duration::from_millis(2));
                    match receive.recv_timeout(wait) {
                        Ok(Event::Input(result)) => {
                            result?;
                            input_done = true;
                        }
                        Ok(Event::Stdout(result)) => out = Some(result?),
                        Ok(Event::Stderr(result)) => err = Some(result?),
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                        Err(mpsc::RecvTimeoutError::Disconnected) => {
                            if !input_done || out.is_none() || err.is_none() {
                                break Err(Error::Worker);
                            }
                            thread::sleep(wait);
                        }
                    }
                }
            });
            if result.is_err() {
                child.abort()?;
            }
            result
        });
        // A post-invocation substitution invalidates any returned response.
        let identity = self.verify();
        match (result, identity) {
            (_, Err(error)) => Err(error),
            (Ok(_), Ok(())) if start.elapsed() >= limits.deadline => Err(Error::Deadline),
            (result, Ok(())) => result,
        }
    }
}

enum Event {
    Input(io::Result<()>),
    Stdout(Result<Vec<u8>, Error>),
    Stderr(Result<Vec<u8>, Error>),
}

fn read_bounded(mut reader: impl Read, max: usize, stream: &'static str) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        // Read at most one byte beyond the limit; never retain an oversized response.
        let remaining = max.saturating_sub(bytes.len());
        let count = reader.read(&mut buffer[..remaining.saturating_add(1).min(8192)])?;
        if count == 0 {
            return Ok(bytes);
        }
        if count > remaining {
            return Err(Error::OutputLimit(stream));
        }
        bytes.extend_from_slice(&buffer[..count]);
    }
}

struct Reap(Child);
impl Reap {
    fn abort(&mut self) -> io::Result<()> {
        if self.0.try_wait()?.is_none() {
            self.0.kill()?;
        }
        self.0.wait()?;
        Ok(())
    }
}
impl Drop for Reap {
    fn drop(&mut self) {
        let _ = self.abort();
    }
}

fn check_path(path: &Path) -> Result<(), Error> {
    if !path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return Err(Error::Path);
    }
    #[cfg(windows)]
    {
        use std::path::Prefix;
        // Avoid remote shares, device namespaces and alternate data streams.
        if !matches!(path.components().next(), Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
            || path.components().any(|component| {
                matches!(component, Component::Normal(name)
                if name.to_string_lossy().contains(':'))
            })
        {
            return Err(Error::Path);
        }
    }
    for ancestor in path.ancestors() {
        let metadata = fs::symlink_metadata(ancestor)?;
        if metadata.file_type().is_symlink() {
            return Err(Error::Path);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Err(Error::Path);
            }
        }
    }
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() {
        return Err(Error::Path);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(Error::Path);
        }
    }
    #[cfg(windows)]
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        return Err(Error::Path);
    }
    Ok(())
}
