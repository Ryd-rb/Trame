#[path = "../implementation/alignment/tests/support/mod.rs"]
mod support;
use support::*;
use trame_alignment::Decision;
fn main() {
    let mut f = Fixture::new(TEXT);
    f.ordinary();
    let agreement = f.decide().unwrap();
    f.report.decision = Decision::Open { goal: "A newly discovered reviewer disagreement about meaning remains unresolved.".into() };
    let issue = f.decide().err().unwrap();
    println!("later_decision={:?}; code={}", issue.disposition, issue.code);
    println!("durable_stop={}; old_agreement_current={}; old_builder_granted={}", f.run.binding("stop").is_ok(), agreement.ensure_current().is_ok(), agreement.builder().is_ok());
}
