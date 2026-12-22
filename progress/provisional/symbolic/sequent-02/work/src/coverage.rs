//! Symbolic paths and concrete branch witnesses retain distinct accounting.
use crate::{Result, Sequent, TrustedProblem, check, ensure, value};
use std::collections::BTreeSet;
use trame_checker_data::Value;
#[derive(Clone, Debug)]
pub enum Partition {
    Leaf {
        id: String,
        property: Value,
    },
    Split {
        site: String,
        predicate: Value,
        yes: Box<Partition>,
        no: Box<Partition>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Outcome {
    pub site: String,
    pub taken: bool,
}
/// Implemented by the trusted independent semantics runner, never by a proof producer.
pub trait Replay {
    fn replay(&self, input: &[u8]) -> Result<Vec<Outcome>>;
}
#[derive(Clone, Debug)]
pub struct CoverageProblem {
    problem: TrustedProblem,
    tree: Partition,
    leaves: BTreeSet<String>,
    outcomes: BTreeSet<Outcome>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverageReport {
    pub executed_paths: usize,
    pub additional_paths_proved: usize,
    pub missing_concrete_outcomes: Vec<Outcome>,
}
impl CoverageProblem {
    pub fn generate(binding: Vec<Vec<u8>>, context: Sequent, tree: Partition) -> Result<Self> {
        context.validate()?;
        let mut goals = Vec::new();
        let mut leaves = BTreeSet::new();
        let mut outcomes = BTreeSet::new();
        fn visit(
            t: &Partition,
            c: &Sequent,
            g: &mut Vec<(String, Sequent)>,
            leaves: &mut BTreeSet<String>,
            outcomes: &mut BTreeSet<Outcome>,
        ) -> Result<()> {
            match t {
                Partition::Leaf { id, property } => {
                    ensure(leaves.insert(id.clone()), "duplicate path")?;
                    g.push((format!("path.{id}"), c.at(property.clone())));
                }
                Partition::Split {
                    site,
                    predicate,
                    yes,
                    no,
                } => {
                    c.at(predicate.clone()).validate()?;
                    for taken in [false, true] {
                        outcomes.insert(Outcome {
                            site: site.clone(),
                            taken,
                        });
                    }
                    visit(
                        yes,
                        &c.assume(predicate.clone(), value!(true)),
                        g,
                        leaves,
                        outcomes,
                    )?;
                    visit(
                        no,
                        &c.assume(value!(["imp", predicate, false]), value!(true)),
                        g,
                        leaves,
                        outcomes,
                    )?;
                }
            }
            Ok(())
        }
        visit(&tree, &context, &mut goals, &mut leaves, &mut outcomes)?;
        Ok(Self {
            problem: TrustedProblem::new(binding, goals)?,
            tree,
            leaves,
            outcomes,
        })
    }
    pub fn problem(&self) -> &TrustedProblem {
        &self.problem
    }
    pub fn verify(
        &self,
        binding: &[Vec<u8>],
        body: &Value,
        runner: &impl Replay,
        inputs: &[Vec<u8>],
    ) -> Result<CoverageReport> {
        check(&self.problem, binding, body)?;
        let mut observed = BTreeSet::new();
        let mut executed = BTreeSet::new();
        let mut unique_inputs = BTreeSet::new();
        for input in inputs {
            ensure(
                unique_inputs.insert(input.clone()),
                "duplicate replay input",
            )?;
            let trace = runner.replay(input)?;
            let mut t = &self.tree;
            let mut cursor = 0;
            loop {
                match t {
                    Partition::Leaf { id, .. } => {
                        ensure(cursor == trace.len(), "extra replay decision")?;
                        executed.insert(id.clone());
                        break;
                    }
                    Partition::Split { site, yes, no, .. } => {
                        let o = trace.get(cursor).ok_or("missing replay decision")?;
                        ensure(&o.site == site, "replay decision site")?;
                        observed.insert(o.clone());
                        t = if o.taken { yes } else { no };
                        cursor += 1;
                    }
                }
            }
        }
        Ok(CoverageReport {
            executed_paths: executed.len(),
            additional_paths_proved: self.leaves.len() - executed.len(),
            missing_concrete_outcomes: self.outcomes.difference(&observed).cloned().collect(),
        })
    }
}
/// Independent goals do not disappear when an unrelated proof succeeds.
#[derive(Clone, Debug)]
pub struct MemoryObligations {
    problem: TrustedProblem,
}
impl MemoryObligations {
    pub fn generate(binding: Vec<Vec<u8>>, separation: Sequent, lifetime: Sequent) -> Result<Self> {
        Ok(Self {
            problem: TrustedProblem::new(
                binding,
                vec![
                    ("memory.separation".into(), separation),
                    ("memory.lifetime".into(), lifetime),
                ],
            )?,
        })
    }
    pub fn problem(&self) -> &TrustedProblem {
        &self.problem
    }
    /// A valid separation proof leaves lifetime explicitly open.
    pub fn check_separation(&self, binding: &[Vec<u8>], body: &Value) -> Result<Vec<&str>> {
        let partial = TrustedProblem::new(
            self.problem.binding.clone(),
            vec![self.problem.goals[0].clone()],
        )?;
        check(&partial, binding, body)?;
        Ok(vec!["memory.lifetime"])
    }
}
