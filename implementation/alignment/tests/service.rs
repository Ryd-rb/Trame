mod support;
use support::*;
use trame_alignment::{Decision, Issue, intent::SortTerms, preserve_sort, screen};
use trame_intake::{Disposition, Stop};
use trame_jobs::Role as Actor;
use trame_platform::{Broker, Role};
use trame_wire::compact::value;
use trame_wire::{Kind, parse_record};

fn blocked(f: &Fixture) -> Issue {
    f.decide().err().expect("must not align")
}

#[test]
fn different_terms_exhaustively_equal_signed_and_idempotent() {
    let f = Fixture::new(TEXT);
    f.ordinary();
    let ok = f.decide().unwrap();
    assert_eq!(ok.comparison().checked, 65536);
    assert_eq!(ok.comparison().status, "agreement");
    assert_ne!(ok.contract().raw_bytes(), ok.independent().raw_bytes());
    assert_eq!(ok.alignment(), f.decide().unwrap().alignment());
    let reopened = Broker::open(f.dir.path().join("service.db"), [67; 32]).unwrap();
    let same = reopened.resume("test-run").unwrap();
    assert_eq!(
        f.authority
            .decide(&same, &f.frozen, None, &f.report, &f.signature())
            .unwrap()
            .alignment(),
        ok.alignment()
    );
    let builder = ok.builder().unwrap();
    let s = builder.snapshot().unwrap();
    assert_eq!(s.get("contract").unwrap(), ok.contract().raw_bytes());
    assert_eq!(s.references().count(), 4);
    for slot in [
        "objective",
        "history",
        "independent",
        "author-reply",
        "job.critic.completion",
        "alignment",
    ] {
        assert!(
            builder
                .read_verified(&f.run.binding(slot).unwrap())
                .is_err()
        );
    }
    assert!(builder.put_once("contract", b"new").is_err());
    let other = f
        .broker
        .reserve("different", "new", trame_platform::Mode::Ordinary, 1)
        .unwrap();
    assert!(f.authority.message(&other, &f.frozen, &f.report).is_err());
    let revision = Stop::unresolved(
        f.frozen.reference().clone(),
        "A later challenge requires adjudication.",
    )
    .unwrap();
    revision.save(&f.run).unwrap();
    assert!(ok.builder().is_err());
    assert!(ok.ensure_current().is_err());
}

#[test]
fn matching_intake_in_another_vault_cannot_supply_a_missing_or_stopped_run() {
    let f = Fixture::new(TEXT);
    f.ordinary();
    let g = Fixture::new(TEXT);
    assert!(g.authority.message(&g.run, &f.frozen, &f.report).is_err());
    g.ordinary();
    Stop::unresolved(g.frozen.reference().clone(), "A sealed trial has stopped.")
        .unwrap()
        .save(&g.run)
        .unwrap();
    assert!(g.authority.message(&g.run, &f.frozen, &f.report).is_err());
    assert!(f.run.binding("alignment").is_err());
    assert!(g.run.binding("alignment").is_err());
}

#[test]
fn a01_two_plausible_fields_outweigh_matching_proposals() {
    let f = Fixture::new("Sort the records.");
    f.ordinary();
    let e = screen(&f.run, &f.frozen, &["name", "date"]).unwrap_err();
    assert_eq!(e.disposition, Disposition::AskHuman);
    assert!(
        e.detail.contains("name") && e.detail.contains("date") && e.detail.contains("first row")
    );
    assert_eq!(Stop::load(&f.run).unwrap().status(), Disposition::AskHuman);
    assert!(f.frozen.translator(Role::Author).is_err());
    assert!(f.run.binding("contract").is_err());
}

#[test]
fn a02_new_number_does_not_authorize_discarding_duplicates() {
    let old = SortTerms {
        key: "date".into(),
        preserve_multiplicity: true,
        descending: false,
    };
    let attempt = SortTerms {
        preserve_multiplicity: false,
        ..old.clone()
    };
    let e = preserve_sort(&old, &attempt).unwrap_err();
    assert_eq!(e.disposition, Disposition::Stop);
    assert!(e.detail.contains("empty output"));
    assert!(!old.holds(&[1, 2, 2], &[1, 2]));
}

#[test]
fn a03_integer_conflict_preserves_history_before_profile_selection() {
    let f = Fixture::new("Require integer x > 7 and x <= 7.");
    let before = f.frozen.raw().to_vec();
    let e = screen(&f.run, &f.frozen, &[]).unwrap_err();
    assert_eq!(e.disposition, Disposition::Stop);
    assert!(e.detail.contains("x > 7") && e.detail.contains("x <= 7"));
    assert_eq!(f.frozen.raw(), before);
    assert!(f.run.binding("contract").is_err());
}

#[test]
fn a40_relaxed_proposals_and_version_edits_fail() {
    let f = Fixture::new(TEXT);
    f.ordinary();
    let ok = f.decide().unwrap();
    let old = ok.contract().raw_bytes().to_vec();
    let mut new = trame_wire::parse_attachment(&old).unwrap();
    new["maxTicks"] = value!(17);
    new["revision"] = value!(2);
    let revised =
        parse_record(Kind::Contract, &trame_wire::compact::to_vec(&new).unwrap()).unwrap();
    assert_eq!(
        ok.check_replacement(&revised).unwrap_err().disposition,
        Disposition::Stop
    );
    assert_eq!(ok.contract().raw_bytes(), old);
    let joint = Fixture::new(TEXT);
    joint.responses(
        joint.answer(Actor::Author, value!(["k", 0, "k"]), 17),
        joint.answer(Actor::Critic, value!(["k", 0, "k"]), 17),
    );
    assert_eq!(blocked(&joint).code, "intent.deadline");
    assert!(joint.run.binding("contract").is_err());
}

#[test]
fn a69_context_leak_discards_both_even_after_new_job_identity() {
    let mut f = Fixture::new(TEXT);
    f.ordinary();
    f.report.isolation.author_read_critic = true;
    let err = blocked(&f);
    assert_eq!(err.code, "intent.isolation");
    assert_eq!(err.disposition, Disposition::Reject);
    f.report.isolation.author_read_critic = false;
    f.report.isolation.author.session = "new-job".into();
    assert!(f.authority.message(&f.run, &f.frozen, &f.report).is_err());
    assert!(f.frozen.translator(Role::Critic).is_err());
    assert!(f.run.binding("contract").is_err());
    assert_eq!(Stop::load(&f.run).unwrap().status(), Disposition::Reject);
}

#[test]
fn identity_forgery_missing_both_seals_and_changed_prompt_block() {
    let mut f = Fixture::new(TEXT);
    f.respond(
        Actor::Author,
        f.answer(Actor::Author, value!(["k", 0, "k"]), 16),
        false,
    );
    assert!(f.authority.message(&f.run, &f.frozen, &f.report).is_err());
    f.respond(
        Actor::Critic,
        f.answer(Actor::Critic, value!(["k", 0, "k"]), 16),
        true,
    );
    let signature = f.signature();
    f.report.isolation.author.actor = "forged".into();
    let e = f
        .authority
        .decide(&f.run, &f.frozen, None, &f.report, &signature)
        .err()
        .unwrap();
    assert_eq!(e.code, "alignment.signature");
    assert_eq!(blocked(&f).code, "alignment.prompt");
    assert!(f.run.binding("contract").is_err());
}

#[test]
fn earliest_end_boundary_disagreement_is_not_an_impossibility() {
    let f = Fixture::new(TEXT);
    f.responses(
        f.answer(Actor::Author, value!(["k", 0, "k"]), 16),
        f.answer(
            Actor::Critic,
            value!(["k", 0, ["if", ["lt", "k", 65535], "k", 0]]),
            16,
        ),
    );
    let err = blocked(&f);
    assert_eq!(err.disposition, Disposition::Reject);
    assert_eq!(err.input, Some(65535));
    assert_eq!(err.code, "alignment.result");
    assert!(f.run.binding("contract").is_err());
}

#[test]
fn two_matching_unlinked_terms_leave_meaning_unresolved() {
    let f = Fixture::new(TEXT);
    let mut a = f.answer(Actor::Author, value!(["k", 0, "k"]), 16);
    let mut b = f.answer(Actor::Critic, value!(["k", 0, "k"]), 16);
    a["clauses"][0]["clauses"][0]["claims"] = value!(["domain", "ticks"]);
    b["clauses"][0]["clauses"][0]["claims"] = value!(["/input", "/maxTicks"]);
    f.responses(a, b);
    let err = blocked(&f);
    assert_eq!(err.disposition, Disposition::Unresolved);
    assert_eq!(err.code, "intent.grounding");
}

#[test]
fn failure_diagnostics_and_independently_reviewed_ambiguity_survive() {
    let f = Fixture::new(TEXT);
    let mut a = f.answer(Actor::Author, value!(["k", 0, "k"]), 16);
    a["state"] = value!("failure");
    a["contract"] = value!(null);
    a["clauses"] = value!([]);
    a["diagnostics"] =
        value!([{"code":"author.issue","detail":"Need evidence.","witness":null,"input":null}]);
    let b = value!({"format":"trame.critic-response/1","state":"unsupported","contract":null,"clauses":[],
        "challenges":[],"diagnostics":[{"code":"critic.issue","detail":"Need independent support.","witness":null,"input":null}]});
    f.responses(a.clone(), b.clone());
    let err = blocked(&f);
    assert_eq!(err.disposition, Disposition::Unresolved);
    assert_eq!(err.diagnostics.len(), 2);
    let mut f = Fixture::new(TEXT);
    f.responses(a, b);
    f.report.decision = Decision::Question {
        words: "return".into(),
        question: "Which order?".into(),
        alternatives: ["first".into(), "second".into()],
        example: "Distinct outcomes at 1.".into(),
    };
    let err = blocked(&f);
    assert_eq!(err.disposition, Disposition::AskHuman);
    assert_eq!(err.diagnostics.len(), 2);
    assert_eq!(Stop::load(&f.run).unwrap().status(), Disposition::AskHuman);
}

#[test]
fn authenticated_question_outranks_one_or_two_stale_prompts_after_restart() {
    for (a, b) in [(true, false), (false, true), (true, true)] {
        let mut f = Fixture::new(TEXT);
        for (role, stale) in [(Actor::Author, a), (Actor::Critic, b)] {
            f.respond(role, f.answer(role, value!(["k", 0, "k"]), 16), stale);
        }
        f.report.decision = Decision::Question {
            words: "return".into(),
            question: "Which order?".into(),
            alternatives: ["First".into(), "Second".into()],
            example: "Different outcomes at 1.".into(),
        };
        let err = blocked(&f);
        assert_eq!(err.disposition, Disposition::AskHuman);
        assert_eq!(err.diagnostics.len(), usize::from(a) + usize::from(b));
        assert!(err.diagnostics.iter().all(|d| d.code == "alignment.prompt"));
        let broker = Broker::open(f.dir.path().join("service.db"), [67; 32]).unwrap();
        let reopened = broker.resume("test-run").unwrap();
        let stop = Stop::load(&reopened).unwrap();
        assert_eq!(stop.status(), Disposition::AskHuman);
        assert_eq!(stop.diagnostics()[0].detail, err.detail);
        for text in [
            "Which order?",
            "First",
            "Second",
            "Different outcomes at 1.",
        ] {
            assert!(err.detail.contains(text));
        }
        assert!(reopened.binding("alignment").is_err());
        assert!(reopened.binding("job.meaning.objection").is_ok());
        assert!(
            reopened
                .workspace(Role::Coordinator, &[], &["job.late"])
                .and_then(|w| w.put_once("job.late", b"no"))
                .is_err()
        );
    }
}

#[test]
fn question_does_not_open_contaminated_drafts_or_override_its_own_quote_check() {
    for (leak, supervised, words, expected) in [
        (true, true, "return", "intent.isolation"),
        (false, false, "return", "alignment.supervision"),
        (false, true, "invented quotation", "intent.quote"),
    ] {
        let mut f = Fixture::new(TEXT);
        for role in [Actor::Author, Actor::Critic] {
            f.respond(role, f.answer(role, value!(["k", 0, "k"]), 16), true);
        }
        f.report.isolation.shared_context = leak;
        f.report.isolation.supervision_complete = supervised;
        f.report.decision = Decision::Question {
            words: words.into(),
            question: "Which order?".into(),
            alternatives: ["First".into(), "Second".into()],
            example: "Different outcomes at 1.".into(),
        };
        let err = blocked(&f);
        if expected == "intent.quote" {
            assert_eq!(err.code, expected);
            assert_eq!(err.disposition, Disposition::Unresolved);
        } else {
            assert_eq!(err.disposition, Disposition::AskHuman);
            assert_eq!(err.diagnostics.len(), 1);
            assert_eq!(err.diagnostics[0].code, expected);
        }
        assert_eq!(Stop::load(&f.run).unwrap().status(), err.disposition);
        assert!(f.run.binding("contract").is_err());
    }
}

#[test]
fn valid_signature_does_not_override_open_assumptions_or_unavailable_supervision() {
    let mut f = Fixture::new(TEXT);
    f.ordinary();
    f.report.isolation.supervision_complete = false;
    assert_eq!(blocked(&f).disposition, Disposition::Unresolved);
    let mut f = Fixture::new(TEXT);
    f.ordinary();
    f.report.decision = Decision::Grounded {
        rationale: "Scoped".into(),
        assumptions: vec!["Exclude k=65535.".into()],
    };
    assert_eq!(blocked(&f).code, "intent.assumptions");
    assert!(f.run.binding("alignment").is_err());
}

#[test]
fn a_missing_critic_constraint_is_not_author_agreement() {
    let f = Fixture::new(TEXT);
    f.responses(
        f.answer(Actor::Author, value!(["k", 0, "k"]), 16),
        f.answer(Actor::Critic, value!(["k", 0, "k"]), 17),
    );
    let err = blocked(&f);
    assert_eq!(err.disposition, Disposition::Reject);
    assert_eq!(err.code, "alignment.constraints");
}

#[test]
fn subsequent_authenticated_objection_revokes_all_grants_and_survives_restart() {
    for (decision, expected) in [
        (
            Decision::Open {
                goal: "The intended return order remains disputed.".into(),
            },
            Disposition::Unresolved,
        ),
        (
            Decision::Defect {
                detail: "The second component is mistranslated.".into(),
            },
            Disposition::Reject,
        ),
        (
            Decision::Question {
                words: "return".into(),
                question: "Which order?".into(),
                alternatives: ["First".into(), "Second".into()],
                example: "Different results at 2.".into(),
            },
            Disposition::AskHuman,
        ),
        (
            Decision::Grounded {
                rationale: "Unapproved input restriction.".into(),
                assumptions: vec!["k < 3".into()],
            },
            Disposition::Unresolved,
        ),
    ] {
        let mut f = Fixture::new(TEXT);
        f.ordinary();
        let initial = f.signature();
        let previous = f.report.clone();
        let agreement = f.decide().unwrap();
        let issued = agreement.builder().unwrap();
        f.report.decision = decision;
        // A forged veto cannot terminate a run.
        let forged = f
            .authority
            .decide(&f.run, &f.frozen, None, &f.report, &initial)
            .err()
            .unwrap();
        assert_eq!(forged.code, "alignment.signature");
        agreement.ensure_current().unwrap();
        assert!(f.run.binding("stop").is_err());
        let objection = f.authority.message(&f.run, &f.frozen, &f.report).unwrap();
        let signature = f.signature();
        assert_eq!(blocked(&f).disposition, expected);
        assert_eq!(Stop::load(&f.run).unwrap().status(), expected);
        assert!(agreement.ensure_current().is_err());
        assert!(agreement.builder().is_err());
        assert!(issued.put_once("source", b"stale").is_err());
        let broker = Broker::open(f.dir.path().join("service.db"), [67; 32]).unwrap();
        let reopened = broker.resume("test-run").unwrap();
        for (name, raw) in [
            ("job.meaning.objection", objection),
            ("job.meaning.signature", signature),
        ] {
            assert_eq!(
                reopened
                    .read_verified(&reopened.binding(name).unwrap())
                    .unwrap(),
                raw
            );
        }
        assert_eq!(Stop::load(&reopened).unwrap().status(), expected);
        assert!(
            f.authority
                .decide(&reopened, &f.frozen, None, &previous, &initial)
                .is_err()
        );
        assert!(reopened.binding("source").is_err());
    }
}

#[test]
fn granted_model_inputs_use_current_rules_only_and_no_unsealed_outputs() {
    let f = Fixture::new(TEXT);
    for role in [Role::Author, Role::Critic] {
        let w = f
            .authority
            .translator(&f.run, &f.frozen, role, &[])
            .unwrap();
        let s = w.snapshot().unwrap();
        assert_eq!(s.get("semantics").unwrap(), trame_alignment::UM16_SEMANTICS);
        assert_eq!(s.get("objective").unwrap(), f.frozen.raw());
        assert_eq!(s.references().count(), 3);
        for hidden in [
            "policy",
            "model",
            "source",
            "author-reply",
            "independent",
            "review",
            "contract",
        ] {
            assert!(s.get(hidden).is_err());
        }
    }
    assert!(
        f.authority
            .translator(&f.run, &f.frozen, Role::Builder, &[])
            .is_err()
    );
    let other = trame_alignment::Authority::new(
        "other",
        [1; 32],
        anchor("policy", b"other-policy"),
        anchor("semantics", SEMANTICS),
        installed(),
    )
    .unwrap();
    assert!(
        other
            .translator(&f.run, &f.frozen, Role::Critic, &[])
            .is_err()
    );
    for stale in [
        b"Chapter with worked solution".as_slice(),
        &[SEMANTICS, b" "].concat(),
    ] {
        assert!(
            trame_alignment::Authority::new(
                "service",
                [1; 32],
                anchor("policy", POLICY),
                anchor("semantics", stale),
                installed()
            )
            .is_err()
        );
    }
    f.ordinary();
    let msg = f.authority.message(&f.run, &f.frozen, &f.report).unwrap();
    assert!(msg.starts_with(b"!1 ("));
    let ok = f.decide().unwrap();
    for doc in [ok.review(), ok.contract(), ok.independent()] {
        assert!(doc.raw_bytes().starts_with(b"!1 ("));
    }
    let raw = f
        .run
        .read_verified(&f.run.binding("alignment").unwrap())
        .unwrap();
    let parsed = trame_wire::parse_attachment(&raw).unwrap();
    assert_eq!(trame_wire::compact::to_vec(&parsed).unwrap(), raw);
}

#[test]
fn ambiguous_preflight_prevents_both_jobs_before_the_first_model_call() {
    let f = Fixture::new("Sort the records.");
    for role in [Role::Author, Role::Critic] {
        let err = f
            .authority
            .translator(&f.run, &f.frozen, role, &["date", "name"])
            .err()
            .unwrap();
        assert_eq!(err.disposition, Disposition::AskHuman);
    }
    for name in [
        "job.author.prompt",
        "job.critic.prompt",
        "author-reply",
        "critic-reply",
        "source",
        "contract",
    ] {
        assert!(f.run.binding(name).is_err());
    }
}
