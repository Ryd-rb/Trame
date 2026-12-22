use rivo_scheck::{Diagnostic, check, message};
use std::{io::Write, path::PathBuf, process::ExitCode};
fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let answer = if args.next().is_some_and(|s| s == "check") {
        let paths: Vec<PathBuf> = args.map(Into::into).collect();
        let private =
            std::env::var_os("RIVO_SCHECK_INPUTS").is_some_and(|v| v == "private-readonly-v1");
        check(&paths, private).unwrap_or_else(|e| e)
    } else {
        Diagnostic {
            status: "reject",
            code: "usage",
            detail: "check S OUT JOB RESULT".into(),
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
