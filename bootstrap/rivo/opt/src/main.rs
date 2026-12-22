#![forbid(unsafe_code)]
use rivo_opt::{
    Fault, Result,
    peer::Peers,
    search::{MAX_BUDGET, search},
};
use std::{env, path::PathBuf, process::ExitCode, time::Duration};
use trame_wire::compact::{self, Value, value};

fn run() -> Result<Value> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() != 3 || args[0] != "search" {
        return Err(Fault::bad("usage", "rivo-opt search U OUT"));
    }
    let budget = match env::var_os("RIVO_OPT_BUDGET") {
        Some(n) => {
            n.to_str()
                .and_then(|s| trame_wire::unsigned(s.as_bytes(), MAX_BUDGET as u64).ok())
                .ok_or_else(|| Fault::bad("budget", "expected decimal 0..16"))? as usize
        }
        None => 8,
    };
    let peers = match (
        env::var_os("RIVO_OPT_EMITTER"),
        env::var_os("RIVO_OPT_VERIFY"),
    ) {
        (None, None) => None,
        (Some(a), Some(b)) => Some(Peers {
            emitter: a.into(),
            verifier: b.into(),
            timeout: Duration::from_secs(30),
        }),
        _ => return Err(Fault::unknown("peers", "pin both emitter and verifier")),
    };
    let report = search(
        &PathBuf::from(&args[1]),
        &PathBuf::from(&args[2]),
        budget,
        peers.as_ref(),
    )?;
    Ok(value!({"code":"searched","status":"ok","detail":report}))
}

fn main() -> ExitCode {
    let (rc, record) = match run() {
        Ok(v) => (0, v),
        Err(e) => (e.exit, e.record()),
    };
    let text = compact::encode(&record);
    use std::io::Write;
    let Ok(data) = text else {
        println!("!1 (code result detail oversized status unresolved)");
        return ExitCode::from(5);
    };
    if std::io::stdout().lock().write_all(&data).is_err() {
        return ExitCode::from(6);
    }
    ExitCode::from(rc)
}
