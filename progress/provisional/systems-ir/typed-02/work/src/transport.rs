//! Producer compact transport. Each public boundary requires its own header.
use crate::{Error, Result};
use trame_wire::compact::{self, Value};

fn decode(bytes: &[u8], header: &[u8]) -> Result<Value> {
    if bytes.len() > compact::LIMIT {
        return Err(Error("unsupported.transport-size".into()));
    }
    if !bytes.starts_with(header) {
        return Err(Error("transport.version".into()));
    }
    compact::parse(bytes).map_err(|e| {
        Error(if e.code == "transport.depth" {
            "unsupported.transport-depth".into()
        } else {
            e.to_string()
        })
    })
}

pub fn systems(bytes: &[u8]) -> Result<Value> {
    decode(bytes, b"!s1 ")
}

pub fn record(bytes: &[u8]) -> Result<Value> {
    decode(bytes, b"!1 ")
}
