//! Emit exact development subjects into a new directory for the separate
//! decoder. No verification result, package authority or implicit inputs.
#![forbid(unsafe_code)]
use std::{env, fs, io::Write, path::Path};
use trame_wasm::lower;

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [source, directory] = args.as_slice() else {
        panic!("expected SOURCE.trame NEW_DIRECTORY")
    };
    let raw = fs::read(source).unwrap();
    let c = lower(&raw).unwrap();
    c.verify().unwrap();
    let root = Path::new(directory);
    fs::create_dir(root).unwrap();
    for (name, data) in [
        ("source.trame", c.source()),
        ("preopt.trame", c.source()),
        ("postopt.trame", c.source()),
        ("target.trc", c.target()),
        ("binary.wasm", c.binary()),
        ("maps.trc", c.map()),
    ] {
        let mut f = fs::File::create_new(root.join(name)).unwrap();
        f.write_all(data).unwrap();
        f.sync_all().unwrap();
    }
}
