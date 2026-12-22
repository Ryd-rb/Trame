use serde_json::{Value, json};
use std::collections::BTreeSet;
use trame_symbolic_kernel::{coverage::*, systems::*, *};
fn fixture() -> Value {
    decode_json(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../../design/fixtures/proof.json"
    )))
    .unwrap()
}
fn binding() -> Vec<Vec<u8>> {
    vec![b"trusted development fixture, not a release identity".to_vec()]
}
fn fixture_problem(f: &Value) -> TrustedProblem {
    TrustedProblem::new(
        binding(),
        f["goals"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| {
                (
                    g[0].as_str().unwrap().to_string(),
                    Sequent::decode(&g[1]).unwrap(),
                )
            })
            .collect(),
    )
    .unwrap()
}
#[test]
fn public_proofs_and_every_mutation() {
    let f = fixture();
    let p = fixture_problem(&f);
    check(&p, &binding(), &f["body"]).unwrap();
    for m in f["invalid"].as_array().unwrap() {
        let mut b = f["body"].clone();
        let mut at = &mut b;
        for key in m[1].as_array().unwrap() {
            at = if let Some(s) = key.as_str() {
                &mut at[s]
            } else {
                &mut at[key.as_u64().unwrap() as usize]
            };
        }
        *at = m[2].clone();
        assert!(check(&p, &binding(), &b).is_err(), "mutation {}", m[0]);
    }
}
#[test]
fn a75_root_context_cycle_and_stale_binding() {
    let f = fixture();
    let p = fixture_problem(&f);
    let mut b = f["body"].clone();
    b["nodes"][0][1] = json!([0]);
    assert!(check(&p, &binding(), &b).unwrap_err().contains("reference"));
    let mut b = f["body"].clone();
    b["roots"].as_array_mut().unwrap().pop();
    assert!(check(&p, &binding(), &b).is_err());
    let mut b = f["body"].clone();
    b["nodes"][2][3][1].as_array_mut().unwrap().pop();
    assert!(check(&p, &binding(), &b).is_err());
    assert!(check(&p, &[b"changed subject".to_vec()], &f["body"]).is_err());
    let mut b = f["body"].clone();
    b["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!(["eval", [], [], [[], [], true]]));
    assert!(
        check(&p, &binding(), &b)
            .unwrap_err()
            .contains("unreferenced")
    );
}
#[test]
fn exact_values_types_and_strict_transport() {
    for b in [
        br#"{"a":1,"\u0061":2}"#.as_slice(),
        b"1.5",
        b"true false",
        b"[1e0]",
        b"\xff",
    ] {
        assert!(decode_json(b).is_err());
    }
    for t in [
        json!(["n", "-1"]),
        json!(["z", "-0"]),
        json!(["z", "01"]),
        json!(["word", 8, "256"]),
        json!(["all", "Int", ["v", 0]]),
        json!(["v", 0]),
        json!(["add", ["n", "0"], ["z", "1"]]),
    ] {
        assert!(
            Sequent::decode(&json!([[], [], ["eq", t, t]])).is_err(),
            "{t}"
        );
    }
}
fn scalar(s: &str) -> Value {
    json!(["z", s])
}
fn node(rule: &str, refs: Vec<usize>, args: Value, d: Value, h: Value, b: Value) -> Value {
    json!([rule, refs, args, [d, h, b]])
}
fn prove(nodes: Vec<Value>, roots: Vec<usize>) -> Result<()> {
    let goals = roots
        .iter()
        .enumerate()
        .map(|(i, &r)| (format!("goal.{i}"), Sequent::decode(&nodes[r][3]).unwrap()))
        .collect();
    let p = TrustedProblem::new(binding(), goals)?;
    let roots = roots
        .iter()
        .enumerate()
        .map(|(i, r)| json!([format!("goal.{i}"), r]))
        .collect::<Vec<_>>();
    check(&p, &binding(), &json!({"nodes":nodes,"roots":roots}))
}
#[test]
fn logic_rules_and_context_mutations() {
    let t = json!(true);
    let and = json!(["and", true, true]);
    let imp = json!(["imp", true, true]);
    let nodes = vec![
        node(
            "hyp",
            vec![],
            json!([0]),
            json!([]),
            json!([true]),
            t.clone(),
        ),
        node("impI", vec![0], json!([]), json!([]), json!([]), imp),
        node("eval", vec![], json!([]), json!([]), json!([]), t.clone()),
        node(
            "impE",
            vec![1, 2],
            json!([]),
            json!([]),
            json!([]),
            t.clone(),
        ),
        node(
            "andI",
            vec![2, 3],
            json!([]),
            json!([]),
            json!([]),
            and.clone(),
        ),
        node("andL", vec![4], json!([]), json!([]), json!([]), t.clone()),
        node("andR", vec![4], json!([]), json!([]), json!([]), t.clone()),
        node(
            "orL",
            vec![5],
            json!([]),
            json!([]),
            json!([]),
            json!(["or", true, false]),
        ),
        node(
            "orR",
            vec![6],
            json!([]),
            json!([]),
            json!([]),
            json!(["or", false, true]),
        ),
        node(
            "weak",
            vec![2],
            json!([]),
            json!([]),
            json!([false]),
            t.clone(),
        ),
        node(
            "lift",
            vec![9],
            json!([]),
            json!(["Int"]),
            json!([false]),
            t.clone(),
        ),
        node(
            "hyp",
            vec![],
            json!([0]),
            json!([]),
            json!([false]),
            json!(false),
        ),
        node(
            "absurd",
            vec![11],
            json!([]),
            json!([]),
            json!([false]),
            and,
        ),
    ];
    prove(nodes.clone(), vec![7, 8, 10, 12]).unwrap();
    let mut bad = nodes;
    bad[10][3][1] = json!([true]);
    assert!(prove(bad, vec![7, 8, 10, 12]).is_err());
}
#[test]
fn disjunction_elimination_checks_both_local_contexts() {
    let nodes = vec![
        node(
            "eval",
            vec![],
            json!([]),
            json!([]),
            json!([]),
            json!(["or", true, false]),
        ),
        node(
            "hyp",
            vec![],
            json!([0]),
            json!([]),
            json!([true]),
            json!(true),
        ),
        node(
            "eval",
            vec![],
            json!([]),
            json!([]),
            json!([false]),
            json!(true),
        ),
        node(
            "orE",
            vec![0, 1, 2],
            json!([]),
            json!([]),
            json!([]),
            json!(true),
        ),
    ];
    prove(nodes.clone(), vec![3]).unwrap();
    let mut bad = nodes;
    bad[2][3][1] = json!([]);
    assert!(prove(bad, vec![3]).is_err());
}
#[test]
fn binder_capture_and_quantifier_rules() {
    assert_eq!(
        lift(&json!(["all", "Int", ["eq", ["v", 0], ["v", 1]]])),
        json!(["all", "Int", ["eq", ["v", 0], ["v", 2]]])
    );
    assert_eq!(
        open(
            &json!(["all", "Int", ["eq", ["v", 1], ["v", 2]]]),
            &json!(["v", 0])
        ),
        json!(["all", "Int", ["eq", ["v", 1], ["v", 1]]])
    );
    let body = json!(["eq", ["v", 0], ["v", 0]]);
    let all = json!(["all", "Int", body]);
    let some = json!(["some", "Int", body]);
    let eq = json!(["eq", ["z", "7"], ["z", "7"]]);
    let nodes = vec![
        node("refl", vec![], json!([]), json!(["Int"]), json!([]), body),
        node("allI", vec![0], json!([]), json!([]), json!([]), all),
        node(
            "allE",
            vec![1],
            json!([scalar("7")]),
            json!([]),
            json!([]),
            eq.clone(),
        ),
        node(
            "someI",
            vec![2],
            json!([scalar("7")]),
            json!([]),
            json!([]),
            some,
        ),
        node(
            "eval",
            vec![],
            json!([]),
            json!(["Int"]),
            json!([["eq", ["v", 0], ["v", 0]]]),
            json!(true),
        ),
        node(
            "someE",
            vec![3, 4],
            json!([]),
            json!([]),
            json!([]),
            json!(true),
        ),
    ];
    prove(nodes.clone(), vec![5]).unwrap();
    let mut bad = nodes;
    bad[4][3][1] = json!([]);
    assert!(prove(bad, vec![5]).is_err());
}
#[test]
fn equality_substitution_projection_and_selection() {
    let seven = scalar("7");
    let eq = json!(["eq", seven, seven]);
    let f = json!(["le", ["v", 0], ["z", "8"]]);
    let nodes = vec![
        node("refl", vec![], json!([]), json!([]), json!([]), eq),
        node(
            "eval",
            vec![],
            json!([]),
            json!([]),
            json!([]),
            json!(["le", seven, ["z", "8"]]),
        ),
        node(
            "subst",
            vec![0, 1],
            json!([f]),
            json!([]),
            json!([]),
            json!(["le", seven, ["z", "8"]]),
        ),
        node(
            "proj",
            vec![],
            json!([]),
            json!([]),
            json!([]),
            json!(["eq", ["get", ["tuple", true, seven], 1], seven]),
        ),
        node("eval", vec![], json!([]), json!([]), json!([]), json!(true)),
        node(
            "branch",
            vec![4],
            json!([]),
            json!([]),
            json!([]),
            json!(["eq", ["ite", true, seven, ["z", "9"]], seven]),
        ),
    ];
    prove(nodes.clone(), vec![2, 3, 5]).unwrap();
    let mut bad = nodes;
    bad[5][3][2][2] = scalar("9");
    assert!(prove(bad, vec![2, 3, 5]).is_err());
}
#[test]
fn map_lookup_both_cases() {
    let m = json!(["v", 0]);
    let k = scalar("1");
    let j = scalar("2");
    let d = json!([["Map", "Int", "Int"]]);
    let nodes = vec![
        node(
            "eval",
            vec![],
            json!([]),
            d.clone(),
            json!([]),
            json!(["eq", k, k]),
        ),
        node(
            "lookup",
            vec![0],
            json!([]),
            d.clone(),
            json!([]),
            json!(["eq", ["read", ["put", m, k, ["z", "5"]], k], ["z", "5"]]),
        ),
        node(
            "eval",
            vec![],
            json!([]),
            d.clone(),
            json!([]),
            json!(["imp", ["eq", k, j], false]),
        ),
        node(
            "lookup",
            vec![2],
            json!([]),
            d,
            json!([]),
            json!(["eq", ["read", ["put", m, k, ["z", "5"]], j], ["read", m, j]]),
        ),
    ];
    prove(nodes.clone(), vec![1, 3]).unwrap();
    let mut bad = nodes;
    bad[3][3][2][2] = scalar("5");
    assert!(prove(bad, vec![1, 3]).is_err());
}
#[test]
fn exhaustive_word_enumeration_and_no_sampling() {
    let mut nodes = Vec::new();
    for i in 0..256 {
        let w = json!(["word", 8, i.to_string()]);
        nodes.push(node(
            "refl",
            vec![],
            json!([]),
            json!([]),
            json!([]),
            json!(["eq", w, w]),
        ));
    }
    nodes.push(node(
        "enum",
        (0..256).collect(),
        json!([]),
        json!([]),
        json!([]),
        json!(["all", ["Word", 8], ["eq", ["v", 0], ["v", 0]]]),
    ));
    prove(nodes.clone(), vec![256]).unwrap();
    let mut bad = nodes.clone();
    bad[256][1].as_array_mut().unwrap().pop();
    assert!(prove(bad, vec![256]).is_err());
    let mut bad = nodes;
    bad[256][1][255] = json!(0);
    assert!(prove(bad, vec![256]).is_err());
}
#[test]
fn closed_words_tuples_and_unbounded_arithmetic() {
    for b in [
        json!([
            "eq",
            [
                "uint",
                [
                    "wrap",
                    128,
                    ["z", "340282366920938463463374607431768211456"]
                ]
            ],
            ["z", "0"]
        ]),
        json!(["eq", ["sint", ["word", 8, "255"]], ["z", "-1"]]),
        json!(["eq", ["get", ["tuple", ["z", "1"], true], 1], true]),
        json!([
            "eq",
            [
                "mul",
                ["z", "340282366920938463463374607431768211456"],
                ["z", "340282366920938463463374607431768211456"]
            ],
            [
                "z",
                "115792089237316195423570985008687907853269984665640564039457584007913129639936"
            ]
        ]),
    ] {
        prove(
            vec![node("eval", vec![], json!([]), json!([]), json!([]), b)],
            vec![0],
        )
        .unwrap();
    }
}
fn model(edges: &[(usize, usize, Event)], fair: Vec<BTreeSet<usize>>) -> FiniteModel {
    let n = edges.iter().flat_map(|(a, b, _)| [*a, *b]).max().unwrap() + 1;
    FiniteModel {
        states: (0..n)
            .map(|_| State {
                safe: true,
                terminal: false,
                require_infinite: true,
            })
            .collect(),
        initial: vec![0],
        edges: edges
            .iter()
            .map(|(a, b, e)| Edge {
                from: *a,
                to: *b,
                event: e.clone(),
            })
            .collect(),
        fairness: fair,
        allowed_cancellations: BTreeSet::new(),
    }
}
#[test]
fn public_monitor_products_and_fairness_mutations() {
    let f = fixture();
    for p in f["products"].as_array().unwrap() {
        let edges = p["edges"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e[0].as_u64().unwrap() as usize,
                    e[1].as_u64().unwrap() as usize,
                    Event::Internal,
                )
            })
            .collect::<Vec<_>>();
        let fair = p["fair"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| {
                a.as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as usize)
                    .collect()
            })
            .collect();
        let accept = p["accept"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as usize)
            .collect();
        let product = TrustedMonitorProduct {
            model: model(&edges, fair),
            accepting: accept,
        };
        let a = product.analyze().unwrap();
        match p["expect"].as_str().unwrap() {
            "closed" => assert_eq!(a, ProductAnalysis::Closed),
            "violation" => assert!(matches!(a, ProductAnalysis::Violation { .. })),
            "vacuous" => assert!(matches!(a, ProductAnalysis::Vacuous { .. })),
            "deadlock" => assert!(matches!(a, ProductAnalysis::Deadlock { .. })),
            _ => panic!(),
        };
        let mut bad = product.clone();
        bad.model.fairness.push(BTreeSet::from([999]));
        assert!(bad.analyze().is_err());
    }
}
#[test]
fn a14_selected_request_starves_despite_later_arrivals_and_completions() {
    let m = model(
        &[
            (0, 1, Event::Accept(7)),
            (1, 2, Event::Accept(8)),
            (2, 1, Event::Respond(8)),
        ],
        vec![BTreeSet::from([1]), BTreeSet::from([2])],
    );
    let Analysis::Starvation {
        prefix,
        cycle,
        request,
    } = m.analyze_response().unwrap()
    else {
        panic!("expected starvation")
    };
    assert_eq!(request, 7);
    m.check_starvation(&prefix, &cycle, request).unwrap();
    let mut bad = cycle.clone();
    bad[0].after = Monitor::Waiting;
    assert!(m.check_starvation(&prefix, &bad, request).is_err());
    assert!(m.check_starvation(&prefix, &[], request).is_err());
    assert!(m.check_starvation(&prefix, &cycle, 8).is_err());
    let mut ambiguous = m.clone();
    ambiguous.edges[1].event = Event::Accept(7);
    assert!(
        ambiguous
            .analyze_response()
            .unwrap_err()
            .contains("duplicate outstanding")
    );
}
#[test]
fn response_monitor_closed_finite_exit_and_cancellation() {
    let mut m = model(
        &[
            (0, 1, Event::Accept(7)),
            (1, 2, Event::Respond(7)),
            (2, 2, Event::Internal),
        ],
        vec![],
    );
    assert_eq!(m.analyze_response().unwrap(), Analysis::Closed);
    m.edges[1].event = Event::Internal;
    m.states[2].terminal = true;
    m.states[2].require_infinite = false;
    m.edges.pop();
    m.states[0].require_infinite = false;
    m.states[1].require_infinite = false;
    assert!(matches!(
        m.analyze_response().unwrap(),
        Analysis::MissingResponse { request: 7, .. }
    ));
    m.edges[1].event = Event::Cancel(7);
    assert!(m.analyze_response().is_err());
    m.allowed_cancellations.insert(7);
    assert_eq!(m.analyze_response().unwrap(), Analysis::Closed);
}
#[test]
fn a42_deadlock_precedes_fairness_and_idle_cannot_be_evidence() {
    let m = model(
        &[(0, 1, Event::Internal), (0, 0, Event::Internal)],
        vec![BTreeSet::new()],
    );
    assert!(matches!(
        m.analyze_response().unwrap(),
        Analysis::Deadlock { state: 1, .. }
    ));
    let p = TrustedMonitorProduct {
        model: m,
        accepting: BTreeSet::from([1]),
    };
    assert!(matches!(
        p.analyze().unwrap(),
        ProductAnalysis::Deadlock { state: 1, .. }
    )); /* Only the trusted model supplies transitions. A submitted artificial idle loop has no transition-evidence field. */
}
#[test]
fn fairness_continuation_each_reachable_branch_and_safety_before_filter() {
    let mut m = model(
        &[
            (0, 0, Event::Internal),
            (0, 1, Event::Internal),
            (1, 1, Event::Internal),
        ],
        vec![BTreeSet::from([0])],
    );
    assert!(matches!(
        m.analyze_response().unwrap(),
        Analysis::IncompatibleAssumptions { state: 1, .. }
    ));
    m.states[1].safe = false;
    assert!(matches!(
        m.analyze_response().unwrap(),
        Analysis::Safety { state: 1, .. }
    ));
}
fn tree(depth: usize, path: String) -> Partition {
    if depth == 2 {
        Partition::Leaf {
            id: path,
            property: json!(true),
        }
    } else {
        Partition::Split {
            site: format!("decision{depth}"),
            predicate: json!(["v", depth]),
            yes: Box::new(tree(depth + 1, format!("{path}1"))),
            no: Box::new(tree(depth + 1, format!("{path}0"))),
        }
    }
}
struct Runner;
impl Replay for Runner {
    fn replay(&self, input: &[u8]) -> Result<Vec<Outcome>> {
        if input.len() != 2 {
            return Err("input domain".into());
        }
        Ok(input
            .iter()
            .enumerate()
            .map(|(i, x)| Outcome {
                site: format!("decision{i}"),
                taken: *x != 0,
            })
            .collect())
    }
}
fn coverage() -> CoverageProblem {
    CoverageProblem::generate(
        binding(),
        Sequent {
            variables: vec![Sort::Bool, Sort::Bool],
            hypotheses: vec![],
            conclusion: json!(true),
        },
        tree(0, String::new()),
    )
    .unwrap()
}
fn coverage_body(p: &CoverageProblem) -> Value {
    let mut nodes = Vec::new();
    let mut roots = Vec::new();
    for (id, s) in p.problem().goals() {
        let d = json!(["Bool", "Bool"]);
        nodes.push(node(
            "eval",
            vec![],
            json!([]),
            d,
            json!(s.hypotheses),
            s.conclusion.clone(),
        ));
        roots.push(json!([id, nodes.len() - 1]));
    }
    json!({"nodes":nodes,"roots":roots})
}
#[test]
fn a08_path_proof_never_claims_four_executions() {
    let c = coverage();
    let body = coverage_body(&c);
    let r = c
        .verify(&binding(), &body, &Runner, &[vec![0, 0], vec![1, 1]])
        .unwrap();
    assert_eq!(r.executed_paths, 2);
    assert_eq!(r.additional_paths_proved, 2);
    assert!(r.missing_concrete_outcomes.is_empty());
    let mut bad = body;
    bad["roots"].as_array_mut().unwrap().pop();
    assert!(
        c.verify(&binding(), &bad, &Runner, &[vec![0, 0], vec![1, 1]])
            .is_err()
    );
}
#[test]
fn a09_branch_witness_still_required_despite_all_path_proofs() {
    let c = coverage();
    let body = coverage_body(&c);
    let r = c.verify(&binding(), &body, &Runner, &[vec![1, 1]]).unwrap();
    assert_eq!(r.missing_concrete_outcomes.len(), 2);
    assert!(r.missing_concrete_outcomes.iter().all(|o| !o.taken));
    assert!(
        c.verify(&binding(), &body, &Runner, &[vec![1, 1], vec![1, 1]])
            .is_err()
    );
}
#[test]
fn a04_budget_exhaustion_preserves_outstanding_goals() {
    let f = fixture();
    let p = fixture_problem(&f);
    let open = budget_exhausted(&p);
    assert_eq!(open.goals.len(), 3);
    assert!(open.reason.starts_with("unresolved"));
}
#[test]
fn a18_separation_does_not_discharge_lifetime() {
    let f = fixture();
    let sep = Sequent::decode(&f["goals"][0][1]).unwrap();
    let life = Sequent::decode(&json!([["Bool"], [], ["v", 0]])).unwrap();
    let m = MemoryObligations::generate(binding(), sep.clone(), life).unwrap();
    let mut b = f["body"].clone();
    b["nodes"].as_array_mut().unwrap().truncate(3);
    b["roots"] = json!([["memory.separation", 2]]);
    assert_eq!(
        m.check_separation(&binding(), &b).unwrap(),
        vec!["memory.lifetime"]
    );
    assert!(check(m.problem(), &binding(), &b).is_err());
}
#[test]
fn progress_generates_every_transition_and_rejects_empty_or_non_natural_rank() {
    let t = TransitionObligation {
        name: "advance".into(),
        relation: json!(true),
        successor_invariant: json!(true),
        rank_before: vec![json!(["v", 0])],
        rank_after: vec![json!(["n", "0"])],
        pulse: json!(true),
    };
    let mut s = TransitionSchema {
        variables: vec![Sort::Nat],
        assumptions: vec![],
        initial: json!(true),
        invariant: json!(true),
        terminal: json!(false),
        enabled: json!(true),
        safety: vec![json!(true)],
        transitions: vec![t.clone()],
    };
    let p = s.problem(binding()).unwrap();
    assert_eq!(p.goals().len(), 6);
    s.transitions[0].rank_after[0] = json!(["z", "0"]);
    assert!(s.problem(binding()).is_err());
    s.transitions[0] = t.clone();
    let mut second = t.clone();
    second.name = "other".into();
    second.rank_before.push(json!(["n", "0"]));
    second.rank_after.push(json!(["n", "0"]));
    s.transitions.push(second);
    assert!(s.problem(binding()).is_err());
    s.transitions.pop();
    s.transitions[0].rank_before.clear();
    assert!(s.problem(binding()).is_err());
    s.transitions.clear();
    assert!(s.problem(binding()).is_err());
}
#[test]
fn untrusted_derivation_bytes_roundtrip_and_duplicate_key_rejection() {
    let t = tempfile::tempdir().unwrap();
    let f = fixture();
    let problem = fixture_problem(&f);
    let path = t.path().join("derivation.json");
    std::fs::write(&path, serde_json::to_vec(&f["body"]).unwrap()).unwrap();
    check_bytes(&problem, &binding(), &std::fs::read(&path).unwrap()).unwrap();
    std::fs::write(&path, br#"{"nodes":[],"\u006eodes":[],"roots":[]}"#).unwrap();
    assert!(
        check_bytes(&problem, &binding(), &std::fs::read(&path).unwrap())
            .unwrap_err()
            .contains("duplicate")
    );
}
#[test]
fn progress_certificates_check_actual_descent_and_fixed_root_binding() {
    let mut schema = TransitionSchema {
        variables: vec![],
        assumptions: vec![],
        initial: json!(true),
        invariant: json!(true),
        terminal: json!(false),
        enabled: json!(true),
        safety: vec![json!(true)],
        transitions: vec![TransitionObligation {
            name: "tick".into(),
            relation: json!(true),
            successor_invariant: json!(true),
            rank_before: vec![json!(["n", "1"])],
            rank_after: vec![json!(["n", "0"])],
            pulse: json!(true),
        }],
    };
    let problem = schema.problem(binding()).unwrap();
    let body_for = |p: &TrustedProblem| {
        let nodes = p
            .goals()
            .iter()
            .map(|(_, s)| {
                node(
                    "eval",
                    vec![],
                    json!([]),
                    json!([]),
                    json!([]),
                    s.conclusion.clone(),
                )
            })
            .collect::<Vec<_>>();
        let roots = p
            .goals()
            .iter()
            .enumerate()
            .map(|(i, (id, _))| json!([id, i]))
            .collect::<Vec<_>>();
        json!({"nodes":nodes,"roots":roots})
    };
    let valid = body_for(&problem);
    check(&problem, &binding(), &valid).unwrap();
    schema.transitions[0].rank_before = vec![json!(["n", "0"])];
    let invalid = schema.problem(binding()).unwrap();
    let bad = body_for(&invalid);
    assert!(
        check(&invalid, &binding(), &bad)
            .unwrap_err()
            .contains("evaluation")
    );
    assert!(check(&problem, &binding(), &bad).is_err());
}
#[test]
fn linear_normalization_keeps_residual_terms_opaque_and_preserves_unit_gap() {
    let t = json!(["ite", true, ["z", "3"], ["z", "4"]]);
    let n = node(
        "lin",
        vec![],
        json!(["3"]),
        json!([]),
        json!([]),
        json!(["le", ["z", "0"], t]),
    );
    assert!(prove(vec![n], vec![0]).unwrap_err().contains("combination"));
    let n = node(
        "lin",
        vec![],
        json!(["3"]),
        json!([]),
        json!([]),
        json!(["le", ["z", "0"], ["add", ["z", "1"], ["z", "2"]]]),
    );
    prove(vec![n], vec![0]).unwrap();
    let n = node(
        "lin",
        vec![],
        json!(["0"]),
        json!([]),
        json!([]),
        json!(["lt", ["z", "0"], ["z", "0"]]),
    );
    assert!(prove(vec![n], vec![0]).is_err());
}
#[test]
fn arithmetic_atoms_do_not_alias_across_hypothesis_contexts() {
    let x = json!(["v", 0]);
    let d = json!(["Int"]);
    let h = json!([["le", ["z", "0"], x]]);
    let nodes = vec![
        node(
            "hyp",
            vec![],
            json!([0]),
            d.clone(),
            h.clone(),
            h[0].clone(),
        ),
        node(
            "lin",
            vec![0],
            json!(["2", "0"]),
            d.clone(),
            h.clone(),
            json!(["le", ["z", "0"], ["mul", ["z", "2"], x]]),
        ),
    ];
    prove(nodes.clone(), vec![1]).unwrap();
    let mut bad = nodes;
    bad[1][3][1] = json!([]);
    assert!(prove(bad, vec![1]).is_err());
}
#[test]
fn fresh_variable_cannot_escape_outer_hypotheses_or_existential_scope() {
    let h = json!([["eq", ["v", 0], ["z", "0"]]]);
    let body = json!(["eq", ["v", 1], ["z", "0"]]);
    let nodes = vec![
        node(
            "hyp",
            vec![],
            json!([0]),
            json!(["Int", "Nat"]),
            json!([["eq", ["v", 1], ["z", "0"]]]),
            body.clone(),
        ),
        node(
            "allI",
            vec![0],
            json!([]),
            json!(["Int"]),
            h,
            json!(["all", "Nat", body]),
        ),
    ];
    prove(nodes.clone(), vec![1]).unwrap();
    let mut bad = nodes;
    bad[0][3][1][0][1] = json!(["v", 0]);
    assert!(prove(bad, vec![1]).is_err());
    let invalid = Sequent {
        variables: vec![Sort::Word(7)],
        hypotheses: vec![],
        conclusion: json!(true),
    };
    assert!(TrustedProblem::new(binding(), vec![("bad".into(), invalid)]).is_err());
}
#[test]
fn finite_exit_violations_are_checked_before_fairness_filtering() {
    let mut m = model(&[(0, 1, Event::Accept(9))], vec![BTreeSet::new()]);
    m.states[1].terminal = true;
    m.states[1].require_infinite = false;
    assert!(matches!(
        m.analyze_response().unwrap(),
        Analysis::MissingResponse { request: 9, .. }
    ));
}
#[test]
fn unsupported_solver_and_untrusted_extra_fields_never_close_goal() {
    let f = fixture();
    let p = fixture_problem(&f);
    let mut b = f["body"].clone();
    b["solver"] = json!("sat-proof");
    assert!(check(&p, &binding(), &b).is_err());
    let mut b = f["body"].clone();
    b["nodes"][0][0] = json!("solver-says-valid");
    assert!(
        check(&p, &binding(), &b)
            .unwrap_err()
            .contains("unsupported inference")
    );
}
#[test]
fn functional_successors_regenerate_invariant_and_rank_under_nested_binders() {
    let invariant = json!(["all", "Int", ["eq", ["v", 1], ["n", "1"]]]);
    let mut s = FunctionalSystem {
        variables: vec![Sort::Nat],
        assumptions: vec![],
        initial: json!(["eq", ["v", 0], ["n", "1"]]),
        invariant,
        terminal: json!(["eq", ["v", 0], ["n", "0"]]),
        safety: vec![json!(true)],
        rank: vec![json!(["v", 0])],
        pulse: json!(true),
        transitions: vec![FunctionalTransition {
            name: "finish".into(),
            guard: json!(true),
            next: vec![json!(["n", "0"])],
        }],
    };
    let p = s.problem(binding()).unwrap();
    let step = &p
        .goals()
        .iter()
        .find(|(id, _)| id == "step.finish")
        .unwrap()
        .1
        .conclusion;
    assert_eq!(
        step[2],
        json!(["all", "Int", ["eq", ["n", "0"], ["n", "1"]]])
    );
    let rank = &p
        .goals()
        .iter()
        .find(|(id, _)| id == "pulse.finish")
        .unwrap()
        .1
        .conclusion;
    assert!(rank.to_string().contains("toZ"));
    s.transitions[0].next[0] = json!(["z", "0"]);
    assert!(s.problem(binding()).is_err());
}
