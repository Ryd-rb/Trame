use crate::*;
use num_bigint::BigInt;
use std::collections::BTreeSet;
use trame_compact::Value;

fn bad(code: &str, path: impl Into<String>, detail: impl Into<String>) -> Diagnostic {
    Diagnostic::new(code, path, detail)
}
fn shape<T: Serialize>(name: &str, value: &T) -> Result<(), Diagnostic> {
    crate::schema::validate(
        name,
        &trame_compact::to_value(value).map_err(|e| bad("record.adapter", "", e.to_string()))?,
    )
}

impl Objective {
    pub fn validate(&self) -> Result<(), Diagnostic> {
        shape("Objective", self)?;
        if self.parent.as_ref() == Some(&self.id) {
            return Err(bad(
                "objective.history",
                "/parent",
                "objective cannot be its own parent",
            ));
        }
        Ok(())
    }
}

impl Program {
    /// Validate every tuple and every successor, including code after a return.
    pub fn validate(&self) -> Result<(), Diagnostic> {
        shape("Program", self)?;
        let n = self.code.len();
        for (pc, op) in self.code.iter().enumerate() {
            let target = match op {
                Instruction::Jmp(t) | Instruction::Br0(_, t) => Some(usize::from(*t)),
                _ => None,
            };
            if target.is_some_and(|t| t <= pc || t >= n) {
                return Err(bad(
                    "program.successor",
                    format!("/code/{pc}"),
                    "direct target must be forward and within program",
                ));
            }
            if !matches!(op, Instruction::Ret(..) | Instruction::Jmp(..)) && pc + 1 >= n {
                return Err(bad(
                    "program.fallthrough",
                    format!("/code/{pc}"),
                    "fallthrough outside program",
                ));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Literal(u16),
    Input,
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    If(Box<Predicate>, Box<Expr>, Box<Expr>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Predicate {
    Le(Expr, Expr),
    Lt(Expr, Expr),
    Eq(Expr, Expr),
}
fn node(depth: usize, count: &mut usize) -> Result<(), Diagnostic> {
    *count += 1;
    if depth > 32 || *count > 255 {
        return Err(bad(
            "contract.unsupported",
            "/outputs",
            "term budget exceeds 255 nodes or 32-node root-to-leaf length",
        ));
    }
    Ok(())
}
fn expression(v: &Value, depth: usize, count: &mut usize) -> Result<Expr, Diagnostic> {
    node(depth, count)?;
    if let Some(n) = v.as_u64() {
        return Ok(Expr::Literal(n as u16));
    }
    if v == "k" {
        return Ok(Expr::Input);
    }
    let op = v[0]
        .as_str()
        .ok_or_else(|| bad("contract.expression", "/outputs", "invalid expression"))?;
    if op == "if" {
        node(depth + 1, count)?;
        let a = expression(&v[1][1], depth + 2, count)?;
        let b = expression(&v[1][2], depth + 2, count)?;
        let p = match v[1][0].as_str() {
            Some("le") => Predicate::Le(a, b),
            Some("lt") => Predicate::Lt(a, b),
            Some("eq") => Predicate::Eq(a, b),
            _ => return Err(bad("contract.expression", "/outputs", "invalid predicate")),
        };
        return Ok(Expr::If(
            Box::new(p),
            Box::new(expression(&v[2], depth + 1, count)?),
            Box::new(expression(&v[3], depth + 1, count)?),
        ));
    }
    let a = Box::new(expression(&v[1], depth + 1, count)?);
    let b = Box::new(expression(&v[2], depth + 1, count)?);
    match op {
        "add" => Ok(Expr::Add(a, b)),
        "sub" => Ok(Expr::Sub(a, b)),
        "mul" => Ok(Expr::Mul(a, b)),
        _ => Err(bad("contract.expression", "/outputs", "invalid operator")),
    }
}
impl Expr {
    pub fn evaluate(&self, k: u16) -> BigInt {
        match self {
            Self::Literal(n) => BigInt::from(*n),
            Self::Input => BigInt::from(k),
            Self::Add(a, b) => a.evaluate(k) + b.evaluate(k),
            Self::Sub(a, b) => a.evaluate(k) - b.evaluate(k),
            Self::Mul(a, b) => a.evaluate(k) * b.evaluate(k),
            Self::If(p, a, b) => {
                if p.evaluate(k) {
                    a.evaluate(k)
                } else {
                    b.evaluate(k)
                }
            }
        }
    }
}
impl Predicate {
    pub fn evaluate(&self, k: u16) -> bool {
        match self {
            Self::Le(a, b) => a.evaluate(k) <= b.evaluate(k),
            Self::Lt(a, b) => a.evaluate(k) < b.evaluate(k),
            Self::Eq(a, b) => a.evaluate(k) == b.evaluate(k),
        }
    }
}
/// Compiled exact-arithmetic expressions, structurally bounded before evaluation.
#[derive(Clone, Debug)]
pub struct ContractTerms {
    pub outputs: [Expr; 3],
}
impl ContractTerms {
    pub fn evaluate(&self, k: u16) -> Result<[u16; 3], Diagnostic> {
        let mut result = [0; 3];
        for (i, e) in self.outputs.iter().enumerate() {
            let n = e.evaluate(k);
            result[i] = u16::try_from(n.clone()).map_err(|_| {
                let mut e = bad(
                    "contract.result",
                    format!("/outputs/{i}"),
                    format!("result {n} outside u16"),
                );
                e.input = Some(k);
                e
            })?;
        }
        Ok(result)
    }
}
impl Contract {
    pub fn terms(&self) -> Result<ContractTerms, Diagnostic> {
        shape("Contract", self)?;
        let mut count = 0;
        Ok(ContractTerms {
            outputs: [
                expression(&self.outputs[0], 1, &mut count)?,
                expression(&self.outputs[1], 1, &mut count)?,
                expression(&self.outputs[2], 1, &mut count)?,
            ],
        })
    }
    pub fn validate(&self) -> Result<(), Diagnostic> {
        let terms = self.terms()?;
        for k in 0..=u16::MAX {
            terms.evaluate(k)?;
        }
        Ok(())
    }
    pub fn bind_objective(&self, objective: &Objective) -> Result<(), Diagnostic> {
        if self.objective != objective.id {
            return Err(bad(
                "subject.mismatch",
                "/objective",
                "contract objective ID mismatch",
            ));
        }
        Ok(())
    }
}
impl Review {
    pub fn validate(&self) -> Result<(), Diagnostic> {
        shape("Review", self)?;
        for (i, c) in self.clause_map.iter().enumerate() {
            if c.start >= c.end {
                return Err(bad(
                    "review.span",
                    format!("/clauseMap/{i}"),
                    "span must be nonempty",
                ));
            }
        }
        Ok(())
    }
    /// Check spans against decoded text UTF-8 bytes and bind both immutable subjects.
    pub fn bind_subjects(
        &self,
        objective: &ParsedRecord,
        contract: &ParsedRecord,
        independent: &ParsedRecord,
    ) -> Result<(), Diagnostic> {
        self.validate()?;
        self.objective.verify(objective.raw_bytes())?;
        self.contract.verify(contract.raw_bytes())?;
        self.independent.verify(independent.raw_bytes())?;
        let (Record::Objective(o), Record::Contract(c), Record::Contract(other)) =
            (objective.record(), contract.record(), independent.record())
        else {
            return Err(bad("record.tag", "", "wrong review subject kinds"));
        };
        c.bind_objective(o)?;
        other.bind_objective(o)?;
        for (i, span) in self.clause_map.iter().enumerate() {
            if span.end as usize > o.text.len()
                || !o.text.is_char_boundary(span.start as usize)
                || !o.text.is_char_boundary(span.end as usize)
            {
                return Err(bad(
                    "review.span",
                    format!("/clauseMap/{i}"),
                    "span outside text or splits UTF-8 scalar",
                ));
            }
        }
        if self.outcome == Status::Aligned {
            if c.max_ticks != other.max_ticks
                || c.effects != other.effects
                || c.revision != other.revision
                || c.input != other.input
                || c.profile != other.profile
            {
                return Err(bad(
                    "review.constraints",
                    "",
                    "independent non-result constraints disagree",
                ));
            }
            let a = c.terms()?;
            let b = other.terms()?;
            for k in 0..=u16::MAX {
                if a.evaluate(k)? != b.evaluate(k)? {
                    let mut d = bad("review.result", "", "independent translations disagree");
                    d.input = Some(k);
                    return Err(d);
                }
            }
        }
        Ok(())
    }
}
impl Request {
    pub fn validate(&self) -> Result<(), Diagnostic> {
        shape("Request", self)?;
        for (i, stage) in self.stages.iter().enumerate() {
            if stage.name != STAGES[i] {
                return Err(bad(
                    "request.stages",
                    format!("/stages/{i}"),
                    "stage order mismatch",
                ));
            }
            if i < 5 {
                if stage.artifact.is_none() || stage.exclusion.is_some() {
                    return Err(bad(
                        "request.stages",
                        format!("/stages/{i}"),
                        "UM16 stage requires artifact and null exclusion",
                    ));
                }
            } else if stage.artifact.is_some()
                || stage.exclusion.as_ref().is_none_or(|s| s.trim().is_empty())
            {
                return Err(bad(
                    "request.exclusion",
                    format!("/stages/{i}"),
                    "UM16 circuit/fault exclusion requires null artifact and nonempty reason",
                ));
            }
        }
        let mut names = BTreeSet::new();
        for a in &self.evidence {
            if !names.insert(&a.name) {
                return Err(bad(
                    "request.evidence",
                    "/evidence",
                    "duplicate evidence role",
                ));
            }
        }
        for role in ["generation-log", "challenge-results", "test-plan"] {
            if !self.evidence.iter().any(|a| a.name == role && a.bytes > 0) {
                return Err(bad(
                    "request.evidence",
                    "/evidence",
                    format!("missing or empty {role}"),
                ));
            }
        }
        Ok(())
    }
}
impl Verdict {
    pub fn validate(&self) -> Result<(), Diagnostic> {
        shape("Verdict", self)?;
        for (i, s) in self.stages.iter().enumerate() {
            if s.stage != STAGES[i] {
                return Err(bad(
                    "verdict.stages",
                    format!("/stages/{i}"),
                    "stage results must be ordered prefix",
                ));
            }
            let mut last = None;
            for edge in &s.edges {
                let key = (edge.pc, edge.kind.tag());
                if last.is_some_and(|prev| prev >= key)
                    || edge.pc >= s.instructions
                    || edge.to >= s.instructions
                    || edge.to <= edge.pc
                    || (edge.count == 0) != edge.first.is_none()
                    || edge.count > s.inputs
                {
                    return Err(bad(
                        "verdict.edges",
                        format!("/stages/{i}/edges"),
                        "invalid edge order, successor, count or witness",
                    ));
                }
                last = Some(key);
            }
        }
        if self.status == Status::Eligible {
            if !self.diagnostics.is_empty()
                || self.released.is_none()
                || self.stages.len() != 5
                || self.stages.iter().any(|s| {
                    s.inputs != 65536
                        || s.instructions == 0
                        || s.paths == 0
                        || s.max_ticks == 0
                        || s.max_ticks > s.instructions
                        || s.replay.bytes == 0
                        || s.edges.iter().any(|e| e.count == 0)
                })
            {
                return Err(bad(
                    "verdict.eligibility",
                    "",
                    "eligible requires five complete stages, released artifact and no diagnostics",
                ));
            }
        } else if self.released.is_some() {
            return Err(bad(
                "verdict.released",
                "/released",
                "noneligible verdict cannot name released bytes",
            ));
        }
        Ok(())
    }
    pub fn bind_request(
        &self,
        request: &ParsedRecord,
        checker: &Artifact,
    ) -> Result<(), Diagnostic> {
        self.validate()?;
        self.request.verify(request.raw_bytes())?;
        let Record::Request(r) = request.record() else {
            return Err(bad("record.tag", "", "expected request"));
        };
        if &self.checker != checker {
            return Err(bad(
                "subject.mismatch",
                "/checker",
                "checker differs from tools.checker",
            ));
        }
        if self.status == Status::Eligible && self.released != r.stages[4].artifact {
            return Err(bad(
                "subject.mismatch",
                "/released",
                "released artifact differs from binary stage",
            ));
        }
        Ok(())
    }
}

/// History is a root-to-current chain; origin is preserved, never authenticated here.
pub fn validate_history(
    history: &[ParsedRecord],
    current: &ParsedRecord,
) -> Result<(), Diagnostic> {
    let mut ids = BTreeSet::new();
    let mut parent = None;
    for record in history {
        let Record::Objective(o) = record.record() else {
            return Err(bad("record.tag", "", "history requires objectives"));
        };
        if o.parent.as_ref() != parent || !ids.insert(o.id.clone()) {
            return Err(bad(
                "objective.history",
                "",
                "history is not a unique acyclic parent chain",
            ));
        }
        parent = Some(&o.id);
    }
    if history
        .last()
        .is_none_or(|last| last.raw_bytes() != current.raw_bytes())
    {
        return Err(bad(
            "objective.history",
            "",
            "history does not end at exact current objective",
        ));
    }
    Ok(())
}
