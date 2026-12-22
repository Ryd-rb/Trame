//! Local context helper. Emits a complete derived record or nothing.
#![forbid(unsafe_code)]
mod context;
use std::{
    env,
    ffi::OsStr,
    fs::File,
    io::{self, Read, Write},
    process::ExitCode,
};
use trame_wire::compact::LIMIT;

fn read(path: &OsStr) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("regular file required".into());
    }
    let mut bytes = Vec::new();
    file.take(LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > LIMIT {
        return Err("record exceeds 4 MiB".into());
    }
    Ok(bytes)
}
fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or(
        "usage focus SOURCE [--check CONTEXT] [[--local] DECL ... | --block FUNCTION LABEL]",
    )?;
    let mut check = None;
    let mut local = false;
    let mut block = false;
    let mut names = Vec::new();
    while let Some(arg) = args.next() {
        match arg.to_str().ok_or("non-UTF8 selection")? {
            "--local" if !local && !block => local = true,
            "--block" if !block && !local => block = true,
            "--check" if check.is_none() => {
                check = Some(args.next().ok_or("missing context path")?)
            }
            other if other.starts_with('-') => return Err("duplicate or unknown option".into()),
            name => names.push(name.to_string()),
        }
    }
    let source = read(&path)?;
    let result = if block {
        let [function, label] = names.as_slice() else {
            return Err("block view needs a function and label".into());
        };
        context::block(&source, function, label, context::BUDGET)?
    } else {
        context::focus(&source, &names, local, context::BUDGET)?
    };
    if let Some(file) = check {
        return context::verify(&read(&file)?, &result);
    }
    io::stdout()
        .lock()
        .write_all(&result)
        .map_err(|e| e.to_string())
}
fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
