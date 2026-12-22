use trame_author::*;
use trame_jobs::*;
use trame_platform::{Broker, Mode, Role as StoreRole};
use trame_wire::compact::{Value, value};

fn fixture(text: &str) -> (Parsed<Job>, SealedContext) {
    let dir = tempfile::tempdir().unwrap();
    let broker = Broker::create(dir.path().join("test.db"), [42; 32]).unwrap();
    let run = broker
        .reserve("author-dev", "dev-only", Mode::Ordinary, 1)
        .unwrap();
    let raw = trame_wire::compact::to_vec(
        &value!({"format":"um.objective/1","id":"root","parent":null,"origin":"human","text":text}),
    )
    .unwrap();
    let objective = Artifact::from_bytes("objective", &raw).unwrap();
    let hist = trame_wire::compact::to_vec(&vec![objective]).unwrap();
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
    let parsed = parse_job(&frame(&trame_wire::compact::to_vec(&j).unwrap()).unwrap()).unwrap();
    (parsed, ctx)
}
fn completion(ctx: &SealedContext) -> Value {
    trame_wire::compact::from_slice(&Restricted::completion(ctx).unwrap()).unwrap()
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
        v["conflict"]["inclusiveUpper"] = value!((a + 1).to_string());
        assert!(
            parse_completion(j.record(), &c, &trame_wire::compact::to_vec(&v).unwrap()).is_err()
        );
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
        ("revision", value!(2)),
        ("objective", value!("other")),
        ("outputs", value!([["add", "k", 1], 0, 0])),
    ] {
        let mut v = completion(&c);
        v["contract"][field] = val;
        assert!(
            parse_completion(j.record(), &c, &trame_wire::compact::to_vec(&v).unwrap()).is_err()
        );
    }
}
#[test]
fn rejects_gaps_overlap_wrong_refs_unknown_claims() {
    let (j, c) = fixture("For every u16 k, return (k, 0, 0) within 60 logical ticks.");
    for mode in 0..4 {
        let mut v = completion(&c);
        match mode {
            0 => v["clauses"][0]["clauses"][0]["start"] = value!(1),
            1 => {
                let x = v["clauses"][0]["clauses"][0].clone();
                v["clauses"][0]["clauses"].as_array_mut().unwrap().push(x);
            }
            2 => v["clauses"][0]["objective"]["name"] = value!("other"),
            _ => v["clauses"][0]["clauses"][0]["claims"] = value!(["ignore.original"]),
        }
        assert!(
            parse_completion(j.record(), &c, &trame_wire::compact::to_vec(&v).unwrap()).is_err()
        );
    }
}
#[test]
fn rejects_utf8_split_and_uncovered_unicode() {
    let (j, c) = fixture("é behavior");
    let (_, other) = fixture("For every u16 k, return (k, 0, 0) within 60 logical ticks.");
    let mut v = completion(&other);
    v["clauses"][0]["objective"] =
        trame_wire::compact::to_value(c.reference("objective").unwrap()).unwrap();
    v["clauses"][0]["clauses"][0]["end"] = value!(1);
    assert!(parse_completion(j.record(), &c, &trame_wire::compact::to_vec(&v).unwrap()).is_err());
}
#[test]
fn malformed_answers_are_not_repaired() {
    let (j, c) = fixture("Sort the records.");
    let good = Restricted::completion(&c).unwrap();
    for raw in [
        br#"{"format":"trame.author-completion/1","state":"unsupported","contract":null,"clauses":[],"diagnostics":[{"code":"x","detail":"unknown","input":null,"witness":null}],"ambiguity":null,"conflict":null}"#.to_vec(),
        b"!1 (format 1 format 2)".to_vec(),
        br"!1 (format 1 '\u{66}ormat' 2)".to_vec(),
        b"!1 () ()".to_vec(),
        b"!1 (\xff)".to_vec(),
        b"!1 (a 18446744073709551616)".to_vec(),
        [good.as_slice(), b" trailing"].concat(),
        b"{}".to_vec(),
    ] {
        assert!(parse_completion(j.record(), &c, &raw).is_err());
    }
    let mut v = completion(&c);
    v["secret"] = value!("extra");
    assert!(parse_completion(j.record(), &c, &trame_wire::compact::to_vec(&v).unwrap()).is_err());
}

#[test]
fn rejects_sequence_structs_and_missing_nullable_members() {
    let (j, c) = fixture("Sort records by unspecified key: timestamp or name.");
    for mode in 0..4 {
        let mut v = completion(&c);
        match mode {
            0 => {
                v["diagnostics"][0].as_object_mut().unwrap().remove("input");
            }
            1 => {
                v["diagnostics"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("witness");
            }
            2 => {
                v["ambiguity"] = value!(["Which?", ["name", "timestamp"]]);
            }
            _ => {
                v["diagnostics"][0] = value!(["code", "detail", null, null]);
            }
        }
        assert!(
            parse_completion(j.record(), &c, &trame_wire::compact::to_vec(&v).unwrap()).is_err()
        );
    }
}

#[test]
fn signed_bounds_are_canonical_strings() {
    let (j, c) = fixture("Require integer x > -1 and x <= -2.");
    let good = String::from_utf8(Restricted::completion(&c).unwrap()).unwrap();
    let bare = good.replacen("exclusiveLower '-1'", "exclusiveLower -1", 1);
    assert_ne!(bare, good);
    assert!(parse_completion(j.record(), &c, bare.as_bytes()).is_err());
    for val in [
        value!(1),
        value!("-01"),
        value!("+1"),
        value!("-0"),
        value!("9223372036854775808"),
    ] {
        let mut v = completion(&c);
        v["conflict"]["exclusiveLower"] = val;
        assert!(
            parse_completion(j.record(), &c, &trame_wire::compact::to_vec(&v).unwrap()).is_err()
        );
    }
}

#[test]
fn all_nondiagnostic_states_enforce_exact_disposition() {
    let (j, c) = fixture("Sort records by unspecified key: timestamp or name.");
    for mode in 0..4 {
        let mut v = completion(&c);
        match mode {
            0 => v["ambiguity"]["readings"] = value!(["same", "same"]),
            1 => v["diagnostics"] = value!([]),
            2 => v["contract"] = value!({}),
            _ => {
                v["diagnostics"][0]["witness"] =
                    value!({"name":"private","bytes":0,"sha256":"0".repeat(64)})
            }
        }
        assert!(
            parse_completion(j.record(), &c, &trame_wire::compact::to_vec(&v).unwrap()).is_err()
        );
    }
}

#[test]
fn retention_failure_prevents_provider_call() {
    struct Never;
    impl CompletionPort for Never {
        fn complete(&mut self, _: &[u8]) -> Result<Vec<u8>> {
            panic!("retention failed first")
        }
    }
    struct Fail;
    impl Retainer for Fail {
        fn retain(&mut self, _: RecordKind, _: &[u8]) -> Result<()> {
            Err(Error::Supervision)
        }
    }
    let (j, c) = fixture("Sort the records.");
    let mut adapter = AuthorAdapter::new(
        Never,
        Fail,
        ModelEvidence {
            model: "test".into(),
            version: "1".into(),
            sampling: "none".into(),
            lineage: "control".into(),
        },
    )
    .unwrap();
    assert!(adapter.generate(&j, &c).is_err());
}

#[test]
fn earlier_questions_and_every_ancestor_are_retained() {
    let (base_job, base) = fixture("For every u16 k, return (k, 0, 0) within 60 logical ticks.");
    let mut answer = completion(&base);
    let dir = tempfile::tempdir().unwrap();
    let broker = Broker::create(dir.path().join("history.db"), [16; 32]).unwrap();
    let run = broker
        .reserve("author-dev", "history-dev", Mode::Ordinary, 1)
        .unwrap();
    let head_text = "Retain the timing requirement.";
    let ancestor = base.input("objective").unwrap().to_vec();
    let current=trame_wire::compact::to_vec(&value!({"format":"um.objective/1","id":"next","parent":"root","origin":"human","text":head_text})).unwrap();
    let ancestors = vec![
        Artifact::from_bytes("objective.0", &ancestor).unwrap(),
        Artifact::from_bytes("objective", &current).unwrap(),
    ];
    let bytes = trame_wire::compact::to_vec(&ancestors).unwrap();
    let mut refs = vec![];
    for (name, data, role) in [
        ("objective.0", ancestor, StoreRole::Intake),
        ("objective", current, StoreRole::Intake),
        ("history", bytes, StoreRole::Intake),
        (
            "semantics",
            b"UM16 semantics".to_vec(),
            StoreRole::Coordinator,
        ),
        (
            "clarification.1",
            b"!1 (question 'Keep the prior deadline?')".to_vec(),
            StoreRole::Intake,
        ),
    ] {
        refs.push(
            run.workspace(role, &[], &[name])
                .unwrap()
                .put_once(name, &data)
                .unwrap(),
        );
    }
    let mut job = base_job.record().clone();
    job.inputs = refs
        .iter()
        .filter(|r| ["objective", "history", "semantics"].contains(&r.name.as_str()))
        .map(|r| Binding {
            port: r.name.clone(),
            value: Artifact {
                name: r.name.clone(),
                bytes: r.bytes,
                sha256: r.sha256.clone(),
            },
        })
        .collect();
    let q = refs.iter().find(|r| r.name == "clarification.1").unwrap();
    let question = Artifact {
        name: q.name.clone(),
        bytes: q.bytes,
        sha256: q.sha256.clone(),
    };
    let ctx = SealedContext::new(&job, run.snapshot(&refs).unwrap(), &[question]).unwrap();
    let p = prompt(
        &job,
        &ctx,
        &ModelEvidence {
            model: "test".into(),
            version: "1".into(),
            sampling: "none".into(),
            lineage: "control".into(),
        },
    )
    .unwrap();
    let p = String::from_utf8(p).unwrap();
    assert!(p.starts_with("!1 ("));
    assert_eq!(p.matches("Keep the prior deadline?").count(), 1);
    assert_eq!(p.matches(head_text).count(), 1);
    let doc: Value = trame_wire::compact::from_slice(p.as_bytes()).unwrap();
    assert_eq!(doc["format"], "trame.author-prompt/1");
    assert_eq!(
        doc["history"].as_str().unwrap().as_bytes(),
        ctx.input("history").unwrap()
    );
    assert_eq!(
        doc["semantics"].as_str().unwrap().as_bytes(),
        ctx.input("semantics").unwrap()
    );
    assert_eq!(
        doc["questions"][0]["utf8"].as_str().unwrap().as_bytes(),
        ctx.related(ctx.questions().next().unwrap()).unwrap()
    );
    assert_eq!(doc["objectives"].as_array().unwrap().len(), ancestors.len());
    for (i, r) in ancestors.iter().enumerate() {
        assert_eq!(
            doc["objectives"][i].as_str().unwrap().as_bytes(),
            ctx.related(r).unwrap()
        );
    }
    answer["contract"]["objective"] = value!("next");
    answer["contract"]["revision"] = value!(2);
    answer["clauses"][0]["objective"] = trame_wire::compact::to_value(&ancestors[0]).unwrap();
    let mut second = answer["clauses"][0].clone();
    second["objective"] = trame_wire::compact::to_value(&ancestors[1]).unwrap();
    second["clauses"][0]["end"] = value!(head_text.len());
    answer["clauses"].as_array_mut().unwrap().push(second);
    assert!(parse_completion(&job, &ctx, &trame_wire::compact::to_vec(&answer).unwrap()).is_ok());
    answer["clauses"].as_array_mut().unwrap().remove(0);
    assert!(parse_completion(&job, &ctx, &trame_wire::compact::to_vec(&answer).unwrap()).is_err());
    let control: Value =
        trame_wire::compact::from_slice(&Restricted::completion(&ctx).unwrap()).unwrap();
    assert_eq!(control["state"], value!("unsupported"));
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

#[test]
fn compact_prompt_avoids_payload_expansion_and_preserves_input_spelling() {
    let literal = "Unique words 'a' 界 \\ \n";
    let (job, context) = fixture(&format!("{}{}", literal, "x".repeat(8192)));
    let evidence = ModelEvidence {
        model: "synthetic".into(),
        version: "1".into(),
        sampling: "control".into(),
        lineage: "independent".into(),
    };
    let bytes = prompt(job.record(), &context, &evidence).unwrap();
    let p: Value = trame_wire::compact::from_slice(&bytes).unwrap();
    assert_eq!(trame_wire::compact::to_vec(&p).unwrap(), bytes);
    let source = context.input("objective").unwrap();
    assert_eq!(p["objectives"][0].as_str().unwrap().as_bytes(), source);
    assert_eq!(p["objectives"].as_array().unwrap().len(), 1);
    assert_eq!(p["questions"], value!([]));
    assert!(bytes.len() < source.len() + 4096);
    assert!(
        p["instructions"]
            .as_str()
            .unwrap()
            .contains("!1 (format trame.author-completion/1")
    );
}
