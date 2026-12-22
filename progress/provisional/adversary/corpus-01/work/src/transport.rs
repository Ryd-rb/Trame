//! Bounded immutable challenger port. No caller-supplied executable or path is resolved.
use crate::{Artifact, Finding, Result};
use std::io::{Read, Write};
use trame_inventory::failure;
pub const MAGIC: &[u8; 8] = b"TRADV1\0\0";
pub const LIMIT: usize = 4 * 1024 * 1024;
fn read_exact(r: &mut impl Read, bytes: &mut [u8]) -> Result<()> {
    r.read_exact(bytes)
        .map_err(|e| failure("transport.truncated", e.to_string()))
}
pub fn read_frame(mut r: impl Read) -> Result<[Vec<u8>; 3]> {
    let mut magic = [0; 8];
    read_exact(&mut r, &mut magic)?;
    if &magic != MAGIC {
        return Err(failure(
            "transport.magic",
            "expected TRADV1 with two NUL bytes",
        ));
    }
    let mut records = [Vec::new(), Vec::new(), Vec::new()];
    for record in &mut records {
        let mut size = [0; 4];
        read_exact(&mut r, &mut size)?;
        let n = u32::from_le_bytes(size) as usize;
        if n > LIMIT {
            return Err(trame_inventory::pending(
                "transport.limit",
                "record exceeds 4 MiB",
            ));
        }
        record.resize(n, 0);
        read_exact(&mut r, record)?;
    }
    let mut tail = [0];
    match r.read(&mut tail) {
        Ok(0) => Ok(records),
        Ok(_) => Err(failure(
            "transport.trailing",
            "bytes follow third input record",
        )),
        Err(e) => Err(failure("transport.read", e.to_string())),
    }
}
pub fn write_frame(mut w: impl Write, records: [&[u8]; 3]) -> Result<()> {
    let write = |w: &mut dyn Write, bytes: &[u8]| {
        w.write_all(bytes)
            .map_err(|e| failure("transport.write", e.to_string()))
    };
    for raw in records {
        if raw.len() > LIMIT {
            return Err(trame_inventory::pending(
                "transport.limit",
                "record exceeds 4 MiB",
            ));
        }
    }
    write(&mut w, MAGIC)?;
    for raw in records {
        write(&mut w, &(raw.len() as u32).to_le_bytes())?;
        write(&mut w, raw)?;
    }
    Ok(())
}
/// Bind every successfully framed input even when semantic checking rejects it.
pub fn identities(raw: &[Vec<u8>; 3]) -> Result<[Artifact; 3]> {
    Ok([
        Artifact::of("contract", &raw[0])?,
        Artifact::of("source", &raw[1])?,
        Artifact::of("binary", &raw[2])?,
    ])
}
pub fn transport_error(detail: &str) -> Finding {
    failure("transport.arguments", detail)
}
