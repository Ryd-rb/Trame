//! Synthetic direct-child controls only; no verification authority.
use std::{
    env,
    io::{self, Read, Write},
    thread,
    time::Duration,
};

fn main() -> io::Result<()> {
    let mode = env::args().nth(1).unwrap_or_default();
    match mode.as_str() {
        "echo" => {
            let mut input = Vec::new();
            io::stdin().read_to_end(&mut input)?;
            io::stdout().write_all(&input)?;
            io::stderr().write_all(b"log\0\xff\n")?;
        }
        "stdout" | "stderr" => {
            let mut stream: Box<dyn Write> = if mode == "stdout" {
                Box::new(io::stdout())
            } else {
                Box::new(io::stderr())
            };
            loop {
                stream.write_all(&[b'x'; 8192])?;
            }
        }
        "hang" => loop {
            thread::sleep(Duration::from_secs(60));
        },
        "env" => {
            for name in [
                "PATH",
                "HOME",
                "USERPROFILE",
                "TEMP",
                "AWS_SECRET_ACCESS_KEY",
                "OPENAI_API_KEY",
            ] {
                if env::var_os(name).is_some() {
                    std::process::exit(19);
                }
            }
            if env::current_dir()? != env::current_exe()?.parent().unwrap() {
                std::process::exit(20);
            }
        }
        "exit" => std::process::exit(7),
        "replace" => {
            let exe = env::current_exe()?;
            std::fs::rename(&exe, exe.with_extension("old"))?;
            std::fs::write(exe, b"substituted after launch")?;
        }
        _ => std::process::exit(2),
    }
    Ok(())
}
