//! Exhaustive successor generation for a deliberately finite scheduler instruction model.
//! It is separate from the UM-S source parser and cannot certify arbitrary source programs.
use crate::{Error, Result};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
pub use trame_symbolic_kernel::systems::{Analysis, Event, FiniteModel, Step};
use trame_symbolic_kernel::systems::{Edge, State};

#[derive(Clone, Debug)]
pub enum Instruction {
    Work(usize),
    Post { channel: usize, next: usize },
    Take { channel: usize, next: usize },
    Accept { request: u64, next: usize },
    Respond { request: u64, next: usize },
    Choose(Vec<usize>),
    End,
}
#[derive(Clone, Debug)]
pub struct Channel {
    /// None means an explicit one-shot external publication, not scheduler idle.
    pub sender: Option<usize>,
    pub receiver: usize,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Choice {
    Task(usize),
    ExternalPublication(usize),
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Recurrence {
    pub choice: Choice,
    /// Optional source PC restricts task fairness to this actual instruction.
    pub pc: Option<usize>,
}
#[derive(Clone, Debug)]
pub struct Program {
    pub tasks: Vec<Vec<Instruction>>,
    pub channels: Vec<Channel>,
    /// Each set specifies actual transition choices required infinitely often.
    pub fairness: Vec<BTreeSet<Choice>>,
    pub require_infinite: bool,
    pub site_fairness: Vec<BTreeSet<Recurrence>>,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Configuration {
    pub pcs: Vec<Option<usize>>,
    /// 0: empty, 1: published, 2: consumed.
    pub channels: Vec<u8>,
    pub violation: bool,
}
pub struct Generated {
    model: FiniteModel,
    configurations: Vec<Configuration>,
    choices: Vec<Choice>,
}
impl Generated {
    pub fn model(&self) -> &FiniteModel {
        &self.model
    }
    pub fn configurations(&self) -> &[Configuration] {
        &self.configurations
    }
    pub fn choices(&self) -> &[Choice] {
        &self.choices
    }
    pub fn analyze(&self) -> Result<Analysis> {
        self.model
            .analyze_response()
            .map_err(|_| Error::Invalid("finite liveness model or request lifecycle"))
    }
}
impl Program {
    fn validate(&self) -> Result<()> {
        if self.tasks.is_empty() || self.tasks.len() > 16 || self.channels.len() > 32 {
            return Err(Error::Unsupported("finite scheduler capacity"));
        }
        for c in &self.channels {
            if c.receiver >= self.tasks.len() || c.sender.is_some_and(|s| s >= self.tasks.len()) {
                return Err(Error::Invalid("scheduler channel endpoint"));
            }
        }
        // Validate every instruction, including unreachable ones.
        for (actor, code) in self.tasks.iter().enumerate() {
            if code.is_empty() || code.len() > 64 {
                return Err(Error::Unsupported("finite code capacity"));
            }
            for instruction in code {
                let nexts = match instruction {
                    Instruction::Work(next)
                    | Instruction::Accept { next, .. }
                    | Instruction::Respond { next, .. } => vec![*next],
                    Instruction::Choose(nexts) => {
                        if nexts.is_empty() {
                            return Err(Error::Invalid("empty scheduler choice"));
                        }
                        nexts.clone()
                    }
                    Instruction::Post { channel, next } | Instruction::Take { channel, next } => {
                        let c = self
                            .channels
                            .get(*channel)
                            .ok_or(Error::Invalid("unknown scheduler channel"))?;
                        let correct = match instruction {
                            Instruction::Post { .. } => c.sender == Some(actor),
                            _ => c.receiver == actor,
                        };
                        if !correct {
                            return Err(Error::Invalid("scheduler endpoint owner"));
                        }
                        vec![*next]
                    }
                    Instruction::End => vec![],
                };
                if nexts.iter().any(|&n| n >= code.len()) {
                    return Err(Error::Invalid("scheduler successor"));
                }
            }
        }
        for choice in self.fairness.iter().flatten() {
            let valid = match choice {
                Choice::Task(t) => *t < self.tasks.len(),
                Choice::ExternalPublication(c) => {
                    self.channels.get(*c).is_some_and(|c| c.sender.is_none())
                }
            };
            if !valid {
                return Err(Error::Invalid("fairness names nonexistent choice"));
            }
        }
        for r in self.site_fairness.iter().flatten() {
            let valid = match r.choice {
                Choice::Task(t) => self
                    .tasks
                    .get(t)
                    .is_some_and(|code| r.pc.is_none_or(|pc| pc < code.len())),
                Choice::ExternalPublication(c) => {
                    r.pc.is_none() && self.channels.get(c).is_some_and(|c| c.sender.is_none())
                }
            };
            if !valid {
                return Err(Error::Invalid("fairness names nonexistent instruction"));
            }
        }
        Ok(())
    }
    fn successors(&self, c: &Configuration) -> Vec<(Choice, Event, Configuration)> {
        if c.violation {
            return vec![];
        }
        let mut out = vec![];
        for (task, pc) in c.pcs.iter().enumerate() {
            let Some(pc) = pc else { continue };
            let instruction = &self.tasks[task][*pc];
            let mut successor = c.clone();
            let mut event = Event::Internal;
            match instruction {
                Instruction::Work(next) => successor.pcs[task] = Some(*next),
                Instruction::Accept { request, next } => {
                    successor.pcs[task] = Some(*next);
                    event = Event::Accept(*request);
                }
                Instruction::Respond { request, next } => {
                    successor.pcs[task] = Some(*next);
                    event = Event::Respond(*request);
                }
                Instruction::Post { channel, next } => {
                    if c.channels[*channel] != 0 {
                        successor.violation = true;
                    } else {
                        successor.channels[*channel] = 1;
                        successor.pcs[task] = Some(*next);
                    }
                }
                Instruction::Take { channel, next } => {
                    if c.channels[*channel] == 0 {
                        continue;
                    }
                    if c.channels[*channel] == 2 {
                        successor.violation = true;
                    } else {
                        successor.channels[*channel] = 2;
                        successor.pcs[task] = Some(*next);
                    }
                }
                Instruction::Choose(nexts) => {
                    for &next in nexts {
                        let mut s = c.clone();
                        s.pcs[task] = Some(next);
                        out.push((Choice::Task(task), Event::Internal, s));
                    }
                    continue;
                }
                Instruction::End => {
                    // Leaving an unconsumed linear endpoint is a safety violation.
                    if self.channels.iter().enumerate().any(|(i, ch)| {
                        (ch.sender == Some(task) && c.channels[i] == 0)
                            || (ch.receiver == task && c.channels[i] != 2)
                    }) {
                        successor.violation = true;
                    } else {
                        successor.pcs[task] = None;
                    }
                }
            }
            out.push((Choice::Task(task), event, successor));
        }
        // No external transitions can remain enabled after all tasks terminate.
        if c.pcs.iter().any(Option::is_some) {
            for (i, ch) in self.channels.iter().enumerate() {
                if ch.sender.is_none() && c.channels[i] == 0 {
                    let mut successor = c.clone();
                    successor.channels[i] = 1;
                    out.push((Choice::ExternalPublication(i), Event::Internal, successor));
                }
            }
        }
        out
    }
    pub fn generate(&self) -> Result<Generated> {
        self.validate()?;
        let initial = Configuration {
            pcs: vec![Some(0); self.tasks.len()],
            channels: vec![0; self.channels.len()],
            violation: false,
        };
        let mut index = BTreeMap::from([(initial.clone(), 0)]);
        let mut configurations = vec![initial];
        let mut todo = VecDeque::from([0]);
        let mut edges = vec![];
        let mut choices = vec![];
        while let Some(from) = todo.pop_front() {
            for (choice, event, next) in self.successors(&configurations[from]) {
                let to = if let Some(&to) = index.get(&next) {
                    to
                } else {
                    if configurations.len() >= 256 {
                        return Err(Error::Unsupported(
                            "scheduler state budget exhausted; unresolved",
                        ));
                    }
                    let to = configurations.len();
                    configurations.push(next.clone());
                    index.insert(next, to);
                    todo.push_back(to);
                    to
                };
                if edges.len() >= 4096 {
                    return Err(Error::Unsupported(
                        "scheduler edge budget exhausted; unresolved",
                    ));
                }
                edges.push(Edge { from, to, event });
                choices.push(choice);
            }
        }
        // Every admissible execution must have a finite exit or an infinite fair
        // continuation. A producer flag cannot make a nonterminating branch vacuous.
        let mut can_terminate: BTreeSet<usize> = configurations
            .iter()
            .enumerate()
            .filter_map(|(i, c)| (!c.violation && c.pcs.iter().all(Option::is_none)).then_some(i))
            .collect();
        loop {
            let before = can_terminate.len();
            for edge in &edges {
                if can_terminate.contains(&edge.to) {
                    can_terminate.insert(edge.from);
                }
            }
            if before == can_terminate.len() {
                break;
            }
        }
        let states = configurations
            .iter()
            .enumerate()
            .map(|(i, c)| State {
                safe: !c.violation,
                terminal: c.violation || c.pcs.iter().all(Option::is_none),
                require_infinite: (self.require_infinite || !can_terminate.contains(&i))
                    && !c.violation
                    && c.pcs.iter().any(Option::is_some),
            })
            .collect();
        let mut fairness: Vec<BTreeSet<usize>> = self
            .fairness
            .iter()
            .map(|set| {
                choices
                    .iter()
                    .enumerate()
                    .filter_map(|(i, c)| set.contains(c).then_some(i))
                    .collect()
            })
            .collect();
        for set in &self.site_fairness {
            fairness.push(
                choices
                    .iter()
                    .enumerate()
                    .filter_map(|(i, c)| {
                        let source = &configurations[edges[i].from];
                        set.iter()
                            .any(|r| {
                                r.choice == *c
                                    && match c {
                                        Choice::Task(t) => r.pc.is_none() || r.pc == source.pcs[*t],
                                        Choice::ExternalPublication(_) => r.pc.is_none(),
                                    }
                            })
                            .then_some(i)
                    })
                    .collect(),
            );
        }
        Ok(Generated {
            model: FiniteModel {
                states,
                edges,
                initial: vec![0],
                fairness,
                allowed_cancellations: BTreeSet::new(),
            },
            configurations,
            choices,
        })
    }
}
