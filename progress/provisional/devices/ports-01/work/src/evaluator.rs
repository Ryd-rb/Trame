use crate::{
    Result, contracts,
    ir::{
        arithmetic::{Int, binary, shift},
        ir::{Module, Op, Term, Type, Value},
    },
    model::Host,
};
use num_bigint::BigInt;
use num_traits::ToPrimitive;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Data {
    Integer(Int, BigInt),
    Bool(bool),
    Pointer(u64, usize),
    Ticket(String, u64),
}
impl Data {
    pub fn integer(ty: &str, value: impl Into<BigInt>) -> Self {
        let t = Int::parse(ty).unwrap();
        Self::Integer(t, t.check(value.into()).unwrap())
    }
    fn ty(&self) -> Type {
        match self {
            Self::Integer(t, _) => Type::Int(*t),
            Self::Bool(_) => Type::Bool,
            Self::Pointer(..) => Type::Ptr,
            Self::Ticket(s, _) => Type::Ticket(s.clone()),
        }
    }
    fn number(&self) -> Result<(&Int, &BigInt)> {
        if let Self::Integer(t, n) = self {
            Ok((t, n))
        } else {
            Err("value.integer".into())
        }
    }
}
#[derive(Debug)]
pub struct Run {
    pub output: Vec<Data>,
    pub ticks: u64,
    pub sites: Vec<String>,
}
pub fn run(
    source: &[u8],
    function: &str,
    args: Vec<Data>,
    host: &mut Host,
    budget: u64,
) -> Result<Run> {
    if host.model != crate::MODEL {
        return Err("model.revision".into());
    }
    for arg in &args {
        if let Data::Integer(t, n) = arg {
            if ![8, 16, 32, 64, 128].contains(&t.width) {
                return Err("value.integer-width".into());
            }
            t.check(n.clone()).map_err(|e| e.0)?;
        }
    }
    let m = Module::decode(source).map_err(|e| e.0)?;
    m.validate(&contracts()).map_err(|e| e.0)?;
    let mut run = Run {
        output: vec![],
        ticks: host.last_tick(),
        sites: vec![],
    };
    let output = execute(&m, function, args, host, budget, &mut run, 0)?;
    run.output = output;
    Ok(run)
}
fn resolve(v: &Value, locals: &mut BTreeMap<String, Data>) -> Result<Data> {
    match v {
        Value::Local(n) => {
            let d = locals.get(n).ok_or("value.unbound")?.clone();
            if matches!(d, Data::Ticket(..)) {
                locals.remove(n);
            }
            Ok(d)
        }
        Value::Int(t, n) => Ok(Data::Integer(*t, n.clone())),
        Value::Bool(v) => Ok(Data::Bool(*v)),
    }
}
fn values(v: &[Value], locals: &mut BTreeMap<String, Data>) -> Result<Vec<Data>> {
    v.iter().map(|v| resolve(v, locals)).collect()
}
fn tick(run: &mut Run, budget: u64, site: &str) -> Result<()> {
    if run.ticks >= budget {
        return Err("unresolved.step-budget".into());
    }
    run.ticks += 1;
    run.sites.push(site.into());
    Ok(())
}
fn execute(
    m: &Module,
    function: &str,
    args: Vec<Data>,
    host: &mut Host,
    budget: u64,
    run: &mut Run,
    depth: usize,
) -> Result<Vec<Data>> {
    if depth >= 32 {
        return Err("unresolved.frame-bound".into());
    }
    let f = m.function(function).map_err(|e| e.0)?;
    if args.iter().map(Data::ty).collect::<Vec<_>>() != f.inputs {
        return Err("entry.types".into());
    }
    let mut block = &f.blocks[0];
    let mut incoming = args;
    loop {
        let mut locals: BTreeMap<_, _> = block
            .params
            .iter()
            .map(|(n, _)| n.clone())
            .zip(incoming)
            .collect();
        for s in &block.steps {
            if run.ticks >= budget {
                return Err("unresolved.step-budget".into());
            }
            let args = values(&s.args, &mut locals)?;
            let mut next = run.ticks + 1;
            let result = match &s.op {
                Op::IoRead(device, port) => {
                    let t = match &s.out[0].1 {
                        Type::Int(t) => *t,
                        _ => return Err("port.type".into()),
                    };
                    vec![Data::Integer(
                        t,
                        host.port(device, port, false, t.width, None, next)?.into(),
                    )]
                }
                Op::IoWrite(device, port) => {
                    let (t, v) = args[0].number()?;
                    host.port(
                        device,
                        port,
                        true,
                        t.width,
                        Some(v.to_u128().ok_or("port.value")?),
                        next,
                    )?;
                    vec![]
                }
                Op::Submit(device, outbound) => {
                    if device != "dma" {
                        return Err("unsupported.device".into());
                    }
                    let (buffer, offset) = match args[0] {
                        Data::Pointer(b, o) => (b, o),
                        _ => return Err("submit.pointer".into()),
                    };
                    let count = args[1].number()?.1.to_usize().ok_or("loan.bounds")?;
                    vec![Data::Ticket(
                        device.clone(),
                        host.submit(buffer, offset, count, !outbound, next)?,
                    )]
                }
                Op::Finish(device) => {
                    let id = match &args[0] {
                        Data::Ticket(d, id) if d == device => *id,
                        _ => return Err("finish.ticket".into()),
                    };
                    while let Some(event) = host.external.pop_front() {
                        if run.ticks >= budget {
                            return Err("unresolved.step-budget".into());
                        }
                        host.transition(event, next)?;
                        tick(run, budget, "external")?;
                        next = run.ticks + 1;
                    }
                    if run.ticks >= budget {
                        return Err("unresolved.step-budget".into());
                    }
                    let (status, count) = host.finish(id, next)?;
                    vec![Data::integer("u16", status), Data::integer("u64", count)]
                }
                Op::Simple(op) => {
                    if op == "eq" && matches!(args[0], Data::Bool(_)) {
                        vec![Data::Bool(args[0] == args[1])]
                    } else {
                        let (t, a) = args[0].number()?;
                        let b = args.get(1).map(Data::number).transpose()?.map(|(_, n)| n);
                        match op.as_str() {
                            "eq" => vec![Data::Bool(a == b.unwrap())],
                            "lt" => vec![Data::Bool(a < b.unwrap())],
                            "le" => vec![Data::Bool(a <= b.unwrap())],
                            "inv" => vec![Data::Integer(*t, t.wrap(-a - BigInt::from(1u8)))],
                            "shl" | "lsr" | "asr" => vec![Data::Integer(
                                *t,
                                shift(op, *t, a, b.unwrap()).map_err(|e| e.0)?,
                            )],
                            _ => vec![Data::Integer(
                                *t,
                                binary(op, *t, a, b.ok_or("arithmetic.arity")?).map_err(|e| e.0)?,
                            )],
                        }
                    }
                }
                Op::Call(name) => {
                    tick(run, budget, &s.site)?;
                    let out = execute(m, name, args, host, budget, run, depth + 1)?;
                    for ((n, _), v) in s.out.iter().zip(out) {
                        locals.insert(n.clone(), v);
                    }
                    continue;
                }
                _ => return Err("unsupported.operation".into()),
            };
            tick(run, budget, &s.site)?;
            for ((n, _), v) in s.out.iter().zip(result) {
                locals.insert(n.clone(), v);
            }
        }
        tick(run, budget, &block.site)?;
        let edge = match &block.term {
            Term::Ret(v) => return values(v, &mut locals),
            Term::Go(e) => e,
            Term::If(v, a, b) => match resolve(v, &mut locals)? {
                Data::Bool(true) => a,
                Data::Bool(false) => b,
                _ => return Err("condition.type".into()),
            },
            _ => return Err("unsupported.term".into()),
        };
        incoming = values(&edge.args, &mut locals)?;
        block = f
            .blocks
            .iter()
            .find(|b| b.name == edge.target)
            .ok_or("edge.missing")?;
    }
}
