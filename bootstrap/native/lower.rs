//! Small, temporary backend for scalar, single-threaded, closed UM-S modules.
//! Generate checked expressions, simultaneous edge arguments and a block loop.
//! Unsupported operations fail the build, including in otherwise dead code.
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};
use trame_systems_ir_provisional::{Module, Type, arithmetic::Int, ir::*};

fn integer(i: &Int) -> String {
    format!("{}{}", if i.signed { 'i' } else { 'u' }, i.width)
}
fn ty(t: &Type) -> String {
    match t {
        Type::Int(i) => integer(i),
        Type::Ptr => "Ptr".into(),
        Type::Bool => "bool".into(),
        _ => panic!("unsupported group type"),
    }
}

fn name(s: &str) -> String {
    assert!(
        s.is_ascii() && !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    );
    format!("v_{s}")
}
fn value(v: &Value) -> String {
    match v {
        Value::Local(n) => name(n),
        Value::Int(t, x) => format!("({x}{})", integer(t)),
        Value::Bool(v) => v.to_string(),
    }
}
fn tuple(items: impl Iterator<Item = String>) -> String {
    let mut s = String::from("(");
    for a in items {
        write!(s, "{a},").unwrap()
    }
    s.push(')');
    s
}
fn arguments(v: &[Value]) -> String {
    tuple(v.iter().map(value))
}
fn narrow(t: &Type) -> usize {
    match t {
        Type::Int(i) => (i.width / 8) as usize,
        Type::Bool => 1,
        _ => panic!("typed scalar required"),
    }
}

fn expression(s: &Step) -> String {
    // Signature and arity have already been checked by the UM-S validator.
    let a = s.args.iter().map(value).collect::<Vec<_>>();
    let x = || &a[0];
    let y = || &a[1];
    let scalar = match &s.op {
        Op::Simple(op) => match op.as_str() {
            "add" | "sub" | "mul" | "rem" | "div" => {
                format!("{}.checked_{op}({}).ok_or(Fault::Integer)?", x(), y())
            }
            "addw" | "subw" | "mulw" => format!("{}.wrapping_{}({})", x(), &op[..3], y()),
            "and" | "or" | "xor" | "lt" | "le" | "eq" => {
                let token = match op.as_str() {
                    "and" => "&",
                    "or" => "|",
                    "xor" => "^",
                    "lt" => "<",
                    "le" => "<=",
                    _ => "==",
                };
                format!("{} {token} {}", x(), y())
            }
            "inv" => format!("!{}", x()),
            "select" => format!("if {} {{ {} }} else {{ {} }}", x(), y(), a[2]),
            "shl" | "asr" => format!(
                "{}.checked_{}(u32::from({})).ok_or(Fault::Shift)?",
                x(),
                if op == "shl" { "shl" } else { "shr" },
                y()
            ),
            "lsr" => {
                let Type::Int(t) = &s.out[0].1 else {
                    panic!("shift")
                };
                format!(
                    "({} as u{}).checked_shr(u32::from({})).ok_or(Fault::Shift)? as {}",
                    x(),
                    t.width,
                    y(),
                    integer(t)
                )
            }
            "off" => format!("ctx.off({},{})?", x(), y()),
            "pos" => format!("ctx.position({})?", x()),
            _ => panic!("unsupported operation {op}"),
        },
        Op::Cast(t) => format!(
            "{}::try_from({}).map_err(|_|Fault::Integer)?",
            integer(t),
            x()
        ),
        Op::Bits(t) => format!("{} as {}", x(), integer(t)),
        Op::Call(f) => {
            let mut args = String::from("ctx");
            for arg in &a {
                write!(args, ",{arg}").unwrap()
            }
            return format!("{}({args})?", name(f));
        }
        Op::Load(Type::Bool) => format!(
            "match ctx.read::<1>({})?[0] {{0=>false,1=>true,_=>return Err(Fault::Boolean)}}",
            x()
        ),
        Op::Load(t) => format!(
            "{}::from_le_bytes(ctx.read::<{}>({})?)",
            ty(t),
            narrow(t),
            x()
        ),
        Op::Store(Type::Bool) => return format!("ctx.write({},[u8::from({})])?", x(), y()),
        Op::Store(t) => {
            return format!("ctx.write::<{}>({},{}.to_le_bytes())?", narrow(t), x(), y());
        }
        other => panic!("unavailable service or operation {other:?}"),
    };
    format!("({scalar},)")
}

fn edge(f: &Function, e: &Edge) -> String {
    let index = f.blocks.iter().position(|b| b.name == e.target).unwrap();
    let args = e.args.iter().map(value).collect::<Vec<_>>().join(",");
    format!("Block::B{index}({args})")
}
fn function(out: &mut String, f: &Function) {
    let params = &f.blocks[0].params;
    let results = tuple(f.outputs.iter().map(ty));
    // Include the small checked callers around a read or a write. Inlining
    // only the straight-line access chain can make the enclosing operation
    // too large for LLVM to inline at the call site. Count terminators too.
    // The guest's tick, fault, branch and access sites remain in order.
    if f.blocks.len() <= 5 && f.blocks.iter().map(|b| 1 + b.steps.len()).sum::<usize>() <= 9 {
        out.push_str("#[inline(always)]\n");
    }
    write!(
        out,
        "pub fn {}<const TRACE:bool>(ctx:&mut Machine<'_, '_, TRACE>",
        name(&f.name)
    )
    .unwrap();
    for (n, t) in params {
        write!(out, ",{}:{}", name(n), ty(t)).unwrap()
    }
    writeln!(out, ")-> Result<{results},Fault>{{").unwrap();
    if let [b] = f.blocks.as_slice()
        && let Term::Ret(values) = &b.term
    {
        steps(out, f, b);
        writeln!(out, "Ok({})}}", arguments(values)).unwrap();
        return;
    }
    out.push_str("enum Block {");
    for (i, b) in f.blocks.iter().enumerate() {
        let ts = b
            .params
            .iter()
            .map(|(_, t)| ty(t))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(out, "B{i}({ts}),").unwrap();
    }
    let initial = params
        .iter()
        .map(|(n, _)| name(n))
        .collect::<Vec<_>>()
        .join(",");
    writeln!(
        out,
        "}} let mut block=Block::B0({initial}); loop {{ block=match block {{"
    )
    .unwrap();
    for (i, b) in f.blocks.iter().enumerate() {
        let ns = b
            .params
            .iter()
            .map(|(n, _)| name(n))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(out, "Block::B{i}({ns})=>{{").unwrap();
        steps(out, f, b);
        match &b.term {
            Term::Ret(v) => writeln!(out, "return Ok({});", arguments(v)).unwrap(),
            Term::Go(e) => writeln!(out, "{}", edge(f, e)).unwrap(),
            Term::If(test, yes, no) => writeln!(
                out,
                "if ctx.branch({}){{ {} }}else{{ {} }}",
                value(test),
                edge(f, yes),
                edge(f, no)
            )
            .unwrap(),
            _ => panic!("unavailable terminator"),
        }
        writeln!(out, "}}").unwrap();
    }
    out.push_str("};}}\n");
}

fn steps(out: &mut String, f: &Function, b: &Block) {
    for step in &b.steps {
        let lhs = tuple(step.out.iter().map(|(n, _)| name(n)));
        let rhs = expression(step);
        writeln!(
            out,
            "ctx.tick({:?},{:?})?; let {lhs}={rhs};",
            f.name, step.site
        )
        .unwrap();
    }
    writeln!(out, "ctx.tick({:?},{:?})?;", f.name, b.site).unwrap();
}

fn depth(
    m: &Module,
    f: &Function,
    path: &mut BTreeSet<String>,
    known: &mut BTreeMap<String, usize>,
) -> usize {
    if let Some(&v) = known.get(&f.name) {
        return v;
    }
    assert!(
        path.len() < 64 && path.insert(f.name.clone()),
        "unproved recursion or call depth"
    );
    let mut max = 1;
    for s in f.blocks.iter().flat_map(|b| &b.steps) {
        if let Op::Call(name) = &s.op {
            max = max.max(1 + depth(m, m.function(name).unwrap(), path, known));
        }
    }
    path.remove(&f.name);
    assert!(max <= 64);
    known.insert(f.name.clone(), max);
    max
}
pub fn module(out: &mut String, id: &str, m: &Module, contracts: &Contracts) {
    m.validate(contracts).expect("typed, closed module");
    assert!(id.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'));
    // Localized style allowances apply only to mechanical, checked output.
    writeln!(out,"#[allow(non_snake_case,unused_variables,unused_parens,clippy::all)] pub mod {id} {{ use super::*;").unwrap();
    let mut known = BTreeMap::new();
    for d in &m.decls {
        let Decl::Function(f) = d else {
            panic!("unlinked declaration")
        };
        depth(m, f, &mut BTreeSet::new(), &mut known);
        function(out, f);
    }
    out.push_str("}\n");
}
