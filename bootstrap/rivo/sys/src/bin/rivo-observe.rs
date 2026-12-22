#![forbid(unsafe_code)]
fn main() -> std::process::ExitCode {
    rivo_sys::reply(rivo_sys::audit_run(
        &std::env::args_os().skip(1).collect::<Vec<_>>(),
    ))
}
