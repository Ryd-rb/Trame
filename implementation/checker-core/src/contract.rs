use crate::{
    Result,
    compact::{self, Value},
    invalid, unresolved,
};
use num_bigint::BigInt;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Expr {
    Literal(u16),
    Input,
    Binary(Op, Box<Expr>, Box<Expr>),
    If(Box<Predicate>, Box<Expr>, Box<Expr>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Predicate {
    op: Compare,
    a: Expr,
    b: Expr,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Compare {
    Le,
    Lt,
    Eq,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contract {
    outputs: [Expr; 3],
    max_ticks: u8,
    revision: u32,
    objective: String,
    raw: Vec<u8>,
}
impl Contract {
    pub fn max_ticks(&self) -> u8 {
        self.max_ticks
    }
    pub fn revision(&self) -> u32 {
        self.revision
    }
    pub fn objective(&self) -> &str {
        &self.objective
    }
    pub fn raw(&self) -> &[u8] {
        &self.raw
    }
}
fn node(n: &mut usize, d: usize) -> Result<()> {
    *n += 1;
    if *n > 255 || d > 32 {
        Err(unresolved(
            "contract.limit",
            "maximum 255 nodes and root-to-leaf length 32",
        ))
    } else {
        Ok(())
    }
}
fn expr(v: &Value, n: &mut usize, d: usize) -> Result<Expr> {
    node(n, d)?;
    match v {
        Value::Number(_) => Ok(Expr::Literal(v.uint(65535)? as u16)),
        Value::String(s) if s == "k" => Ok(Expr::Input),
        Value::Array(a) => match a.first().and_then(|v| v.string().ok()) {
            Some("if") if a.len() == 4 => Ok(Expr::If(
                Box::new(pred(&a[1], n, d + 1)?),
                Box::new(expr(&a[2], n, d + 1)?),
                Box::new(expr(&a[3], n, d + 1)?),
            )),
            Some(op @ ("add" | "sub" | "mul")) if a.len() == 3 => Ok(Expr::Binary(
                match op {
                    "add" => Op::Add,
                    "sub" => Op::Sub,
                    _ => Op::Mul,
                },
                Box::new(expr(&a[1], n, d + 1)?),
                Box::new(expr(&a[2], n, d + 1)?),
            )),
            _ => Err(invalid(
                "contract.expression",
                "unknown expression or arity",
            )),
        },
        _ => Err(invalid("contract.expression", "invalid expression")),
    }
}
fn pred(v: &Value, n: &mut usize, d: usize) -> Result<Predicate> {
    node(n, d)?;
    let a = v.array()?;
    if a.len() != 3 {
        return Err(invalid("contract.predicate", "predicate arity"));
    }
    let op = match a[0].string()? {
        "le" => Compare::Le,
        "lt" => Compare::Lt,
        "eq" => Compare::Eq,
        _ => return Err(invalid("contract.predicate", "unknown comparison")),
    };
    Ok(Predicate {
        op,
        a: expr(&a[1], n, d + 1)?,
        b: expr(&a[2], n, d + 1)?,
    })
}
pub fn parse_contract(raw: &[u8]) -> Result<Contract> {
    let v = compact::parse(raw)?;
    let o = v.fields(&[
        "format",
        "profile",
        "revision",
        "objective",
        "input",
        "outputs",
        "maxTicks",
        "effects",
    ])?;
    if o["format"].string()? != "um.contract/1"
        || o["profile"].string()? != "UM16"
        || o["input"].string()? != "u16"
    {
        return Err(unresolved(
            "contract.profile",
            "unsupported contract format, profile or domain",
        ));
    }
    let revision = o["revision"].uint(2147483647)? as u32;
    if revision == 0 {
        return Err(invalid("contract.revision", "revision must be positive"));
    }
    let objective = o["objective"].string()?;
    if objective.is_empty()
        || objective.len() > 96
        || !objective.bytes().enumerate().all(|(i, b)| {
            b.is_ascii_lowercase()
                || b.is_ascii_digit()
                || (i > 0 && matches!(b, b'.' | b'_' | b'-'))
        })
    {
        return Err(invalid("contract.objective", "invalid objective ID"));
    }
    if !o["effects"].array()?.is_empty() {
        return Err(invalid("contract.effects", "UM16 has no effects"));
    }
    let max_ticks = o["maxTicks"].uint(64)? as u8;
    if max_ticks == 0 {
        return Err(invalid("contract.ticks", "bound must be positive"));
    }
    let a = o["outputs"].array()?;
    if a.len() != 3 {
        return Err(invalid("contract.outputs", "expected triple"));
    }
    let mut n = 0;
    let outputs = [
        expr(&a[0], &mut n, 1)?,
        expr(&a[1], &mut n, 1)?,
        expr(&a[2], &mut n, 1)?,
    ];
    Ok(Contract {
        outputs,
        max_ticks,
        revision,
        objective: objective.into(),
        raw: raw.to_vec(),
    })
}
fn eval(e: &Expr, k: u16) -> BigInt {
    match e {
        Expr::Literal(v) => BigInt::from(*v),
        Expr::Input => BigInt::from(k),
        Expr::Binary(op, a, b) => {
            let a = eval(a, k);
            let b = eval(b, k);
            match op {
                Op::Add => a + b,
                Op::Sub => a - b,
                Op::Mul => a * b,
            }
        }
        Expr::If(p, a, b) => {
            let x = eval(&p.a, k);
            let y = eval(&p.b, k);
            let yes = match p.op {
                Compare::Le => x <= y,
                Compare::Lt => x < y,
                Compare::Eq => x == y,
            };
            eval(if yes { a } else { b }, k)
        }
    }
}
pub fn evaluate(c: &Contract, k: u16) -> Result<[u16; 3]> {
    let mut result = [0; 3];
    for (i, e) in c.outputs.iter().enumerate() {
        let value = eval(e, k);
        result[i] = u16::try_from(&value).map_err(|_| {
            invalid(
                "contract.range",
                format!("output {i} is outside u16: {value}"),
            )
            .at(k)
        })?;
    }
    Ok(result)
}
/// Exhaustively compare outputs and non-result constraints. A discrepancy is a
/// formalization counterexample, never proof that the human objective is impossible.
pub fn compare_contracts(a: &Contract, b: &Contract) -> Result<()> {
    if a.objective != b.objective || a.revision != b.revision || a.max_ticks != b.max_ticks {
        return Err(invalid(
            "alignment.constraints",
            "objective, revision or time bound differs",
        ));
    }
    for k in 0..=u16::MAX {
        if evaluate(a, k)? != evaluate(b, k)? {
            return Err(invalid("alignment.result", "contract outputs differ").at(k));
        }
    }
    Ok(())
}
