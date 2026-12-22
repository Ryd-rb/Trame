use trame_compact::{Value, value};
use trame_web_events::{App, Phase, Scalar, replay::*};

const SOURCE: &[u8] = include_bytes!("../fixtures/control.trame");
const SESSION: &[u8] = include_bytes!("../fixtures/session.trc");
fn bytes(v: &Value) -> Vec<u8> {
    trame_compact::to_vec(v).unwrap()
}
fn record() -> Value {
    trame_compact::parse(SESSION).unwrap()
}
fn action(sequence: u64, operation: Operation) -> Action {
    Action {
        sequence,
        instance: 7,
        generation: 1,
        operation,
        route: None,
        value: Value::Null,
        ticket: None,
        status: None,
    }
}
#[test]
fn compact_session_replays_all_nonvisual_observations_deterministically() {
    let replay = Replay::parse(SESSION).unwrap();
    assert_eq!(replay.original_bytes(), SESSION);
    assert_eq!(replay.source_bytes(), SOURCE);
    let a = replay.run().unwrap();
    assert_eq!(a, replay.run().unwrap());
    assert_eq!(a.len(), 12);
    assert_eq!(a[2].snapshot.state["packed"], Scalar::Word(65535));
    assert_eq!(a[7].snapshot.phase, Phase::Suspended);
    assert_eq!(a[7].snapshot.state["packed"], Scalar::Word(65535));
    assert_eq!(a[8].snapshot.state["packed"], Scalar::Word(7));
    assert_eq!(a[8].snapshot.state["busy"], Scalar::Bool(false));
    assert_eq!(a[9].outcome, Outcome::Stale);
    assert_eq!(a[11].outcome, Outcome::Stale);
    assert_eq!(a[10].snapshot, a[11].snapshot);
    assert_eq!(a[11].snapshot.phase, Phase::Disposed);
    assert!(a[11].snapshot.tree.is_empty());
    assert!(a[11].snapshot.delivered.windows(2).all(|p| p[0] < p[1]));
    // Alternate transport spelling is not silently rewritten for identity.
    let mut alternate = SESSION.to_vec();
    alternate.extend(b" \n");
    let other = Replay::parse(&alternate).unwrap();
    assert_ne!(other.original_bytes(), replay.original_bytes());
    assert_eq!(other.run().unwrap(), a);
}
#[test]
fn invalid_envelopes_do_not_consume_a_sequence_or_mutate_the_runtime() {
    let mut session = Session::new(App::parse(SOURCE).unwrap(), 7, &[]).unwrap();
    let before = session.snapshot();
    for (sequence, instance, generation) in [(0, 7, 1), (2, 7, 1), (1, 8, 1), (1, 7, 2)] {
        let mut a = action(sequence, Operation::Initialize);
        a.instance = instance;
        a.generation = generation;
        assert!(session.dispatch(&a).is_err());
        assert_eq!(session.snapshot(), before);
    }
    let mut bad = action(1, Operation::Initialize);
    bad.status = Some(0);
    assert!(session.dispatch(&bad).is_err());
    assert_eq!(session.snapshot(), before);
    session.dispatch(&action(1, Operation::Initialize)).unwrap();
    let active = session.snapshot();
    assert!(session.dispatch(&action(1, Operation::Initialize)).is_err());
    assert_eq!(session.snapshot(), active);
    let denied = session.dispatch(&action(2, Operation::Initialize)).unwrap();
    assert!(matches!(denied.outcome, Outcome::Rejected(_)));
    session.dispatch(&action(3, Operation::Dispose)).unwrap();
}
#[test]
fn grant_identity_and_scope_are_closed_and_source_cannot_grant_authority() {
    let app = App::parse(SOURCE).unwrap();
    for (id, kind, scope) in [
        ("other", "copy", "committed decimal only"),
        ("clip", "fetch", "committed decimal only"),
        ("clip", "copy", "broader"),
    ] {
        assert!(
            Session::new(
                app.clone(),
                7,
                &[Grant {
                    id: id.into(),
                    kind: kind.into(),
                    scope: scope.into()
                }]
            )
            .is_err()
        );
    }
    let grant = || Grant {
        id: "clip".into(),
        kind: "copy".into(),
        scope: "committed decimal only".into(),
    };
    assert!(Session::new(app, 7, &[grant(), grant()]).is_err());
    let mut v = record();
    v["grants"] = value!([]);
    let rows = Replay::parse(&bytes(&v)).unwrap().run().unwrap();
    // Missing environment grant takes declared denial, never a successful service.
    assert_eq!(rows[4].snapshot.state["busy"], Scalar::Bool(false));
    assert!(
        rows[4]
            .snapshot
            .effects
            .iter()
            .any(|e| matches!(e, trame_web_events::Effect::Request { granted: false, .. }))
    );
}
#[test]
fn replay_rejects_unknown_fields_versions_gaps_and_malformed_payloads() {
    for (path, new) in [
        ("format", value!("trame.web-event-session/2")),
        ("instance", value!(0u64)),
        ("generation", value!(2u64)),
    ] {
        let mut v = record();
        v[path] = new;
        assert!(Replay::parse(&bytes(&v)).is_err());
    }
    for (field, new) in [
        ("sequence", value!(4u64)),
        ("generation", value!(2u64)),
        ("instance", value!(8u64)),
        ("route", value!(0u64)),
        ("status", value!(0u64)),
        ("value", value!("unexpected")),
        (
            "ticket",
            value!({"instance":7u64,"generation":1u64,"capability":0u64,"number":1u64}),
        ),
    ] {
        let mut v = record();
        v["actions"][0][field] = new;
        assert!(Replay::parse(&bytes(&v)).is_err(), "{field}");
    }
    for field in ["route", "status", "ticket", "value", "operation"] {
        let mut v = record();
        v["actions"][0].as_object_mut().unwrap().remove(field);
        assert!(Replay::parse(&bytes(&v)).is_err(), "required {field}");
    }
    let mut v = record();
    v.as_object_mut()
        .unwrap()
        .insert("extra".into(), Value::Null);
    assert!(Replay::parse(&bytes(&v)).is_err());
    let duplicate = String::from_utf8(SESSION.to_vec()).unwrap().replacen(
        "instance 7",
        "instance 7 'instanc\\u{65}' 7",
        1,
    );
    assert!(Replay::parse(duplicate.as_bytes()).is_err());
    for bytes in [b"{}".as_slice(), b"!2 ()", b"!w1 ()", &[0xff], b"!1 () ()"] {
        assert!(Replay::parse(bytes).is_err());
    }
}
#[test]
fn source_requires_profile_header_exact_fields_and_required_nullable_members() {
    let s = String::from_utf8(SOURCE.to_vec()).unwrap();
    for (old, new) in [
        ("!w1 ", "!1 "),
        ("!w1 ", "!s1 "),
        ("!w1 ", "!w2 "),
        (
            "abi web-mailbox/1",
            "format trame.web-app/1 abi web-mailbox/1",
        ),
        ("parent ~ ", ""),
        ("bad ~ ", ""),
        ("[packed 42]", "(packed 42)"),
    ] {
        let changed = s.replacen(old, new, 1);
        assert_ne!(changed, s);
        assert!(App::parse(changed.as_bytes()).is_err(), "{old}");
    }
    assert!(App::parse(b"{}").is_err());
    assert!(App::parse(&vec![b' '; 4 * 1024 * 1024 + 1]).is_err());
    let nested = format!("!w1 {}~{}", "[".repeat(129), "]".repeat(129));
    assert!(App::parse(nested.as_bytes()).is_err());
}
