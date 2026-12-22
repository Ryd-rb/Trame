#![forbid(unsafe_code)]
mod io;
pub mod machine;
pub mod peer;
pub mod replay;
pub mod search;
mod transform;
pub mod unit;

use std::io::Write;
use trame_wire::compact::{self, Value, value};
pub type Result<T> = std::result::Result<T, Fault>;

#[derive(Debug)]
pub struct Fault {
    pub code: String,
    pub detail: String,
    pub status: &'static str,
    pub exit: u8,
}
impl Fault {
    pub fn bad(code: &str, detail: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            detail: detail.into(),
            status: "reject",
            exit: 4,
        }
    }
    pub fn unknown(code: &str, detail: impl Into<String>) -> Self {
        Self {
            status: "unresolved",
            exit: 5,
            ..Self::bad(code, detail)
        }
    }
    pub fn io(code: &str, detail: impl Into<String>) -> Self {
        Self {
            status: "io",
            exit: 6,
            ..Self::bad(code, detail)
        }
    }
    pub fn record(&self) -> Value {
        value!({"code":self.code,"detail":self.detail,"status":self.status})
    }
}
impl From<std::io::Error> for Fault {
    fn from(e: std::io::Error) -> Self {
        Self::io("io", e.to_string())
    }
}
impl From<compact::Error> for Fault {
    fn from(e: compact::Error) -> Self {
        if matches!(e.code, "transport.depth" | "transport.size") || e.code.contains("limit") {
            Self::unknown(e.code, e.detail)
        } else {
            Self::bad(e.code, e.detail)
        }
    }
}
impl From<trame_vm::Diagnostic> for Fault {
    fn from(e: trame_vm::Diagnostic) -> Self {
        Self::bad(&e.code, e.to_string())
    }
}

fn evidence(record: Value) -> Result<()> {
    let mut bytes = compact::encode(&record)?;
    bytes.push(b'\n');
    Ok(std::io::stderr().lock().write_all(&bytes)?)
}
