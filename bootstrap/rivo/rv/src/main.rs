#![forbid(unsafe_code)]
use std::{io::Write, process::ExitCode};
use trame_wire::compact::{self, value};
fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(std::path::PathBuf::from)
        .collect::<Vec<_>>();
    let (status, code, detail) = match rivo_rv::run(&args) {
        Ok((op, detail)) => ("ok", op, detail),
        Err(e) => (e.status, e.code, e.detail),
    };
    let mut out = std::io::stdout().lock();
    let wire = compact::encode(&value!({"code":code,"detail":detail,"status":status}));
    let (status, mut bytes) = match wire {
        Ok(bytes) => (status, bytes),
        Err(_) => (
            "unresolved",
            b"!1 (code resource detail 'result exceeds transport bound' status unresolved)"
                .to_vec(),
        ),
    };
    bytes.push(b'\n');
    if out.write_all(&bytes).is_err() || out.flush().is_err() {
        return ExitCode::from(6);
    }
    ExitCode::from(match status {
        "ok" => 0,
        "reject" => 4,
        "unresolved" => 5,
        _ => 6,
    })
}
