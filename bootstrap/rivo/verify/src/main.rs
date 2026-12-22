#![forbid(unsafe_code)]
use rivo_verify::{Issue, check};
use std::process::ExitCode;
fn main() -> ExitCode {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let answer = match args.as_slice() {
        [mode, u, out] if mode == "check" => match check(u.as_ref(), out.as_ref()) {
            Ok(r) => Issue {
                code: "checked",
                status: "ok",
                detail: format!(
                    "65536 inputs, {} cuts, {} instructions, sha256 {}, private model only",
                    r.cuts.len(),
                    r.selected.len(),
                    r.image
                ),
            },
            Err(e) => e,
        },
        _ => Issue::reject("usage", "rivo-verify check U OUT"),
    };
    let Ok(record) = trame_checker_data::to_string(&answer) else {
        println!("!1 (code transport detail encoding status io)");
        return ExitCode::from(6);
    };
    println!("{record}");
    ExitCode::from(answer.exit())
}
