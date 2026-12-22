#![forbid(unsafe_code)]
fn main() -> std::process::ExitCode {
    rivo_driver::reply(rivo_driver::command(
        std::env::args_os().skip(1).take(16).collect(),
    ))
}
