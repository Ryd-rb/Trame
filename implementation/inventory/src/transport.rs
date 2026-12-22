//! Explicit files and fixed-order private process framing. Never resolves a path
//! supplied inside a record. Provenance authentication belongs to the caller.
use crate::{Artifact, Bindings, Result, failure, pending};
use serde::Serialize;
use std::io::{Read, Write};
pub const MAX_RECORD: usize = 4 * 1024 * 1024;
const MAGIC: &[u8; 8] = b"TRINV1\0\0";
fn record_error(scope: &str, error: trame_checker_data::Error) -> crate::Finding {
    match error.status {
        trame_checker_data::Status::Unresolved => error.into(),
        trame_checker_data::Status::Reject => failure(scope, error.to_string()),
    }
}
pub fn parse_bindings(raw: &[u8]) -> Result<Bindings> {
    if raw.len() > MAX_RECORD {
        return Err(pending("transport.size", "binding record exceeds 4 MiB"));
    }
    // Independent compact parsing rejects duplicate decoded keys before typed
    // conversion. Closed decoding rejects positional records and omitted nulls.
    let b: Bindings = trame_checker_data::closed(raw, MAX_RECORD)
        .map_err(|e| record_error("transport.bindings", e))?;
    b.validate()?;
    Ok(b)
}
fn read_exact(r: &mut impl Read, bytes: &mut [u8]) -> Result<()> {
    r.read_exact(bytes)
        .map_err(|e| failure("transport.truncated", e.to_string()))
}
/// Frame: magic; then eight length-prefixed payloads (bindings, contract,
/// independent, source, preopt, postopt, target, binary), each u32 LE + bytes.
/// The binding record carries the expected role-local lengths and digests.
pub fn read_frame(r: &mut impl Read) -> Result<(Bindings, [Vec<u8>; 7])> {
    let mut magic = [0; 8];
    read_exact(r, &mut magic)?;
    if &magic != MAGIC {
        return Err(failure("transport.magic", "wrong inventory frame header"));
    }
    let mut records = Vec::new();
    for _ in 0..8 {
        let mut length = [0; 4];
        read_exact(r, &mut length)?;
        let n = u32::from_le_bytes(length) as usize;
        if n > MAX_RECORD {
            return Err(pending("transport.size", "framed record exceeds 4 MiB"));
        }
        let mut b = vec![0; n];
        read_exact(r, &mut b)?;
        records.push(b)
    }
    let mut extra = [0];
    if r.read(&mut extra)
        .map_err(|e| failure("transport.read", e.to_string()))?
        != 0
    {
        return Err(failure("transport.trailing", "trailing frame data"));
    }
    let bindings = parse_bindings(&records.remove(0))?;
    let raw = records.try_into().expect("seven framed subjects");
    Ok((bindings, raw))
}
pub fn write_frame(w: &mut impl Write, bindings: &Bindings, raw: &[Vec<u8>; 7]) -> Result<()> {
    let metadata =
        trame_checker_data::to_vec(bindings).map_err(|e| record_error("transport.serialize", e))?;
    let write = |w: &mut dyn Write, b: &[u8]| {
        w.write_all(b)
            .map_err(|e| failure("transport.write", e.to_string()))
    };
    write(w, MAGIC)?;
    for bytes in std::iter::once(metadata.as_slice()).chain(raw.iter().map(Vec::as_slice)) {
        if bytes.len() > MAX_RECORD {
            return Err(pending("transport.size", "framed record exceeds 4 MiB"));
        }
        write(w, &(bytes.len() as u32).to_le_bytes())?;
        write(w, bytes)?
    }
    Ok(())
}
#[derive(Serialize)]
pub struct Output<'a> {
    pub format: &'static str,
    pub status: &'static str,
    pub run: &'a str,
    pub bindings: &'a Bindings,
    pub stages: &'a [crate::StageResult],
    pub evidence: &'a [crate::StageEvidence],
}
pub fn output_compact(v: &crate::Verified) -> Result<Vec<u8>> {
    trame_checker_data::to_vec(&Output {
        format: "trame.inventory-result/1",
        status: "checked",
        run: &v.bindings().run,
        bindings: v.bindings(),
        stages: v.stages(),
        evidence: v.evidence(),
    })
    .map_err(|e| record_error("transport.serialize", e))
}
/// Read one explicit caller-selected regular file into a bounded private copy.
pub fn read_private(path: &std::path::Path) -> Result<Vec<u8>> {
    let meta =
        std::fs::symlink_metadata(path).map_err(|e| failure("transport.file", e.to_string()))?;
    if !meta.is_file() || meta.is_symlink() {
        return Err(failure(
            "transport.file",
            "subject must be a regular non-link file",
        ));
    }
    let mut file =
        std::fs::File::open(path).map_err(|e| failure("transport.file", e.to_string()))?;
    let mut data = Vec::new();
    Read::by_ref(&mut file)
        .take(MAX_RECORD as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|e| failure("transport.file", e.to_string()))?;
    if data.len() > MAX_RECORD {
        return Err(pending("transport.size", "file exceeds 4 MiB"));
    }
    Ok(data)
}
pub fn stream_reference(stage: &str, bytes: &[u8]) -> Result<Artifact> {
    Artifact::of(&format!("{stage}-stream"), bytes)
}
