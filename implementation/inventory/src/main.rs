use std::{io::Write, path::Path};
use trame_inventory::{self as inv, Finding, STAGES, Status};
fn io(e: std::io::Error) -> Finding {
    inv::failure("checker.io", e.to_string())
}
fn run() -> std::result::Result<Vec<u8>, Finding> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let (bindings, raw, out) = if args.len() == 2 && args[0] == "--stdin" {
        let (b, r) = inv::transport::read_frame(&mut std::io::stdin().lock())?;
        (b, r, args[1].clone())
    } else if args.len() == 10 && args[0] == "--files" {
        let b =
            inv::transport::parse_bindings(&inv::transport::read_private(Path::new(&args[1]))?)?;
        let mut r = Vec::new();
        for p in &args[2..9] {
            r.push(inv::transport::read_private(Path::new(p))?)
        }
        (b, r.try_into().expect("seven input paths"), args[9].clone())
    } else {
        return Err(inv::failure(
            "checker.arguments",
            "usage: trame-inventory --stdin NEW_PRIVATE_OUTDIR | --files BINDINGS CONTRACT INDEPENDENT SOURCE PREOPT POSTOPT TARGET BINARY NEW_PRIVATE_OUTDIR",
        ));
    };
    let checked = inv::verify(&bindings, &raw)?;
    let output = inv::transport::output_compact(&checked)?;
    // All verification finishes before any output directory is created. The caller
    // supplies a protected private parent. Never overwrite an existing destination.
    let out = Path::new(&out);
    std::fs::create_dir(out).map_err(io)?;
    for stage in STAGES {
        let path = out.join(format!("{stage}-stream"));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(io)?;
        file.write_all(checked.stream(stage)?).map_err(io)?;
        file.sync_all().map_err(io)?
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join("stage-results.trc"))
        .map_err(io)?;
    file.write_all(&output).map_err(io)?;
    file.sync_all().map_err(io)?;
    Ok(output)
}
fn main() {
    match run() {
        Ok(bytes) => {
            if std::io::stdout().lock().write_all(&bytes).is_err() {
                std::process::exit(6)
            }
        }
        Err(f) => {
            let code = if f.code == "checker.io" {
                6
            } else if f.status == Status::Unresolved {
                5
            } else {
                4
            };
            let bytes=trame_checker_data::to_vec(&trame_checker_data::value!({"format":"trame.inventory-result/1","status":if f.status==Status::Unresolved{"unresolved"}else{"reject"},"diagnostics":[f],"stages":[]})).expect("serialize diagnostic");
            let _ = std::io::stdout().lock().write_all(&bytes);
            std::process::exit(code)
        }
    }
}
