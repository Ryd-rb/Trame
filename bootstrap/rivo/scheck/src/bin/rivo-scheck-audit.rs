use rivo_scheck::{Diagnostic, audit, message};
use std::{io::Write, path::PathBuf, process::ExitCode};
fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let answer = if args.next().is_some_and(|s| s == "check") {
        let paths: Vec<PathBuf> = args.map(Into::into).collect();
        audit::check(&paths)
    } else {
        Diagnostic {
            status: "reject",
            code: "usage",
            detail: "check FROZEN IMAGE JOB RESULT".into(),
        }
    };
    if std::io::stdout().write_all(&message(&answer)).is_err() {
        return ExitCode::from(6);
    }
    ExitCode::from(match answer.status {
        "ok" => 0,
        "reject" => 4,
        "unresolved" => 5,
        _ => 6,
    })
}
