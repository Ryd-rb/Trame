//! Compact-only boundary between tramec and a separately installed protected
//! service. Both parse the typed invocation. Paths travel as OS arguments,
//! independently of the data stream. No shell is involved.
use crate::{Error, Result, require};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};
use std::{
    ffi::{OsStr, OsString},
    path::Path,
    time::Duration,
};
use trame_package::{
    closed,
    invocation::Invocation,
    result::{Failure, Finding, Outcome},
};
use trame_process::{Installed, Limits};
use trame_wire::{compact, valid_id};
const LIMIT: usize = 4 * 1024 * 1024;
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Message {
    format: String,
    nonce: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    format: String,
    nonce: String,
    outcome: Outcome,
}
fn validate(op: &Invocation, id: &str, reply: Reply) -> Result<Outcome> {
    require(
        reply.format == "trame.host-result/1" && reply.nonce == id,
        "wrong service response",
    )?;
    let result = Outcome::parse(op.command(), &compact::to_vec(&reply.outcome)?)?;
    if let Invocation::Analyze { run, .. } | Invocation::Explain { run } = op {
        require(result.run() == run, "wrong report identity")?;
    }
    Ok(result)
}
/// Entry point for the installed service. The handler is the trusted host,
/// which must enforce authenticated intake, replay, stop and approval gates.
/// The returned bytes are private IPC. Exit status is that of the operation.
pub fn serve(
    args: Vec<OsString>,
    raw: &[u8],
    handler: impl FnOnce(&Invocation) -> Result<Outcome>,
) -> Result<(u8, Vec<u8>)> {
    require(raw.len() <= 1024, "oversized invocation")?;
    let message: Message = closed(raw)?;
    require(
        message.format == "trame.invoke/1" && valid_id(&message.nonce),
        "invocation envelope",
    )?;
    let op = Invocation::parse(args)?;
    let result = handler(&op)?;
    let reply = Reply {
        format: "trame.host-result/1".into(),
        nonce: message.nonce.clone(),
        outcome: result,
    };
    let raw = compact::to_vec(&reply)?;
    require(raw.len() <= LIMIT, "oversized result")?;
    Ok((validate(&op, &message.nonce, reply)?.exit(), raw))
}
fn local_id() -> String {
    let mut random = [0u8; 16];
    if SystemRandom::new().fill(&mut random).is_ok() {
        return format!("invoke-{:032x}", u128::from_le_bytes(random));
    }
    // Diagnostic identity only. A host must assign a separate authenticated
    // run ID and must never treat an invocation nonce as a credential.
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    format!(
        "local-{}-{}-{}",
        std::process::id(),
        stamp.as_nanos(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}
fn absolute(args: &mut [OsString], op: &Invocation) -> Result<()> {
    let label = |s: &mut OsString| -> Result<()> {
        // Join without resolving links or folding parent components. The
        // protected service is responsible for matching its actual grants.
        if Path::new(s).is_relative() {
            *s = std::env::current_dir()?.join(&*s).into_os_string();
        }
        require(Path::new(s).is_absolute(), "ambiguous drive-relative path")
    };
    if matches!(
        op,
        Invocation::Build { .. } | Invocation::Replay { .. } | Invocation::Run { .. }
    ) {
        label(&mut args[1])?
    }
    for pair in args[2..].as_chunks_mut::<2>().0 {
        if ["--out", "--scope", "--source"]
            .iter()
            .any(|k| pair[0] == *k)
        {
            label(&mut pair[1])?
        }
    }
    Ok(())
}
fn call(mut args: Vec<OsString>, id: &str, host: Option<(&Path, &str)>) -> Result<Outcome> {
    let op = Invocation::parse(args.clone())?;
    absolute(&mut args, &op)?;
    let op = Invocation::parse(args.clone())?;
    let (path, sha) = host.ok_or(Error::Unresolved("protected Trame host is not installed"))?;
    let service = Installed::open(path, sha)?;
    let input = compact::to_vec(&Message {
        format: "trame.invoke/1".into(),
        nonce: id.into(),
    })?;
    let args: Vec<&OsStr> = args.iter().map(OsString::as_os_str).collect();
    let response = service.run(
        &args,
        &input,
        Limits {
            deadline: Duration::from_secs(3600),
            max_input: 1024,
            max_stdout: LIMIT,
            max_stderr: 65536,
        },
    )?;
    let result = validate(&op, id, closed(&response.stdout)?)?;
    require(
        i32::from(result.exit()) == response.code,
        "host status mismatch",
    )?;
    Ok(result)
}
fn failure(id: &str, status: Failure, code: &str, detail: &str) -> Outcome {
    let diag = Finding {
        code: code.into(),
        detail: detail.into(),
        input: None,
        witness: None,
    };
    Outcome::failure(id, status, vec![diag]).expect("local result shape")
}
pub fn invoke(args: Vec<OsString>, host: Option<(&Path, &str)>) -> Outcome {
    use trame_package::Error as Package;
    use trame_process::Error as Process;
    let id = local_id();
    match call(args, &id, host) {
        Ok(r) => r,
        Err(Error::Package(Package::Invalid(s)) | Error::Invalid(s)) => {
            failure(&id, Failure::Reject, "command.invalid", s)
        }
        Err(Error::Package(Package::Unresolved(s)) | Error::Unresolved(s)) => {
            failure(&id, Failure::Unresolved, "command.unresolved", s)
        }
        Err(Error::Process(Process::Deadline | Process::OutputLimit(_))) => failure(
            &id,
            Failure::Unresolved,
            "host.incomplete",
            "service result incomplete, reconcile the reserved run before retrying",
        ),
        Err(Error::Process(Process::DigestMismatch | Process::DigestFormat | Process::Path)) => {
            failure(
                &id,
                Failure::Reject,
                "host.identity",
                "installed service identity failed",
            )
        }
        Err(Error::Process(_) | Error::Io(_)) => failure(
            &id,
            Failure::Internal,
            "host.storage",
            "protected service unavailable",
        ),
        Err(_) => failure(
            &id,
            Failure::Reject,
            "host.reply",
            "host response failed closed validation",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn response_is_bound_to_command_and_invocation() {
        let args = vec!["explain".into(), "task1".into()];
        let response = || failure("task1", Failure::Unresolved, "goal.open", "retained goal");
        let body = b"!1 (format trame.invoke/1 nonce abc)";
        let (exit, raw) = serve(args.clone(), body, |_| Ok(response())).unwrap();
        assert_eq!(exit, 5);
        let op = Invocation::parse(args.clone()).unwrap();
        assert!(validate(&op, "other", closed(&raw).unwrap()).is_err());
        assert_eq!(
            validate(&op, "abc", closed(&raw).unwrap()).unwrap(),
            response()
        );
        for bad in [
            &b"{}"[..],
            b"!1 (format trame.invoke/1 nonce abc extra 0)",
            b"!1 (format trame.invoke/1 nonce abc nonce abc)",
        ] {
            assert!(serve(args.clone(), bad, |_| panic!("called host")).is_err());
        }
        assert!(
            serve(args.clone(), body, |_| Ok(failure(
                "wrong",
                Failure::Reject,
                "bad",
                "failed"
            )))
            .is_err()
        );
        assert!(
            serve(args, body, |_| Ok(Outcome::success(
                trame_package::result::Command::Run,
                "task1",
                trame_package::result::Value::Observation(trame_package::result::Observation {
                    result: [0; 3],
                    ticks: 1
                })
            )
            .unwrap()))
            .is_err()
        );
    }
}
