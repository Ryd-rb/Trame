use ring::signature::{Ed25519KeyPair, KeyPair};
use tempfile::{TempDir, tempdir};
use trame_intake::{Authority, Change, Conflict, Disposition, Error, Frozen, Stop, document};
use trame_platform::{Broker, Mode, Role, Run};
use trame_wire::compact::{self, value};
use trame_wire::{Kind, ParsedRecord, parse_record};

// All signers and messages in this suite are synthetic. Production has
// verification only and must receive the public key from a trusted host.
struct Harness {
    dir: TempDir,
    broker: Broker,
    signer: Ed25519KeyPair,
    authority: Authority,
}
impl Harness {
    fn new() -> Self {
        let dir = tempdir().unwrap();
        let broker = Broker::create(dir.path().join("intake"), [41; 32]).unwrap();
        let signer = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();
        let registry = broker
            .reserve("intake", "registry", Mode::Ordinary, 1)
            .unwrap();
        let authority = Authority::new(
            "person",
            signer.public_key().as_ref().try_into().unwrap(),
            registry,
        )
        .unwrap();
        Self {
            dir,
            broker,
            signer,
            authority,
        }
    }
    fn run(&self, id: &str) -> Run {
        self.broker.reserve(id, id, Mode::Ordinary, 1).unwrap()
    }
    fn accept(&self, run: &Run, raw: &[u8], change: Change<'_>) -> Frozen {
        let p = self.authority.propose(run, raw, change).unwrap();
        assert_eq!(p.document(), raw);
        let sig = self.signer.sign(&p.message().unwrap());
        self.authority.accept(p, sig.as_ref()).unwrap()
    }
    fn root(&self, run: &Run) -> Frozen {
        self.accept(
            run,
            &document(
                "root",
                None,
                "Return the input three times in 16 ticks or fewer.",
            )
            .unwrap(),
            Change::Root,
        )
    }
}

fn contract(id: &str, rev: u32, ticks: u8, outputs: &str) -> ParsedRecord {
    let source = format!(
        "!1 (format um.contract/1 profile UM16 objective {id} revision {rev} input u16 outputs {outputs} effects [] maxTicks {ticks})"
    );
    parse_record(Kind::Contract, source.as_bytes()).unwrap()
}
fn pin(run: &Run, contract: &ParsedRecord) {
    run.workspace(Role::Alignment, &[], &["contract"])
        .unwrap()
        .put_once("contract", contract.raw_bytes())
        .unwrap();
}
fn ask(run: &Run, current: &Frozen) {
    let report = Stop::ambiguity(
        current.reference().clone(),
        "Which order?",
        ["increasing", "decreasing"],
        Some((1, [[0, 1, 2], [2, 1, 0]])),
    )
    .unwrap();
    report.save(run).unwrap();
    assert_eq!(Stop::load(run).unwrap(), report);
    assert_eq!(report.status().exit(), 2);
    assert_eq!(report.diagnostics()[0].input, Some(1));
}

#[test]
fn signature_binds_exact_bytes_actor_run_epoch_and_mode() {
    let h = Harness::new();
    let run = h.run("ordinary");
    let text = "  Résultat ∈ [0, 65535] 🔎\r\n";
    let raw = document("unique", None, text).unwrap();
    let p = h.authority.propose(&run, &raw, Change::Root).unwrap();
    let before = p.message().unwrap();
    let sig = h.signer.sign(&before);
    let mut respace = raw.clone();
    respace.push(b' ');
    let trial = h.broker.reserve("trial", "other", Mode::Trial, 2).unwrap();
    for (r, bytes) in [(&run, &respace), (&trial, &raw)] {
        let p = h.authority.propose(r, bytes, Change::Root).unwrap();
        assert!(matches!(
            h.authority.accept(p, sig.as_ref()),
            Err(Error::Authentication)
        ));
        assert!(r.binding("objective").is_err());
    }
    let fake = Ed25519KeyPair::from_seed_unchecked(&[8; 32]).unwrap();
    assert!(matches!(
        h.authority.accept(p, fake.sign(&before).as_ref()),
        Err(Error::Authentication)
    ));
    let frozen = h.accept(&run, &raw, Change::Root);
    assert_eq!(frozen.raw(), raw);
    assert_eq!(frozen.current().text, text);
    assert_eq!(frozen.revision(), 1);
    let again = h.accept(&run, &raw, Change::Root);
    assert_eq!(frozen.log_ref(), again.log_ref());
    let wrong = Authority::new(
        "stranger",
        h.signer.public_key().as_ref().try_into().unwrap(),
        h.broker.resume("intake").unwrap(),
    )
    .unwrap();
    assert!(matches!(wrong.resume(&run), Err(Error::Authentication)));
    let p = h
        .authority
        .propose(&h.run("repeated"), &raw, Change::Root)
        .unwrap();
    let signature = h.signer.sign(&p.message().unwrap());
    assert!(h.authority.accept(p, signature.as_ref()).is_err());
}

#[test]
fn even_an_authenticated_relabeling_cannot_promote_the_public_example() {
    let h = Harness::new();
    let fixture = include_str!("../../wire/vectors/objective.trc");
    let forged = fixture.replace("origin example", "origin human");
    let run = h.run("first");
    assert!(
        h.authority
            .propose(&run, fixture.as_bytes(), Change::Root)
            .is_err()
    );
    assert!(matches!(
        h.authority.propose(&run, forged.as_bytes(), Change::Root),
        Err(Error::Example)
    ));
    let example = h
        .broker
        .reserve("sample", "sample", Mode::Example, 1)
        .unwrap();
    assert!(matches!(
        h.authority.propose(
            &example,
            &document("live", None, "new task").unwrap(),
            Change::Root
        ),
        Err(Error::Example)
    ));
    assert!(h.authority.resume(&run).is_err());
}

#[test]
fn a01_questions_stop_both_jobs_and_forks_survive_restart() {
    let h = Harness::new();
    let run = h.run("first");
    let root = h.accept(
        &run,
        &document("root", None, "Sort the records.").unwrap(),
        Change::Root,
    );
    let left = h.run("left");
    let a = document("answer-a", Some("root"), "Sort by the name field.").unwrap();
    assert!(matches!(
        h.authority
            .propose(&left, &a, Change::Clarify { prior: &root }),
        Err(Error::Question)
    ));
    let question = Stop::ambiguity(
        root.reference().clone(),
        "Which field is the key?",
        ["name", "date"],
        None,
    )
    .unwrap();
    question.save(&run).unwrap();
    assert!(matches!(root.ensure_open(), Err(Error::Stopped)));
    assert!(matches!(root.translator(Role::Author), Err(Error::Stopped)));
    assert!(matches!(root.translator(Role::Critic), Err(Error::Stopped)));
    let a = h.accept(&left, &a, Change::Clarify { prior: &root });
    let right = h.run("right");
    let b = h.accept(
        &right,
        &document("answer-b", Some("root"), "Sort by creation date.").unwrap(),
        Change::Clarify { prior: &root },
    );
    assert_eq!((a.revision(), b.revision()), (2, 2));
    assert_ne!(a.log_ref(), b.log_ref());
    assert!(matches!(root.ensure_open(), Err(Error::Stopped)));
    assert!(
        h.authority
            .propose(
                &h.run("bad"),
                &document("bad", Some("other"), "name").unwrap(),
                Change::Clarify { prior: &root }
            )
            .is_err()
    );
    let dir = h.dir;
    drop((h.broker, h.authority, a, b, left, right, root, run));
    let broker = Broker::open(dir.path().join("intake"), [41; 32]).unwrap();
    let auth = Authority::new(
        "person",
        h.signer.public_key().as_ref().try_into().unwrap(),
        broker.resume("intake").unwrap(),
    )
    .unwrap();
    for (id, answer) in [("left", "answer-a"), ("right", "answer-b")] {
        let frozen = auth.resume(&broker.resume(id).unwrap()).unwrap();
        assert_eq!(frozen.current().id, answer);
        assert_eq!(frozen.history().count(), 2);
        assert_eq!(frozen.current().parent.as_deref(), Some("root"));
        frozen.ensure_open().unwrap();
    }
}

#[test]
fn a40_clarification_retains_old_deadline_and_every_output() {
    let h = Harness::new();
    let first = h.run("first");
    let root = h.root(&first);
    let old = contract("root", 1, 16, "[k k k]");
    root.check_evolution(None, &old).unwrap();
    pin(&first, &old);
    let replaced = contract("root", 1, 17, "[k k k]");
    assert!(matches!(
        root.check_evolution(None, &replaced),
        Err(Error::Weakening(_))
    ));
    ask(&first, &root);
    let next = h.run("next");
    let answer = h.accept(
        &next,
        &document("response", Some("root"), "Use the original order.").unwrap(),
        Change::Clarify { prior: &root },
    );
    let relaxed = contract("response", 2, 17, "[k k k]");
    assert!(matches!(
        answer.check_evolution(Some(&old), &relaxed),
        Err(Error::Weakening(_))
    ));
    assert!(answer.check_evolution(None, &relaxed).is_err());
    let substitute = contract("root", 1, 17, "[k k k]");
    assert!(answer.check_evolution(Some(&substitute), &relaxed).is_err());
    let changed = contract("response", 2, 16, "[k k [if [eq k 65535] 0 k]]");
    assert!(
        answer
            .check_evolution(Some(&old), &changed)
            .unwrap_err()
            .to_string()
            .contains("65535")
    );
    let stronger = contract("response", 2, 15, "[k [add k 0] k]");
    answer.check_evolution(Some(&old), &stronger).unwrap();
    ask(&next, &answer);
    let third = h.accept(
        &h.run("last"),
        &document("final", Some("response"), "Yes, keep that order.").unwrap(),
        Change::Clarify { prior: &answer },
    );
    let late = contract("final", 3, 17, "[k k k]");
    assert!(third.check_evolution(None, &late).is_err());
    assert!(matches!(
        third.check_evolution(Some(&old), &late),
        Err(Error::Weakening(_))
    ));
}

#[test]
fn a02_only_a_new_signed_objective_and_version_can_supersede_a_contract() {
    let h = Harness::new();
    let first = h.run("first");
    let root = h.root(&first);
    let old = contract("root", 1, 16, "[k k k]");
    let altered = contract("root", 2, 17, "[0 0 0]");
    assert!(root.check_evolution(Some(&old), &altered).is_err());
    pin(&first, &old);
    let next = h.run("next");
    let replacement = document(
        "new",
        Some("root"),
        "Replace the previous requirement. Return three zeros within 17 ticks.",
    )
    .unwrap();
    assert!(
        h.authority
            .propose(&next, &replacement, Change::Root)
            .is_err()
    );
    assert!(
        h.authority
            .propose(
                &next,
                &document("new", Some("root"), &root.current().text).unwrap(),
                Change::Supersede {
                    prior: &root,
                    contract: &old
                }
            )
            .is_err()
    );
    let forged = contract("root", 1, 16, "[0 0 0]");
    assert!(
        h.authority
            .propose(
                &next,
                &replacement,
                Change::Supersede {
                    prior: &root,
                    contract: &forged
                }
            )
            .is_err()
    );
    let new = h.accept(
        &next,
        &replacement,
        Change::Supersede {
            prior: &root,
            contract: &old,
        },
    );
    let revised = contract("new", 2, 17, "[0 0 0]");
    new.check_evolution(Some(&old), &revised).unwrap();
    assert!(new.check_evolution(Some(&forged), &revised).is_err());
    assert!(new.check_evolution(None, &revised).is_err());
    assert!(
        new.check_evolution(Some(&old), &contract("new", 1, 17, "[0 0 0]"))
            .is_err()
    );
}

#[test]
fn a03_contradictions_require_checked_evidence_and_unknown_stays_open() {
    let h = Harness::new();
    let run = h.run("first");
    let root = h.accept(
        &run,
        &document("root", None, "Require x > 7 and x <= 7.").unwrap(),
        Change::Root,
    );
    let id = root.reference().clone();
    assert!(
        Stop::contradiction(
            id.clone(),
            Conflict::IntegerInterval {
                exclusive_lower: 6,
                inclusive_upper: 7
            }
        )
        .is_err()
    );
    assert!(
        Stop::contradiction(
            id.clone(),
            Conflict::Component {
                k: 5,
                index: 0,
                first: 1,
                second: 1
            }
        )
        .is_err()
    );
    let pending = Stop::unresolved(id.clone(), "No proof for termination yet").unwrap();
    assert_eq!(pending.status().exit(), 5);
    let stop = Stop::contradiction(
        id.clone(),
        Conflict::IntegerInterval {
            exclusive_lower: 7,
            inclusive_upper: 7,
        },
    )
    .unwrap();
    assert_eq!(stop.status(), Disposition::Stop);
    assert_eq!(stop.status().exit(), 3);
    stop.save(&run).unwrap();
    assert!(pending.save(&run).is_err());
    let other = h.run("other");
    h.accept(
        &other,
        &document("second", None, "another request").unwrap(),
        Change::Root,
    );
    assert!(stop.save(&other).is_err());
    assert!(root.ensure_open().is_err());
    assert!(Stop::ambiguity(id, "Which?", ["same", "same"], None).is_err());
}

#[test]
fn model_boundaries_receive_identical_input_and_cannot_see_other_drafts() {
    let h = Harness::new();
    let run = h.run("first");
    let root = h.root(&run);
    assert!(root.translator(Role::Author).is_err());
    run.workspace(Role::Coordinator, &[], &["semantics"])
        .unwrap()
        .put_once(
            "semantics",
            include_bytes!("../../../design/spec/02-um16.md"),
        )
        .unwrap();
    let author = root.translator(Role::Author).unwrap();
    let critic = root.translator(Role::Critic).unwrap();
    assert!(root.translator(Role::Builder).is_err());
    let (a, b) = (author.snapshot().unwrap(), critic.snapshot().unwrap());
    assert_eq!(a.references().count(), 3);
    assert!(a.references().eq(b.references()));
    assert_eq!(a.get("objective").unwrap(), root.raw());
    let x = author.put_once("translation", b"private-a").unwrap();
    let y = critic.put_once("independent", b"private-b").unwrap();
    assert!(author.read_verified(&y).is_err());
    assert!(critic.read_verified(&x).is_err());
    assert!(author.put_once("objective", b"replace").is_err());
}

fn semantics(run: &Run) {
    run.workspace(Role::Coordinator, &[], &["semantics"])
        .unwrap()
        .put_once(
            "semantics",
            include_bytes!("../../../design/spec/02-um16.md"),
        )
        .unwrap();
}

#[test]
fn yes_answers_keep_each_question_after_restart_and_only_in_the_right_context() {
    let h = Harness::new();
    let r0 = h.run("r0");
    let root = h.accept(
        &r0,
        &document("q0", None, "Copy the value.").unwrap(),
        Change::Root,
    );
    let q1 = Stop::ambiguity(
        root.reference().clone(),
        "Copy into all three fields?",
        ["all fields", "first field only"],
        Some((1, [[1, 1, 1], [1, 0, 0]])),
    )
    .unwrap();
    q1.save(&r0).unwrap();
    let r1 = h.run("r1");
    let first = h.accept(
        &r1,
        &document("q1", Some("q0"), "yes").unwrap(),
        Change::Clarify { prior: &root },
    );
    semantics(&r1);
    let q1raw = compact::to_vec(&q1).unwrap();
    for role in [Role::Author, Role::Critic] {
        let snap = first.translator(role).unwrap().snapshot().unwrap();
        assert_eq!(snap.get("clarification.1").unwrap(), q1raw);
        assert_eq!(snap.get("objective.0").unwrap(), root.raw());
        assert_eq!(snap.get("objective").unwrap(), first.raw());
        assert_eq!(snap.references().count(), 5);
    }
    let q2 = Stop::ambiguity(
        first.reference().clone(),
        "Within 16 ticks?",
        ["16 ticks", "20 ticks"],
        None,
    )
    .unwrap();
    q2.save(&r1).unwrap();
    let r2 = h.run("r2");
    let last = h.accept(
        &r2,
        &document("q2", Some("q1"), "yes").unwrap(),
        Change::Clarify { prior: &first },
    );
    semantics(&r2);
    let unrelated = r2
        .workspace(Role::Intake, &[], &["clarification.3"])
        .unwrap()
        .put_once("clarification.3", b"unrelated question")
        .unwrap();
    let reopened = Broker::open(h.dir.path().join("intake"), [41; 32]).unwrap();
    let authority = Authority::new(
        "person",
        h.signer.public_key().as_ref().try_into().unwrap(),
        reopened.resume("intake").unwrap(),
    )
    .unwrap();
    let frozen = authority.resume(&reopened.resume("r2").unwrap()).unwrap();
    let q2raw = compact::to_vec(&q2).unwrap();
    assert_eq!(
        frozen.context().map(|(_, q)| q).collect::<Vec<_>>(),
        vec![None, Some(q1raw.as_slice()), Some(q2raw.as_slice())]
    );
    let author = frozen.translator(Role::Author).unwrap();
    let critic = frozen.translator(Role::Critic).unwrap();
    for grant in [&author, &critic] {
        let snap = grant.snapshot().unwrap();
        assert_eq!(snap.get("objective.0").unwrap(), root.raw());
        assert_eq!(snap.get("objective.1").unwrap(), first.raw());
        assert_eq!(snap.get("objective").unwrap(), last.raw());
        assert_eq!(snap.get("clarification.1").unwrap(), q1raw);
        assert_eq!(snap.get("clarification.2").unwrap(), q2raw);
        assert_eq!(snap.references().count(), 7);
        assert!(grant.read_verified(&unrelated).is_err());
        assert!(snap.get("intake-log").is_err());
    }
    assert!(
        r2.workspace(
            Role::Builder,
            &[r2.binding("clarification.1").unwrap()],
            &[]
        )
        .is_err()
    );
    assert!(frozen.alignment().is_err());
    let private = author.put_once("translation", b"sealed author").unwrap();
    author.put_once("author-clauses", b"!1 []").unwrap();
    author.put_once("author-reply", b"author").unwrap();
    assert!(critic.read_verified(&private).is_err());
    assert!(frozen.alignment().is_err());
    // A diagnostic response contributes no proposal group.
    critic.put_once("critic-reply", b"question").unwrap();
    let alignment = frozen.alignment().unwrap().snapshot().unwrap();
    assert_eq!(alignment.get("clarification.2").unwrap(), q2raw);
    assert_eq!(alignment.get("translation").unwrap(), b"sealed author");
    assert!(alignment.get("clarification.3").is_err());
    assert!(frozen.challenger().is_err());
    for (role, name) in [
        (Role::Alignment, "contract"),
        (Role::Builder, "source"),
        (Role::Coordinator, "evidence"),
    ] {
        r2.workspace(role, &[], &[name])
            .unwrap()
            .put_once(name, b"bound")
            .unwrap();
    }
    let challenge = frozen.challenger().unwrap().snapshot().unwrap();
    assert_eq!(challenge.get("clarification.1").unwrap(), q1raw);
    assert!(challenge.get("translation").is_err());
}

#[test]
fn a_partial_draft_cannot_be_unblinded_as_a_complete_group() {
    let h = Harness::new();
    let run = h.run("partial");
    let frozen = h.root(&run);
    semantics(&run);
    let author = frozen.translator(Role::Author).unwrap();
    author.put_once("translation", b"partial").unwrap();
    author.put_once("author-reply", b"author").unwrap();
    frozen
        .translator(Role::Critic)
        .unwrap()
        .put_once("critic-reply", b"critic")
        .unwrap();
    assert!(matches!(frozen.alignment(), Err(Error::Evidence)));
    ask(&run, &frozen);
    assert!(matches!(frozen.alignment(), Err(Error::Stopped)));
    assert!(matches!(frozen.challenger(), Err(Error::Stopped)));
}

#[test]
fn alternate_compact_spelling_keeps_exact_identity_through_restart() {
    let h = Harness::new();
    let run = h.run("raw");
    let raw = b"!1 \n( text 'Copy \\u{6b} exactly.' parent ~ origin human id raw format um.objective/1 )\r\n";
    let proposal = h.authority.propose(&run, raw, Change::Root).unwrap();
    let message = proposal.message().unwrap();
    assert!(message.starts_with(b"!1 ("));
    let event = compact::parse(&message).unwrap();
    assert_eq!(event["objective"]["bytes"], value!(raw.len()));
    assert_eq!(
        event["objective"]["sha256"],
        value!(
            trame_wire::Artifact::from_bytes("objective", raw)
                .unwrap()
                .sha256
        )
    );
    let canonical = document("raw", None, "Copy k exactly.").unwrap();
    assert_ne!(canonical, raw);
    let signed = h.signer.sign(&message);
    let frozen = h.authority.accept(proposal, signed.as_ref()).unwrap();
    semantics(&run);
    let reopened = Broker::open(h.dir.path().join("intake"), [41; 32]).unwrap();
    let resumed = h
        .authority
        .resume(&reopened.resume("raw").unwrap())
        .unwrap();
    assert_eq!(resumed.raw(), raw);
    assert_eq!(resumed.reference(), frozen.reference());
    assert_eq!(
        resumed
            .translator(Role::Author)
            .unwrap()
            .snapshot()
            .unwrap()
            .get("objective")
            .unwrap(),
        raw
    );
    for name in ["history", "intake-log"] {
        let bytes = run.read_verified(&run.binding(name).unwrap()).unwrap();
        assert!(bytes.starts_with(b"!1 "));
        compact::parse(&bytes).unwrap();
    }
    let repeated = h.authority.propose(&run, &canonical, Change::Root).unwrap();
    assert!(matches!(
        h.authority.accept(repeated, signed.as_ref()),
        Err(Error::Authentication)
    ));
}

#[test]
fn objective_has_no_json_or_malformed_compact_fallback() {
    let h = Harness::new();
    let run = h.run("invalid");
    for raw in [
        include_bytes!("../../../design/examples/split/objective.json").as_slice(),
        br#"{"format":"um.objective/1","id":"new","parent":null,"origin":"human","text":"Copy k."}"#,
        b"!1 (format um.objective/1 id new parent ~ origin human text yes text no)",
        b"!1 (format um.objective/1 id new parent ~ origin human text yes) ()",
        b"!1 (format um.objective/1 id new parent ~ origin human text yes,)",
        b"!2 (format um.objective/1 id new parent ~ origin human text yes)",
        b"!1 (format um.objective/1 id new parent ~ origin example text yes)",
        b"!1 (format um.objective/1 id new parent ~ origin human text '')",
        b"!1 (format um.objective/1 id new parent ~ origin human text yes consent +)",
        b"!1 (format um.objective/1 id new parent ~ origin human text '\\u{d800}')",
    ] {
        assert!(h.authority.propose(&run, raw, Change::Root).is_err(), "{raw:?}");
        assert!(run.binding("objective").is_err());
    }
}

#[test]
fn malformed_persisted_history_log_and_stops_fail_after_restart() {
    // These records are written with the proper storage roles: decoding and
    // authentication must still refuse them after reopening the broker.
    for (name, role, raw) in [
        ("history", Role::Intake, b"[]".as_slice()),
        ("history", Role::Intake, b"!1 [() ()]"),
        ("intake-log", Role::Intake, b"[]"),
        ("intake-log", Role::Intake, b"!1 [(event () signature [])]"),
        (
            "intake-log",
            Role::Intake,
            b"!1 [(event ~ event ~ signature [])]",
        ),
        ("stop", Role::Coordinator, b"{}"),
        (
            "stop",
            Role::Coordinator,
            b"!1 (objective ~ status ask_human diagnostics [])",
        ),
    ] {
        let h = Harness::new();
        let run = h.run("broken");
        let raw_objective = document("broken", None, "Copy the input.").unwrap();
        let proposal = h
            .authority
            .propose(&run, &raw_objective, Change::Root)
            .unwrap();
        let event = compact::parse(&proposal.message().unwrap()).unwrap();
        let log =
            compact::to_vec(&value!([{"event": event, "signature": [0; 64].to_vec()}])).unwrap();
        let history = compact::to_vec(&vec![
            trame_wire::Artifact::from_bytes("objective", &raw_objective).unwrap(),
        ])
        .unwrap();
        for (port, data) in [
            ("objective", raw_objective.as_slice()),
            ("history", history.as_slice()),
            ("intake-log", log.as_slice()),
        ] {
            if port != name {
                run.workspace(Role::Intake, &[], &[port])
                    .unwrap()
                    .put_once(port, data)
                    .unwrap();
            }
        }
        run.workspace(role, &[], &[name])
            .unwrap()
            .put_once(name, raw)
            .unwrap();
        let reopened = Broker::open(h.dir.path().join("intake"), [41; 32]).unwrap();
        let broken = reopened.resume("broken").unwrap();
        if name == "stop" {
            assert!(Stop::load(&broken).is_err());
        } else {
            assert!(h.authority.resume(&broken).is_err());
        }
    }
}

#[test]
fn signed_consent_is_closed_and_reverified_after_restart() {
    for variant in 0..10 {
        let h = Harness::new();
        let run = h.run("consent");
        let raw = document("consent", None, "Copy k.").unwrap();
        let proposal = h.authority.propose(&run, &raw, Change::Root).unwrap();
        let mut event = compact::parse(&proposal.message().unwrap()).unwrap();
        match variant {
            1 => event["actor"] = value!("someone-else"),
            2 => event["epoch"] = value!(2),
            3 => event["mode"] = value!("trial"),
            4 => event["run"] = value!("other"),
            5 => {
                event.as_object_mut().unwrap().remove("question");
            }
            6 => {
                event
                    .as_object_mut()
                    .unwrap()
                    .insert("consent".into(), value!(true));
            }
            _ => (),
        }
        let message = compact::to_vec(&event).unwrap();
        let mut signature = h.signer.sign(&message).as_ref().to_vec();
        if variant == 7 {
            signature.pop();
        }
        if variant == 8 {
            signature[0] ^= 1;
        }
        let signed = value!({"event": event, "signature": signature});
        let signed_raw = compact::to_vec(&signed).unwrap();
        let mut log = compact::to_vec(&vec![signed]).unwrap();
        if variant == 9 {
            log.push(b' ');
        }
        let history = compact::to_vec(&vec![
            trame_wire::Artifact::from_bytes("objective", &raw).unwrap(),
        ])
        .unwrap();
        let slot = format!(
            "objective.{}",
            trame_wire::Artifact::from_bytes("id", b"consent")
                .unwrap()
                .sha256
        );
        h.broker
            .resume("intake")
            .unwrap()
            .workspace(Role::Intake, &[], &[&slot])
            .unwrap()
            .put_once(&slot, &signed_raw)
            .unwrap();
        for (port, data) in [
            ("objective", raw),
            ("history", history),
            ("intake-log", log),
        ] {
            run.workspace(Role::Intake, &[], &[port])
                .unwrap()
                .put_once(port, &data)
                .unwrap();
        }
        let reopened = Broker::open(h.dir.path().join("intake"), [41; 32]).unwrap();
        let result = h.authority.resume(&reopened.resume("consent").unwrap());
        assert_eq!(result.is_ok(), variant == 0, "variant {variant}");
    }
}
