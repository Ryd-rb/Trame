//! Lift closed, read-only byte computations to borrowed slices. No instruction
//! can observe a host pointer, mutate memory or change the machine clock in
//! the speculative graph. Every failure reruns the original graph.
use super::*;
use shift::{params, result, simple};

// Require both edges, every operand and the complete effect order. The
// validated function signature also fixes the block parameter types.
pub(super) fn reader(f: &Function) -> bool {
    let u = Type::integer("u64");
    let wide = Type::integer("u16");
    let [entry, read, eof] = f.blocks.as_slice() else {
        return false;
    };
    if f.inputs != [Type::Ptr, u.clone(), u] || f.outputs != [wide.clone()] {
        return false;
    }
    let [cmp] = entry.steps.as_slice() else {
        return false;
    };
    let Term::If(test, yes, no) = &entry.term else {
        return false;
    };
    let head = params(entry);
    let [p, n, i] = head.as_slice() else {
        return false;
    };
    let Term::Ret(sentinel) = &eof.term else {
        return false;
    };
    let Type::Int(t) = wide else { unreachable!() };
    if !simple(cmp, "lt", &[i.clone(), n.clone()])
        || result(cmp, &Type::Bool).as_ref() != Some(test)
        || yes.target != read.name
        || yes.args != [p.clone(), i.clone()]
        || no.target != eof.name
        || !no.args.is_empty()
        || !eof.steps.is_empty()
        || sentinel != &[Value::Int(t, 256.into())]
    {
        return false;
    }
    let [cast, off, load, extend] = read.steps.as_slice() else {
        return false;
    };
    let args = params(read);
    let [p, i] = args.as_slice() else {
        return false;
    };
    let d = Type::integer("i128");
    let byte = Type::integer("u8");
    let (Some(delta), Some(ptr), Some(b), Some(v)) = (
        result(cast, &d),
        result(off, &Type::Ptr),
        result(load, &byte),
        result(extend, &wide),
    ) else {
        return false;
    };
    matches!(cast.op, Op::Cast(t) if Type::Int(t) == d)
        && cast.args == std::slice::from_ref(i)
        && simple(off, "off", &[p.clone(), delta])
        && matches!(&load.op, Op::Load(t) if *t == byte)
        && load.args == [ptr]
        && matches!(extend.op, Op::Cast(t) if Type::Int(t) == wide)
        && extend.args == [b]
        && matches!(&read.term, Term::Ret(vs) if vs == &[v])
}

pub(super) fn ty_for(t: &Type) -> String {
    if *t == Type::Ptr {
        "&[u8]".into()
    } else {
        ty(t)
    }
}

// Reserve a whole block locally, including its terminator. Nested calls
// return their remaining credit. Reordering *reservations* is invisible:
// failures commit nothing and retry from the original instruction clock.
pub(super) fn steps_for(out: &mut String, b: &Block) {
    writeln!(
        out,
        "fuel=fuel.checked_sub({}u64).ok_or(Fault::Limit)?;",
        b.steps.len() + 1
    )
    .unwrap();
    for step in &b.steps {
        let lhs = tuple(step.out.iter().map(|(id, _)| name(id)));
        if let Op::Call(callee) = &step.op {
            write!(out, "let ({lhs},left)=slice_{}(fuel", name(callee)).unwrap();
            for a in &step.args {
                write!(out, ",{}", value(a)).unwrap();
            }
            out.push_str(")?; fuel=left;\n");
        } else {
            writeln!(out, "let {lhs}={};", expression(step)).unwrap();
        }
    }
}

type Eligibility = BTreeMap<String, bool>;

// Validate the full call graph before planning. Cache only the eligibility
// bit for shared dependencies, including rejections. Never retain all bodies.
fn compile(m: &Module, f: &Function, memo: &mut Eligibility) -> bool {
    if let Some(ok) = memo.get(&f.name) {
        return *ok;
    }
    let ok = eligible(m, f, memo).is_some();
    memo.insert(f.name.clone(), ok);
    ok
}
fn eligible(m: &Module, f: &Function, memo: &mut Eligibility) -> Option<()> {
    if f.outputs.contains(&Type::Ptr) {
        return None;
    }
    if reader(f) {
        return Some(());
    }
    let mut reads = false;
    for block in &f.blocks {
        for step in &block.steps {
            if let Op::Call(id) = &step.op {
                let target = m.function(id).ok()?;
                if !compile(m, target, memo) {
                    return None;
                }
                reads |= target.inputs.contains(&Type::Ptr);
                continue;
            }
            // Outside the recognized leaf, capabilities may flow through
            // edges and calls only. In particular, slice equality would
            // compare bytes, not allocation identity.
            let pointer = |v: &Value| {
                matches!(v, Value::Local(id)
                    if block.params.iter().any(|(n, t)| n == id && *t == Type::Ptr))
            };
            let checked = matches!(&step.op, Op::Simple(op) if matches!(op.as_str(),
                "add" | "sub" | "mul" | "rem" | "div" | "lsr" | "asr" | "shl"));
            if step.out.iter().any(|(_, t)| *t == Type::Ptr)
                || step.args.iter().any(pointer)
                || !(pure(step) || checked || matches!(step.op, Op::Cast(_)))
            {
                return None;
            }
        }
    }
    if f.inputs.contains(&Type::Ptr) && !reads {
        return None;
    }
    layout(f).map(|_| ())
}

pub(super) struct Plan(BTreeSet<String>);

pub(super) fn plan(sink: &mut impl Write, m: &Module) -> Plan {
    let functions = || {
        m.decls.iter().filter_map(|d| {
            if let Decl::Function(f) = d {
                Some(f)
            } else {
                None
            }
        })
    };
    let mut roots = BTreeSet::new();
    if !functions().any(reader) {
        return Plan(roots);
    }
    let mut memo = BTreeMap::new();
    for f in functions() {
        if f.inputs.contains(&Type::Ptr) && compile(m, f, &mut memo) {
            roots.insert(f.name.clone());
        }
    }
    // A scalar dependency of a rejected caller need not be emitted. Walk
    // from successful roots and consume each accepted body at most once.
    let mut pending = roots.iter().map(String::as_str).collect::<Vec<_>>();
    let mut out = String::new();
    while let Some(id) = pending.pop() {
        out.clear();
        let Some(true) = memo.remove(id) else {
            continue;
        };
        let f = m.function(id).unwrap();
        for step in f.blocks.iter().flat_map(|b| &b.steps) {
            if let Op::Call(target) = &step.op {
                pending.push(target);
            }
        }
        let results = tuple(f.outputs.iter().map(ty));
        if f.blocks.len() <= 3 {
            out.push_str("#[inline]\n");
        }
        let mutable = if reader(f) { "" } else { "mut " };
        write!(out, "fn slice_{}({mutable}fuel:u64", name(id)).unwrap();
        for (n, t) in &f.blocks[0].params {
            write!(out, ",{}:{}", name(n), ty_for(t)).unwrap();
        }
        writeln!(
            out,
            ")->Result<({results},u64),Fault>{{ #[allow(dead_code)] const TRACE:bool=false;"
        )
        .unwrap();
        if reader(f) {
            let args = params(&f.blocks[0]);
            let (p, n, i) = (value(&args[0]), value(&args[1]), value(&args[2]));
            // A successful get proves both the original off and load, including
            // representability. Both paths charge comparison, branch and return.
            // Only a load charges the two casts, offset and memory instruction.
            writeln!(
                out,
                "if {i} >= {n} {{
            return Ok(((256u16,),fuel.checked_sub(3).ok_or(Fault::Limit)?));
        }}
        let left=fuel.checked_sub(7).ok_or(Fault::Limit)?;
        let at=usize::try_from({i}).map_err(|_|Fault::Position)?;
        Ok(((u16::from(*{p}.get(at).ok_or(Fault::Access)?),),left))"
            )
            .unwrap();
        } else {
            assert!(direct(&mut out, m, f, Mode::Bytes));
        }
        out.push_str("}\n");
        sink.write_str(&out).unwrap();
    }
    Plan(roots)
}

pub(super) fn emit(out: &mut String, plan: &Plan, f: &Function) {
    if !plan.0.contains(&f.name) {
        return;
    }
    let mut call = String::new();
    out.push_str("if !TRACE");
    for (n, t) in &f.blocks[0].params {
        let arg = name(n);
        if *t == Type::Ptr {
            write!(out, " && let Some(view_{arg})=ctx.byte_view({arg})").unwrap();
            write!(call, ",view_{arg}").unwrap();
        } else {
            write!(call, ",{arg}").unwrap();
        }
    }
    let id = name(&f.name);
    writeln!(out," && let Ok((answer,left))=slice_{id}(ctx.remaining{call}) {{ctx.remaining=left; return Ok(answer);}}").unwrap();
}
