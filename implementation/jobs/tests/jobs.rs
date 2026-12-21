use serde_json::{Value, json};
use trame_jobs::*;
use trame_platform::{Broker, Mode, Role as StoreRole, Run};

fn framed<T: serde::Serialize>(value: &T) -> Vec<u8> {
    frame(&serde_json::to_vec(value).unwrap()).unwrap()
}
fn art(name: &str, data: &[u8]) -> Artifact {
    Artifact::from_bytes(name, data).unwrap()
}
fn put(run: &Run, role: StoreRole, name: &str, data: &[u8]) -> Artifact {
    let a = run
        .workspace(role, &[], &[name])
        .unwrap()
        .put_once(name, data)
        .unwrap();
    Artifact {
        name: a.name,
        bytes: a.bytes,
        sha256: a.sha256,
    }
}
fn store_ref(a: &Artifact) -> trame_platform::Artifact {
    trame_platform::Artifact {
        name: a.name.clone(),
        bytes: a.bytes,
        sha256: a.sha256.clone(),
    }
}
fn budget() -> Budget {
    Budget {
        input_tokens: 100,
        output_tokens: 100,
        tool_calls: 2,
        wall_ms: 10000,
        memory_mi_b: 100,
    }
}
struct Fixture {
    _dir: tempfile::TempDir,
    broker: Broker,
    run: Run,
    policy: Policy,
    job: Job,
}
impl Fixture {
    fn new(role: Role) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let broker = Broker::create(dir.path().join("vault.db"), [7; 32]).unwrap();
        let run = broker
            .reserve("main", "destination", Mode::Ordinary, 1)
            .unwrap();
        let policy_ref = put(&run, StoreRole::Coordinator, "policy", b"approved-policy");
        let policy = Policy {
            run: "main".into(),
            profile: "um16".into(),
            policy: policy_ref.clone(),
            model: art("model", b"pinned model"),
            adapter: art("generator", b"pinned adapter"),
            verification: art("test-plan", b"reserved verification"),
            per_job: budget(),
            total: Budget {
                input_tokens: 1000,
                output_tokens: 1000,
                tool_calls: 20,
                wall_ms: 100000,
                memory_mi_b: 1000,
            },
            max_attempts: 10,
            translation_rounds: 2,
            candidate_proposals: 8,
        };
        let objective = br#"{"format":"um.objective/1","id":"root","parent":null,"origin":"human","text":"Return zero."}"#;
        let objective_ref = put(&run, StoreRole::Intake, "objective", objective);
        put(
            &run,
            StoreRole::Intake,
            "history",
            &serde_json::to_vec(&vec![objective_ref]).unwrap(),
        );
        put(
            &run,
            StoreRole::Coordinator,
            "semantics",
            b"installed semantics",
        );
        put(&run, StoreRole::Alignment, "contract", b"frozen contract");
        put(&run, StoreRole::Coordinator, "constraints", b"[]");
        put(&run, StoreRole::Coordinator, "regressions", b"[]");
        put(&run, StoreRole::Builder, "source", b"candidate");
        put(&run, StoreRole::Coordinator, "evidence", b"[]");
        let inputs = role
            .inputs()
            .iter()
            .map(|p| {
                let name = if *p == "candidate" { "source" } else { p };
                let r = run.binding(name).unwrap();
                Binding {
                    port: (*p).into(),
                    value: Artifact {
                        name: r.name,
                        bytes: r.bytes,
                        sha256: r.sha256,
                    },
                }
            })
            .collect();
        let job = Job {
            format: "trame.job/1".into(),
            run: "main".into(),
            job: "job1".into(),
            role,
            attempt: 1,
            profile: "um16".into(),
            policy: policy_ref,
            inputs,
            limit: budget(),
        };
        Self {
            _dir: dir,
            broker,
            run,
            policy,
            job,
        }
    }
    fn context(&self, job: &Job) -> SealedContext {
        let refs = job
            .inputs
            .iter()
            .map(|b| store_ref(&b.value))
            .collect::<Vec<_>>();
        SealedContext::new(job, self.run.snapshot(&refs).unwrap(), &[]).unwrap()
    }
    fn output_run(&self, id: &str) -> Run {
        self.broker
            .reserve(id, &format!("destination-{id}"), Mode::Ordinary, 1)
            .unwrap()
    }
}
fn proposal(job: &Job, state: State) -> Proposal {
    let artifacts: Vec<Output> = if state == State::Proposed {
        job.role
            .outputs()
            .iter()
            .map(|p| Output {
                port: (*p).into(),
                bytes: format!("{p} bytes").into_bytes(),
            })
            .collect()
    } else {
        vec![]
    };
    let outputs = artifacts
        .iter()
        .map(|o| Binding {
            port: o.port.clone(),
            value: art(output_name(job.role, &o.port).unwrap(), &o.bytes),
        })
        .collect();
    let reply = Reply {
        format: "trame.reply/1".into(),
        run: job.run.clone(),
        job: job.job.clone(),
        attempt: job.attempt,
        state,
        outputs,
        diagnostics: if state == State::Proposed {
            vec![]
        } else {
            vec![Finding {
                code: "intent.open".into(),
                detail: "Needs review".into(),
                input: None,
                witness: None,
            }]
        },
    };
    Proposal {
        reply_frame: framed(&reply),
        artifacts,
    }
}
struct Adapter;
impl ModelAdapter for Adapter {
    fn generate(&mut self, _: &Parsed<Job>, _: &SealedContext) -> Result<Proposal> {
        panic!("test supervisor supplies output, no real provider")
    }
}
struct Host {
    proposal: Proposal,
    complete: bool,
    eof: bool,
    usage: Budget,
    calls: usize,
}
impl Host {
    fn new(p: Proposal) -> Self {
        Self {
            proposal: p,
            complete: true,
            eof: true,
            usage: Budget::default(),
            calls: 0,
        }
    }
}
impl Supervisor for Host {
    fn run(
        &mut self,
        p: &Policy,
        _: &Parsed<Job>,
        _: &SealedContext,
        _: &mut dyn ModelAdapter,
    ) -> Result<Receipt> {
        self.calls += 1;
        Ok(Receipt {
            model: p.model.clone(),
            adapter: p.adapter.clone(),
            usage: self.usage,
            complete: self.complete,
            request_closed: true,
            reply_eof: self.eof,
            exit_success: true,
            verification_reserved: true,
            proposal: Some(self.proposal.clone()),
        })
    }
}

#[test]
fn framing_and_original_bytes() {
    let f = Fixture::new(Role::Author);
    let body = format!(" \n{}\t", serde_json::to_string(&f.job).unwrap());
    let raw = frame(body.as_bytes()).unwrap();
    let j = parse_job(&raw).unwrap();
    assert_eq!(j.raw_bytes(), raw);
    for raw in [
        vec![],
        vec![0; 3],
        vec![0; 4],
        {
            let mut b = raw.clone();
            b.push(0);
            b
        },
        {
            let mut b = raw.clone();
            b.pop();
            b
        },
    ] {
        assert!(parse_job(&raw).is_err());
    }
    let mut over = ((MAX_RECORD + 1) as u32).to_le_bytes().to_vec();
    over.extend_from_slice(b"{}");
    assert!(parse_job(&over).is_err());
}

#[test]
fn strict_transport_closed_records_and_counters() {
    let f = Fixture::new(Role::Author);
    let good = serde_json::to_string(&f.job).unwrap();
    for bad in [
        good.replacen('{', "{\"format\":\"trame.job/1\",", 1),
        good.replacen('{', "{\"fo\\u0072mat\":\"trame.job/1\",", 1),
        good.replace("\"attempt\":1", "\"attempt\":1.0"),
        good.replace("\"attempt\":1", "\"attempt\":1e0"),
        good.replace("\"attempt\":1", "\"attempt\":-0"),
        good.replace("\"attempt\":1", "\"attempt\":2147483648"),
        good.replace("\"attempt\":1", "\"attempt\":0"),
        good.replacen('{', "{\"extra\":true,", 1),
    ] {
        assert!(parse_job(&frame(bad.as_bytes()).unwrap()).is_err(), "{bad}");
    }
    let mut invalid = frame(good.as_bytes()).unwrap();
    invalid[4] = 0xff;
    assert!(parse_job(&invalid).is_err());
    let mut value = serde_json::to_value(&f.job).unwrap();
    for field in ["run", "job", "profile"] {
        value[field] = json!("../escape");
        assert!(parse_job(&framed(&value)).is_err());
        value = serde_json::to_value(&f.job).unwrap();
    }
    value["inputs"][0]["value"]["sha256"] = json!("A".repeat(64));
    assert!(parse_job(&framed(&value)).is_err());
    value = serde_json::to_value(&f.job).unwrap();
    value["inputs"][1] = value["inputs"][0].clone();
    assert!(parse_job(&framed(&value)).is_err());
}

#[test]
fn all_states_and_missing_nullable_fields() {
    let f = Fixture::new(Role::Author);
    for state in [
        State::Proposed,
        State::Question,
        State::Conflict,
        State::Unsupported,
        State::Failure,
    ] {
        let p = proposal(&f.job, state);
        assert_eq!(
            parse_reply(&p.reply_frame, &f.job).unwrap().record().state,
            state
        );
    }
    let p = proposal(&f.job, State::Question);
    let mut v: Value = serde_json::from_slice(&p.reply_frame[4..]).unwrap();
    for field in ["input", "witness"] {
        let mut x = v.clone();
        x["diagnostics"][0].as_object_mut().unwrap().remove(field);
        assert!(parse_reply(&framed(&x), &f.job).is_err());
    }
    v["outputs"] = json!([{"port":"contract","value":art("translation",b"x")}]);
    assert!(parse_reply(&framed(&v), &f.job).is_err());
    let p = proposal(&f.job, State::Proposed);
    v = serde_json::from_slice(&p.reply_frame[4..]).unwrap();
    v["job"] = json!("other");
    assert!(parse_reply(&framed(&v), &f.job).is_err());
}

#[test]
fn proposed_and_diagnostic_promote_exact_bytes_reply_last() {
    for (role, state) in [
        (Role::Author, State::Proposed),
        (Role::Critic, State::Proposed),
        (Role::Builder, State::Proposed),
        (Role::Challenger, State::Proposed),
        (Role::Author, State::Question),
    ] {
        let f = Fixture::new(role);
        let c = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
        let job = parse_job(&framed(&f.job)).unwrap();
        let context = f.context(&f.job);
        let out = f.output_run("job1");
        let p = proposal(&f.job, state);
        let mut host = Host::new(p.clone());
        let accepted = c
            .dispatch(&job, &context, &out, &mut host, &mut Adapter)
            .unwrap();
        assert_eq!(accepted.reply().raw_bytes(), p.reply_frame);
        let selected = f
            .broker
            .reserve("selected", "selected-destination", Mode::Ordinary, 1)
            .unwrap();
        let mut names = role
            .outputs()
            .iter()
            .map(|p| output_name(role, p).unwrap())
            .collect::<Vec<_>>();
        names.push(reply_name(role).unwrap());
        let ws = selected
            .workspace(
                match role {
                    Role::Author => StoreRole::Author,
                    Role::Critic => StoreRole::Critic,
                    Role::Builder => StoreRole::Builder,
                    Role::Challenger => StoreRole::Challenger,
                    _ => unreachable!(),
                },
                &[],
                &names,
            )
            .unwrap();
        accepted.commit_to(&ws).unwrap();
        let r = selected.binding(reply_name(role).unwrap()).unwrap();
        assert_eq!(selected.read_verified(&r).unwrap(), p.reply_frame);
    }
}

#[test]
fn malformed_output_charged_and_retained_restart_cannot_reset() {
    let f = Fixture::new(Role::Author);
    let c = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
    let job = parse_job(&framed(&f.job)).unwrap();
    let context = f.context(&f.job);
    let out = f.output_run("job1");
    let mut p = proposal(&f.job, State::Proposed);
    p.artifacts[0].bytes.push(1);
    let mut host = Host::new(p);
    assert!(
        c.dispatch(&job, &context, &out, &mut host, &mut Adapter)
            .is_err()
    );
    assert!(f.run.binding("attempt.jobs.1").is_ok());
    assert!(f.run.binding("job.result.1").is_ok());
    assert!(out.binding("translation").is_err());
    let c = Coordinator::open(f.broker.resume("main").unwrap(), f.policy.clone()).unwrap();
    assert!(
        c.dispatch(&job, &context, &out, &mut host, &mut Adapter)
            .is_err()
    );
    assert_eq!(host.calls, 1);
    let mut next = f.job.clone();
    next.job = "job2".into();
    next.attempt = 2;
    let job = parse_job(&framed(&next)).unwrap();
    let mut host = Host::new(proposal(&next, State::Question));
    c.dispatch(
        &job,
        &f.context(&next),
        &f.output_run("job2"),
        &mut host,
        &mut Adapter,
    )
    .unwrap();
    next.job = "job3".into();
    next.attempt = 3;
    let job = parse_job(&framed(&next)).unwrap();
    assert!(
        c.dispatch(
            &job,
            &f.context(&next),
            &f.output_run("job3"),
            &mut host,
            &mut Adapter
        )
        .is_err()
    );
    assert_eq!(host.calls, 1);
}

#[test]
fn supervisor_failures_and_unmetered_resources_fail_closed() {
    for variant in 0..4 {
        let f = Fixture::new(Role::Builder);
        let c = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
        let job = parse_job(&framed(&f.job)).unwrap();
        let mut host = Host::new(proposal(&f.job, State::Proposed));
        match variant {
            0 => host.complete = false,
            1 => host.eof = false,
            2 => host.usage.tool_calls = 3,
            _ => host.usage.memory_mi_b = 101,
        };
        let out = f.output_run("job1");
        assert!(
            c.dispatch(&job, &f.context(&f.job), &out, &mut host, &mut Adapter)
                .is_err()
        );
        assert!(out.binding("source").is_err());
        assert!(f.run.binding("attempt.jobs.1").is_ok());
    }
}

#[test]
fn narrow_context_does_not_expose_extra_snapshot_entries() {
    let f = Fixture::new(Role::Author);
    let mut refs = f
        .job
        .inputs
        .iter()
        .map(|b| store_ref(&b.value))
        .collect::<Vec<_>>();
    refs.push(f.run.binding("contract").unwrap());
    let context = SealedContext::new(&f.job, f.run.snapshot(&refs).unwrap(), &[]).unwrap();
    assert!(context.input("contract").is_none());
    assert!(
        context
            .related(&art("contract", b"frozen contract"))
            .is_err()
    );
    assert_eq!(context.questions().count(), 0);
    let mut job = f.job.clone();
    job.inputs[0].value = art("semantics", b"installed semantics");
    assert!(SealedContext::new(&job, f.run.snapshot(&refs).unwrap(), &[]).is_err());
}

#[test]
fn budget_and_frozen_policy_survive_reopen() {
    let mut f = Fixture::new(Role::Builder);
    f.policy.total = f.job.limit;
    let c = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
    let job = parse_job(&framed(&f.job)).unwrap();
    let mut host = Host::new(proposal(&f.job, State::Question));
    c.dispatch(
        &job,
        &f.context(&f.job),
        &f.output_run("job1"),
        &mut host,
        &mut Adapter,
    )
    .unwrap();
    let c = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
    let mut next = f.job.clone();
    next.job = "job2".into();
    next.attempt = 2;
    let job = parse_job(&framed(&next)).unwrap();
    assert!(
        c.dispatch(
            &job,
            &f.context(&next),
            &f.output_run("job2"),
            &mut host,
            &mut Adapter
        )
        .is_err()
    );
    assert_eq!(host.calls, 1);
    f.policy.total = budget();
    f.policy.max_attempts = 100;
    assert!(Coordinator::open(f.run.clone(), f.policy).is_err());
}

#[test]
fn durable_broker_reopen_and_crashed_dispatch_keep_the_charge() {
    let f = Fixture::new(Role::Author);
    let c = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
    let job = parse_job(&framed(&f.job)).unwrap();
    let mut host = Host::new(proposal(&f.job, State::Question));
    c.dispatch(
        &job,
        &f.context(&f.job),
        &f.output_run("job1"),
        &mut host,
        &mut Adapter,
    )
    .unwrap();
    // Simulate process restart using a distinct authenticated SQLite connection.
    let reopened = Broker::open(f._dir.path().join("vault.db"), [7; 32]).unwrap();
    let c = Coordinator::open(reopened.resume("main").unwrap(), f.policy.clone()).unwrap();
    assert!(
        c.dispatch(
            &job,
            &f.context(&f.job),
            &f.output_run("retry"),
            &mut host,
            &mut Adapter
        )
        .is_err()
    );
    assert_eq!(host.calls, 1);
    // A durable charge with no result is an interrupted attempt, never credit.
    let mut next = f.job.clone();
    next.job = "job2".into();
    next.attempt = 2;
    put(
        &f.run,
        StoreRole::Coordinator,
        "attempt.jobs.2",
        &framed(&next),
    );
    let next = parse_job(&framed(&next)).unwrap();
    assert!(
        c.dispatch(
            &next,
            &f.context(next.record()),
            &f.output_run("job2"),
            &mut host,
            &mut Adapter
        )
        .is_err()
    );
    assert_eq!(host.calls, 1);
}

#[test]
fn zero_execution_resources_never_launch_and_zero_tools_prohibit_calls() {
    for memory in [true, false] {
        let mut f = Fixture::new(Role::Builder);
        if memory {
            f.job.limit.memory_mi_b = 0;
        } else {
            f.job.limit.wall_ms = 0;
        }
        let c = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
        let job = parse_job(&framed(&f.job)).unwrap();
        let mut host = Host::new(proposal(&f.job, State::Question));
        assert!(
            c.dispatch(
                &job,
                &f.context(&f.job),
                &f.output_run("job1"),
                &mut host,
                &mut Adapter
            )
            .is_err()
        );
        assert_eq!(host.calls, 0);
    }
    let mut f = Fixture::new(Role::Builder);
    f.job.limit.tool_calls = 0;
    let c = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
    let job = parse_job(&framed(&f.job)).unwrap();
    let mut host = Host::new(proposal(&f.job, State::Question));
    host.usage.tool_calls = 1;
    assert!(
        c.dispatch(
            &job,
            &f.context(&f.job),
            &f.output_run("job1"),
            &mut host,
            &mut Adapter
        )
        .is_err()
    );
}

#[test]
fn unicode_bom_depth_nested_unknowns_and_reply_port_changes_rejected() {
    let f = Fixture::new(Role::Author);
    let body = serde_json::to_vec(&f.job).unwrap();
    let mut bom = vec![0xef, 0xbb, 0xbf];
    bom.extend_from_slice(&body);
    assert!(parse_job(&frame(&bom).unwrap()).is_err());
    let invalid = String::from_utf8(body)
        .unwrap()
        .replace("\"main\"", r#""\ud800""#);
    assert!(parse_job(&frame(invalid.as_bytes()).unwrap()).is_err());
    let deep = format!("{}0{}", "[".repeat(129), "]".repeat(129));
    assert!(parse_job(&frame(deep.as_bytes()).unwrap()).is_err());
    let mut v = serde_json::to_value(&f.job).unwrap();
    v["inputs"][0]["value"]["extra"] = json!(0);
    assert!(parse_job(&framed(&v)).is_err());
    let p = proposal(&f.job, State::Proposed);
    v = serde_json::from_slice(&p.reply_frame[4..]).unwrap();
    v["outputs"][1] = v["outputs"][0].clone();
    assert!(parse_reply(&framed(&v), &f.job).is_err());
}

#[test]
fn simultaneous_reservation_has_one_dispatch_winner() {
    let f = Fixture::new(Role::Builder);
    let c1 = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
    let c2 = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
    let out = f.output_run("job1");
    let barrier = std::sync::Barrier::new(2);
    let winners = std::thread::scope(|s| {
        let handles = [&c1, &c2].map(|c| {
            let barrier = &barrier;
            let out = &out;
            let f = &f;
            s.spawn(move || {
                let job = parse_job(&framed(&f.job)).unwrap();
                let context = f.context(&f.job);
                let mut host = Host::new(proposal(&f.job, State::Question));
                barrier.wait();
                c.dispatch(&job, &context, out, &mut host, &mut Adapter)
                    .is_ok()
            })
        });
        handles.map(|h| h.join().unwrap())
    });
    assert_ne!(winners[0], winners[1]);
}

#[test]
fn ancestry_and_authenticated_questions_resolve_without_ambient_lookup() {
    let f = Fixture::new(Role::Author);
    let run = f
        .broker
        .reserve("revision", "revision-dest", Mode::Ordinary, 1)
        .unwrap();
    let root=put(&run,StoreRole::Intake,"objective.0",br#"{"format":"um.objective/1","id":"root","parent":null,"origin":"human","text":"Return a value."}"#);
    let head=put(&run,StoreRole::Intake,"objective",br#"{"format":"um.objective/1","id":"second","parent":"root","origin":"human","text":"Return zero."}"#);
    let history = put(
        &run,
        StoreRole::Intake,
        "history",
        &serde_json::to_vec(&vec![root.clone(), head.clone()]).unwrap(),
    );
    let question = put(
        &run,
        StoreRole::Intake,
        "clarification.1",
        br#"{"question":"Which value?"}"#,
    );
    let semantics = put(&run, StoreRole::Coordinator, "semantics", b"semantics");
    let mut job = f.job.clone();
    job.run = "revision".into();
    job.inputs = vec![
        Binding {
            port: "objective".into(),
            value: head.clone(),
        },
        Binding {
            port: "history".into(),
            value: history.clone(),
        },
        Binding {
            port: "semantics".into(),
            value: semantics.clone(),
        },
    ];
    let refs = [root.clone(), head, history, semantics, question.clone()]
        .iter()
        .map(store_ref)
        .collect::<Vec<_>>();
    let context = SealedContext::new(
        &job,
        run.snapshot(&refs).unwrap(),
        std::slice::from_ref(&question),
    )
    .unwrap();
    assert!(SealedContext::new(&job, run.snapshot(&refs).unwrap(), &[]).is_err());
    assert_eq!(context.questions().collect::<Vec<_>>(), vec![&question]);
    root.verify(context.related(&root).unwrap()).unwrap();
    question
        .verify(context.related(&question).unwrap())
        .unwrap();
    assert!(context.related(&art("clarification.2", b"{}")).is_err());
    let bad = art("clarification.2", b"{}");
    assert!(SealedContext::new(&job, run.snapshot(&refs).unwrap(), &[bad]).is_err());
}

#[test]
fn unresolvable_witness_or_wrong_output_mapping_is_rejected_before_writes() {
    for witness in [true, false] {
        let f = Fixture::new(Role::Author);
        let c = Coordinator::open(f.run.clone(), f.policy.clone()).unwrap();
        let job = parse_job(&framed(&f.job)).unwrap();
        let mut p = proposal(
            &f.job,
            if witness {
                State::Question
            } else {
                State::Proposed
            },
        );
        let mut v: Value = serde_json::from_slice(&p.reply_frame[4..]).unwrap();
        if witness {
            v["diagnostics"][0]["witness"] = json!(art("intake-log", b"secret"));
        } else {
            v["outputs"][0]["value"]["name"] = json!("contract");
        }
        p.reply_frame = framed(&v);
        let mut host = Host::new(p);
        let out = f.output_run("job1");
        assert!(
            c.dispatch(&job, &f.context(&f.job), &out, &mut host, &mut Adapter)
                .is_err()
        );
        assert!(out.binding("translation").is_err());
        assert!(out.binding("author-reply").is_err());
    }
}

fn positional(value: &Value, fields: &[&str]) -> Value {
    Value::Array(fields.iter().map(|field| value[*field].clone()).collect())
}

#[test]
fn record_objects_cannot_be_substituted_with_positional_arrays() {
    let f = Fixture::new(Role::Author);
    let job = serde_json::to_value(&f.job).unwrap();
    let mut invalid = Vec::new();
    invalid.push(positional(
        &job,
        &[
            "format", "run", "job", "role", "attempt", "profile", "policy", "inputs", "limit",
        ],
    ));
    let mut v = job.clone();
    v["policy"] = positional(&v["policy"], &["name", "bytes", "sha256"]);
    invalid.push(v);
    let mut v = job.clone();
    v["inputs"][0] = positional(&v["inputs"][0], &["port", "value"]);
    invalid.push(v);
    let mut v = job.clone();
    v["inputs"][0]["value"] = positional(&v["inputs"][0]["value"], &["name", "bytes", "sha256"]);
    invalid.push(v);
    let mut v = job.clone();
    v["limit"] = positional(
        &v["limit"],
        &[
            "inputTokens",
            "outputTokens",
            "toolCalls",
            "wallMs",
            "memoryMiB",
        ],
    );
    invalid.push(v);
    for v in invalid {
        assert!(parse_job(&framed(&v)).is_err(), "{v}");
    }
    for state in [State::Proposed, State::Question] {
        let p = proposal(&f.job, state);
        let reply: Value = serde_json::from_slice(&p.reply_frame[4..]).unwrap();
        let mut invalid = vec![positional(
            &reply,
            &[
                "format",
                "run",
                "job",
                "attempt",
                "state",
                "outputs",
                "diagnostics",
            ],
        )];
        if state == State::Proposed {
            let mut v = reply.clone();
            v["outputs"][0] = positional(&v["outputs"][0], &["port", "value"]);
            invalid.push(v);
            let mut v = reply.clone();
            v["outputs"][0]["value"] =
                positional(&v["outputs"][0]["value"], &["name", "bytes", "sha256"]);
            invalid.push(v);
        } else {
            let mut v = reply.clone();
            v["diagnostics"][0] = positional(
                &v["diagnostics"][0],
                &["code", "detail", "input", "witness"],
            );
            invalid.push(v);
            let mut v = reply.clone();
            v["diagnostics"][0].as_object_mut().unwrap().remove("input");
            v["diagnostics"][0]
                .as_object_mut()
                .unwrap()
                .remove("witness");
            invalid.push(v);
        }
        for v in invalid {
            assert!(parse_reply(&framed(&v), &f.job).is_err(), "{v}");
        }
    }
}
