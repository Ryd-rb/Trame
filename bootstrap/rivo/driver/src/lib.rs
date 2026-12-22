//! Development-only composition of explicitly installed, hash-bound ports.
//! This crate never selects the service used by the protected release CLI.
#![forbid(unsafe_code)]
pub use rivo_sys::{Error, Result, Status, reply};
use sha2::{Digest, Sha256};
use std::path::Path;
use trame_wire::compact::{self, Value};
mod chain;
pub use chain::{bootstrap, fragments};
mod cli;
mod encode;
mod product;
mod systems;
pub use cli::command;
pub use product::{Request, build, replay};
mod files;
mod host;
mod m2;
mod policy;
pub use host::Host;

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn reject(code: &'static str, detail: impl Into<String>) -> Error {
    Error {
        status: Status::Reject,
        code,
        detail: detail.into(),
    }
}
fn pending(code: &'static str, detail: impl Into<String>) -> Error {
    Error {
        status: Status::Unresolved,
        code,
        detail: detail.into(),
    }
}
fn invalid() -> Error {
    reject("driver.shape", "invalid compact port record")
}
fn record(raw: &[u8]) -> Result<Value> {
    if !raw.starts_with(b"!1 ") {
        return Err(invalid());
    }
    compact::parse(raw).map_err(|e| {
        if matches!(e.code, "transport.depth" | "transport.size") {
            pending("driver.transport", e.detail)
        } else {
            invalid()
        }
    })
}
fn encoded(v: Value) -> Result<Vec<u8>> {
    compact::to_vec(&v).map_err(|e| pending("driver.record", e.detail))
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or_else(invalid)
}
fn rows(v: &Value) -> Result<&[Value]> {
    v.as_array().map(Vec::as_slice).ok_or_else(invalid)
}
fn unsigned(v: &Value) -> Result<u64> {
    v.as_u64().ok_or_else(invalid)
}
fn exact(v: &Value, keys: &[&str]) -> Result<()> {
    if v.as_object()
        .is_some_and(|o| o.len() == keys.len() && keys.iter().all(|k| o.contains_key(*k)))
    {
        Ok(())
    } else {
        Err(invalid())
    }
}
fn absolute(path: &Path) -> Result<std::path::PathBuf> {
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(reject("driver.path", "no parent traversal"));
    }
    Ok(std::path::absolute(path)?)
}
