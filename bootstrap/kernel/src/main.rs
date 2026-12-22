//! Development-only expansion. No publication or execution capability.
#![forbid(unsafe_code)]
use std::io::{Read, Write};

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let usage = "usage: tramec-kernel SOURCE.trame > expanded.trame";
    let path = args.next().ok_or(usage)?;
    if args.next().is_some() {
        return Err(usage.into());
    }
    let mut bytes = vec![];
    std::fs::File::open(path)
        .and_then(|f| {
            f.take(trame_compact::LIMIT as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|e| e.to_string())?;
    let program = trame_kernel::expand(&bytes)?;
    std::io::stdout()
        .write_all(program.source.as_bytes())
        .map_err(|e| e.to_string())
}
