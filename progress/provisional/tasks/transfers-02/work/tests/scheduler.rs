use std::collections::BTreeSet;
use trame_tasks_provisional::scheduler::*;

fn program(tasks: Vec<Vec<Instruction>>, channels: Vec<Channel>) -> Program {
    Program {
        tasks,
        channels,
        fairness: vec![],
        require_infinite: false,
        site_fairness: vec![],
    }
}

#[test]
fn a42_two_waiters_produce_real_deadlock_without_idle_escape() {
    let p = program(
        vec![
            vec![
                Instruction::Take {
                    channel: 1,
                    next: 1,
                },
                Instruction::Post {
                    channel: 0,
                    next: 2,
                },
                Instruction::End,
            ],
            vec![
                Instruction::Take {
                    channel: 0,
                    next: 1,
                },
                Instruction::Post {
                    channel: 1,
                    next: 2,
                },
                Instruction::End,
            ],
        ],
        vec![
            Channel {
                sender: Some(0),
                receiver: 1,
            },
            Channel {
                sender: Some(1),
                receiver: 0,
            },
        ],
    );
    let g = p.generate().unwrap();
    assert!(g.model().edges.is_empty());
    assert_eq!(g.configurations()[0].pcs, vec![Some(0), Some(0)]);
    assert!(matches!(g.analyze().unwrap(),Analysis::Deadlock{state:0,prefix} if prefix.is_empty()));
    let mut fair = p;
    fair.fairness = vec![
        BTreeSet::from([Choice::Task(0)]),
        BTreeSet::from([Choice::Task(1)]),
    ];
    assert!(matches!(
        fair.generate().unwrap().analyze().unwrap(),
        Analysis::Deadlock { .. }
    ));
}

#[test]
fn a14_safe_infinite_work_still_starves_selected_request_with_replayable_lasso() {
    let mut p = program(
        vec![vec![
            Instruction::Accept {
                request: 77,
                next: 1,
            },
            Instruction::Work(1),
        ]],
        vec![],
    );
    p.require_infinite = true;
    p.fairness = vec![BTreeSet::from([Choice::Task(0)])];
    let g = p.generate().unwrap();
    let Analysis::Starvation {
        request,
        prefix,
        cycle,
    } = g.analyze().unwrap()
    else {
        panic!("expected starvation");
    };
    assert_eq!(request, 77);
    assert!(!cycle.is_empty());
    g.model()
        .check_starvation(&prefix, &cycle, request)
        .unwrap();
    let mut forged = cycle.clone();
    forged[0].edge = usize::MAX;
    assert!(
        g.model()
            .check_starvation(&prefix, &forged, request)
            .is_err()
    );
}

#[test]
fn required_response_at_finite_exit_and_duplicate_identity_are_not_hidden() {
    let p = program(
        vec![vec![
            Instruction::Accept {
                request: 1,
                next: 1,
            },
            Instruction::End,
        ]],
        vec![],
    );
    assert!(matches!(
        p.generate().unwrap().analyze().unwrap(),
        Analysis::MissingResponse { request: 1, .. }
    ));
    let p = program(
        vec![vec![Instruction::Accept {
            request: 1,
            next: 0,
        }]],
        vec![],
    );
    assert!(p.generate().unwrap().analyze().is_err());
}

#[test]
fn every_interleaving_and_external_wait_is_enumerated() {
    let p = program(
        vec![
            vec![
                Instruction::Post {
                    channel: 0,
                    next: 1,
                },
                Instruction::End,
            ],
            vec![
                Instruction::Take {
                    channel: 0,
                    next: 1,
                },
                Instruction::End,
            ],
        ],
        vec![Channel {
            sender: Some(0),
            receiver: 1,
        }],
    );
    let g = p.generate().unwrap();
    assert!(g.configurations().len() > 4);
    assert_eq!(g.analyze().unwrap(), Analysis::Closed);
    let external = program(
        vec![vec![
            Instruction::Take {
                channel: 0,
                next: 1,
            },
            Instruction::End,
        ]],
        vec![Channel {
            sender: None,
            receiver: 0,
        }],
    );
    let g = external.generate().unwrap();
    assert_eq!(g.choices()[0], Choice::ExternalPublication(0));
    assert_eq!(g.analyze().unwrap(), Analysis::Closed);
}

#[test]
fn lost_endpoint_and_repeated_post_are_safety_failures() {
    let p = program(
        vec![
            vec![Instruction::End],
            vec![
                Instruction::Take {
                    channel: 0,
                    next: 1,
                },
                Instruction::End,
            ],
        ],
        vec![Channel {
            sender: Some(0),
            receiver: 1,
        }],
    );
    assert!(matches!(
        p.generate().unwrap().analyze().unwrap(),
        Analysis::Safety { .. }
    ));
    let p = program(
        vec![
            vec![Instruction::Post {
                channel: 0,
                next: 0,
            }],
            vec![Instruction::Take {
                channel: 0,
                next: 0,
            }],
        ],
        vec![Channel {
            sender: Some(0),
            receiver: 1,
        }],
    );
    assert!(matches!(
        p.generate().unwrap().analyze().unwrap(),
        Analysis::Safety { .. }
    ));
}

#[test]
fn fairness_cannot_discard_reachable_abandoned_branch() {
    let mut p = program(
        vec![vec![
            Instruction::Choose(vec![1, 2]),
            Instruction::Work(1),
            Instruction::Work(2),
        ]],
        vec![],
    );
    p.require_infinite = true;
    // A task recurrence permits both concrete work loops: ordinary fairness is realizable.
    p.fairness = vec![BTreeSet::from([Choice::Task(0)])];
    assert_eq!(p.generate().unwrap().analyze().unwrap(), Analysis::Closed);
    // PC 1 has a fair loop, but the reachable abandoned PC 2 cannot reach it.
    p.site_fairness = vec![BTreeSet::from([Recurrence {
        choice: Choice::Task(0),
        pc: Some(1),
    }])];
    let g = p.generate().unwrap();
    let Analysis::IncompatibleAssumptions { state, prefix } = g.analyze().unwrap() else {
        panic!("expected incompatible assumptions");
    };
    assert_eq!(g.configurations()[state].pcs, vec![Some(2)]);
    assert_eq!(prefix.len(), 1);
}

#[test]
fn malformed_unreachable_instruction_rejected_and_budget_is_unresolved() {
    let p = program(
        vec![vec![Instruction::Work(0), Instruction::Work(99)]],
        vec![],
    );
    assert!(p.generate().is_err());
    let p = program(
        vec![vec![Instruction::Work(1), Instruction::End]; 9],
        vec![],
    );
    let Err(e) = p.generate() else {
        panic!("expected budget exhaustion");
    };
    assert!(format!("{e:?}").contains("unresolved"));
}

#[test]
fn nonterminating_request_cannot_be_vacuously_closed_by_false_infinite_flag() {
    let mut p = program(
        vec![vec![
            Instruction::Accept {
                request: 9,
                next: 1,
            },
            Instruction::Work(1),
        ]],
        vec![],
    );
    p.fairness = vec![BTreeSet::new()];
    assert!(!p.require_infinite);
    assert!(matches!(
        p.generate().unwrap().analyze().unwrap(),
        Analysis::IncompatibleAssumptions { .. }
    ));
}

#[test]
fn later_response_cannot_discharge_selected_earlier_request() {
    let mut p = program(
        vec![vec![
            Instruction::Accept {
                request: 77,
                next: 1,
            },
            Instruction::Accept {
                request: 88,
                next: 2,
            },
            Instruction::Respond {
                request: 88,
                next: 3,
            },
            Instruction::Work(3),
        ]],
        vec![],
    );
    let g = p.generate().unwrap();
    let Analysis::Starvation {
        request,
        prefix,
        cycle,
    } = g.analyze().unwrap()
    else {
        panic!("expected earlier outstanding request");
    };
    assert_eq!(request, 77);
    g.model()
        .check_starvation(&prefix, &cycle, request)
        .unwrap();
    assert!(g.model().check_starvation(&prefix, &cycle, 88).is_err());

    p.tasks[0][3] = Instruction::Respond {
        request: 77,
        next: 4,
    };
    p.tasks[0].push(Instruction::End);
    assert_eq!(p.generate().unwrap().analyze().unwrap(), Analysis::Closed);
}

#[test]
fn unreachable_wrong_owner_and_nonexistent_fairness_are_rejected() {
    let mut p = program(
        vec![vec![
            Instruction::Work(0),
            Instruction::Post {
                channel: 0,
                next: 0,
            },
        ]],
        vec![Channel {
            sender: None,
            receiver: 0,
        }],
    );
    assert!(p.generate().is_err());
    p.tasks[0].pop();
    p.site_fairness = vec![BTreeSet::from([Recurrence {
        choice: Choice::ExternalPublication(0),
        pc: Some(0),
    }])];
    assert!(p.generate().is_err());
    p.site_fairness.clear();
    p.fairness = vec![BTreeSet::from([Choice::Task(1)])];
    assert!(p.generate().is_err());
    p.fairness.clear();
    assert_eq!(p.generate().unwrap().analyze().unwrap(), Analysis::Closed);
}
