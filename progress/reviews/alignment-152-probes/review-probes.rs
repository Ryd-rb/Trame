#[path = "support/mod.rs"]
mod support;
use support::*;
use trame_alignment::Decision;
use trame_intake::{Disposition, Stop};
use trame_jobs::Role as Actor;
use trame_platform::{Broker, Role};
use trame_wire::compact::value;

fn question() -> Decision {
    Decision::Question {
        words: "return".into(),
        question: "Which component order is intended?".into(),
        alternatives: ["Preserve given order".into(), "Reverse given order".into()],
        example: "At k=1, (1,0,1) and (1,1,0) differ.".into(),
    }
}

#[test]
fn signed_human_question_preserves_stale_prompt_and_other_worker_failure() {
    let mut f = Fixture::new(TEXT);
    f.respond(Actor::Author, f.answer(Actor::Author, value!(["k", 0, "k"]), 16), true);
    f.respond(Actor::Critic, value!({"format":"trame.critic-response/1","state":"failure","contract":null,"clauses":[],"challenges":[],"diagnostics":[{"code":"critic.review-probe","detail":"Independent support unavailable.","witness":null,"input":null}]}), false);
    f.report.decision = question();
    let signature = f.signature();
    let message = f.authority.message(&f.run, &f.frozen, &f.report).unwrap();
    let issue = f.decide().err().unwrap();
    assert_eq!(issue.disposition, Disposition::AskHuman);
    assert_eq!(issue.diagnostics.len(), 2);
    assert!(issue.diagnostics.iter().any(|d| d.code == "alignment.prompt"));
    assert!(issue.diagnostics.iter().any(|d| d.code == "critic.review-probe"));
    let reopened = Broker::open(f.dir.path().join("service.db"), [67;32]).unwrap().resume("test-run").unwrap();
    let stop = Stop::load(&reopened).unwrap();
    assert_eq!(stop.status(), Disposition::AskHuman);
    assert_eq!(stop.diagnostics()[0].detail, issue.detail);
    for (name, bytes) in [("job.meaning.objection", message), ("job.meaning.signature", signature)] {
        assert_eq!(reopened.read_verified(&reopened.binding(name).unwrap()).unwrap(), bytes);
    }
    assert!(reopened.binding("alignment").is_err());
    assert!(reopened.workspace(Role::Coordinator, &[], &["job.probe"]).and_then(|w| w.put_once("job.probe", b"no")).is_err());
}

#[test]
fn forged_question_with_stale_prompt_has_no_stop_authority() {
    let mut f = Fixture::new(TEXT);
    f.respond(Actor::Author, f.answer(Actor::Author, value!(["k", 0, "k"]), 16), true);
    f.respond(Actor::Critic, f.answer(Actor::Critic, value!(["k", 0, "k"]), 16), false);
    let old_signature = f.signature();
    f.report.decision = question();
    let issue = f.authority.decide(&f.run, &f.frozen, None, &f.report, &old_signature).err().unwrap();
    assert_eq!(issue.code, "alignment.signature");
    assert!(f.run.binding("stop").is_err());
    assert!(f.frozen.translator(Role::Author).is_ok());
    assert_eq!(f.decide().err().unwrap().disposition, Disposition::AskHuman);
}

#[test]
fn invalid_alternative_pair_cannot_become_a_human_question() {
    for alternatives in [["same", "same"], ["same", " same "], ["", "other"]] {
        let mut f = Fixture::new(TEXT);
        f.ordinary();
        f.report.decision = Decision::Question {
            words: "return".into(), question: "Which order?".into(),
            alternatives: alternatives.map(str::to_string), example: String::new(),
        };
        let issue = f.decide().err().unwrap();
        assert_ne!(issue.disposition, Disposition::AskHuman);
        assert_ne!(Stop::load(&f.run).unwrap().status(), Disposition::AskHuman);
        assert!(f.run.binding("contract").is_err());
    }
}

#[test]
fn grounded_review_retains_both_stale_prompt_findings() {
    let f = Fixture::new(TEXT);
    for role in [Actor::Author, Actor::Critic] {
        f.respond(role, f.answer(role, value!(["k", 0, "k"]), 16), true);
    }
    let issue = f.decide().err().unwrap();
    assert_eq!(issue.code, "alignment.prompt");
    assert_eq!(issue.diagnostics.len(), 1);
    assert_eq!(issue.diagnostics[0].code, "alignment.prompt");
    assert_eq!(issue.disposition, Disposition::Reject);
    assert!(f.run.binding("contract").is_err());
}

#[test]
fn independent_comparator_uses_exact_integers_and_selected_arms() {
    for (a, b) in [
        (value!([["add", ["sub", 0, "k"], "k"], 0, 0]), value!([0, 0, 0])),
        (value!([["if", ["eq", "k", "k"], "k", ["sub", 0, 1]], 0, 0]), value!(["k", 0, 0])),
        (value!([["if", ["lt", ["add", "k", 1], 2], 1, 0], 0, 0]), value!([["if", ["eq", "k", 0], 1, 0], 0, 0])),
    ] {
        let contract = |outputs| trame_wire::compact::to_vec(&value!({"format":"um.contract/1","profile":"UM16","objective":"review-probe","revision":1,"input":"u16","outputs":outputs,"maxTicks":16,"effects":[]})).unwrap();
        let result = trame_alignment::Comparison::check(&installed(), &contract(a), &contract(b)).unwrap();
        assert_eq!(result.checked, 65536);
        assert_eq!(result.status, "agreement");
    }
}
