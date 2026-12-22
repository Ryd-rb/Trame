//! Write the checked binary module, without a text shader intermediate.
#![forbid(unsafe_code)]
use std::{env, fs, io::Read};

fn main() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [path, output] = args.as_slice() else {
        return Err("usage: tramec-gpu source.trame output.spv".into());
    };
    let mut source = vec![];
    fs::File::open(path)
        .and_then(|f| {
            f.take(trame_compact::LIMIT as u64 + 1)
                .read_to_end(&mut source)
        })
        .map_err(|e| e.to_string())?;
    let module = trame_gpu::compile(&source)?;
    eprintln!(
        "checked translation: {:?}",
        trame_gpu::audit::translation(&source, &module.words)?
    );
    let resources = module
        .bindings
        .iter()
        .map(|b| b.resource)
        .collect::<Vec<_>>();
    eprintln!(
        "checked storage: {:?}",
        trame_gpu::audit::check_storage(&module.words, &resources)?
    );
    for s in &module.entries {
        eprintln!("{} {:?}", s.name, s.kind);
    }
    let bytes = module.bytes();
    use std::io::Write;
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .and_then(|mut f| f.write_all(&bytes))
        .map_err(|e| e.to_string())
}
