use trame_package::result::{Command, Outcome};
use trame_release::client::invoke;

#[test]
fn manifest_exhaustion_is_an_open_command_and_seal_failure_is_not() {
    use trame_release::{Error, commands::checked_reply};
    let limit = trame_wire::compact::LIMIT;
    let err = trame_package::Manifest::parse(&vec![b' '; limit + 1]).unwrap_err();
    let out = checked_reply("trial-1", Err(Error::Package(err))).unwrap();
    let raw = trame_wire::compact::to_vec(&out).unwrap();
    let parsed = Outcome::parse(Command::Replay, &raw).unwrap();
    assert_eq!(parsed.exit(), 5);
    assert!(parsed.value().is_none());
    let d = &parsed.diagnostics()[0];
    assert_eq!(d.code, "command.unresolved");
    assert!(d.input.is_none() && d.witness.is_none());
    let seal = trame_package::Error::Invalid("sealed object length");
    assert!(matches!(
        checked_reply("trial-1", Err(Error::Package(seal))),
        Err(Error::Package(trame_package::Error::Invalid(_)))
    ));
}

#[test]
fn executable_emits_one_compact_result_and_unique_invalid_ids() {
    let binary = env!("CARGO_BIN_EXE_tramec");
    let mut ids = std::collections::BTreeSet::new();
    for args in [
        vec![],
        vec!["run", "demo", "65536"],
        vec!["run", "demo", "00"],
        vec!["run", "demo", "+1"],
        vec!["explain", "bad/id"],
        vec!["build", "demo", "--out", "repo"],
        vec!["replay", "a", "b"],
    ] {
        let r = std::process::Command::new(binary)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(4));
        assert!(r.stderr.is_empty());
        assert_eq!(r.stdout.iter().filter(|&&b| b == b'\n').count(), 1);
        assert!(r.stdout.starts_with(b"!1 ("));
        let out = Outcome::parse(Command::Build, &r.stdout).unwrap();
        assert_eq!(out.exit(), 4);
        assert!(ids.insert(out.run().to_string()));
        assert!(out.value().is_none() && !out.diagnostics().is_empty());
    }
}

#[test]
fn no_service_never_succeeds_or_downgrades() {
    for args in [
        vec!["run", "some package", "65535"],
        vec!["replay", "p"],
        vec!["build", "a", "--profile", "UM16", "--out", "p"],
        vec!["build", "a", "--target", "web", "--out", "p"],
        vec![
            "build",
            "a",
            "--source",
            "x",
            "--profile",
            "UM-S",
            "--target",
            "cpu",
            "--out",
            "p",
        ],
        vec!["analyze", "r", "--scope", "s", "--out", "p"],
        vec!["explain", "r"],
    ] {
        let r = invoke(args.into_iter().map(Into::into).collect(), None);
        assert_eq!(r.exit(), 5);
        assert!(r.value().is_none());
    }
    let exe = std::env::current_exe().unwrap();
    let r = invoke(
        vec!["replay".into(), "data".into()],
        Some((&exe, &"0".repeat(64))),
    );
    assert_eq!(r.exit(), 4);
    assert_eq!(r.diagnostics()[0].code, "host.identity");
}

#[test]
fn no_proof_retains_the_exact_open_obligation_without_a_counterexample() {
    use trame_release::{Error, commands::checked_reply, ledgers::Error as Ledger};
    for err in [
        Ledger::Unresolved("private incomplete process output".into()),
        Ledger::Process(trame_process::Error::Deadline),
        Ledger::Process(trame_process::Error::OutputLimit("stdout")),
    ] {
        let out = checked_reply("trial-1", Err(Error::Inventory(err))).unwrap();
        let raw = trame_wire::compact::to_vec(&out).unwrap();
        let out = Outcome::parse(Command::Replay, &raw).unwrap();
        assert_eq!(out.run(), "trial-1");
        assert_eq!(out.exit(), 5);
        assert!(out.value().is_none());
        let d = &out.diagnostics()[0];
        assert_eq!(d.code, "proof.open");
        assert!(d.detail.contains("all five UM16 stages over every input"));
        assert!(!d.detail.contains("private"));
        assert!(d.input.is_none() && d.witness.is_none());
        assert!(checked_reply("wrong", Ok(out)).is_err());
    }
    let stale = checked_reply(
        "trial-1",
        Err(Error::Approval(trame_approval::Error::Stale(
            "old semantics",
        ))),
    )
    .unwrap();
    assert_eq!(stale.exit(), 5);
    assert_eq!(stale.diagnostics()[0].code, "review.missing");
    assert!(matches!(
        checked_reply(
            "trial-1",
            Err(Error::Inventory(Ledger::Rejected("counterexample".into())))
        ),
        Err(Error::Inventory(Ledger::Rejected(_)))
    ));
}
