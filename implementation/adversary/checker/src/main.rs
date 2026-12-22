#![forbid(unsafe_code)]
use std::io::Write;
use trame_adversary::{Status, challenge, transport};
use trame_checker_data::value;
fn main() {
    let framed = if std::env::args().skip(1).collect::<Vec<_>>() == ["--stdin"] {
        transport::read_frame(std::io::stdin().lock())
    } else {
        Err(transport::transport_error("usage: trame-adversary --stdin"))
    };
    let (exit, result) = match framed {
        Err(mut f) => {
            f.detail = f.detail.chars().take(4096).collect();
            let exit = if f.status == Status::Reject { 4 } else { 5 };
            (
                exit,
                value!({"format":"trame.adversary-result/1", "status":f.status, "inputs":null, "value":null, "diagnostics":[f]}),
            )
        }
        Ok(raw) => {
            let inputs = transport::identities(&raw).expect("bounded role-local records");
            match challenge(&raw[0], &raw[1], &raw[2]) {
                Ok(checked) => (
                    0,
                    value!({"format":"trame.adversary-result/1", "status":"checked", "inputs":inputs, "value":checked.report(), "diagnostics":[]}),
                ),
                Err(mut f) => {
                    f.detail = f.detail.chars().take(4096).collect();
                    let exit = if f.status == Status::Reject { 4 } else { 5 };
                    (
                        exit,
                        value!({"format":"trame.adversary-result/1", "status":f.status, "inputs":inputs, "value":null, "diagnostics":[f]}),
                    )
                }
            }
        }
    };
    let mut out = std::io::stdout().lock();
    if trame_checker_data::to_writer(&mut out, &result).is_err() || out.write_all(b"\n").is_err() {
        std::process::exit(6);
    }
    std::process::exit(exit);
}
