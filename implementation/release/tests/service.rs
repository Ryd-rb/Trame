//! This harness is also its own pinned child executable. Only a fixed
//! synthetic reply is available. It accepts no data or publication authority.
#![forbid(unsafe_code)]
use std::{
    ffi::OsString,
    io::{Read, Write},
    process::ExitCode,
};
use trame_package::{
    invocation::{Invocation, Selection},
    result::{Command, Observation, Outcome, Value},
};
use trame_release::client::{invoke, serve};

fn reply(op: &Invocation) -> trame_release::Result<Outcome> {
    let id = match op {
        Invocation::Run { package, k } => {
            assert!(package.is_absolute() && package.ends_with("bundle with spaces"));
            assert_eq!(*k, 65535);
            return Ok(Outcome::success(
                Command::Run,
                "dev",
                Value::Observation(Observation {
                    result: [*k, 0, 1],
                    ticks: 1,
                }),
            )?);
        }
        Invocation::Build {
            objective,
            source,
            selection,
            out,
        } => {
            assert_eq!(selection, &Selection::Um16);
            assert!(objective.is_absolute() && objective.ends_with("objective & data"));
            let s = source.as_ref().unwrap();
            assert!(s.is_absolute() && s.ends_with("résumé.trame"));
            assert!(out.is_absolute() && out.ends_with("output folder"));
            "dev"
        }
        Invocation::Analyze { run, scope, out } => {
            assert!(scope.is_absolute() && out.is_absolute());
            run.as_str()
        }
        Invocation::Replay { package } => {
            assert!(package.is_absolute());
            "dev"
        }
        Invocation::Explain { run } => run.as_str(),
    };
    trame_release::commands::checked_reply(
        id,
        Err(trame_release::Error::Inventory(
            trame_release::ledgers::Error::Unresolved("private incomplete process output".into()),
        )),
    )
}
fn child(args: Vec<OsString>) -> ExitCode {
    let mut raw = Vec::new();
    std::io::stdin().take(1025).read_to_end(&mut raw).unwrap();
    let corrupt = args[1] == "corrupt";
    let mismatch = args[1] == "mismatch";
    let trailing = args[1] == "trailing";
    let (status, mut bytes) = serve(args, &raw, reply).unwrap();
    if corrupt {
        bytes[0] = b'?';
    }
    if trailing {
        bytes.extend_from_slice(b" !1 ()");
    }
    std::io::stdout().write_all(&bytes).unwrap();
    ExitCode::from(if mismatch { 0 } else { status })
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() >= 2
        && args.first().is_some_and(|s| {
            ["build", "run", "analyze", "explain", "replay"]
                .iter()
                .any(|k| s == *k)
        })
    {
        return child(args);
    }
    let exe = std::env::current_exe().unwrap();
    let pin = trame_wire::Artifact::from_bytes("service", &std::fs::read(&exe).unwrap()).unwrap();
    let run = |args: &[&str]| {
        invoke(
            args.iter().map(OsString::from).collect(),
            Some((&exe, &pin.sha256)),
        )
    };
    for args in [
        &[
            "build",
            "objective & data",
            "--source",
            "résumé.trame",
            "--out",
            "output folder",
            "--profile",
            "UM16",
        ][..],
        &["analyze", "dev", "--scope", "s", "--out", "d"],
        &["explain", "dev"],
        &["replay", "package"],
    ] {
        let r = run(args);
        assert_eq!(r.run(), "dev", "{r:?}");
        assert_eq!(r.exit(), 5);
        assert_eq!(r.diagnostics()[0].code, "proof.open");
        assert!(r.value().is_none());
    }
    let result = run(&["run", "bundle with spaces", "65535"]);
    assert_eq!(result.exit(), 0, "{result:?}");
    assert!(matches!(
        result.value(),
        Some(Value::Observation(Observation {
            result: [65535, 0, 1],
            ticks: 1
        }))
    ));
    for damaged in ["corrupt", "trailing", "mismatch"] {
        let r = run(&["explain", damaged]);
        assert_eq!(r.exit(), 4, "{r:?}");
        assert!(r.value().is_none());
    }
    println!("pinned child process passed all five commands and three broken replies");
    ExitCode::SUCCESS
}
