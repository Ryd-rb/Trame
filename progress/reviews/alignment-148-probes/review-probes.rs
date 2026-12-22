mod support;
use support::*;
use trame_alignment::Decision;
use trame_jobs::Role;
use trame_intake::{Disposition, Stop};
use trame_wire::compact::value;
#[test]
fn signed_human_question_survives_a_stale_prompt() {
    let mut f = Fixture::new(TEXT);
    f.respond(Role::Author, f.answer(Role::Author, value!(["k", 0, "k"]), 16), true);
    f.respond(Role::Critic, f.answer(Role::Critic, value!(["k", 0, "k"]), 16), false);
    f.report.decision = Decision::Question {
        words: "return".into(), question: "Which order?".into(),
        alternatives: ["First".into(), "Second".into()], example: "Different outcomes at 1.".into()
    };
    let issue = f.decide().err().unwrap();
    eprintln!("issue={} {:?}; persisted={:?}", issue.code, issue.disposition, Stop::load(&f.run).unwrap().status());
    assert_eq!(issue.disposition, Disposition::AskHuman);
}
