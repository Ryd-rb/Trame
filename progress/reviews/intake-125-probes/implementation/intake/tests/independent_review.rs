use ring::signature::{Ed25519KeyPair, KeyPair};
use trame_intake::{Authority, Change, Error, Stop, document};
use trame_platform::{Broker, Mode, Role};

#[test]
fn independently_reject_malformed_objective_boundaries() {
    let dir = tempfile::tempdir().unwrap();
    let broker = Broker::create(dir.path().join("vault"), [19; 32]).unwrap();
    let signer = Ed25519KeyPair::from_seed_unchecked(&[23; 32]).unwrap();
    let registry = broker
        .reserve("registry", "registry", Mode::Ordinary, 1)
        .unwrap();
    let authority = Authority::new(
        "review-human",
        signer.public_key().as_ref().try_into().unwrap(),
        registry,
    )
    .unwrap();
    let run = broker.reserve("run", "run", Mode::Ordinary, 1).unwrap();
    let malformed: &[&[u8]] = &[
        b"!1 (format um.objective/1 id x parent ~ origin human text '\xff')",
        b"\xef\xbb\xbf!1 (format um.objective/1 id x parent ~ origin human text x)",
        b"!1 (format um.objective/1 id x parent ~ origin human text x '\\u{74}ext' y)",
        b"!1 (format um.objective/1 id x origin human text x)",
        b"!1 (format um.objective/1 id x parent ~ origin human text x extra 18446744073709551616)",
        b"!1 (format um.objective/1 id x parent ~ origin human text x)\0",
    ];
    for raw in malformed {
        assert!(
            authority.propose(&run, raw, Change::Root).is_err(),
            "{raw:?}"
        );
    }
    let prefix = "!1 (format um.objective/1 id x parent ~ origin human text '";
    let mut boundary = prefix.to_owned();
    boundary.push_str(&"a".repeat(1024 * 1024 - prefix.len() - 2));
    boundary.push_str("')");
    assert_eq!(boundary.len(), 1024 * 1024);
    assert!(
        authority
            .propose(&run, boundary.as_bytes(), Change::Root)
            .is_ok()
    );
    boundary.push(' ');
    assert!(
        authority
            .propose(&run, boundary.as_bytes(), Change::Root)
            .is_err()
    );
    assert!(run.binding("objective").is_err());
}

#[test]
fn interrupted_matching_write_recovers_and_stop_stays_closed_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault");
    let broker = Broker::create(&path, [19; 32]).unwrap();
    let signer = Ed25519KeyPair::from_seed_unchecked(&[23; 32]).unwrap();
    let registry = broker
        .reserve("registry", "registry", Mode::Ordinary, 1)
        .unwrap();
    let authority = Authority::new(
        "review-human",
        signer.public_key().as_ref().try_into().unwrap(),
        registry,
    )
    .unwrap();
    let run = broker.reserve("run", "run", Mode::Ordinary, 1).unwrap();
    let raw = document("task", None, "Return k, k, k within 12 ticks.").unwrap();
    let proposal = authority.propose(&run, &raw, Change::Root).unwrap();
    let signature = signer.sign(&proposal.message().unwrap());
    run.workspace(Role::Intake, &[], &["objective"])
        .unwrap()
        .put_once("objective", &raw)
        .unwrap();
    assert!(authority.resume(&run).is_err());
    let frozen = authority.accept(proposal, signature.as_ref()).unwrap();
    Stop::unresolved(
        frozen.reference().clone(),
        "Independent proof remains unavailable.",
    )
    .unwrap()
    .save(&run)
    .unwrap();
    drop((authority, broker, run, frozen));
    let reopened = Broker::open(path, [19; 32]).unwrap();
    let authority = Authority::new(
        "review-human",
        signer.public_key().as_ref().try_into().unwrap(),
        reopened.resume("registry").unwrap(),
    )
    .unwrap();
    let run = reopened.resume("run").unwrap();
    let frozen = authority.resume(&run).unwrap();
    assert_eq!(frozen.raw(), raw);
    assert_eq!(Stop::load(&run).unwrap().status().exit(), 5);
    assert!(matches!(frozen.ensure_open(), Err(Error::Stopped)));
    assert!(matches!(
        frozen.translator(Role::Author),
        Err(Error::Stopped)
    ));
    assert!(matches!(
        frozen.translator(Role::Critic),
        Err(Error::Stopped)
    ));
    assert!(matches!(frozen.alignment(), Err(Error::Stopped)));
    assert!(matches!(frozen.challenger(), Err(Error::Stopped)));
}
