//! RIVO-10. No driver, producer or loader is linked.
#![deny(unsafe_code)]
mod chain;
mod process;
mod source;
mod store;
#[cfg(test)]
mod tests;
mod um16;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, io::Write, path::Path, process::ExitCode};
use trame_checker_core::{
    Diagnostic, Status,
    compact::{self, Value as V},
};
type Result<T> = std::result::Result<T, Fault>;
type Map = BTreeMap<String, V>;

#[derive(Debug)]
struct Fault(u8, &'static str, String);
fn bad(code: &'static str) -> Fault {
    Fault(4, code, String::new())
}
fn open(code: &'static str) -> Fault {
    Fault(5, code, String::new())
}
impl Fault {
    fn at(mut self, context: impl std::fmt::Display) -> Self {
        self.2 = format!("{context} {}", self.2).trim_end().to_owned();
        self
    }
}
impl From<std::io::Error> for Fault {
    fn from(e: std::io::Error) -> Self {
        Fault(6, "io", e.to_string())
    }
}
impl From<Diagnostic> for Fault {
    fn from(e: Diagnostic) -> Self {
        Fault(
            if e.status == Status::Reject { 4 } else { 5 },
            e.code,
            e.detail,
        )
    }
}
fn require(ok: bool, code: &'static str) -> Result<()> {
    if ok { Ok(()) } else { Err(bad(code)) }
}
fn sha(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}
fn hex(s: &str) -> Result<Vec<u8>> {
    require(
        s.len().is_multiple_of(2)
            && s.bytes()
                .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f')),
        "hex",
    )?;
    Ok((0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("two hex digits"))
        .collect())
}
fn pin(v: &V, bytes: &[u8], code: &'static str) -> Result<()> {
    require(v.string()? == sha(bytes), code)
}
fn record<'a>(v: &'a V, keys: &[&str], tag: &str) -> Result<&'a Map> {
    let obj = v.fields(keys)?;
    require(obj["format"].string()? == tag, "format")?;
    Ok(obj)
}
fn tuple<const N: usize>(v: &V) -> Result<&[V; N]> {
    v.array()?.try_into().map_err(|_| bad("arity"))
}
fn num(v: &V) -> Result<u64> {
    Ok(v.uint(u64::MAX)?)
}
fn s(value: impl Into<String>) -> V {
    V::String(value.into())
}
fn parse(raw: &[u8]) -> Result<V> {
    Ok(compact::parse(raw)?)
}
fn object<const N: usize>(pairs: [(&str, V); N]) -> V {
    V::Object(pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
fn run() -> Result<(&'static str, String)> {
    let argv = std::env::args_os().skip(1).collect::<Vec<_>>();
    match &argv[..] {
        [op, c] if op == "check" => chain::check(Path::new(c)),
        [op, src, image] if op == "um16" => um16::check(Path::new(src), Path::new(image)),
        _ => Err(open("usage").at("check C | um16 SOURCE IMAGE_OR_--rejected")),
    }
}
fn main() -> ExitCode {
    let (exit, code, detail) = match run() {
        Ok((c, d)) => (0, c, d),
        Err(Fault(e, c, d)) => (e, c, d),
    };
    let status = match exit {
        0 => "ok",
        4 => "reject",
        5 => "unresolved",
        _ => "io",
    };
    // Keep complete bounded peer diagnostics, including a late witness.
    let detail = if detail.len() > 131072 {
        format!(
            "oversized diagnostic, bytes={} sha256={}",
            detail.len(),
            sha(detail.as_bytes())
        )
    } else {
        detail
    };
    let result = object([
        ("code", s(code)),
        ("detail", s(detail)),
        ("status", s(status)),
    ]);
    let mut bytes = compact::encode(&result).expect("bounded response");
    bytes.push(b'\n');
    if std::io::stdout().lock().write_all(&bytes).is_err() {
        return ExitCode::from(6);
    }
    ExitCode::from(exit)
}
