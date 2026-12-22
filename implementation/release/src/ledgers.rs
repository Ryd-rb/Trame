//! Five independent M1 ledgers. The host passes only length-delimited subjects to
//! a pinned checker process and compares its result with producer observations.
use std::{
    ffi::OsStr,
    fs,
    io::{self, Read},
    path::Path,
    time::Duration,
};
use trame_challenge_port::stage_expectation;
use trame_process::{Installed, Limits};
use trame_synthesis::Candidate;
use trame_wire::compact::{Value, value};
use trame_wire::{Artifact, ParsedRecord, Record, STAGES, Stage, StageResult, parse_attachment};

pub const NAMES: [&str; 5] = ["source", "preopt", "postopt", "target", "binary"];
const MAX: usize = trame_jobs::MAX_RECORD;
pub const CIRCUIT: &str = "UM16 virtual instruction semantics only";
pub const FAULTS: &str = "Healthy UM16 model without fault inputs";
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("independent inventory rejected: {0}")]
    Rejected(String),
    #[error("unresolved inventory: {0}")]
    Unresolved(String),
    #[error("inventory binding error: {0}")]
    Invalid(&'static str),
    #[error(transparent)]
    Wire(#[from] trame_wire::Diagnostic),
    #[error(transparent)]
    Challenge(#[from] trame_challenge_port::Error),
    #[error(transparent)]
    Compact(#[from] trame_wire::compact::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Process(#[from] trame_process::Error),
}
pub type Result<T> = std::result::Result<T, Error>;
fn require(b: bool, what: &'static str) -> Result<()> {
    if b { Ok(()) } else { Err(Error::Invalid(what)) }
}

/// A receipt binds five role-specific ledgers. For the M1 identity pipeline the
/// five verified streams are byte-identical and share a single immutable blob.
pub struct Ledgers {
    stages: Vec<Stage>,
    results: Vec<StageResult>,
    report: Vec<u8>,
    checker: String,
}
impl Ledgers {
    pub fn stages(&self) -> &[Stage] {
        &self.stages
    }
    pub fn results(&self) -> &[StageResult] {
        &self.results
    }
    pub fn report(&self) -> &[u8] {
        &self.report
    }
    pub fn checker(&self) -> &str {
        &self.checker
    }
}
pub fn dispositions(candidate: &Candidate) -> Result<Vec<Stage>> {
    let mut list = Vec::new();
    for (&name, stage) in NAMES.iter().zip(STAGES) {
        let bytes = if name == "binary" {
            candidate.binary()
        } else {
            candidate.source()
        };
        list.push(Stage {
            name: stage,
            artifact: Some(Artifact::from_bytes(name, bytes)?),
            exclusion: None,
        });
    }
    for (stage, reason) in STAGES.into_iter().skip(5).zip([CIRCUIT, FAULTS]) {
        list.push(Stage {
            name: stage,
            artifact: None,
            exclusion: Some(reason.into()),
        });
    }
    Ok(list)
}

fn shape(meta: &fs::Metadata, dir: bool) -> Result<()> {
    require(
        if dir { meta.is_dir() } else { meta.is_file() },
        "non-regular checker output",
    )?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        require(meta.file_attributes() & 0x400 == 0, "checker reparse point")?;
    }
    #[cfg(unix)]
    if !dir {
        use std::os::unix::fs::MetadataExt;
        require(meta.nlink() == 1, "linked checker file")?;
    }
    Ok(())
}
fn exact(path: &Path, expected: &[u8]) -> Result<()> {
    let m = fs::symlink_metadata(path)?;
    shape(&m, false)?;
    require(m.len() == expected.len() as u64, "checker file length")?;
    let mut handle = fs::File::open(path)?;
    shape(&handle.metadata()?, false)?;
    let mut buf = [0u8; 16384];
    for chunk in expected.chunks(buf.len()) {
        handle.read_exact(&mut buf[..chunk.len()])?;
        require(
            &buf[..chunk.len()] == chunk,
            "checker output differs from expected bytes",
        )?;
    }
    require(handle.read(&mut buf[..1])? == 0, "trailing checker bytes")
}
fn files(folder: &Path, report: &[u8], stream: &[u8]) -> Result<()> {
    shape(&fs::symlink_metadata(folder)?, true)?;
    let mut names = std::collections::BTreeSet::from(["stage-results.trc".to_string()]);
    names.extend(NAMES.map(|n| format!("{n}-stream")));
    for file in fs::read_dir(folder)? {
        let name = file?
            .file_name()
            .into_string()
            .map_err(|_| Error::Invalid("invalid checker file name"))?;
        require(names.remove(&name), "unlisted checker file")?;
        exact(
            &folder.join(&name),
            if name == "stage-results.trc" {
                report
            } else {
                stream
            },
        )?;
    }
    require(names.is_empty(), "missing checker files")
}
/// The parent is a trusted host directory with no proposal-worker access. The
/// verifier writes to a fresh child and is reaped before we read any output.
pub fn verify(
    checker: &Installed,
    parent: &Path,
    run: &str,
    contract: &ParsedRecord,
    independent: &ParsedRecord,
    candidate: &Candidate,
) -> Result<Ledgers> {
    require(
        matches!(contract.record(), Record::Contract(_))
            && matches!(independent.record(), Record::Contract(_)),
        "both contract records required",
    )?;
    require(
        contract.artifact("contract")? == *candidate.contract(),
        "wrong candidate contract",
    )?;
    let stages = dispositions(candidate)?;
    let bindings = value!({"format":"trame.inventory-inputs/1","run":run,"model":"UM16/1","contract":candidate.contract(),"independent":independent.artifact("independent")?,"stages":stages});
    let metadata = trame_wire::compact::to_vec(&bindings)?;
    let mut frame = b"TRINV1\0\0".to_vec();
    let src = candidate.source();
    for raw in [
        metadata.as_slice(),
        contract.raw_bytes(),
        independent.raw_bytes(),
        src,
        src,
        src,
        src,
        candidate.binary(),
    ] {
        if raw.len() > MAX {
            return Err(Error::Unresolved(
                "record exceeds the installed inventory limit".into(),
            ));
        }
        frame.extend((raw.len() as u32).to_le_bytes());
        frame.extend(raw);
    }
    require(parent.is_absolute(), "private absolute parent required")?;
    shape(&fs::symlink_metadata(parent)?, true)?;
    let scratch = tempfile::Builder::new()
        .prefix("ledgers-")
        .tempdir_in(parent)?;
    let output = scratch.path().join("checked");
    let answer = checker.run(
        &[OsStr::new("--stdin"), output.as_os_str()],
        &frame,
        Limits {
            deadline: Duration::from_secs(120),
            max_input: 8 * MAX + 40,
            max_stdout: MAX,
            max_stderr: 65536,
        },
    )?;
    if answer.code != 0 {
        let diagnostic = String::from_utf8_lossy(&answer.stdout).into_owned();
        return match answer.code {
            4 => Err(Error::Rejected(diagnostic)),
            5 => Err(Error::Unresolved(diagnostic)),
            _ => Err(Error::Unresolved(format!(
                "inventory process exited {}: {diagnostic}",
                answer.code
            ))),
        };
    }
    require(answer.stderr.is_empty(), "unexpected inventory diagnostics")?;
    let value = parse_attachment(&answer.stdout)?;
    let (results, evidence): (Vec<_>, Vec<_>) = NAMES
        .iter()
        .map(|name| stage_expectation(candidate, name))
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .unzip();
    let expected = value!({"format":"trame.inventory-result/1","status":"checked","run":run,"bindings":bindings,"stages":results,"evidence":evidence});
    match value {
        Value::Object(_) if value == expected => (),
        _ => {
            return Err(Error::Invalid(
                "independent evidence differs from the five reconstructed ledgers",
            ));
        }
    }
    files(&output, &answer.stdout, candidate.stream())?;
    scratch.close()?;
    Ok(Ledgers {
        stages,
        results,
        report: answer.stdout,
        checker: checker.digest().into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_directory_rejects_splices_trailing_data_missing_and_excess() -> Result<()> {
        let d = tempfile::tempdir()?;
        let verify = || files(d.path(), b"report", b"ordered");
        fs::write(d.path().join("stage-results.trc"), b"report")?;
        for name in NAMES {
            assert!(verify().is_err());
            fs::write(d.path().join(format!("{name}-stream")), b"ordered")?;
        }
        verify()?;
        for bad in [b"ordEred".as_slice(), b"ordered!", b"ordere"] {
            fs::write(d.path().join("postopt-stream"), bad)?;
            assert!(verify().is_err());
        }
        fs::write(d.path().join("postopt-stream"), b"ordered")?;
        fs::write(d.path().join("extra"), b"")?;
        assert!(verify().is_err());
        Ok(())
    }
}
