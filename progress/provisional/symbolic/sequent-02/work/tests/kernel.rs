use std::collections::BTreeSet;
use trame_checker_data::{Value, value};
use trame_symbolic_kernel::{coverage::*, systems::*, *};
fn fixture() -> Value {
    decode_compact(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/proof.trc"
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
    b["nodes"][0][1] = value!([0]);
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
        .push(value!(["eval", [], [], [[], [], true]]));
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
        assert!(decode_compact(b).is_err());
    }
    for t in [
        value!(["n", "-1"]),
        value!(["z", "-0"]),
        value!(["z", "01"]),
        value!(["word", 8, "256"]),
        value!(["all", "Int", ["v", 0]]),
        value!(["v", 0]),
        value!(["add", ["n", "0"], ["z", "1"]]),
    ] {
        assert!(
            Sequent::decode(&value!([[], [], ["eq", t, t]])).is_err(),
            "{t}"
        );
    }
}
fn scalar(s: &str) -> Value {
    value!(["z", s])
}
fn node(rule: &str, refs: Vec<usize>, args: Value, d: Value, h: Value, b: Value) -> Value {
    value!([rule, refs, args, [d, h, b]])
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
        .map(|(i, r)| value!([format!("goal.{i}"), r]))
        .collect::<Vec<_>>();
    check(&p, &binding(), &value!({"nodes":nodes,"roots":roots}))
}
#[test]
fn logic_rules_and_context_mutations() {
    let t = value!(true);
    let and = value!(["and", true, true]);
    let imp = value!(["imp", true, true]);
    let nodes = vec![
        node(
            "hyp",
            vec![],
            value!([0]),
            value!([]),
            value!([true]),
            t.clone(),
        ),
        node("impI", vec![0], value!([]), value!([]), value!([]), imp),
        node(
            "eval",
            vec![],
            value!([]),
            value!([]),
            value!([]),
            t.clone(),
        ),
        node(
            "impE",
            vec![1, 2],
            value!([]),
            value!([]),
            value!([]),
            t.clone(),
        ),
        node(
            "andI",
            vec![2, 3],
            value!([]),
            value!([]),
            value!([]),
            and.clone(),
        ),
        node(
            "andL",
            vec![4],
            value!([]),
            value!([]),
            value!([]),
            t.clone(),
        ),
        node(
            "andR",
            vec![4],
            value!([]),
            value!([]),
            value!([]),
            t.clone(),
        ),
        node(
            "orL",
            vec![5],
            value!([]),
            value!([]),
            value!([]),
            value!(["or", true, false]),
        ),
        node(
            "orR",
            vec![6],
            value!([]),
            value!([]),
            value!([]),
            value!(["or", false, true]),
        ),
        node(
            "weak",
            vec![2],
            value!([]),
            value!([]),
            value!([false]),
            t.clone(),
        ),
        node(
            "lift",
            vec![9],
            value!([]),
            value!(["Int"]),
            value!([false]),
            t.clone(),
        ),
        node(
            "hyp",
            vec![],
            value!([0]),
            value!([]),
            value!([false]),
            value!(false),
        ),
        node(
            "absurd",
            vec![11],
            value!([]),
            value!([]),
            value!([false]),
            and,
        ),
    ];
    prove(nodes.clone(), vec![7, 8, 10, 12]).unwrap();
    let mut bad = nodes;
    bad[10][3][1] = value!([true]);
    assert!(prove(bad, vec![7, 8, 10, 12]).is_err());
}
#[test]
fn disjunction_elimination_checks_both_local_contexts() {
    let nodes = vec![
        node(
            "eval",
            vec![],
            value!([]),
            value!([]),
            value!([]),
            value!(["or", true, false]),
        ),
        node(
            "hyp",
            vec![],
            value!([0]),
            value!([]),
            value!([true]),
            value!(true),
        ),
        node(
            "eval",
            vec![],
            value!([]),
            value!([]),
            value!([false]),
            value!(true),
        ),
        node(
            "orE",
            vec![0, 1, 2],
            value!([]),
            value!([]),
            value!([]),
            value!(true),
        ),
    ];
    prove(nodes.clone(), vec![3]).unwrap();
    let mut bad = nodes;
    bad[2][3][1] = value!([]);
    assert!(prove(bad, vec![3]).is_err());
}
#[test]
fn binder_capture_and_quantifier_rules() {
    assert_eq!(
        lift(&value!(["all", "Int", ["eq", ["v", 0], ["v", 1]]])),
        value!(["all", "Int", ["eq", ["v", 0], ["v", 2]]])
    );
    assert_eq!(
        open(
            &value!(["all", "Int", ["eq", ["v", 1], ["v", 2]]]),
            &value!(["v", 0])
        ),
        value!(["all", "Int", ["eq", ["v", 1], ["v", 1]]])
    );
    let body = value!(["eq", ["v", 0], ["v", 0]]);
    let all = value!(["all", "Int", body]);
    let some = value!(["some", "Int", body]);
    let eq = value!(["eq", ["z", "7"], ["z", "7"]]);
    let nodes = vec![
        node(
            "refl",
            vec![],
            value!([]),
            value!(["Int"]),
            value!([]),
            body,
        ),
        node("allI", vec![0], value!([]), value!([]), value!([]), all),
        node(
            "allE",
            vec![1],
            value!([scalar("7")]),
            value!([]),
            value!([]),
            eq.clone(),
        ),
        node(
            "someI",
            vec![2],
            value!([scalar("7")]),
            value!([]),
            value!([]),
            some,
        ),
        node(
            "eval",
            vec![],
            value!([]),
            value!(["Int"]),
            value!([["eq", ["v", 0], ["v", 0]]]),
            value!(true),
        ),
        node(
            "someE",
            vec![3, 4],
            value!([]),
            value!([]),
            value!([]),
            value!(true),
        ),
    ];
    prove(nodes.clone(), vec![5]).unwrap();
    let mut bad = nodes;
    bad[4][3][1] = value!([]);
    assert!(prove(bad, vec![5]).is_err());
}
#[test]
fn equality_substitution_projection_and_selection() {
    let seven = scalar("7");
    let eq = value!(["eq", seven, seven]);
    let f = value!(["le", ["v", 0], ["z", "8"]]);
    let nodes = vec![
        node("refl", vec![], value!([]), value!([]), value!([]), eq),
        node(
            "eval",
            vec![],
            value!([]),
            value!([]),
            value!([]),
            value!(["le", seven, ["z", "8"]]),
        ),
        node(
            "subst",
            vec![0, 1],
            value!([f]),
            value!([]),
            value!([]),
            value!(["le", seven, ["z", "8"]]),
        ),
        node(
            "proj",
            vec![],
            value!([]),
            value!([]),
            value!([]),
            value!(["eq", ["get", ["tuple", true, seven], 1], seven]),
        ),
        node(
            "eval",
            vec![],
            value!([]),
            value!([]),
            value!([]),
            value!(true),
        ),
        node(
            "branch",
            vec![4],
            value!([]),
            value!([]),
            value!([]),
            value!(["eq", ["ite", true, seven, ["z", "9"]], seven]),
        ),
    ];
    prove(nodes.clone(), vec![2, 3, 5]).unwrap();
    let mut bad = nodes;
    bad[5][3][2][2] = scalar("9");
    assert!(prove(bad, vec![2, 3, 5]).is_err());
}
#[test]
fn map_lookup_both_cases() {
    let m = value!(["v", 0]);
    let k = scalar("1");
    let j = scalar("2");
    let d = value!([["Map", "Int", "Int"]]);
    let nodes = vec![
        node(
            "eval",
            vec![],
            value!([]),
            d.clone(),
            value!([]),
            value!(["eq", k, k]),
        ),
        node(
            "lookup",
            vec![0],
            value!([]),
            d.clone(),
            value!([]),
            value!(["eq", ["read", ["put", m, k, ["z", "5"]], k], ["z", "5"]]),
        ),
        node(
            "eval",
            vec![],
            value!([]),
            d.clone(),
            value!([]),
            value!(["imp", ["eq", k, j], false]),
        ),
        node(
            "lookup",
            vec![2],
            value!([]),
            d,
            value!([]),
            value!(["eq", ["read", ["put", m, k, ["z", "5"]], j], ["read", m, j]]),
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
        let w = value!(["word", 8, i.to_string()]);
        nodes.push(node(
            "refl",
            vec![],
            value!([]),
            value!([]),
            value!([]),
            value!(["eq", w, w]),
        ));
    }
    nodes.push(node(
        "enum",
        (0..256).collect(),
        value!([]),
        value!([]),
        value!([]),
        value!(["all", ["Word", 8], ["eq", ["v", 0], ["v", 0]]]),
    ));
    prove(nodes.clone(), vec![256]).unwrap();
    let mut bad = nodes.clone();
    bad[256][1].as_array_mut().unwrap().pop();
    assert!(prove(bad, vec![256]).is_err());
    let mut bad = nodes;
    bad[256][1][255] = value!(0);
    assert!(prove(bad, vec![256]).is_err());
}
#[test]
fn closed_words_tuples_and_unbounded_arithmetic() {
    for b in [
        value!([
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
        value!(["eq", ["sint", ["word", 8, "255"]], ["z", "-1"]]),
        value!(["eq", ["get", ["tuple", ["z", "1"], true], 1], true]),
        value!([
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
            vec![node("eval", vec![], value!([]), value!([]), value!([]), b)],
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
            property: value!(true),
        }
    } else {
        Partition::Split {
            site: format!("decision{depth}"),
            predicate: value!(["v", depth]),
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
            conclusion: value!(true),
        },
        tree(0, String::new()),
    )
    .unwrap()
}
fn coverage_body(p: &CoverageProblem) -> Value {
    let mut nodes = Vec::new();
    let mut roots = Vec::new();
    for (id, s) in p.problem().goals() {
        let d = value!(["Bool", "Bool"]);
        nodes.push(node(
            "eval",
            vec![],
            value!([]),
            d,
            value!(s.hypotheses),
            s.conclusion.clone(),
        ));
        roots.push(value!([id, nodes.len() - 1]));
    }
    value!({"nodes":nodes,"roots":roots})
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
    let life = Sequent::decode(&value!([["Bool"], [], ["v", 0]])).unwrap();
    let m = MemoryObligations::generate(binding(), sep.clone(), life).unwrap();
    let mut b = f["body"].clone();
    b["nodes"].as_array_mut().unwrap().truncate(3);
    b["roots"] = value!([["memory.separation", 2]]);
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
        relation: value!(true),
        successor_invariant: value!(true),
        rank_before: vec![value!(["v", 0])],
        rank_after: vec![value!(["n", "0"])],
        pulse: value!(true),
    };
    let mut s = TransitionSchema {
        variables: vec![Sort::Nat],
        assumptions: vec![],
        initial: value!(true),
        invariant: value!(true),
        terminal: value!(false),
        enabled: value!(true),
        safety: vec![value!(true)],
        transitions: vec![t.clone()],
    };
    let p = s.problem(binding()).unwrap();
    assert_eq!(p.goals().len(), 6);
    s.transitions[0].rank_after[0] = value!(["z", "0"]);
    assert!(s.problem(binding()).is_err());
    s.transitions[0] = t.clone();
    let mut second = t.clone();
    second.name = "other".into();
    second.rank_before.push(value!(["n", "0"]));
    second.rank_after.push(value!(["n", "0"]));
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
    let path = t.path().join("derivation.trc");
    std::fs::write(&path, trame_checker_data::to_vec(&f["body"]).unwrap()).unwrap();
    check_bytes(&problem, &binding(), &std::fs::read(&path).unwrap()).unwrap();
    std::fs::write(&path, br"!1 (nodes [] '\u{6e}odes' [] roots [])").unwrap();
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
        initial: value!(true),
        invariant: value!(true),
        terminal: value!(false),
        enabled: value!(true),
        safety: vec![value!(true)],
        transitions: vec![TransitionObligation {
            name: "tick".into(),
            relation: value!(true),
            successor_invariant: value!(true),
            rank_before: vec![value!(["n", "1"])],
            rank_after: vec![value!(["n", "0"])],
            pulse: value!(true),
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
                    value!([]),
                    value!([]),
                    value!([]),
                    s.conclusion.clone(),
                )
            })
            .collect::<Vec<_>>();
        let roots = p
            .goals()
            .iter()
            .enumerate()
            .map(|(i, (id, _))| value!([id, i]))
            .collect::<Vec<_>>();
        value!({"nodes":nodes,"roots":roots})
    };
    let valid = body_for(&problem);
    check(&problem, &binding(), &valid).unwrap();
    schema.transitions[0].rank_before = vec![value!(["n", "0"])];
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
    let t = value!(["ite", true, ["z", "3"], ["z", "4"]]);
    let n = node(
        "lin",
        vec![],
        value!(["3"]),
        value!([]),
        value!([]),
        value!(["le", ["z", "0"], t]),
    );
    assert!(prove(vec![n], vec![0]).unwrap_err().contains("combination"));
    let n = node(
        "lin",
        vec![],
        value!(["3"]),
        value!([]),
        value!([]),
        value!(["le", ["z", "0"], ["add", ["z", "1"], ["z", "2"]]]),
    );
    prove(vec![n], vec![0]).unwrap();
    let n = node(
        "lin",
        vec![],
        value!(["0"]),
        value!([]),
        value!([]),
        value!(["lt", ["z", "0"], ["z", "0"]]),
    );
    assert!(prove(vec![n], vec![0]).is_err());
}
#[test]
fn arithmetic_atoms_do_not_alias_across_hypothesis_contexts() {
    let x = value!(["v", 0]);
    let d = value!(["Int"]);
    let h = value!([["le", ["z", "0"], x]]);
    let nodes = vec![
        node(
            "hyp",
            vec![],
            value!([0]),
            d.clone(),
            h.clone(),
            h[0].clone(),
        ),
        node(
            "lin",
            vec![0],
            value!(["2", "0"]),
            d.clone(),
            h.clone(),
            value!(["le", ["z", "0"], ["mul", ["z", "2"], x]]),
        ),
    ];
    prove(nodes.clone(), vec![1]).unwrap();
    let mut bad = nodes;
    bad[1][3][1] = value!([]);
    assert!(prove(bad, vec![1]).is_err());
}
#[test]
fn fresh_variable_cannot_escape_outer_hypotheses_or_existential_scope() {
    let h = value!([["eq", ["v", 0], ["z", "0"]]]);
    let body = value!(["eq", ["v", 1], ["z", "0"]]);
    let nodes = vec![
        node(
            "hyp",
            vec![],
            value!([0]),
            value!(["Int", "Nat"]),
            value!([["eq", ["v", 1], ["z", "0"]]]),
            body.clone(),
        ),
        node(
            "allI",
            vec![0],
            value!([]),
            value!(["Int"]),
            h,
            value!(["all", "Nat", body]),
        ),
    ];
    prove(nodes.clone(), vec![1]).unwrap();
    let mut bad = nodes;
    bad[0][3][1][0][1] = value!(["v", 0]);
    assert!(prove(bad, vec![1]).is_err());
    let invalid = Sequent {
        variables: vec![Sort::Word(7)],
        hypotheses: vec![],
        conclusion: value!(true),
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
    b["solver"] = value!("sat-proof");
    assert!(check(&p, &binding(), &b).is_err());
    let mut b = f["body"].clone();
    b["nodes"][0][0] = value!("solver-says-valid");
    assert!(
        check(&p, &binding(), &b)
            .unwrap_err()
            .contains("unsupported inference")
    );
}
#[test]
fn functional_successors_regenerate_invariant_and_rank_under_nested_binders() {
    let invariant = value!(["all", "Int", ["eq", ["v", 1], ["n", "1"]]]);
    let mut s = FunctionalSystem {
        variables: vec![Sort::Nat],
        assumptions: vec![],
        initial: value!(["eq", ["v", 0], ["n", "1"]]),
        invariant,
        terminal: value!(["eq", ["v", 0], ["n", "0"]]),
        safety: vec![value!(true)],
        rank: vec![value!(["v", 0])],
        pulse: value!(true),
        transitions: vec![FunctionalTransition {
            name: "finish".into(),
            guard: value!(true),
            next: vec![value!(["n", "0"])],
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
        value!(["all", "Int", ["eq", ["n", "0"], ["n", "1"]]])
    );
    let rank = &p
        .goals()
        .iter()
        .find(|(id, _)| id == "pulse.finish")
        .unwrap()
        .1
        .conclusion;
    assert!(rank.to_string().contains("toZ"));
    s.transitions[0].next[0] = value!(["z", "0"]);
    assert!(s.problem(binding()).is_err());
}

#[test]
fn compact_hostile_shapes_versions_and_legacy_never_receive_credit() {
    let f = fixture();
    let p = fixture_problem(&f);
    for raw in [
        br"!1 (nodes [] '\u{6e}odes' [] roots [])".as_slice(),
        b"!1 (nodes [] roots [] extra ~)",
        b"!1 [nodes [] roots []]",
        b"!1 (nodes (0 [eval [] [] [[] [] +]]) roots [])",
        b"!1 (nodes [] roots [()])",
        b"!1 (nodes [] roots []) ()",
        b"!2 (nodes [] roots [])",
        b"!s1 (nodes [] roots [])",
        b"!w1 (nodes [] roots [])",
        b"!u1\nret 0 0 0\n",
        br#"{"nodes":[],"roots":[]}"#,
        b"!1 (nodes [], roots [])",
        b"!1 (nodes [] roots [18446744073709551616])",
        br"!1 (nodes [] roots ['\u{d800}'])",
        b"\xef\xbb\xbf!1 (nodes [] roots [])",
        b"!1 (nodes [] roots ['\xff'])",
    ] {
        assert!(check_bytes(&p, &binding(), raw).is_err(), "{raw:?}");
    }
    let raw = trame_checker_data::to_vec(&f["body"]).unwrap();
    check_bytes(&p, &binding(), &raw).unwrap();
    let spelling = String::from_utf8(raw.clone())
        .unwrap()
        .replacen("nodes", "'\\u{6e}odes'", 1);
    check_bytes(&p, &binding(), spelling.as_bytes()).unwrap();
    // Equivalent decoding never makes separately submitted bytes identical dependencies.
    let old = TrustedProblem::new(vec![raw], p.goals().to_vec()).unwrap();
    assert!(
        check(&old, &[spelling.into_bytes()], &f["body"])
            .unwrap_err()
            .contains("stale")
    );
}

#[test]
fn compact_resource_bounds_leave_all_generated_goals_unresolved() {
    let f = fixture();
    let p = fixture_problem(&f);
    for raw in [
        format!("!1 {}0{}", "[".repeat(129), "]".repeat(129)).into_bytes(),
        vec![b' '; 4 * 1024 * 1024 + 1],
    ] {
        let error = check_bytes(&p, &binding(), &raw).unwrap_err();
        assert!(error.contains("unsupported"), "{error}");
        let diagnostic = decode_compact(&diagnose_bytes(&p, &binding(), &raw).unwrap()).unwrap();
        assert_eq!(diagnostic["status"], "unresolved");
        assert_eq!(
            diagnostic["outstanding"].as_array().unwrap().len(),
            p.goals().len()
        );
    }
    let deep = format!("!1 {}0{}", "[".repeat(128), "]".repeat(128));
    assert!(decode_compact(deep.as_bytes()).is_ok());
    let mut body = f["body"].clone();
    body["nodes"] = Value::Array(vec![value!([]); 100_001]);
    assert_eq!(
        check(&p, &binding(), &body).unwrap_err(),
        "unsupported proof size"
    );
    let raw = trame_checker_data::to_vec(&f["body"]).unwrap();
    let diagnostic = diagnose_bytes(&p, &binding(), &raw).unwrap();
    assert!(diagnostic.starts_with(b"!1 "));
    assert_eq!(decode_compact(&diagnostic).unwrap()["status"], "checked");
    let bad = diagnose_bytes(&p, &binding(), br#"{"nodes":[],"roots":[]}"#).unwrap();
    assert_eq!(decode_compact(&bad).unwrap()["status"], "reject");
}

#[test]
fn actual_functional_successors_close_invariant_enabled_and_progress_roots() {
    // One active state (word 0) responds by moving to terminal word 1.
    // All other words are admitted terminal states; no transition from them is enabled.
    let zero = value!(["eq", ["v", 0], ["word", 8, "0"]]);
    let mut system = FunctionalSystem {
        variables: vec![Sort::Word(8)],
        assumptions: vec![],
        initial: zero.clone(),
        invariant: value!(true),
        terminal: value!(["imp", zero.clone(), false]),
        safety: vec![value!(true)],
        rank: vec![value!(["ite", zero, ["n", "1"], ["n", "0"]])],
        pulse: value!(true),
        transitions: vec![FunctionalTransition {
            name: "respond".into(),
            guard: value!(true),
            next: vec![value!(["word", 8, "1"])],
        }],
    };
    let p = system.problem(binding()).unwrap();
    assert_eq!(p.goals().len(), 6);
    let mut nodes = Vec::new();
    let mut roots = Vec::new();
    for (id, goal) in p.goals() {
        let mut premises = Vec::new();
        for i in 0..256 {
            premises.push(nodes.len());
            nodes.push(node(
                "eval",
                vec![],
                value!([]),
                value!([]),
                value!([]),
                open(&goal.conclusion, &value!(["word", 8, i.to_string()])),
            ));
        }
        let theorem = value!(["all", ["Word", 8], goal.conclusion]);
        let enumeration = nodes.len();
        nodes.push(node(
            "enum",
            premises,
            value!([]),
            value!([]),
            value!([]),
            theorem.clone(),
        ));
        let lifted = nodes.len();
        nodes.push(node(
            "lift",
            vec![enumeration],
            value!([]),
            value!([["Word", 8]]),
            value!([]),
            theorem,
        ));
        let root = nodes.len();
        nodes.push(node(
            "allE",
            vec![lifted],
            value!([["v", 0]]),
            value!([["Word", 8]]),
            value!([]),
            goal.conclusion.clone(),
        ));
        roots.push(value!([id, root]));
    }
    let body = value!({"nodes":nodes, "roots":roots});
    let bytes = trame_checker_data::to_vec(&body).unwrap();
    check_bytes(&p, &binding(), &bytes).unwrap();
    // Keeping the request active forever changes the generated successor rank.
    system.transitions[0].next[0] = value!(["word", 8, "0"]);
    let stalled = system.problem(binding()).unwrap();
    assert!(
        check_bytes(&stalled, &binding(), &bytes)
            .unwrap_err()
            .contains("goal mismatch")
    );
    // A changed terminal policy cannot reuse these enabled-choice roots either.
    system.terminal = value!(false);
    let changed = system.problem(binding()).unwrap();
    assert!(check_bytes(&changed, &binding(), &bytes).is_err());
}

#[test]
fn memory_full_roots_require_independent_lifetime_evidence() {
    let f = fixture();
    let sep = Sequent::decode(&f["goals"][0][1]).unwrap();
    // Explicit approved liveness assumption is a distinct checker-generated context.
    let life = Sequent::decode(&value!([["Bool"], [["v", 0]], ["v", 0]])).unwrap();
    let memory = MemoryObligations::generate(binding(), sep, life).unwrap();
    let mut b = f["body"].clone();
    b["nodes"].as_array_mut().unwrap().truncate(3);
    b["nodes"].as_array_mut().unwrap().push(node(
        "hyp",
        vec![],
        value!([0]),
        value!(["Bool"]),
        value!([["v", 0]]),
        value!(["v", 0]),
    ));
    b["roots"] = value!([["memory.separation", 2], ["memory.lifetime", 3]]);
    check(memory.problem(), &binding(), &b).unwrap();
    let mut forged = b.clone();
    forged["roots"][1][1] = value!(2);
    assert!(check(memory.problem(), &binding(), &forged).is_err());
    b["nodes"][3][3][1] = value!([]);
    assert!(check(memory.problem(), &binding(), &b).is_err());
}

#[test]
fn exact_arithmetic_budget_exhaustion_cannot_prove_impossibility() {
    let f = fixture();
    let p = fixture_problem(&f);
    let oversized = value!(["z", "9".repeat(4097)]);
    let bad = Sequent::decode(&value!([[], [], ["eq", oversized, oversized]])).unwrap_err();
    assert!(bad.contains("unsupported integer literal size"));
    // A compact term with bounded literal size can still multiply beyond the evaluator budget.
    let mut huge = value!(["z", "9".repeat(4096)]);
    for _ in 0..5 {
        huge = value!(["mul", huge, ["z", "9".repeat(4096)]]);
    }
    let formula = value!(["eq", ["add", huge, ["z", "0"]], ["z", "0"]]);
    let goal = Sequent::decode(&value!([[], [], formula.clone()])).unwrap();
    let bounded_problem = TrustedProblem::new(binding(), vec![("magnitude".into(), goal)]).unwrap();
    let body = value!({"nodes":[["eval", [], [], [[], [], formula]]], "roots":[["magnitude", 0]]});
    let bytes = trame_checker_data::to_vec(&body).unwrap();
    let report =
        decode_compact(&diagnose_bytes(&bounded_problem, &binding(), &bytes).unwrap()).unwrap();
    assert_eq!(report["status"], "unresolved");
    assert!(
        report["detail"]
            .as_str()
            .unwrap()
            .contains("arithmetic magnitude")
    );
    assert_eq!(budget_exhausted(&p).goals.len(), 3);
}
