#![forbid(unsafe_code)]
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
    process::ExitCode,
};
use trame_bootstrap_audit::{MAX_BYTES, Product, Status, audit, unavailable};
fn read(path: &Path) -> Result<Vec<u8>, (&'static str, String)> {
    let file = File::open(path).map_err(|e| ("audit.io", format!("open failed: {e}")))?;
    if !file
        .metadata()
        .map_err(|e| ("audit.io", format!("metadata failed: {e}")))?
        .is_file()
    {
        return Err(("audit.io", "input must be a regular file".into()));
    }
    let mut out = Vec::new();
    file.take((MAX_BYTES + 1) as u64)
        .read_to_end(&mut out)
        .map_err(|e| ("audit.io", format!("read failed: {e}")))?;
    if out.len() > MAX_BYTES {
        return Err((
            "audit.resource",
            "input exceeds 4 MiB resource limit".into(),
        ));
    }
    Ok(out)
}
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let report = if args.len() != 2 {
        unavailable(
            "audit.usage",
            "usage: trame-bootstrap-audit SOURCE IMAGE | SOURCE --rejected",
        )
    } else {
        match read(Path::new(&args[0])) {
            Err((code, detail)) => unavailable(code, &detail),
            Ok(source) => {
                if args[1] == "--rejected" {
                    audit(&source, Product::Rejected)
                } else {
                    match read(Path::new(&args[1])) {
                        Ok(image) => audit(&source, Product::Image(&image)),
                        Err((code, detail)) => unavailable(code, &detail),
                    }
                }
            }
        }
    };
    let exit = match report.status {
        Status::Pass => 0,
        Status::Fail => 4,
        Status::Unresolved if report.code == "audit.io" => 6,
        Status::Unresolved => 5,
    };
    let mut out = std::io::stdout().lock();
    if out
        .write_all(&report.to_compact())
        .and_then(|()| out.write_all(b"\n"))
        .is_err()
    {
        return ExitCode::from(6);
    }
    ExitCode::from(exit)
}
