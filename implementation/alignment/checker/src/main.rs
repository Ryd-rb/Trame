//! Independent pair checker process. No approval or release authority.
#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};
use trame_checker_core::{self as core, Status};
const MAX_RECORD: usize = 4 * 1024 * 1024;
const MAGIC: &[u8; 8] = b"TRPAIR1\0";
struct Failure {
    exit: i32,
    code: String,
    detail: String,
    input: Option<u16>,
}
impl Failure {
    fn reject(code: &str, detail: impl Into<String>) -> Self {
        Self {
            exit: 4,
            code: code.into(),
            detail: detail.into(),
            input: None,
        }
    }
    fn io(error: io::Error) -> Self {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            Self::reject("transport.truncated", "incomplete pair frame")
        } else {
            Self {
                exit: 6,
                code: "transport.io".into(),
                detail: error.to_string(),
                input: None,
            }
        }
    }
}
impl From<core::Diagnostic> for Failure {
    fn from(d: core::Diagnostic) -> Self {
        Self {
            exit: match d.status {
                Status::Reject => 4,
                Status::Unresolved => 5,
            },
            code: d.code.into(),
            detail: d.detail,
            input: d.input,
        }
    }
}
fn read_frame(r: &mut impl Read) -> Result<[Vec<u8>; 2], Failure> {
    let mut magic = [0; 8];
    r.read_exact(&mut magic).map_err(Failure::io)?;
    if &magic != MAGIC {
        return Err(Failure::reject(
            "transport.magic",
            "expected TRPAIR1 followed by NUL",
        ));
    }
    let mut records = [Vec::new(), Vec::new()];
    for record in &mut records {
        let mut length = [0; 4];
        r.read_exact(&mut length).map_err(Failure::io)?;
        let n = u32::from_le_bytes(length) as usize;
        if n > MAX_RECORD {
            return Err(Failure {
                exit: 5,
                code: "transport.size".into(),
                detail: "pair contract exceeds supported 4 MiB".into(),
                input: None,
            });
        }
        record.resize(n, 0);
        r.read_exact(record).map_err(Failure::io)?;
    }
    let mut extra = [0];
    loop {
        match r.read(&mut extra) {
            Ok(0) => break,
            Ok(_) => {
                return Err(Failure::reject(
                    "transport.trailing",
                    "bytes follow the two pair subjects",
                ));
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(Failure::io(e)),
        }
    }
    Ok(records)
}
fn check(raw: &[Vec<u8>; 2]) -> Result<(), Failure> {
    let author = core::parse_contract(&raw[0])?;
    let critic = core::parse_contract(&raw[1])?;
    core::compare_contracts(&author, &critic)?;
    Ok(())
}
fn output(
    result: Result<(), Failure>,
    digests: Option<[String; 2]>,
) -> (trame_checker_data::Value, i32) {
    let (author, critic) = match digests {
        Some([a, c]) => (Some(a), Some(c)),
        None => (None, None),
    };
    match result {
        Ok(()) => (
            trame_checker_data::value!({"format":"trame.pair/1","status":"agreement","author":author,"critic":critic,"checked":65536u32,"code":"alignment.equal","detail":"All 65536 inputs and contract constraints agree.","input":null}),
            0,
        ),
        Err(f) => {
            let status = if f.exit == 4 { "reject" } else { "unresolved" };
            (
                trame_checker_data::value!({"format":"trame.pair/1","status":status,"author":author,"critic":critic,"checked":0u32,"code":f.code,"detail":f.detail,"input":f.input}),
                f.exit,
            )
        }
    }
}
fn run(args: &[std::ffi::OsString], r: &mut impl Read) -> (trame_checker_data::Value, i32) {
    if args.len() != 1 || args[0] != "--stdin" {
        return output(
            Err(Failure::reject(
                "transport.arguments",
                "usage: trame-pair --stdin",
            )),
            None,
        );
    }
    match read_frame(r) {
        Err(f) => output(Err(f), None),
        Ok(raw) => {
            let digests = raw
                .each_ref()
                .map(|bytes| format!("{:x}", Sha256::digest(bytes)));
            output(check(&raw), Some(digests))
        }
    }
}
fn main() {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let (value, exit) = run(&args, &mut io::stdin().lock());
    let bytes = match trame_checker_data::to_vec(&value) {
        Ok(b) => b,
        Err(_) => std::process::exit(6),
    };
    if io::stdout().lock().write_all(&bytes).is_err() {
        std::process::exit(6)
    }
    std::process::exit(exit)
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("synthetic storage failure"))
        }
    }
    #[test]
    fn internal_read_error_has_closed_unresolved_output() {
        let (value, exit) = run(&["--stdin".into()], &mut Broken);
        assert_eq!(exit, 6);
        assert_eq!(value["status"], "unresolved");
        assert_eq!(value["checked"], 0);
        assert_eq!(value.as_object().unwrap().len(), 8);
        assert!(value["author"].is_null());
        assert!(value["critic"].is_null());
    }
}
