use std::io::Read;
use std::{
    env, fs,
    io::{self, Write},
};
fn main() -> Result<(), String> {
    let args = env::args_os().skip(1).collect::<Vec<_>>();
    let [path] = args.as_slice() else {
        return Err("usage: trame-migrate legacy.trame > current.trame".into());
    };
    let mut bytes = vec![];
    fs::File::open(path)
        .and_then(|f| {
            f.take(trame_compact::LIMIT as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|e| e.to_string())?;
    let out = trame_source::migrate(&bytes)?;
    io::stdout()
        .write_all(out.as_bytes())
        .map_err(|e| e.to_string())
}
