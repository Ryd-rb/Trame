//! Native specialization for the full-array invocation API only. Input
//! comes exclusively from this crate's checked, freshly expanded !k2 source.
//! Commands, symbols and types can never contain arbitrary host expressions.
use super::{Expansion, Result};
use std::collections::BTreeMap;
use std::fmt::Write;
use trame_systems_ir_provisional::{Type, ir::*};
#[rustfmt::skip]
#[path = "../../native/lower/structure.rs"]
mod structure;
mod counted;
mod mask;
mod scalar;
mod window;

fn val(v: &Value) -> String {
    match v {
        Value::Local(n) => format!("v_{n}"),
        Value::Bool(v) => v.to_string(),
        Value::Int(t, x) => format!("({x}{}{})", if t.signed { 'i' } else { 'u' }, t.width),
    }
}
fn ty(t: &Type) -> &'static str {
    match t {
        Type::Ptr => "usize",
        Type::Bool => "bool",
        Type::Int(i) if i.signed && i.width == 32 => "i32",
        _ => unreachable!("kernel scalar"),
    }
}
fn tuple(fields: impl Iterator<Item = String>) -> String {
    let mut t = "(".to_owned();
    for x in fields {
        write!(t, "{x},").unwrap();
    }
    t.push(')');
    t
}
fn args(v: &[Value]) -> String {
    tuple(v.iter().map(val))
}
fn bindings(b: &Block) -> String {
    tuple(b.params.iter().map(|(n, _)| format!("v_{n}")))
}

pub(super) fn emit(kernel: &Expansion) -> Result<String> {
    let mut out = String::from(
        "#[allow(non_snake_case,unused_variables,unused_parens,dead_code,clippy::all)] pub mod flat {use super::Fault;\n",
    );
    out.push_str(include_str!("flat.in.rs"));
    out.push('\n');
    let mut known = scalar::Costs::new();
    let mut small = BTreeMap::new();
    for d in &kernel.module.decls {
        let Decl::Function(f) = d else {
            return Err("kernel declaration".into());
        };
        let inline = inline_cost(f, &small);
        emit_function(&mut out, f, &mut known, inline.is_some())?;
        if let Some(size) = inline {
            small.insert(f.name.clone(), size);
        }
    }
    out.push_str("}\n");
    Ok(out)
}

// Charge every nested call site, including repeated uses. This keeps small
// packed reads and writes inline without duplicating an unbounded call tree.
// This is an emission size hint only. It never affects the logical clock.
fn inline_cost(f: &Function, small: &BTreeMap<String, usize>) -> Option<usize> {
    if f.blocks.len() > 6 {
        return None;
    }
    let mut size = f.blocks.len();
    for step in f.blocks.iter().flat_map(|b| &b.steps) {
        size += 1;
        if let Op::Call(name) = &step.op {
            size += small.get(name)?;
        }
        if size > 56 {
            return None;
        }
    }
    Some(size)
}

fn emit_function(
    out: &mut String,
    f: &Function,
    known: &mut scalar::Costs,
    inline: bool,
) -> Result<()> {
    let id = &f.name;
    let ret = tuple(f.outputs.iter().map(|t| ty(t).into()));
    let mut params = String::new();
    let mut inputs = String::new();
    let mut call = String::new();
    let mut loans = String::new();
    let mut ordinal = 0;
    for (n, t) in &f.blocks[0].params {
        write!(params, ",v_{n}:{}", ty(t)).unwrap();
        if *t == Type::Ptr {
            write!(inputs, ",v_{n}:&mut [[u8;4]]").unwrap();
            write!(loans, "v_{n},").unwrap();
            write!(call, ",{ordinal}").unwrap();
            ordinal += 1;
        } else {
            write!(inputs, ",v_{n}:{}", ty(t)).unwrap();
            write!(call, ",v_{n}").unwrap();
        }
    }
    writeln!(
        out,
        "pub fn v_{id}(fuel:&mut u64{inputs})->Result<{ret},Fault>{{
        f_{id}(&mut Run{{buffers:&mut [{loans}],fuel}}{call})
    }}"
    )
    .unwrap();
    if scalar::emit(out, f, &params, &call, &ret, known)? {
        return Ok(());
    }
    let guard = window::guard(f);
    if guard.is_some() || inline {
        out.push_str("#[inline(always)]\n");
    }
    writeln!(
        out,
        "fn f_{id}(r:&mut Run<'_,'_>{params})->Result<{ret},Fault>{{"
    )
    .unwrap();
    if let Some(check) = guard {
        out.push_str(&check);
    }
    let ids = f
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i))
        .collect::<BTreeMap<_, _>>();
    let edges: Vec<Vec<usize>> = f
        .blocks
        .iter()
        .map(|b| match &b.term {
            Term::Go(e) => vec![ids[e.target.as_str()]],
            Term::If(_, a, b) => vec![ids[a.target.as_str()], ids[b.target.as_str()]],
            Term::Ret(_) => vec![],
            _ => unreachable!("closed kernel"),
        })
        .collect();
    let plan =
        structure::layout(&edges).ok_or_else(|| format!("{id}: missing structured layout"))?;
    groups(out, f, &ids, &plan, &mut vec![], known)?;
    out.push_str("}\n");
    Ok(())
}

fn groups(
    out: &mut String,
    f: &Function,
    ids: &BTreeMap<&str, usize>,
    plan: &[structure::Group],
    loops: &mut Vec<usize>,
    known: &scalar::Costs,
) -> Result<()> {
    for group in plan.iter().skip(1).rev() {
        let index = group.head;
        let b = &f.blocks[index];
        writeln!(
            out,
            "let {}:{}='exit_{index}:{{",
            bindings(b),
            tuple(b.params.iter().map(|(_, t)| ty(t).into()))
        )
        .unwrap();
    }
    for (i, group) in plan.iter().enumerate() {
        let h = group.head;
        if i != 0 {
            out.push_str("};\n");
        }
        let b = &f.blocks[h];
        if !group.body.is_empty() {
            if let Some(fast) = counted::guard(f, group, ids, loops, known) {
                out.push_str(&fast);
            }
            let vars = bindings(b);
            writeln!(
                out,
                "let mut carry_{h}={vars}; 'repeat_{h}:loop{{let {vars}=carry_{h};"
            )
            .unwrap();
            loops.push(h);
            groups(out, f, ids, &group.body, loops, known)?;
            loops.pop();
            out.push_str("}\n");
            continue;
        }
        let edge = |e: &Edge| {
            let dest = ids[e.target.as_str()];
            let values = args(&e.args);
            if loops.contains(&dest) {
                format!("carry_{dest}={values};continue 'repeat_{dest};")
            } else {
                format!("break 'exit_{dest} {values};")
            }
        };
        let charge = steps(out, &b.steps, known)?;
        writeln!(out, "r.take({charge})?;").unwrap();
        match &b.term {
            Term::Ret(v) => writeln!(out, "return Ok({});", args(v)),
            Term::Go(e) => writeln!(out, "{}", edge(e)),
            Term::If(v, a, z) => {
                writeln!(out, "if {}{{ {} }}else{{ {} }}", val(v), edge(a), edge(z))
            }
            _ => unreachable!("closed kernel"),
        }
        .unwrap();
    }
    Ok(())
}

fn word_access(seq: &[Step]) -> Result<(&Value, &Value, &Step)> {
    let [cast, mul, off, access] = seq else {
        return Err("missing word access".into());
    };
    let wide = Type::integer("i128");
    let local = |s: &Step| Value::Local(s.out[0].0.clone());
    if !matches!(&cast.op,Op::Cast(t) if t.signed && t.width==128)
        || cast.out[0].1 != wide
        || !matches!(&mul.op,Op::Simple(n) if n=="mulw")
        || mul.args[0] != local(cast)
        || !matches!(&mul.args[1],Value::Int(_,x) if *x==4.into())
        || !matches!(&off.op,Op::Simple(n) if n=="off")
        || off.args[1] != local(mul)
        || access.args[0] != local(off)
    {
        return Err("unexpected indexed word lowering".into());
    }
    Ok((&off.args[0], &cast.args[0], access))
}

fn access(out: &mut String, access: &Step, slot: &str) -> Result<()> {
    let word = Type::integer("i32");
    match &access.op {
        Op::Load(t) if *t == word => writeln!(
            out,
            "let v_{}=i32::from_le_bytes(*{slot});",
            access.out[0].0
        )
        .unwrap(),
        Op::Store(t) if *t == word => {
            writeln!(out, "*{slot}={}.to_le_bytes();", val(&access.args[1])).unwrap()
        }
        _ => return Err("nonword access".into()),
    }
    Ok(())
}

// An infallible prefix may be computed before its charge. It cannot change
// storage. Faulting ops reserve fuel first and spend a tick only on success.
// Return the still uncharged prefix plus the terminating instruction.
fn steps(out: &mut String, seq: &[Step], known: &scalar::Costs) -> Result<usize> {
    let mut i = 0;
    let mut pure = 0;
    let mut masks = mask::Masks::default();
    while i < seq.len() {
        let s = &seq[i];
        let bounded = masks.bounded(s);
        masks.record(s, known);
        if matches!(&s.op,Op::Cast(t) if t.width==128) {
            let (buf, index, op) = word_access(seq.get(i..i + 4).ok_or("short word access")?)?;
            let slot = format!("r.slot({pure},{},{})?", val(buf), val(index));
            access(out, op, &slot)?;
            i += 4;
            pure = 0;
            continue;
        }
        let a = s.args.iter().map(val).collect::<Vec<_>>();
        let x = || &a[0];
        let y = || &a[1];
        let mut charged = false;
        let expr = match &s.op {
            Op::Call(name) => {
                let lhs = tuple(s.out.iter().map(|(n, _)| format!("v_{n}")));
                if let Some(summary) = known.get(name) {
                    let cost = summary.ticks;
                    // Bound speculative arithmetic across runs of calls.
                    // Never move it across a store, possible fault or edge.
                    if pure + cost + 1 > scalar::GROUP_TICKS {
                        writeln!(out, "r.take({pure})?;").unwrap();
                        pure = 0;
                    }
                    writeln!(out, "let {lhs}=s_{name}({});", a.join(",")).unwrap();
                    pure += cost + 1;
                    i += 1;
                    continue;
                }
                writeln!(
                    out,
                    "r.take({})?;let {lhs}=f_{name}(r,{})?;",
                    pure + 1,
                    a.join(",")
                )
                .unwrap();
                i += 1;
                pure = 0;
                continue;
            }
            Op::Cast(t) if t.width == 64 && t.signed => format!("i64::from({})", x()),
            Op::Cast(t) if t.width == 32 && t.signed => {
                charged = true;
                format!(
                    "r.checked({pure},i32::try_from({}).ok(),Fault::Integer)?",
                    x()
                )
            }
            Op::Cast(t) if t.width == 8 && bounded => format!("({} as u8)", x()),
            Op::Cast(t) if t.width == 8 => {
                charged = true;
                writeln!(out, "r.take({})?;", pure + 1).unwrap();
                format!(
                    "match u8::try_from({}){{Ok(x)=>x,Err(_)=>{{*r.fuel+=1;return Err(Fault::Integer)}}}}",
                    x()
                )
            }
            Op::Simple(op) => match op.as_str() {
                "add" | "sub" | "mul" | "rem" | "div" => {
                    if let Some(value) = scalar::fold(s) {
                        format!("({value}i32)")
                    } else {
                        charged = true;
                        format!(
                            "r.checked({pure},{}.checked_{op}({}),Fault::Integer)?",
                            x(),
                            y()
                        )
                    }
                }
                "addw" | "subw" | "mulw" => format!("{}.wrapping_{}({})", x(), &op[..3], y()),
                "inv" => format!("!{}", x()),
                "and" | "or" | "xor" | "lt" | "le" | "eq" => {
                    let sym = match op.as_str() {
                        "and" => "&",
                        "or" => "|",
                        "xor" => "^",
                        "lt" => "<",
                        "le" => "<=",
                        _ => "==",
                    };
                    format!("{} {sym} {}", x(), y())
                }
                "shl" | "lsr" | "asr" => {
                    let left = if op == "lsr" {
                        format!("({} as u32)", x())
                    } else {
                        x().clone()
                    };
                    if bounded {
                        let sym = if op == "shl" { "<<" } else { ">>" };
                        format!("({left} {sym} {}) as i32", y())
                    } else if matches!(s.args[1], Value::Int(_, _)) {
                        return Err("invalid static shift".into());
                    } else {
                        charged = true;
                        let method = if op == "shl" {
                            "checked_shl"
                        } else {
                            "checked_shr"
                        };
                        format!(
                            "r.checked({pure},{left}.{method}(u32::from({})).map(|n|n as i32),Fault::Shift)?",
                            y()
                        )
                    }
                }
                "select" => format!("if {}{{ {} }}else{{ {} }}", x(), y(), a[2]),
                _ => return Err(format!("unsupported kernel op {op}")),
            },
            _ => return Err("unsupported kernel step".into()),
        };
        writeln!(out, "let v_{}={expr};", s.out[0].0).unwrap();
        i += 1;
        pure = if charged { 0 } else { pure + 1 };
    }
    Ok(pure + 1)
}
