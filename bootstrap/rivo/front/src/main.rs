use rivo_front::{Status, reject, validate};
use std::{
    env,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};
use trame_wire::compact;
fn main() -> ExitCode {
    let argv: Vec<_> = env::args_os().skip(1).collect();
    let result = match &argv[..] {
        [cmd, src, out] if cmd == "validate" => validate(Path::new(src), Path::new(out)),
        _ => Err(reject("usage", "rivo-front validate S OUT")),
    };
    let (rc, status, code, detail) = match result {
        Ok(_) => (0, "ok", "front.validated", String::new()),
        Err(e) => {
            let (rc, status) = match e.status {
                Status::Reject => (4, "reject"),
                Status::Unresolved => (5, "unresolved"),
                Status::Io => (6, "io"),
            };
            (rc, status, e.code, e.detail)
        }
    };
    let rec =
        std::collections::BTreeMap::from([("code", code), ("detail", &detail), ("status", status)]);
    let (rc, raw) = match compact::to_vec(&rec) {
        Ok(bytes) => (rc, bytes),
        Err(_) => (
            5,
            b"!1 (code report.limit detail '' status unresolved)".to_vec(),
        ),
    };
    let mut stdout = io::stdout().lock();
    if stdout.write_all(&raw).and_then(|_| stdout.flush()).is_err() {
        return ExitCode::from(6);
    }
    ExitCode::from(rc)
}
