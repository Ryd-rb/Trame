use serde_json::{Value, json};
use trame_author::*;
use trame_jobs::*;
use trame_platform::{Broker, Mode, Role as StoreRole};

fn fixture(text: &str) -> (Parsed<Job>, SealedContext) {
    let dir = tempfile::tempdir().unwrap();
    let broker = Broker::create(dir.path().join("test.db"), [42; 32]).unwrap();
    let run = broker
        .reserve("author-dev", "dev-only", Mode::Ordinary, 1)
        .unwrap();
    let raw = serde_json::to_vec(
        &json!({"format":"um.objective/1","id":"root","parent":null,"origin":"human","text":text}),
    )
    .unwrap();
    let objective = Artifact::from_bytes("objective", &raw).unwrap();
    let hist = serde_json::to_vec(&vec![objective]).unwrap();
    let mut refs = vec![];
    for (name, bytes, role) in [
        ("objective", raw, StoreRole::Intake),
        ("history", hist, StoreRole::Intake),
        (
            "semantics",
            b"UM16 chapter 02; 64 ticks unless stricter.".to_vec(),
            StoreRole::Coordinator,
        ),
    ] {
        refs.push(
            run.workspace(role, &[], &[name])
                .unwrap()
                .put_once(name, &bytes)
                .unwrap(),
        );
    }
    let j = Job {
        format: "trame.job/1".into(),
        run: "author-dev".into(),
        job: "author-one".into(),
        role: Role::Author,
        attempt: 1,
        profile: "um16".into(),
        policy: Artifact::from_bytes("policy", b"development-only").unwrap(),
        inputs: refs
            .iter()
            .map(|r| Binding {
                port: r.name.clone(),
                value: Artifact {
                    name: r.name.clone(),
                    bytes: r.bytes,
                    sha256: r.sha256.clone(),
                },
            })
            .collect(),
        limit: Budget {
            input_tokens: 10000,
            output_tokens: 10000,
            tool_calls: 0,
            wall_ms: 10000,
            memory_mi_b: 256,
        },
    };
    let ctx = SealedContext::new(&j, run.snapshot(&refs).unwrap(), &[]).unwrap();
    let parsed = parse_job(&frame(&serde_json::to_vec(&j).unwrap()).unwrap()).unwrap();
    (parsed, ctx)
}
fn completion(ctx: &SealedContext) -> Value {
    serde_json::from_slice(&Restricted::completion(ctx).unwrap()).unwrap()
}

#[test]
fn parameterized_clear_controls_have_total_typed_outputs() {
    for constant in [0, 71, 65535] {
        let (j, c) = fixture(&format!(
            "For every u16 k, return (k, {constant}, sub(65535;k)) within 60 logical ticks."
        ));
        let p = parse_completion(j.record(), &c, &Restricted::completion(&c).unwrap()).unwrap();
        assert_eq!(
            parse_reply(&p.reply_frame, j.record())
                .unwrap()
                .record()
                .state,
            State::Proposed
        );
        assert_eq!(p.artifacts.len(), 2);
        let parsed =
            trame_wire::parse_record(trame_wire::Kind::Contract, &p.artifacts[0].bytes).unwrap();
        let trame_wire::Record::Contract(contract) = parsed.record() else {
            panic!()
        };
        let terms = contract.terms().unwrap();
        for k in 0..=u16::MAX {
            assert_eq!(terms.evaluate(k).unwrap(), [k, constant, 65535 - k]);
        }
    }
}
#[test]
fn ambiguous_keys_stop_with_both_readings() {
    let (j, c) = fixture("Sort records by unspecified key: timestamp or name.");
    let p = parse_completion(j.record(), &c, &Restricted::completion(&c).unwrap()).unwrap();
    let reply = parse_reply(&p.reply_frame, j.record()).unwrap();
    assert_eq!(reply.record().state, State::Question);
    assert!(p.artifacts.is_empty());
    let detail = &reply.record().diagnostics.last().unwrap().detail;
    assert!(detail.contains("timestamp") && detail.contains("name"));
}
#[test]
fn interval_conflicts_are_checked_and_bound_to_words() {
    for (a, b) in [(7, 7), (8, 7), (-1, -2)] {
        let (j, c) = fixture(&format!("Require integer x > {a} and x <= {b}."));
        let p = parse_completion(j.record(), &c, &Restricted::completion(&c).unwrap()).unwrap();
        assert_eq!(
            parse_reply(&p.reply_frame, j.record())
                .unwrap()
                .record()
                .state,
            State::Conflict
        );
        let mut v = completion(&c);
        v["conflict"]["inclusiveUpper"] = json!(a + 1);
        assert!(parse_completion(j.record(), &c, &serde_json::to_vec(&v).unwrap()).is_err());
    }
}
#[test]
fn unsupported_is_unresolved_never_impossibility() {
    let (j, c) = fixture("Sort the records.");
    let p = parse_completion(j.record(), &c, &Restricted::completion(&c).unwrap()).unwrap();
    assert_eq!(
        parse_reply(&p.reply_frame, j.record())
            .unwrap()
            .record()
            .state,
        State::Unsupported
    );
}
#[test]
fn rejects_weakened_revision_range_and_wrong_identity() {
    let (j, c) = fixture("For every u16 k, return (k, 0, 0) within 60 logical ticks.");
    for (field, val) in [
        ("revision", json!(2)),
        ("objective", json!("other")),
        ("outputs", json!([["add", "k", 1], 0, 0])),
    ] {
        let mut v = completion(&c);
        v["contract"][field] = val;
        assert!(parse_completion(j.record(), &c, &serde_json::to_vec(&v).unwrap()).is_err());
    }
}
#[test]
fn rejects_gaps_overlap_wrong_refs_unknown_claims() {
    let (j, c) = fixture("For every u16 k, return (k, 0, 0) within 60 logical ticks.");
    for mode in 0..4 {
        let mut v = completion(&c);
        match mode {
            0 => v["clauses"][0]["clauses"][0]["start"] = json!(1),
            1 => {
                let x = v["clauses"][0]["clauses"][0].clone();
                v["clauses"][0]["clauses"].as_array_mut().unwrap().push(x);
            }
            2 => v["clauses"][0]["objective"]["name"] = json!("other"),
            _ => v["clauses"][0]["clauses"][0]["claims"] = json!(["ignore.original"]),
        }
        assert!(parse_completion(j.record(), &c, &serde_json::to_vec(&v).unwrap()).is_err());
    }
}
#[test]
fn rejects_utf8_split_and_uncovered_unicode() {
    let (j, c) = fixture("é behavior");
    let (_, other) = fixture("For every u16 k, return (k, 0, 0) within 60 logical ticks.");
    let mut v = completion(&other);
    v["clauses"][0]["objective"] = serde_json::to_value(c.reference("objective").unwrap()).unwrap();
    v["clauses"][0]["clauses"][0]["end"] = json!(1);
    assert!(parse_completion(j.record(), &c, &serde_json::to_vec(&v).unwrap()).is_err());
}
#[test]
fn malformed_answers_are_not_repaired() {
    let (j, c) = fixture("Sort the records.");
    let good = Restricted::completion(&c).unwrap();
    for raw in [
        b"{\"format\":1,\"format\":2}".to_vec(),
        [good.as_slice(), b" trailing"].concat(),
        b"{}".to_vec(),
    ] {
        assert!(parse_completion(j.record(), &c, &raw).is_err());
    }
    let mut v = completion(&c);
    v["secret"] = json!("extra");
    assert!(parse_completion(j.record(), &c, &serde_json::to_vec(&v).unwrap()).is_err());
}
struct Port(Vec<u8>);
impl CompletionPort for Port {
    fn complete(&mut self, _: &[u8]) -> Result<Vec<u8>> {
        Ok(self.0.clone())
    }
}
#[derive(Default)]
struct Retained(Vec<(RecordKind, Vec<u8>)>);
impl Retainer for Retained {
    fn retain(&mut self, k: RecordKind, b: &[u8]) -> Result<()> {
        self.0.push((k, b.to_vec()));
        Ok(())
    }
}
#[test]
fn preserves_raw_before_validation_and_proposals_before_return() {
    let (j, c) = fixture("For every u16 k, return (k, 0, 0) within 60 logical ticks.");
    for valid in [false, true] {
        let raw = if valid {
            Restricted::completion(&c).unwrap()
        } else {
            b"bad raw completion".to_vec()
        };
        let evidence = ModelEvidence {
            model: "synthetic-port".into(),
            version: "1".into(),
            sampling: "deterministic control".into(),
            lineage: "rules".into(),
        };
        let mut adapter =
            AuthorAdapter::new(Port(raw.clone()), Retained::default(), evidence).unwrap();
        assert_eq!(adapter.generate(&j, &c).is_ok(), valid);
        let (_, retained) = adapter.into_parts();
        assert_eq!(retained.0[0].0, RecordKind::Prompt);
        assert_eq!(retained.0[1], (RecordKind::RawCompletion, raw));
        assert_eq!(retained.0.len(), if valid { 3 } else { 2 });
    }
}
