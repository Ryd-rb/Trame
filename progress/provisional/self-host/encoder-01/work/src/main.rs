//! Local development candidate only. No package or publication credentials.
#![forbid(unsafe_code)]
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    process::ExitCode,
};
use trame_bootstrap::{Bootstrap, COMPILER, IMAGE_CAPACITY, RECORD_LIMIT, SCANNER};
use trame_wire::{
    Artifact,
    compact::{Value, to_vec, value},
};

fn report() -> Result<(u8, Value), (u8, String)> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let (path, out) = match args.as_slice() {
        [path] => (path, None),
        [path, flag, out] if flag == "--emit-new" => (path, Some(out)),
        _ => {
            return Err((
                5,
                "usage: trame-bootstrap SOURCE [--emit-new CANDIDATE]".into(),
            ));
        }
    };
    let io = |e: std::io::Error| (6, e.to_string());
    let f = File::open(path).map_err(io)?;
    if !f.metadata().map_err(io)?.is_file() {
        return Err((6, "regular source file required".into()));
    }
    let mut source = vec![];
    f.take((RECORD_LIMIT + 1) as u64)
        .read_to_end(&mut source)
        .map_err(io)?;
    let result = Bootstrap::installed()
        .and_then(|b| b.interpret(&source, IMAGE_CAPACITY))
        .map_err(|e| (5, e.to_string()))?;
    let identity =
        |name: &str, b: &[u8]| Artifact::from_bytes(name, b).map_err(|e| (5, e.to_string()));
    let mut image = None;
    let mut hex = None;
    if let Some(bytes) = &result.image {
        image = Some(identity("binary", bytes)?);
        hex = Some(bytes.iter().map(|b| format!("{b:02x}")).collect::<String>());
    }
    let status = match result.status {
        0 => "candidate",
        8 | 9 => "unresolved",
        _ => "reject",
    };
    let record = value!({
        "format":"trame.bootstrap/1","scope":"development","status":status,
        "compiler":identity("encoder",COMPILER)?,"scanner":identity("scanner",SCANNER)?,
        "source":identity("source",&source)?,"code":result.diagnostic(),"position":result.position,
        "compilerTicks":result.ticks,"binary":image,"hex":hex
    });
    if let (Some(file), Some(bytes)) = (out, result.image) {
        let mut dest = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(file)
            .map_err(io)?;
        dest.write_all(&bytes).map_err(io)?;
        dest.sync_all().map_err(io)?;
    }
    Ok((
        match result.status {
            0 => 0,
            8 | 9 => 5,
            _ => 4,
        },
        record,
    ))
}

fn main() -> ExitCode {
    let (code,record)=report().unwrap_or_else(|(exit,detail)| (exit,value!({
        "format":"trame.bootstrap/1","scope":"development","status":"unresolved","detail":detail
    })));
    let Ok(bytes) = to_vec(&record) else {
        return ExitCode::from(6);
    };
    let mut stdout = std::io::stdout().lock();
    if stdout
        .write_all(&bytes)
        .and_then(|_| stdout.write_all(b"\n"))
        .is_err()
    {
        return ExitCode::from(6);
    }
    ExitCode::from(code)
}
