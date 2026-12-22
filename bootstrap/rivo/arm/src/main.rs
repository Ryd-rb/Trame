#![forbid(unsafe_code)]
use rivo_arm::{Failure, produce};
use std::io::Write;
use std::process::ExitCode;
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let result = match &args[..] {
        [command, input, out] if command == "emit" => produce(input.as_ref(), out.as_ref(), false),
        _ => Err(Failure {
            code: "usage",
            detail: "rivo-arm emit U OUT".into(),
            status: "reject",
        }),
    };
    let mut record = result.err().unwrap_or(Failure {
        status: "ok",
        code: "emitted",
        detail: "aarch64/1 candidate".into(),
    });
    // Decoded field names can be as large as the entire transport. Bound
    // before canonical quoting, preserving the original status and code.
    if record.detail.len() > 8192 {
        record
            .detail
            .truncate(record.detail.floor_char_boundary(8180));
        record.detail.push_str(" [trimmed]");
    }
    let status = match record.status {
        "ok" => 0,
        "reject" => 4,
        "unresolved" => 5,
        _ => 6,
    };
    let Ok(data) = trame_compact::to_vec(&record) else {
        return ExitCode::from(6);
    };
    if std::io::stdout().write_all(&data).is_err() {
        return ExitCode::from(6);
    }
    ExitCode::from(status)
}
