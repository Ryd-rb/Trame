//! Finite evaluation of named pure UM-S predicates. This crate consumes
//! the serialized preoptimization graph. It has no dependency on either
//! native code generator or on an application's compiled implementation.
#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};
use trame_compact::Value as Spec;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contracts, Edge, Function, Op, Step, Term, Value},
};
mod eval;
pub mod source;
use eval::*;

type Result<T> = std::result::Result<T, String>;
const MAX_CASES: u64 = 8_388_608;
const FUEL: u64 = 1_000_000_000;
const ARG_LIMIT: usize = 64;
const LOCAL_LIMIT: usize = 512;
const MAX_DEPTH: usize = 24;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Claim {
    pub function: String,
    pub extents: Vec<u32>,
    pub cases: u64,
    pub ticks: u64,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    pub claims: Vec<Claim>,
    pub cases: u64,
    pub ticks: u64,
}
impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for claim in &self.claims {
            writeln!(
                f,
                "{} {:?} cases={} ticks={}",
                claim.function, claim.extents, claim.cases, claim.ticks
            )?;
        }
        writeln!(
            f,
            "Total predicates={} cases={} ticks={}",
            self.claims.len(),
            self.cases,
            self.ticks
        )
    }
}

/// Each row names a pure bool predicate and one positive exclusive upper
/// bound per i32 parameter. Validate the whole decoded graph first. For
/// every admitted row enumerate the entire Cartesian product. Stop on any
/// unsupported instruction, execution fault, budget stop or counterexample.
pub fn verify(source: &[u8], contracts: &Contracts, claims: &Spec) -> Result<Report> {
    let module = Module::decode(source).map_err(|e| e.to_string())?;
    module.validate(contracts).map_err(|e| e.to_string())?;
    let rows = claims.as_array().ok_or("expected predicate list")?;
    if !(1..=64).contains(&rows.len()) {
        return Err("expected 1..64 finite claims".into());
    }
    let mut names = BTreeSet::new();
    let mut report = Report {
        claims: vec![],
        cases: 0,
        ticks: 0,
    };
    for row in rows {
        let (first, rest) = row
            .as_array()
            .and_then(|v| v.split_first())
            .ok_or("empty claim")?;
        let n = first.as_str().ok_or("predicate name")?;
        if !names.insert(n) || !(1..=8).contains(&rest.len()) {
            return Err(format!("{n}: duplicate or unsupported arity"));
        }
        let pred = module.function(n).map_err(|e| format!("{n}: {e}"))?;
        if pred.outputs != [Type::Bool] || pred.inputs != vec![Type::integer("i32"); rest.len()] {
            return Err(format!(
                "{n}: expected integer arguments and Boolean result"
            ));
        }
        let mut extents = Vec::new();
        let mut cases = 1;
        for axis in rest {
            let end = axis
                .as_u64()
                .filter(|x| (1..=MAX_CASES).contains(x))
                .ok_or("empty or excessive axis")?;
            cases *= end;
            if report.cases + cases > MAX_CASES {
                return Err("finite case budget".into());
            }
            extents.push(end as u32);
        }
        report.cases += cases;
        report.claims.push(Claim {
            function: n.into(),
            extents,
            cases,
            ticks: 0,
        });
    }
    let mut plan = Plan::default();
    for claim in &report.claims {
        plan.load(&module, &claim.function, 0)?;
    }
    let mut left = FUEL;
    for claim in &mut report.claims {
        let start = left;
        let f = plan.names[claim.function.as_str()];
        let mut args = [0i64; 8];
        for case in 0..claim.cases {
            // Mixed-radix expansion is a bijection from [0, product) onto
            // the promised tuples. All radices are strictly positive.
            let mut k = case;
            for (x, &radix) in args.iter_mut().zip(&claim.extents) {
                *x = (k % u64::from(radix)) as i64;
                k /= u64::from(radix);
            }
            let input = &args[..claim.extents.len()];
            let err = |why: &str| format!("{} {input:?}: {why}", claim.function);
            match plan.run(f, input, &mut left, 0).map_err(err)? {
                1 => (),
                0 => return Err(err("counterexample")),
                _ => return Err(err("invalid predicate result")),
            }
        }
        claim.ticks = start - left;
    }
    report.ticks = FUEL - left;
    Ok(report)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Width {
    I32,
    I64,
    U8,
    Flag,
}
fn width(t: &Type) -> Result<Width> {
    match t {
        Type::Bool => Ok(Width::Flag),
        Type::Int(i) => match (i.signed, i.width) {
            (true, 32) => Ok(Width::I32),
            (true, 64) => Ok(Width::I64),
            (false, 8) => Ok(Width::U8),
            _ => Err("unsupported finite width".into()),
        },
        _ => Err("impure predicate dependency".into()),
    }
}
#[derive(Clone, Copy)]
enum Expr {
    Reg(usize),
    Lit(i64),
}
type Vars = BTreeMap<String, usize>;
fn read(v: &Value, vars: &Vars) -> Result<Expr> {
    Ok(match v {
        Value::Bool(v) => Expr::Lit(i64::from(*v)),
        Value::Int(t, n) => {
            width(&Type::Int(*t))?;
            Expr::Lit(i64::try_from(n).map_err(|_| "out of range literal")?)
        }
        Value::Local(n) => Expr::Reg(*vars.get(n).ok_or("unknown scalar")?),
    })
}
fn inputs(values: &[Value], vars: &Vars) -> Result<Vec<Expr>> {
    if values.len() > ARG_LIMIT {
        return Err("finite arity".into());
    }
    values.iter().map(|arg| read(arg, vars)).collect()
}

struct Branch {
    dest: usize,
    args: Vec<Expr>,
}
enum End {
    Return(Expr),
    Go(Branch),
    Test(Expr, Branch, Branch),
}
struct Block {
    params: usize,
    steps: Vec<Inst>,
    end: End,
}
struct Body(Vec<Block>);
#[derive(Default)]
struct Plan {
    names: BTreeMap<String, usize>,
    bodies: Vec<Body>,
    visiting: BTreeSet<String>,
}
impl Plan {
    fn load(&mut self, module: &Module, n: &str, depth: usize) -> Result<usize> {
        if let Some(&v) = self.names.get(n) {
            return Ok(v);
        }
        if depth >= MAX_DEPTH || !self.visiting.insert(n.to_owned()) {
            return Err("cyclic or excessive finite call chain".into());
        }
        let f = module.function(n).map_err(|e| e.to_string())?;
        if f.outputs.len() != 1 || f.inputs.len() > ARG_LIMIT {
            return Err(format!("{n}: expected closed scalar function"));
        }
        for t in f.inputs.iter().chain(&f.outputs) {
            width(t)?;
        }
        // Inspect every block and every dependency, even for an unselected
        // arm. No effects, storage or external data can enter an evaluation.
        for b in &f.blocks {
            for step in &b.steps {
                if let Op::Call(callee) = &step.op {
                    self.load(module, callee, depth + 1)?;
                }
            }
        }
        let body = self.body(f).map_err(|e| format!("{n}: {e}"))?;
        let i = self.bodies.len();
        self.bodies.push(body);
        self.names.insert(n.to_owned(), i);
        self.visiting.remove(n);
        Ok(i)
    }
    fn body(&self, f: &Function) -> Result<Body> {
        let mut blocks = Vec::new();
        let indices = f
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| (&b.name, i))
            .collect::<BTreeMap<_, _>>();
        for b in &f.blocks {
            if b.params.len() > ARG_LIMIT || b.params.len() + b.steps.len() > LOCAL_LIMIT {
                return Err("finite block size".into());
            }
            let mut vars = Vars::new();
            for (n, t) in &b.params {
                width(t)?;
                vars.insert(n.clone(), vars.len());
            }
            let mut steps = Vec::new();
            for step in &b.steps {
                let [(n, t)] = step.out.as_slice() else {
                    return Err("unsupported effect or result".into());
                };
                let w = width(t)?;
                let operands = inputs(&step.args, &vars)?;
                let code = opcode(step, w, &self.names)?;
                steps.push(Inst {
                    code,
                    operands,
                    width: w,
                });
                if vars.insert(n.to_owned(), vars.len()).is_some() {
                    return Err("redefined scalar".into());
                }
            }
            let jump = |edge: &Edge| -> Result<Branch> {
                Ok(Branch {
                    dest: *indices.get(&edge.target).ok_or("missing block")?,
                    args: inputs(&edge.args, &vars)?,
                })
            };
            let end = match &b.term {
                Term::Ret(vals) if vals.len() == 1 => End::Return(read(&vals[0], &vars)?),
                Term::Go(q) => End::Go(jump(q)?),
                Term::If(test, yes, no) => End::Test(read(test, &vars)?, jump(yes)?, jump(no)?),
                _ => return Err("unsupported finite transfer".into()),
            };
            blocks.push(Block {
                params: b.params.len(),
                steps,
                end,
            });
        }
        Ok(Body(blocks))
    }
}
