#![forbid(unsafe_code)]
use std::{env, path::Path, process::ExitCode};
use trame_compact::{encode, value};

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (status, code, detail) = match args.as_slice() {
        [cmd, u, out] if cmd == "emit" => match rivo_x64::emit(Path::new(u), Path::new(out)) {
            Ok(_) => ("ok", "emitted", "x86-64/1 candidate".to_string()),
            Err(e) => (e.status, e.code, e.detail),
        },
        _ => ("reject", "usage", "rivo-x64 emit U OUT".to_string()),
    };
    let bytes = encode(&value!({"code":code,"detail":detail,"status":status})).unwrap();
    println!("{}", std::str::from_utf8(&bytes).unwrap());
    ExitCode::from(match status {
        "ok" => 0,
        "reject" => 4,
        "unresolved" => 5,
        _ => 6,
    })
}
