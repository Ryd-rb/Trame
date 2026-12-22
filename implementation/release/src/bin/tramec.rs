//! The service image and digest are immutable installation inputs. Package
//! paths, command arguments and runtime environment cannot select an authority.
#![forbid(unsafe_code)]
use std::{io::Write, path::Path, process::ExitCode};

fn main() -> ExitCode {
    let host = option_env!("TRAME_PROTECTED_SERVICE")
        .zip(option_env!("TRAME_PROTECTED_SERVICE_SHA256"))
        .map(|(p, d)| (Path::new(p), d));
    let out = trame_release::client::invoke(std::env::args_os().skip(1).take(11).collect(), host);
    let Ok(mut bytes) = trame_wire::compact::to_vec(&out) else {
        return ExitCode::from(6);
    };
    bytes.push(b'\n');
    let mut stdout = std::io::stdout().lock();
    if stdout
        .write_all(&bytes)
        .and_then(|_| stdout.flush())
        .is_err()
    {
        return ExitCode::from(6);
    }
    ExitCode::from(out.exit())
}
