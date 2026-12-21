use std::{sync::Barrier, thread};
use tempfile::tempdir;
use trame_platform::{Broker, Error, Mode, Role};

const KEY: [u8; 32] = [57; 32]; // Synthetic authority only.

#[test]
fn history_questions_need_an_explicit_grant_and_are_not_drafts() {
    let dir = tempdir().unwrap();
    let broker = Broker::create(dir.path().join("vault"), KEY).unwrap();
    let run = broker.reserve("answer", "out", Mode::Ordinary, 1).unwrap();
    let names = [
        "objective.0",
        "clarification.1",
        "clarification.2",
        "clarification.0",
        "clarification.01",
        "objective.private",
        "intake-log",
        "clarification.draft",
    ];
    let intake = run.workspace(Role::Intake, &[], &names).unwrap();
    let records = names.map(|name| intake.put_once(name, name.as_bytes()).unwrap());
    for role in [
        Role::Author,
        Role::Critic,
        Role::Alignment,
        Role::Challenger,
    ] {
        let reader = run.workspace(role, &records[..2], &[]).unwrap();
        assert_eq!(
            reader.read_verified(&records[1]).unwrap(),
            b"clarification.1"
        );
        assert!(reader.read_verified(&records[2]).is_err());
        assert!(reader.put_once("clarification.1", b"edited").is_err());
        for invalid in &records[3..] {
            assert!(
                run.workspace(role, std::slice::from_ref(invalid), &[])
                    .is_err()
            );
        }
    }
    for r in &records {
        assert!(
            run.workspace(Role::Builder, std::slice::from_ref(r), &[])
                .is_err()
        );
    }
    assert!(run.workspace(Role::Challenger, &[], &["mutations"]).is_ok());
    assert!(run.workspace(Role::Builder, &[], &["mutations"]).is_err());
}

#[test]
fn two_connections_cannot_replace_the_winner() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("vault");
    let broker = Broker::create(&path, KEY).unwrap();
    let run = broker
        .reserve("job-1", "output", Mode::Ordinary, 1)
        .unwrap();
    let start = Barrier::new(2);
    let results = thread::scope(|s| {
        let workers = [b"first".as_slice(), b"second"].map(|payload| {
            let (path, start) = (&path, &start);
            s.spawn(move || {
                let owner = Broker::open(path, KEY).unwrap();
                let other = owner.resume("job-1").unwrap();
                let builder = other.workspace(Role::Builder, &[], &["source"]).unwrap();
                start.wait();
                (payload, builder.put_once("source", payload))
            })
        });
        workers.map(|w| w.join().unwrap())
    });
    assert_eq!(
        results
            .iter()
            .filter(|(_, r)| matches!(r, Err(Error::Occupied)))
            .count(),
        1
    );
    let (bytes, winner) = results.iter().find(|(_, r)| r.is_ok()).unwrap();
    let winner = winner.as_ref().unwrap();
    assert_eq!(run.read_verified(winner).unwrap(), *bytes);
    assert_eq!(run.producer(winner).unwrap(), Role::Builder);
    assert!(matches!(Broker::open(&path, [9; 32]), Err(Error::Denied)));
    assert!(Broker::create(&path, KEY).is_err());
    assert_eq!(
        Broker::open(&path, KEY)
            .unwrap()
            .resume("job-1")
            .unwrap()
            .read_verified(winner)
            .unwrap(),
        *bytes
    );
}

#[test]
fn builder_cannot_grant_itself_intake_or_publication() {
    let dir = tempdir().unwrap();
    let broker = Broker::create(dir.path().join("vault"), KEY).unwrap();
    let run = broker.reserve("job", "out", Mode::Trial, 3).unwrap();
    let builder = run.workspace(Role::Builder, &[], &["source"]).unwrap();
    for denied in [
        "objective",
        "history",
        "admission",
        "verdict",
        "review",
        "policy",
        "challenge-results",
        "trial",
        "manifest",
        "binary",
        "source-stream",
        "../source",
        "tests",
    ] {
        assert!(builder.put_once(denied, b"forged").is_err());
        if denied != "tests" {
            assert!(run.workspace(Role::Builder, &[], &[denied]).is_err());
        }
    }
    let marker = run
        .workspace(Role::Scorer, &[], &["trial"])
        .unwrap()
        .put_once("trial", b"restricted synthetic marker")
        .unwrap();
    assert!(matches!(builder.read_verified(&marker), Err(Error::Denied)));
    assert!(run.workspace(Role::Builder, &[marker], &[]).is_err());
    assert!(broker.installed("out").unwrap().is_none());
}
