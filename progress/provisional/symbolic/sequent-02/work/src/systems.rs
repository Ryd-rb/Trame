//! Trusted-model obligations and exhaustive finite response checking.
use crate::{Result, Sequent, Sort, TrustedProblem, ensure, sort, value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use trame_checker_data::Value;
#[derive(Clone, Debug)]
pub struct TransitionSchema {
    pub variables: Vec<Sort>,
    pub assumptions: Vec<Value>,
    pub initial: Value,
    pub invariant: Value,
    pub terminal: Value,
    pub enabled: Value,
    pub safety: Vec<Value>,
    pub transitions: Vec<TransitionObligation>,
}
#[derive(Clone, Debug)]
pub struct TransitionObligation {
    pub name: String,
    pub relation: Value,
    pub successor_invariant: Value,
    pub rank_before: Vec<Value>,
    pub rank_after: Vec<Value>,
    pub pulse: Value,
}
impl TransitionSchema {
    /// Installed semantics must enumerate every actual alternative before invoking this method.
    pub fn problem(&self, binding: Vec<Vec<u8>>) -> Result<TrustedProblem> {
        let mut goals = Vec::new();
        let mk = |b| Sequent {
            variables: self.variables.clone(),
            hypotheses: self.assumptions.clone(),
            conclusion: b,
        };
        goals.push((
            "initial".into(),
            mk(value!(["imp", self.initial, self.invariant])),
        ));
        goals.push((
            "enabled".into(),
            mk(value!([
                "imp",
                ["and", self.invariant, ["imp", self.terminal, false]],
                self.enabled
            ])),
        ));
        for (i, s) in self.safety.iter().enumerate() {
            goals.push((
                format!("safety.{i}"),
                mk(value!(["imp", self.invariant, s])),
            ));
        }
        ensure(!self.transitions.is_empty(), "no transition inventory")?;
        let rank_length = self.transitions[0].rank_before.len();
        for t in &self.transitions {
            let guard = value!(["and", self.invariant, t.relation]);
            goals.push((
                format!("step.{}", t.name),
                mk(value!(["imp", guard, t.successor_invariant])),
            ));
            ensure(
                rank_length > 0
                    && t.rank_before.len() == rank_length
                    && t.rank_after.len() == rank_length,
                "rank arity",
            )?;
            for v in t.rank_before.iter().chain(&t.rank_after) {
                ensure(
                    sort(v, &self.variables, 0)? == Sort::Nat,
                    "rank must be natural",
                )?;
            }
            let strict = lex_less(&t.rank_after, &t.rank_before);
            // Build tuple terms explicitly: nested arrays are not a tuple term.
            let mut left = vec![value!("tuple")];
            left.extend(t.rank_after.clone());
            let mut right = vec![value!("tuple")];
            right.extend(t.rank_before.clone());

            goals.push((
                format!("rank.{}", t.name),
                mk(value!(["imp", guard, ["or", strict, ["eq", left, right]]])),
            ));
            goals.push((
                format!("pulse.{}", t.name),
                mk(value!(["imp", ["and", guard, t.pulse], strict])),
            ));
        }
        TrustedProblem::new(binding, goals)
    }
}
fn lex_less(a: &[Value], b: &[Value]) -> Value {
    let mut r = value!(false);
    for (x, y) in a.iter().zip(b).rev() {
        r = value!([
            "or",
            ["lt", ["toZ", x], ["toZ", y]],
            ["and", ["eq", x, y], r]
        ]);
    }
    r
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Internal,
    Accept(u64),
    Respond(u64),
    Cancel(u64),
}
#[derive(Clone, Debug)]
pub struct State {
    pub safe: bool,
    pub terminal: bool,
    pub require_infinite: bool,
}
#[derive(Clone, Debug)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub event: Event,
}
/// This is the checker-decoded model, never a graph supplied in proof evidence.
#[derive(Clone, Debug)]
pub struct FiniteModel {
    pub states: Vec<State>,
    pub initial: Vec<usize>,
    pub edges: Vec<Edge>,
    pub fairness: Vec<BTreeSet<usize>>,
    pub allowed_cancellations: BTreeSet<u64>,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Monitor {
    Waiting,
    Tracking(u64),
    Done,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub edge: usize,
    pub before: Monitor,
    pub after: Monitor,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Analysis {
    Closed,
    Safety {
        prefix: Vec<usize>,
        state: usize,
    },
    Deadlock {
        prefix: Vec<usize>,
        state: usize,
    },
    IncompatibleAssumptions {
        prefix: Vec<usize>,
        state: usize,
    },
    MissingResponse {
        prefix: Vec<Step>,
        state: usize,
        request: u64,
    },
    Starvation {
        prefix: Vec<Step>,
        cycle: Vec<Step>,
        request: u64,
    },
}
#[derive(Clone)]
struct Graph {
    edges: Vec<(usize, usize)>,
    initial: Vec<usize>,
    count: usize,
}
type ResponseProduct = (Graph, Vec<(usize, Monitor)>, Vec<usize>);
impl Graph {
    fn reachable(&self) -> BTreeSet<usize> {
        let mut seen = BTreeSet::new();
        let mut q = self.initial.clone();
        while let Some(v) = q.pop() {
            if seen.insert(v) {
                for &(a, b) in &self.edges {
                    if a == v {
                        q.push(b)
                    }
                }
            }
        }
        seen
    }
    fn path(&self, starts: &[usize], end: usize, allowed: &BTreeSet<usize>) -> Option<Vec<usize>> {
        let mut q = VecDeque::from(starts.to_vec());
        let mut prev = BTreeMap::new();
        for &s in starts {
            prev.insert(s, None);
        }
        while let Some(v) = q.pop_front() {
            if v == end {
                let mut result = Vec::new();
                let mut at = v;
                while let Some(Some((old, e))) = prev.get(&at) {
                    result.push(*e);
                    at = *old;
                }
                result.reverse();
                return Some(result);
            }
            for (i, &(a, b)) in self.edges.iter().enumerate() {
                if a == v && allowed.contains(&b) && !prev.contains_key(&b) {
                    prev.insert(b, Some((a, i)));
                    q.push_back(b);
                }
            }
        }
        None
    }
    fn components(&self) -> Vec<BTreeSet<usize>> {
        // Exact transitive closure, intended only for explicitly finite development models.
        let mut reach = vec![vec![false; self.count]; self.count];
        for (i, row) in reach.iter_mut().enumerate() {
            row[i] = true;
        }
        for &(a, b) in &self.edges {
            reach[a][b] = true;
        }
        for k in 0..self.count {
            let through = reach[k].clone();
            for row in &mut reach {
                if row[k] {
                    for (cell, via) in row.iter_mut().zip(&through) {
                        *cell |= via;
                    }
                }
            }
        }
        let mut unused = self.reachable();
        let mut out = Vec::new();
        while let Some(&v) = unused.first() {
            let c: BTreeSet<_> = unused
                .iter()
                .copied()
                .filter(|&w| reach[v][w] && reach[w][v])
                .collect();
            for w in &c {
                unused.remove(w);
            }
            out.push(c);
        }
        out
    }
    fn cyclic(&self, c: &BTreeSet<usize>) -> bool {
        c.len() > 1 || self.edges.iter().any(|(a, b)| a == b && c.contains(a))
    }
    fn fair(&self, c: &BTreeSet<usize>, fair: &[BTreeSet<usize>]) -> bool {
        self.cyclic(c)
            && fair.iter().all(|f| {
                f.iter().any(|&i| {
                    let (a, b) = self.edges[i];
                    c.contains(&a) && c.contains(&b)
                })
            })
    }
    fn walk(&self, c: &BTreeSet<usize>, start: usize, required: &[BTreeSet<usize>]) -> Vec<usize> {
        let mut at = start;
        let mut result = Vec::new();
        let mut required = required.to_vec();
        required.push(
            self.edges
                .iter()
                .enumerate()
                .filter_map(|(i, (a, b))| (c.contains(a) && c.contains(b)).then_some(i))
                .collect(),
        );
        for f in required {
            let e = *f
                .iter()
                .find(|&&i| {
                    let (a, b) = self.edges[i];
                    c.contains(&a) && c.contains(&b)
                })
                .unwrap();
            let (a, b) = self.edges[e];
            result.extend(self.path(&[at], a, c).unwrap());
            result.push(e);
            at = b;
        }
        result.extend(self.path(&[at], start, c).unwrap());
        result
    }
}
impl FiniteModel {
    fn validate(&self) -> Result<Graph> {
        ensure(
            !self.states.is_empty() && !self.initial.is_empty() && self.states.len() <= 4096,
            "unsupported finite model size",
        )?;
        let n = self.states.len();
        ensure(self.initial.iter().all(|&s| s < n), "initial index")?;
        for e in &self.edges {
            ensure(
                e.from < n && e.to < n && !self.states[e.from].terminal,
                "transition index or terminal successor",
            )?;
            if let Event::Cancel(r) = e.event {
                ensure(
                    self.allowed_cancellations.contains(&r),
                    "unapproved cancellation",
                )?;
            }
        }
        for f in &self.fairness {
            ensure(f.iter().all(|&e| e < self.edges.len()), "fairness edge")?;
        }
        // A request key identifies one outstanding occurrence. Reuse after completion is legal.
        // Ambiguous concurrent reuse could let a later response conceal the selected request.
        let mut pending = self
            .initial
            .iter()
            .map(|&s| (s, BTreeSet::new()))
            .collect::<Vec<_>>();
        let mut seen = BTreeSet::new();
        while let Some((state, outstanding)) = pending.pop() {
            if !seen.insert((state, outstanding.clone())) {
                continue;
            }
            ensure(
                seen.len() <= 4096,
                "unsupported request lifecycle product size",
            )?;
            for edge in self.edges.iter().filter(|e| e.from == state) {
                let mut next = outstanding.clone();
                match edge.event {
                    Event::Accept(r) => {
                        ensure(next.insert(r), "ambiguous duplicate outstanding request")?
                    }
                    Event::Respond(r) | Event::Cancel(r) => ensure(
                        next.remove(&r),
                        "response without matching accepted request",
                    )?,
                    Event::Internal => (),
                }
                pending.push((edge.to, next));
            }
        }
        Ok(Graph {
            edges: self.edges.iter().map(|e| (e.from, e.to)).collect(),
            initial: self.initial.clone(),
            count: n,
        })
    }
    pub fn analyze_response(&self) -> Result<Analysis> {
        let graph = self.validate()?;
        let reachable = graph.reachable();
        let path = |s| graph.path(&self.initial, s, &reachable).unwrap();
        for &s in &reachable {
            if !self.states[s].safe {
                return Ok(Analysis::Safety {
                    prefix: path(s),
                    state: s,
                });
            }
            if !self.states[s].terminal && !self.edges.iter().any(|e| e.from == s) {
                return Ok(Analysis::Deadlock {
                    prefix: path(s),
                    state: s,
                });
            }
        }
        let (product, states, mapping) = self.product()?;
        let all = product.reachable();
        let steps = |p: Vec<usize>| {
            p.into_iter()
                .map(|e| {
                    let (a, b) = product.edges[e];
                    Step {
                        edge: mapping[e],
                        before: states[a].1.clone(),
                        after: states[b].1.clone(),
                    }
                })
                .collect()
        };
        for &s in &all {
            let (model, ref m) = states[s];
            if self.states[model].terminal
                && let Monitor::Tracking(r) = m
            {
                return Ok(Analysis::MissingResponse {
                    prefix: steps(product.path(&product.initial, s, &all).unwrap()),
                    state: model,
                    request: *r,
                });
            }
        }
        // Fairness cannot hide deadlock, nor may it discard a reachable abandoned branch.
        let fair = graph
            .components()
            .into_iter()
            .filter(|c| graph.fair(c, &self.fairness))
            .collect::<Vec<_>>();
        for &s in &reachable {
            if self.states[s].require_infinite
                && !fair
                    .iter()
                    .any(|c| graph.path(&[s], *c.first().unwrap(), &reachable).is_some())
            {
                return Ok(Analysis::IncompatibleAssumptions {
                    prefix: path(s),
                    state: s,
                });
            }
        }
        let fairness = self
            .fairness
            .iter()
            .map(|f| {
                mapping
                    .iter()
                    .enumerate()
                    .filter_map(|(i, e)| f.contains(e).then_some(i))
                    .collect()
            })
            .collect::<Vec<_>>();
        for c in product.components() {
            if !product.fair(&c, &fairness) {
                continue;
            }
            if let Some((&s, r)) = c.iter().find_map(|s| {
                if let Monitor::Tracking(r) = states[*s].1 {
                    Some((s, r))
                } else {
                    None
                }
            }) {
                return Ok(Analysis::Starvation {
                    prefix: steps(product.path(&product.initial, s, &all).unwrap()),
                    cycle: steps(product.walk(&c, s, &fairness)),
                    request: r,
                });
            }
        }
        Ok(Analysis::Closed)
    }
    fn product(&self) -> Result<ResponseProduct> {
        let mut states = self
            .initial
            .iter()
            .map(|&s| (s, Monitor::Waiting))
            .collect::<Vec<_>>();
        let initial = (0..states.len()).collect();
        let mut edges = Vec::new();
        let mut mapping = Vec::new();
        let mut cursor = 0;
        while cursor < states.len() {
            let (s, ref m) = states[cursor].clone();
            for (i, e) in self.edges.iter().enumerate() {
                if e.from != s {
                    continue;
                }
                let next = match (m, &e.event) {
                    (Monitor::Waiting, Event::Accept(r)) => {
                        vec![Monitor::Waiting, Monitor::Tracking(*r)]
                    }
                    (Monitor::Tracking(r), Event::Respond(q) | Event::Cancel(q)) if r == q => {
                        vec![Monitor::Done]
                    }
                    _ => vec![m.clone()],
                };
                for m2 in next {
                    let next = (e.to, m2);
                    let j = if let Some(j) = states.iter().position(|x| *x == next) {
                        j
                    } else {
                        ensure(states.len() < 4096, "unsupported response product size")?;
                        states.push(next);
                        states.len() - 1
                    };
                    edges.push((cursor, j));
                    mapping.push(i);
                }
            }
            cursor += 1;
        }
        Ok((
            Graph {
                edges,
                initial,
                count: states.len(),
            },
            states,
            mapping,
        ))
    }
    /// Independently replay the supplied lasso against the trusted product, including fairness.
    pub fn check_starvation(&self, prefix: &[Step], cycle: &[Step], request: u64) -> Result<()> {
        self.validate()?;
        ensure(!cycle.is_empty(), "empty cycle")?;
        let (g, states, mapping) = self.product()?;
        let mut possible = g.initial.clone();
        let replay = |possible: &mut Vec<usize>, steps: &[Step]| -> Result<()> {
            for step in steps {
                let mut next = Vec::new();
                for (i, &(a, b)) in g.edges.iter().enumerate() {
                    if possible.contains(&a)
                        && mapping[i] == step.edge
                        && states[a].1 == step.before
                        && states[b].1 == step.after
                    {
                        next.push(b)
                    }
                }
                ensure(!next.is_empty(), "invalid lasso transition")?;
                *possible = next;
            }
            Ok(())
        };
        replay(&mut possible, prefix)?;
        let starts = possible.clone();
        replay(&mut possible, cycle)?;
        ensure(
            possible
                .iter()
                .any(|s| starts.contains(s) && states[*s].1 == Monitor::Tracking(request)),
            "lasso not closed on selected request",
        )?;
        for f in &self.fairness {
            ensure(cycle.iter().any(|e| f.contains(&e.edge)), "unfair cycle")?;
        }
        ensure(
            cycle.iter().all(|e| {
                e.before == Monitor::Tracking(request) && e.after == Monitor::Tracking(request)
            }),
            "request completed or reset",
        )
    }
}
/// Absence of evidence always remains unresolved; it is never an impossibility proof.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outstanding {
    pub goals: Vec<String>,
    pub reason: String,
}
pub fn budget_exhausted(problem: &TrustedProblem) -> Outstanding {
    Outstanding {
        goals: problem.goals().iter().map(|(id, _)| id.clone()).collect(),
        reason: "unresolved: proof search budget exhausted".into(),
    }
}

/// Reviewed finite monitor product. Construction is part of the trusted semantics boundary.
#[derive(Clone, Debug)]
pub struct TrustedMonitorProduct {
    pub model: FiniteModel,
    pub accepting: BTreeSet<usize>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProductAnalysis {
    Closed,
    Deadlock {
        state: usize,
        prefix: Vec<usize>,
    },
    Unsafe {
        state: usize,
        prefix: Vec<usize>,
    },
    Vacuous {
        state: usize,
        prefix: Vec<usize>,
    },
    Violation {
        prefix: Vec<usize>,
        cycle: Vec<usize>,
    },
}
impl TrustedMonitorProduct {
    pub fn analyze(&self) -> Result<ProductAnalysis> {
        let g = self.model.validate()?;
        ensure(
            self.accepting.iter().all(|&s| s < g.count),
            "acceptance state",
        )?;
        let r = g.reachable();
        let path = |s| g.path(&g.initial, s, &r).unwrap();
        for &s in &r {
            if !self.model.states[s].safe {
                return Ok(ProductAnalysis::Unsafe {
                    state: s,
                    prefix: path(s),
                });
            }
            if !self.model.states[s].terminal && !g.edges.iter().any(|(a, _)| *a == s) {
                return Ok(ProductAnalysis::Deadlock {
                    state: s,
                    prefix: path(s),
                });
            }
        }
        let fair = g
            .components()
            .into_iter()
            .filter(|c| g.fair(c, &self.model.fairness))
            .collect::<Vec<_>>();
        for &s in &r {
            if self.model.states[s].require_infinite
                && !fair
                    .iter()
                    .any(|c| g.path(&[s], *c.first().unwrap(), &r).is_some())
            {
                return Ok(ProductAnalysis::Vacuous {
                    state: s,
                    prefix: path(s),
                });
            }
        }
        for c in fair {
            if let Some(&s) = c.intersection(&self.accepting).next() {
                return Ok(ProductAnalysis::Violation {
                    prefix: path(s),
                    cycle: g.walk(&c, s, &self.model.fairness),
                });
            }
        }
        Ok(ProductAnalysis::Closed)
    }
}
/// Trusted finite-choice functional symbolic system. Successor facts and ranks are regenerated
/// from the same invariant/rank and typed next-state terms, never accepted as supplied postconditions.
#[derive(Clone, Debug)]
pub struct FunctionalSystem {
    pub variables: Vec<Sort>,
    pub assumptions: Vec<Value>,
    pub initial: Value,
    pub invariant: Value,
    pub terminal: Value,
    pub safety: Vec<Value>,
    pub rank: Vec<Value>,
    pub pulse: Value,
    pub transitions: Vec<FunctionalTransition>,
}
#[derive(Clone, Debug)]
pub struct FunctionalTransition {
    pub name: String,
    pub guard: Value,
    pub next: Vec<Value>,
}
impl FunctionalSystem {
    pub fn problem(&self, binding: Vec<Vec<u8>>) -> Result<TrustedProblem> {
        let mut transitions = Vec::new();
        let mut enabled = value!(false);
        for t in &self.transitions {
            ensure(
                t.next.len() == self.variables.len(),
                "successor state arity",
            )?;
            for (term, expected) in t.next.iter().zip(&self.variables) {
                ensure(
                    sort(term, &self.variables, 0)? == *expected,
                    "successor state type",
                )?;
            }
            // next is ordered oldest to newest, exactly as D.
            let substitute = |formula: &Value| {
                crate::rewrite(formula, 0, &|i, depth| {
                    if i < depth {
                        return value!(["v", i]);
                    }
                    let mut replacement = t.next[t.next.len() - 1 - (i - depth)].clone();
                    for _ in 0..depth {
                        replacement = crate::lift(&replacement);
                    }
                    replacement
                })
            };
            // Validate first so substitution cannot encounter unbound indices or malformed binders.
            let state = Sequent {
                variables: self.variables.clone(),
                hypotheses: self.assumptions.clone(),
                conclusion: self.invariant.clone(),
            };
            state.validate()?;
            for rank in &self.rank {
                ensure(
                    sort(rank, &self.variables, 0)? == Sort::Nat,
                    "rank must be natural",
                )?;
            }
            let guard = value!(["and", ["imp", self.terminal, false], t.guard]);
            enabled = value!(["or", enabled, guard]);
            transitions.push(TransitionObligation {
                name: t.name.clone(),
                relation: guard,
                successor_invariant: substitute(&self.invariant),
                rank_before: self.rank.clone(),
                rank_after: self.rank.iter().map(substitute).collect(),
                pulse: self.pulse.clone(),
            });
        }
        TransitionSchema {
            variables: self.variables.clone(),
            assumptions: self.assumptions.clone(),
            initial: self.initial.clone(),
            invariant: self.invariant.clone(),
            terminal: self.terminal.clone(),
            enabled,
            safety: self.safety.clone(),
            transitions,
        }
        .problem(binding)
    }
}
