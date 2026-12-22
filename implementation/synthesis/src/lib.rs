//! UM16 proposal generation and preflight. Only a current protected agreement
//! can advance a private candidate to the independent challenge stage.
#![forbid(unsafe_code)]
pub mod proposal;
pub mod repair;
pub mod search;
use std::collections::{BTreeMap, BTreeSet};
pub use trame_vm::{Outcome, TraceStep};
use trame_wire::compact;
use trame_wire::{Artifact, Contract, Expr, Instruction, ParsedRecord, Predicate, Record};
pub type Result<T> = std::result::Result<T, Failure>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub code: String,
    pub detail: String,
    pub input: Option<u16>,
    pub pc: Option<u8>,
    pub expected: Option<[u16; 3]>,
    pub observed: Option<[u16; 3]>,
    pub subject: Option<Box<FailedSubject>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedSubject {
    pub contract: Artifact,
    pub source: Vec<u8>,
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.detail)
    }
}
impl std::error::Error for Failure {}
impl From<trame_wire::Diagnostic> for Failure {
    fn from(d: trame_wire::Diagnostic) -> Self {
        Self {
            code: d.code,
            detail: d.detail,
            input: d.input,
            pc: None,
            expected: None,
            observed: None,
            subject: None,
        }
    }
}
impl From<compact::Error> for Failure {
    fn from(d: compact::Error) -> Self {
        fail("synthesis.serialization", d.to_string())
    }
}
fn fail(code: &str, detail: impl Into<String>) -> Failure {
    Failure {
        code: code.into(),
        detail: detail.into(),
        input: None,
        pc: None,
        expected: None,
        observed: None,
        subject: None,
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Regression {
    pub input: u16,
    pub expected: [u16; 3],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub count: u32,
    pub first: u16,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coverage {
    pub inputs: u32,
    pub max_ticks: u8,
    pub sites: BTreeMap<u8, Hit>,
    pub outcomes: BTreeMap<(u8, Outcome), Hit>,
    pub paths: BTreeMap<Vec<TraceStep>, Hit>,
}
#[derive(Clone, Debug)]
pub struct Candidate {
    contract: Artifact,
    source: Vec<u8>,
    binary: Vec<u8>,
    stream: Vec<u8>,
    coverage: Coverage,
}
impl Candidate {
    pub fn contract(&self) -> &Artifact {
        &self.contract
    }
    pub fn source(&self) -> &[u8] {
        &self.source
    }
    pub fn binary(&self) -> &[u8] {
        &self.binary
    }
    pub fn stream(&self) -> &[u8] {
        &self.stream
    }
    pub fn coverage(&self) -> &Coverage {
        &self.coverage
    }
}
fn contract(record: &ParsedRecord) -> Result<&Contract> {
    let Record::Contract(c) = record.record() else {
        return Err(fail("synthesis.contract", "expected typed Contract record"));
    };
    Ok(c)
}
#[derive(Clone)]
struct Env {
    next: u8,
    memo: Vec<(Expr, u8)>,
}
impl Env {
    fn new() -> Self {
        Self {
            next: 1,
            memo: vec![(Expr::Input, 0), (Expr::Literal(0), 15)],
        }
    }
    fn allocate(&mut self) -> Result<u8> {
        if self.next > 14 {
            return Err(fail(
                "synthesis.resources",
                "monotone pool exhausted; another charged allocation strategy may be tried",
            ));
        }
        let r = self.next;
        self.next += 1;
        Ok(r)
    }
    fn expression(&mut self, e: &Expr, code: &mut Vec<Instruction>) -> Result<u8> {
        if let Some((_, r)) = self.memo.iter().find(|(old, _)| old == e) {
            return Ok(*r);
        }
        let instruction = match e {
            Expr::Literal(n) => {
                let r = self.allocate()?;
                Instruction::Const(r, *n)
            }
            Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) => {
                let a = self.expression(a, code)?;
                let b = self.expression(b, code)?;
                let r = self.allocate()?;
                match e {
                    Expr::Add(..) => Instruction::Addw(r, a, b),
                    Expr::Sub(..) => Instruction::Subw(r, a, b),
                    _ => Instruction::Mulw(r, a, b),
                }
            }
            _ => {
                return Err(fail(
                    "synthesis.unsupported",
                    "direct path supports arithmetic expressions and one common outer predicate only",
                ));
            }
        };
        let r = match instruction {
            Instruction::Const(r, _)
            | Instruction::Addw(r, ..)
            | Instruction::Subw(r, ..)
            | Instruction::Mulw(r, ..) => r,
            _ => unreachable!(),
        };
        emit(code, instruction)?;
        self.memo.push((e.clone(), r));
        Ok(r)
    }
    fn predicate(&mut self, p: &Predicate, code: &mut Vec<Instruction>) -> Result<u8> {
        let (a, b) = match p {
            Predicate::Le(a, b) | Predicate::Lt(a, b) | Predicate::Eq(a, b) => (a, b),
        };
        let a = self.expression(a, code)?;
        let b = self.expression(b, code)?;
        let r = self.allocate()?;
        emit(
            code,
            match p {
                Predicate::Le(..) => Instruction::Ule(r, a, b),
                Predicate::Lt(..) => Instruction::Ult(r, a, b),
                Predicate::Eq(..) => Instruction::Eq(r, a, b),
            },
        )?;
        Ok(r)
    }
    fn triple(&mut self, outputs: [&Expr; 3], code: &mut Vec<Instruction>) -> Result<()> {
        let a = self.expression(outputs[0], code)?;
        let b = self.expression(outputs[1], code)?;
        let c = self.expression(outputs[2], code)?;
        emit(code, Instruction::Ret(a, b, c))
    }
}
fn emit(code: &mut Vec<Instruction>, instruction: Instruction) -> Result<()> {
    if code.len() >= 64 {
        return Err(fail(
            "synthesis.resources",
            "candidate instruction count exceeds 64",
        ));
    }
    code.push(instruction);
    Ok(())
}

/// Deterministic chapter-17 attempt. Failure never establishes impossibility.
pub fn synthesize(record: &ParsedRecord, regressions: &[Regression]) -> Result<Candidate> {
    let source = direct_source(record)?;
    preflight(record, &source, regressions)
}

fn direct_source(record: &ParsedRecord) -> Result<Vec<u8>> {
    let c = contract(record)?;
    let terms = c.terms()?;
    let mut env = Env::new();
    let mut code = Vec::new();
    if let [Expr::If(p, a, b), Expr::If(q, c, d), Expr::If(r, e, f)] = &terms.outputs {
        if p != q || p != r {
            return Err(fail("synthesis.unsupported", "outer predicates differ"));
        }
        let condition = env.predicate(p, &mut code)?;
        let branch = code.len();
        emit(&mut code, Instruction::Br0(condition, 0))?;
        env.clone().triple([a, c, e], &mut code)?;
        let target = code.len() as u16;
        code[branch] = Instruction::Br0(condition, target);
        env.triple([b, d, f], &mut code)?;
    } else {
        env.triple(
            [&terms.outputs[0], &terms.outputs[1], &terms.outputs[2]],
            &mut code,
        )?;
    }
    let source = compact::to_vec(&trame_wire::Program {
        format: "um.program/1".into(),
        profile: "UM16".into(),
        code,
    })?;
    Ok(source)
}

fn hit<K: Ord>(map: &mut BTreeMap<K, Hit>, key: K, k: u16) {
    let h = map.entry(key).or_insert(Hit { count: 0, first: k });
    h.count += 1;
    h.first = h.first.min(k);
}
/// Ordered ordinary regressions cannot override the frozen exact contract.
/// Exhaustive producer replay is mandatory even after all regressions pass.
pub fn preflight(
    record: &ParsedRecord,
    source: &[u8],
    regressions: &[Regression],
) -> Result<Candidate> {
    preflight_inner(record, source, regressions).map_err(|mut failure| {
        if source.len() <= 4 * 1024 * 1024
            && let Ok(contract) = record.artifact("contract")
        {
            failure.subject = Some(Box::new(FailedSubject {
                contract,
                source: source.to_vec(),
            }));
        }
        failure
    })
}
fn preflight_inner(
    record: &ParsedRecord,
    source: &[u8],
    regressions: &[Regression],
) -> Result<Candidate> {
    let c = contract(record)?;
    let terms = c.terms()?;
    for regression in regressions {
        let expected = terms.evaluate(regression.input)?;
        if regression.expected != expected {
            let mut f = fail(
                "regression.contract",
                "ordinary regression contradicts frozen contract",
            );
            f.input = Some(regression.input);
            f.expected = Some(expected);
            f.observed = Some(regression.expected);
            return Err(f);
        }
    }
    let pipeline = trame_encode::IdentityPipeline::new(source)?;
    let vm = trame_vm::Program::from_source(source)?;
    let binary = trame_vm::Program::from_image(pipeline.binary())?;
    // Regressions are evaluated in supplied order before full-domain replay.
    // They never replace exhaustive checking or grant coverage credit.
    for regression in regressions {
        let trace = vm.run(regression.input);
        if trace.result != regression.expected || trace.ticks > c.max_ticks {
            let mut f = fail(
                "regression.result",
                "ordered retained regression failed; witness is smallest known, not a completed full-domain finding",
            );
            f.input = Some(regression.input);
            f.pc = trace.steps.last().map(|s| s.pc);
            f.expected = Some(regression.expected);
            f.observed = Some(trace.result);
            return Err(f);
        }
    }
    let mut coverage = Coverage {
        inputs: 0,
        max_ticks: 0,
        sites: BTreeMap::new(),
        outcomes: BTreeMap::new(),
        paths: BTreeMap::new(),
    };
    let mut stream = Vec::new();
    for k in 0..=u16::MAX {
        let expected = terms.evaluate(k)?;
        let trace = vm.run(k);
        let pc = trace.steps.last().expect("validated return").pc;
        if trace.result != expected {
            let mut f = fail(
                "contract.result",
                "modular candidate changes mathematical observable",
            );
            f.input = Some(k);
            f.pc = Some(pc);
            f.expected = Some(expected);
            f.observed = Some(trace.result);
            return Err(f);
        }
        if trace.ticks > c.max_ticks {
            let mut f = fail(
                "ticks.exceeded",
                format!(
                    "observed {} ticks; contract permits {}",
                    trace.ticks, c.max_ticks
                ),
            );
            f.input = Some(k);
            f.pc = Some(pc);
            return Err(f);
        }
        if let Some(diff) = trame_vm::first_difference(&trace, &binary.run(k)) {
            let mut f = fail("subject.mismatch", diff.detail);
            f.input = Some(k);
            f.pc = Some(diff.pc);
            return Err(f);
        }
        coverage.inputs += 1;
        coverage.max_ticks = coverage.max_ticks.max(trace.ticks);
        hit(&mut coverage.paths, trace.steps.clone(), k);
        for step in &trace.steps {
            hit(&mut coverage.sites, step.pc, k);
            hit(&mut coverage.outcomes, (step.pc, step.outcome), k);
        }
        trace.write_row(k, &mut stream).expect("Vec writer");
    }
    for (pc, op) in vm.instructions().iter().enumerate() {
        let pc = pc as u8;
        let outcomes: &[Outcome] = match op {
            Instruction::Br0(..) => &[Outcome::Zero, Outcome::Nonzero],
            Instruction::Jmp(..) => &[Outcome::Jump],
            Instruction::Ret(..) => &[Outcome::Return],
            _ => &[Outcome::Next],
        };
        for outcome in outcomes {
            if !coverage.outcomes.contains_key(&(pc, *outcome)) {
                let mut f = fail(
                    "coverage.dead",
                    format!(
                        "unreachable {outcome:?} outcome at original PC {pc}; fresh verified proposal required"
                    ),
                );
                f.pc = Some(pc);
                return Err(f);
            }
        }
    }
    Ok(Candidate {
        contract: record.artifact("contract")?,
        source: source.to_vec(),
        binary: pipeline.binary().to_vec(),
        stream,
        coverage,
    })
}

/// A provider-neutral wrapper used ONLY inside the existing charged coordinator
/// dispatch. One call forwards one original answer, including malformed answers.
/// This log limit is defensive storage bounding; it is not attempt authority.
pub struct PromptBuilder<A> {
    inner: A,
    max_logs: usize,
    logs: Vec<Observation>,
    identities: BTreeSet<(String, String, u32)>,
}
#[derive(Clone, Debug)]
pub struct Observation {
    pub run: String,
    pub job: String,
    pub attempt: u32,
    pub source: Option<Artifact>,
    pub contract: Option<Artifact>,
    pub regressions: Option<Artifact>,
    pub reply: Option<Artifact>,
    pub outcome: std::result::Result<(), Failure>,
}
impl<A> PromptBuilder<A> {
    pub fn new(inner: A, max_logs: usize) -> Self {
        Self {
            inner,
            max_logs,
            logs: Vec::new(),
            identities: BTreeSet::new(),
        }
    }
    pub fn observations(&self) -> &[Observation] {
        &self.logs
    }
}
impl<A: trame_jobs::ModelAdapter> trame_jobs::ModelAdapter for PromptBuilder<A> {
    fn generate(
        &mut self,
        job: &trame_jobs::Parsed<trame_jobs::Job>,
        context: &trame_jobs::SealedContext,
    ) -> trame_jobs::Result<trame_jobs::Proposal> {
        let j = job.record();
        if j.role != trame_jobs::Role::Builder
            || self.logs.len() >= self.max_logs
            || !self
                .identities
                .insert((j.run.clone(), j.job.clone(), j.attempt))
        {
            return Err(trame_jobs::Error::Invalid(
                "builder observation limit, duplicate job or wrong role",
            ));
        }
        // Reserve observation before provider call; no malformed/error call vanishes.
        self.logs.push(Observation {
            run: j.run.clone(),
            job: j.job.clone(),
            attempt: j.attempt,
            source: None,
            contract: context.reference("contract").cloned(),
            regressions: context.reference("regressions").cloned(),
            reply: None,
            outcome: Err(fail(
                "proposal.pending",
                "provider did not return a proposal",
            )),
        });
        if j.profile != "um16"
            || context.input("semantics") != Some(trame_alignment::UM16_SEMANTICS)
        {
            self.logs.last_mut().expect("reserved observation").outcome = Err(fail(
                "proposal.semantics",
                "requires exact installed UM16 semantics",
            ));
            return Err(trame_jobs::Error::Invalid("unapproved machine semantics"));
        }
        let proposal = match self.inner.generate(job, context) {
            Ok(proposal) => proposal,
            Err(error) => {
                self.logs.last_mut().expect("reserved observation").outcome =
                    Err(fail("proposal.adapter", error.to_string()));
                return Err(error);
            }
        };
        let observation = self.logs.last_mut().expect("reserved observation");
        observation.reply = Artifact::from_bytes("builder-reply", &proposal.reply_frame).ok();
        let assessment = (|| -> Result<()> {
            let constraints = context
                .input("constraints")
                .ok_or_else(|| fail("proposal.context", "missing constraints"))?;
            if trame_wire::parse_attachment(constraints)? != compact::value!([]) {
                return Err(fail(
                    "proposal.constraints",
                    "only empty additional constraints supported by this adapter assessment",
                ));
            }
            let reply = trame_jobs::parse_reply(&proposal.reply_frame, j)
                .map_err(|e| fail("proposal.reply", e.to_string()))?;
            if reply.record().state != trame_jobs::State::Proposed {
                return Err(fail(
                    "proposal.finding",
                    "non-proposed finding requires external assessment; no candidate",
                ));
            }
            let mut ports = BTreeSet::new();
            for output in &proposal.artifacts {
                if !ports.insert(output.port.as_str()) {
                    return Err(fail("proposal.artifacts", "duplicate output port"));
                }
                let binding = reply
                    .record()
                    .outputs
                    .iter()
                    .find(|b| b.port == output.port)
                    .ok_or_else(|| fail("proposal.artifacts", "unknown output"))?;
                binding.value.verify(&output.bytes)?;
            }
            if ports.len() != 3 {
                return Err(fail("proposal.artifacts", "missing output bytes"));
            }
            let raw = context
                .input("contract")
                .ok_or_else(|| fail("proposal.context", "missing sealed contract"))?;
            let record = trame_wire::parse_record(trame_wire::Kind::Contract, raw)?;
            let controls = context
                .input("regressions")
                .ok_or_else(|| fail("proposal.context", "missing regressions"))?;
            let regressions = parse_regressions(controls)?;
            let output = proposal
                .artifacts
                .iter()
                .find(|a| a.port == "program")
                .ok_or_else(|| fail("proposal.artifacts", "missing program"))?;
            observation.source = Some(Artifact::from_bytes("source", &output.bytes)?);
            preflight(&record, &output.bytes, &regressions)?;
            Ok(())
        })();
        observation.outcome = assessment;
        Ok(proposal) // Never silently repair or rewrite a provider response.
    }
}
pub fn parse_regressions(bytes: &[u8]) -> Result<Vec<Regression>> {
    let value = trame_wire::parse_attachment(bytes)?;
    let entries = value
        .as_array()
        .ok_or_else(|| fail("regression.shape", "expected ordered regression array"))?;
    let mut regressions = Vec::new();
    for entry in entries {
        let object = entry
            .as_object()
            .ok_or_else(|| fail("regression.shape", "regression must be object"))?;
        if object.len() != 2 || !object.contains_key("input") || !object.contains_key("expected") {
            return Err(fail(
                "regression.shape",
                "exact input and expected fields required",
            ));
        }
        let input = entry["input"]
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .ok_or_else(|| fail("regression.shape", "input outside u16"))?;
        let expected: [u16; 3] = compact::from_value(entry["expected"].clone())?;
        regressions.push(Regression { input, expected });
    }
    Ok(regressions)
}
