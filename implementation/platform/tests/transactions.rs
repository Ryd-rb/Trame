use rusqlite::Connection;
use std::cell::Cell;
use tempfile::tempdir;
use trame_platform::{Artifact, Broker, Error, Mode, Role, Run};

const KEY: [u8; 32] = [130; 32];

fn put(run: &Run, role: Role, name: &str, data: &[u8]) -> Artifact {
    run.workspace(role, &[], &[name])
        .unwrap()
        .put_once(name, data)
        .unwrap()
}

// Opaque records for storage tests. Only the release checker can establish
// their semantic content. These temporary vaults have no external authority.
fn subjects(run: &Run) -> Vec<Artifact> {
    use Role::*;
    [
        (Intake, "objective"),
        (Intake, "history"),
        (Intake, "provenance"),
        (Alignment, "contract"),
        (Alignment, "review"),
        (Critic, "independent"),
        (Coordinator, "request"),
        (Coordinator, "policy"),
        (Encoder, "binary"),
        (Checker, "verdict"),
        (Replay, "replay"),
        (Publisher, "admission"),
        (Publisher, "manifest"),
    ]
    .into_iter()
    .map(|(role, name)| put(run, role, name, name.as_bytes()))
    .collect()
}

#[test]
fn example_authority_cannot_be_created_by_changing_json() {
    let dir = tempdir().unwrap();
    let broker = Broker::create(dir.path().join("vault"), KEY).unwrap();
    let run = broker.reserve("fixture", "out", Mode::Example, 1).unwrap();
    let fixture = include_str!("../../../design/examples/split/objective.json");
    let forged = fixture.replace("\"example\"", "\"human\"");
    assert_ne!(fixture, forged);
    let obj = put(&run, Role::Example, "objective", forged.as_bytes());
    assert_eq!(run.producer(&obj).unwrap(), Role::Example);
    assert!(matches!(run.publisher(), Err(Error::Denied)));
    assert!(run.workspace(Role::Intake, &[], &["objective"]).is_err());
    assert!(run.workspace(Role::Publisher, &[], &["manifest"]).is_err());
    assert!(matches!(
        broker.reserve("fixture", "other", Mode::Ordinary, 1),
        Err(Error::Occupied)
    ));
    assert!(matches!(
        broker.reserve("other", "out", Mode::Trial, 2),
        Err(Error::Occupied)
    ));
    assert!(broker.installed("out").unwrap().is_none());
}

#[test]
fn exact_grants_keep_drafts_blind_and_check_every_read() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("vault");
    let broker = Broker::create(&path, KEY).unwrap();
    let run = broker.reserve("a", "dest", Mode::Ordinary, 1).unwrap();
    let text = include_bytes!("../../../design/examples/split/objective.json");
    let obj = put(&run, Role::Intake, "objective", text);
    assert_eq!(obj.bytes, 308);
    assert_eq!(
        obj.sha256,
        "8fa328cde1c93a7fab2cb23cf40256f154b0f3e286f6ab2aed48aaab60ed6b37"
    );
    let author = run
        .workspace(Role::Author, std::slice::from_ref(&obj), &["translation"])
        .unwrap();
    let critic = run
        .workspace(Role::Critic, std::slice::from_ref(&obj), &["independent"])
        .unwrap();
    let a = author.put_once("translation", b"alternative").unwrap();
    let b = critic.put_once("independent", b"alternative").unwrap();
    assert_eq!(a.sha256, b.sha256);
    assert_ne!(a, b);
    assert!(author.read_verified(&b).is_err());
    assert!(critic.read_verified(&a).is_err());
    assert!(run.workspace(Role::Critic, &[a], &[]).is_err());
    assert!(run.workspace(Role::Author, &[b], &[]).is_err());
    let history = put(&run, Role::Intake, "history", b"[]");
    assert!(author.read_verified(&history).is_err()); // Allowed by role, absent from grant.
    let mut fake = obj.clone();
    fake.bytes += 1;
    assert!(run.read_verified(&fake).is_err());
    assert!(run.snapshot(&[obj.clone(), obj.clone()]).is_err());
    let copy = author.snapshot().unwrap();
    let other = broker.reserve("b", "other", Mode::Ordinary, 1).unwrap();
    assert!(other.read_verified(&obj).is_err());
    let attacker = Connection::open(path).unwrap();
    attacker
        .execute(
            "UPDATE artifacts SET payload=x'01', digest=?1 WHERE name='objective'",
            [Artifact::of("objective", &[1]).unwrap().sha256],
        )
        .unwrap();
    assert!(matches!(run.binding("objective"), Err(Error::Mismatch)));
    assert!(author.read_verified(&obj).is_err());
    assert!(critic.snapshot().is_err());
    assert_eq!(copy.get("objective").unwrap(), text);
}

#[test]
fn denial_is_invisible_and_recovery_requires_matching_identity_and_fresh_gates() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("vault");
    let broker = Broker::create(&path, KEY).unwrap();
    let run = broker.reserve("attempt", "out", Mode::Ordinary, 7).unwrap();
    let mut refs = subjects(&run);
    let publisher = run.publisher().unwrap();
    assert!(publisher.prepare(&refs[1..]).is_err());
    refs.reverse();
    let ticket = publisher.prepare(&refs).unwrap();
    assert!(publisher.prepare(&refs).is_err());
    assert!(
        run.workspace(Role::Builder, &[], &["source"])
            .unwrap()
            .put_once("source", b"x")
            .is_err()
    );
    let mut stale = ticket.clone();
    stale.manifest.bytes += 1;
    assert!(publisher.recover(&stale).is_err());
    assert!(
        publisher
            .commit(&stale, 7, |_| panic!("incorrect receipt"))
            .is_err()
    );
    assert!(
        publisher
            .commit(&ticket, 8, |_| panic!("obsolete epoch"))
            .is_err()
    );
    let calls = Cell::new(0);
    assert!(matches!(
        publisher.commit(&ticket, 7, |_| {
            calls.set(calls.get() + 1);
            Err(Error::Denied)
        }),
        Err(Error::Denied)
    ));
    assert!(broker.installed("out").unwrap().is_none());
    drop((publisher, run, broker));
    let broker = Broker::open(&path, KEY).unwrap();
    let publisher = broker.resume("attempt").unwrap().publisher().unwrap();
    assert_eq!(publisher.prepared().unwrap(), ticket);
    assert!(publisher.recover(&ticket).unwrap().is_none());
    publisher
        .commit(&ticket, 7, |p| {
            calls.set(calls.get() + 1);
            assert_eq!(p.objects.get("binary")?, b"binary");
            assert_eq!(p.objects.producer("verdict")?, Role::Checker);
            assert_eq!(p.objects.references().count(), refs.len());
            Ok(())
        })
        .unwrap();
    assert_eq!(calls.get(), 2);
    drop((publisher, broker)); // Lose acknowledgement and recover via the durable reservation.
    let broker = Broker::open(&path, KEY).unwrap();
    let run = broker.resume("attempt").unwrap();
    let publisher = run.publisher().unwrap();
    assert_eq!(publisher.recover(&ticket).unwrap().unwrap().ticket, ticket);
    assert!(
        publisher
            .commit(&ticket, 7, |_| panic!("duplicate install"))
            .is_err()
    );
    assert_eq!(broker.installed("out").unwrap().unwrap().ticket, ticket);
    assert!(publisher.recover(&stale).is_err());
    run.cancel().unwrap();
    assert!(broker.installed("out").unwrap().is_none());
    assert!(publisher.recover(&ticket).is_err());
    assert!(run.read_verified(&ticket.manifest).is_ok());
}

#[test]
fn trial_preparation_needs_a_redacted_score_and_cancellation_blocks_commit() {
    let dir = tempdir().unwrap();
    let broker = Broker::create(dir.path().join("vault"), KEY).unwrap();
    let run = broker.reserve("t", "trial", Mode::Trial, 1).unwrap();
    let mut refs = subjects(&run);
    let publisher = run.publisher().unwrap();
    assert!(matches!(publisher.prepare(&refs), Err(Error::Missing)));
    refs.push(put(&run, Role::Scorer, "trial", b"redacted commitment"));
    let ticket = publisher.prepare(&refs).unwrap();
    run.cancel().unwrap();
    run.cancel().unwrap();
    assert!(matches!(
        publisher.commit(&ticket, 1, |_| panic!("cancelled")),
        Err(Error::Closed)
    ));
    assert!(broker.installed("trial").unwrap().is_none());
}

#[test]
fn post_check_mutation_and_partial_installation_are_never_returned() {
    for (after_install, change) in [
        (
            false,
            "UPDATE artifacts SET payload=x'00' WHERE name='binary'",
        ),
        (
            false,
            "UPDATE artifacts SET producer=1 WHERE name='verdict'",
        ),
        (false, "UPDATE runs SET state=2"),
        (true, "DELETE FROM selected WHERE name='review'"),
        (
            true,
            "UPDATE artifacts SET payload=x'01' WHERE name='request'",
        ),
        (true, "UPDATE runs SET mode=2"),
    ] {
        let dir = tempdir().unwrap();
        let path = dir.path().join("vault");
        let broker = Broker::create(&path, KEY).unwrap();
        let run = broker.reserve("case", "out", Mode::Ordinary, 1).unwrap();
        let publisher = run.publisher().unwrap();
        let ticket = publisher.prepare(&subjects(&run)).unwrap();
        if after_install {
            publisher.commit(&ticket, 1, |_| Ok(())).unwrap();
        }
        Connection::open(path).unwrap().execute(change, []).unwrap();
        assert!(publisher.recover(&ticket).is_err(), "{change}");
        assert!(
            publisher
                .commit(&ticket, 1, |_| panic!("substitution reached gate"))
                .is_err()
        );
        assert!(!matches!(broker.installed("out"), Ok(Some(_))), "{change}");
    }
}

#[test]
fn identifiers_are_data_and_access_does_not_follow_paths() {
    let dir = tempdir().unwrap();
    let broker = Broker::create(dir.path().join("vault"), KEY).unwrap();
    for bad in [
        "",
        "../data",
        "absolute:path",
        "C:\\file",
        "a\0b",
        "a/b",
        "a\nb",
        "Uppercase",
        "ā",
        &"a".repeat(97),
    ] {
        assert!(matches!(
            broker.reserve(bad, "dest", Mode::Ordinary, 1),
            Err(Error::Name)
        ));
        assert!(matches!(Artifact::of(bad, b"x"), Err(Error::Name)));
    }
    assert!(Artifact::of(&"z".repeat(96), b"").is_ok());
    let run = broker.reserve("job", "out", Mode::Ordinary, 1).unwrap();
    assert!(run.workspace(Role::Scorer, &[], &["trial"]).is_err());
    assert!(
        run.workspace(Role::Intake, &[], &["objective", "objective"])
            .is_err()
    );
    assert!(
        run.workspace(Role::Coordinator, &[], &["unrecognized"])
            .is_err()
    );
}
