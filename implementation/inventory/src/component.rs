//! Bounded component models for A07-A11. These do not replace M1 enumeration or
//! constitute a symbolic-proof/kernel interface for other profiles.
use crate::{Result, Status, failure, located, pending};
use serde::Serialize;
use std::collections::BTreeSet;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    TwoDecisions,
    BooleanDecision,
    AlignmentGuard,
    WidenedU8,
}
impl Model {
    fn maximum(self) -> u16 {
        match self {
            Self::TwoDecisions => 3,
            Self::BooleanDecision | Self::AlignmentGuard => 1,
            Self::WidenedU8 => 255,
        }
    }
    fn path(self, input: u16) -> Result<Vec<bool>> {
        if input > self.maximum() {
            return Err(failure(
                "component.input",
                "input outside fixed model domain",
            ));
        }
        Ok(match self {
            Self::TwoDecisions => vec![input & 1 != 0, input & 2 != 0],
            Self::BooleanDecision => vec![input != 0],
            Self::AlignmentGuard => vec![input == 0],
            Self::WidenedU8 => vec![u32::from(input) > 255],
        })
    }
    fn sites(self) -> usize {
        if self == Self::TwoDecisions { 2 } else { 1 }
    }
}
#[derive(Debug, Serialize)]
pub struct Assessment {
    pub stage: String,
    pub outcomes_executed: usize,
    pub outcomes_required: usize,
    pub paths_executed: usize,
    pub paths_proved: usize,
    pub missing_paths: Vec<Vec<bool>>,
    pub missing_outcomes: Vec<(usize, bool)>,
    pub impossible_outcomes: Vec<(usize, bool)>,
    pub status: Option<Status>,
}
pub struct Ledger {
    model: Model,
    executed: BTreeSet<Vec<bool>>,
    proved: BTreeSet<Vec<bool>>,
}
impl Ledger {
    pub fn new(model: Model) -> Self {
        Self {
            model,
            executed: BTreeSet::new(),
            proved: BTreeSet::new(),
        }
    }
    pub fn execute(&mut self, input: u16) -> Result<()> {
        self.executed.insert(self.model.path(input)?);
        Ok(())
    }
    /// Exhaustively check the entire class under this installed finite component
    /// model. The only claimed properties are domain/path membership and totality.
    pub fn prove_class(&mut self, path: &[bool]) -> Result<()> {
        let witnesses = (0..=self.model.maximum())
            .filter_map(|k| self.model.path(k).ok())
            .filter(|p| p == path)
            .count();
        if witnesses == 0 {
            return Err(failure(
                "component.empty",
                "no admitted execution in requested path class",
            ));
        }
        if !self.executed.contains(path) {
            self.proved.insert(path.to_vec());
        }
        Ok(())
    }
    pub fn assess(&self) -> Assessment {
        let feasible = (0..=self.model.maximum())
            .map(|k| self.model.path(k).expect("fixed domain"))
            .collect::<BTreeSet<_>>();
        let outcomes = |paths: &BTreeSet<Vec<bool>>| {
            paths
                .iter()
                .flat_map(|p| p.iter().copied().enumerate())
                .collect::<BTreeSet<_>>()
        };
        let possible = outcomes(&feasible);
        let hit = outcomes(&self.executed);
        let all = (0..self.model.sites())
            .flat_map(|site| [(site, false), (site, true)])
            .collect::<BTreeSet<_>>();
        let missing_paths = feasible
            .difference(&self.executed.union(&self.proved).cloned().collect())
            .cloned()
            .collect::<Vec<_>>();
        let impossible_outcomes = all.difference(&possible).copied().collect::<Vec<_>>();
        let missing_outcomes = possible.difference(&hit).copied().collect::<Vec<_>>();
        let status = if !impossible_outcomes.is_empty() {
            Some(Status::Reject)
        } else if !missing_paths.is_empty() || !missing_outcomes.is_empty() {
            Some(Status::Unresolved)
        } else {
            None
        };
        Assessment {
            stage: if self.model == Model::AlignmentGuard {
                "binary"
            } else {
                "component"
            }
            .into(),
            outcomes_executed: hit.len(),
            outcomes_required: all.len(),
            paths_executed: self.executed.len(),
            paths_proved: self.proved.difference(&self.executed).count(),
            missing_paths,
            missing_outcomes,
            impossible_outcomes,
            status,
        }
    }
    pub fn require_closed(&self) -> Result<Assessment> {
        let a = self.assess();
        match a.status {
            None => Ok(a),
            Some(Status::Reject) => Err(located(
                failure(
                    "component.impossible",
                    format!(
                        "impossible outcomes {:?}; remove and recheck",
                        a.impossible_outcomes
                    ),
                ),
                &a.stage,
                None,
            )),
            Some(Status::Unresolved) => Err(located(
                pending(
                    "component.coverage",
                    format!(
                        "missing concrete outcomes {:?} and paths {:?}",
                        a.missing_outcomes, a.missing_paths
                    ),
                ),
                &a.stage,
                None,
            )),
        }
    }
}
