//! Private per-invocation correspondence only.
#![deny(unsafe_code)]
use compact::Value as V;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
use std::path::{Path, PathBuf};
pub mod audit;
mod compact;
mod input;
mod machine;
mod model;
mod source;
use input::*;
pub use model::{Buffer, Event, Run, Step};
use model::{Job, Transition};
use source::*;
pub type Result<T> = std::result::Result<T, Diagnostic>;
#[derive(Debug)]
pub struct Diagnostic {
    pub status: &'static str,
    pub code: &'static str,
    pub detail: String,
}
fn invalid(code: &'static str, detail: impl Into<String>) -> Diagnostic {
    Diagnostic {
        status: "reject",
        code,
        detail: detail.into(),
    }
}
fn unresolved(code: &'static str, detail: impl Into<String>) -> Diagnostic {
    Diagnostic {
        status: "unresolved",
        code,
        detail: detail.into(),
    }
}
impl From<std::io::Error> for Diagnostic {
    fn from(_: std::io::Error) -> Self {
        Self {
            status: "io",
            code: "io",
            detail: "input unavailable".into(),
        }
    }
}
fn ensure(b: bool, code: &'static str) -> Result<()> {
    if b {
        Ok(())
    } else {
        Err(invalid(code, "inconsistent or malformed input"))
    }
}
fn limit(b: bool) -> Result<()> {
    if b {
        Ok(())
    } else {
        Err(unresolved("limit", "private replay bound"))
    }
}
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn row<const N: usize>(v: &V) -> Result<&[V; N]> {
    v.array()?
        .try_into()
        .map_err(|_| invalid("arity", "wrong tuple length"))
}
fn id(v: &V) -> Result<&str> {
    let s = v.string()?;
    limit(s.len() <= 128)?;
    ensure(
        s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'),
        "name",
    )?;
    Ok(s)
}
fn number(v: &V) -> Result<usize> {
    v.uint(u64::MAX)?
        .try_into()
        .map_err(|_| unresolved("limit", "integer width"))
}
pub fn message(v: &Diagnostic) -> Vec<u8> {
    compact::encode(&V::Object(Map::from([
        ("code".into(), V::String(v.code.into())),
        ("status".into(), V::String(v.status.into())),
        ("detail".into(), V::String(v.detail.clone())),
    ])))
    .expect("bounded diagnostic")
}
fn verify(subject: &Snapshot) -> Result<Run> {
    let program = source::link(&subject.modules, &subject.manifest)?;
    let job = input::job(&subject.job, &program)?;
    let native = machine::decode(&subject.image, &subject.code, &program, &subject.manifest)?;
    let a = model::run(&program, &job)?;
    let b = machine::execute(&native, &job)?;
    if a != b {
        let n = a
            .steps
            .iter()
            .zip(&b.steps)
            .position(|(x, y)| x != y)
            .unwrap_or(a.steps.len().min(b.steps.len()));
        return Err(invalid(
            "divergence",
            format!("first unequal transition or terminal after {n} steps"),
        ));
    }
    input::compare(&subject.result, &a, &program, &job)?;
    input::compare(&subject.result, &b, &program, &job)?;
    Ok(a)
}
/// Internal witness. PC numbers index sites in declaration order. Includes pre-rollback effects.
#[derive(Debug)]
pub struct Evidence {
    pub subject: String,
    pub run: Run,
}
/// The launcher, never an input artifact, must provide the immutable-input boundary.
pub fn evidence(paths: &[PathBuf], isolated: bool) -> Result<Evidence> {
    ensure(paths.len() == 4, "usage")?;
    let snapshot = input::snapshot(paths)?;
    let run = verify(&snapshot)?;
    if !isolated {
        return Err(unresolved("isolation", "immutable private inputs required"));
    }
    // Manifest and image pin all referenced bytes. Also bind the exact run-specific inputs.
    let mut h = Sha256::new();
    h.update(b"rivo.scheck.monitor/1");
    for bytes in [
        &snapshot.manifest,
        &snapshot.image,
        &snapshot.job,
        &snapshot.result,
    ] {
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(bytes);
    }
    Ok(Evidence {
        subject: format!("{:x}", h.finalize()),
        run,
    })
}
pub fn check(paths: &[PathBuf], isolated: bool) -> Result<Diagnostic> {
    let Evidence { subject, run: a } = evidence(paths, isolated)?;
    let detail = format!(
        "one run {} ticks {} effects {} subject {}",
        a.status,
        a.steps.len(),
        a.steps.iter().filter(|x| x.memory.is_some()).count(),
        subject
    );
    Ok(Diagnostic {
        status: "ok",
        code: "correspondence",
        detail,
    })
}
#[cfg(test)]
mod corpus;
