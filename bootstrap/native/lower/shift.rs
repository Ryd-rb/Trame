//! Recognize a closed typed graph, never a library or function name.
use std::fmt::Write;
use trame_systems_ir_provisional::{Module, Type, ir::*};

fn local(n: &str) -> Value {
    Value::Local(n.into())
}
pub(super) fn simple(s: &Step, op: &str, args: &[Value]) -> bool {
    matches!(&s.op, Op::Simple(v) if v == op) && s.args == args
}
pub(super) fn result(s: &Step, ty: &Type) -> Option<Value> {
    let [(n, t)] = s.out.as_slice() else {
        return None;
    };
    (t == ty).then(|| local(n))
}
pub(super) fn uint(n: u64) -> Value {
    let Type::Int(t) = Type::integer("u64") else {
        unreachable!()
    };
    Value::Int(t, n.into())
}
pub(super) fn params(b: &Block) -> Vec<Value> {
    b.params.iter().map(|(n, _)| local(n)).collect()
}
fn signature(f: &Function, inputs: &[Type], outputs: &[Type]) -> bool {
    f.inputs == inputs
        && f.outputs == outputs
        && f.blocks.len() == 1
        && f.blocks[0].params.iter().map(|(_, t)| t).eq(inputs.iter())
}
// Return the exact checked stride in bytes. Scalar column accesses
// require eight. A strided scan can also handle larger records.
pub(super) fn stride(m: &Module, name: &str) -> Option<u64> {
    let (bytes, one_based) = record_stride(m, name)?;
    (!one_based).then_some(bytes)
}

// Recognize the optional checked subtraction separately. Scans and
// ordinary word columns must continue to require zero-based indexing.
pub(super) fn record_stride(m: &Module, name: &str) -> Option<(u64, bool)> {
    let f = m.function(name).ok()?;
    let u = Type::integer("u64");
    let i = Type::integer("i128");
    if !signature(f, &[Type::Ptr, u.clone()], &[Type::Ptr]) {
        return None;
    }
    let b = &f.blocks[0];
    let p = params(b);
    let (index, one_based, rest) = match &b.steps[..] {
        [step, rest @ ..] if simple(step, "sub", &[p[1].clone(), uint(1)]) => {
            (result(step, &u)?, true, rest)
        }
        rest => (p[1].clone(), false, rest),
    };
    let [mul, cast, off] = rest else { return None };
    let (bytes, delta, ptr) = (
        result(mul, &u)?,
        result(cast, &i)?,
        result(off, &Type::Ptr)?,
    );
    let Value::Int(_, amount) = mul.args.get(1)? else {
        return None;
    };
    let stride = u64::try_from(amount).ok()?;
    (simple(mul, "mul", &[index, uint(stride)])
        && matches!(&cast.op, Op::Cast(t) if Type::Int(*t) == i)
        && cast.args == [bytes]
        && simple(off, "off", &[p[0].clone(), delta])
        && matches!(&b.term, Term::Ret(v) if v == &[ptr]))
    .then_some((stride, one_based))
}
pub(super) fn access(m: &Module, name: &str, write: bool) -> bool {
    let Ok(f) = m.function(name) else {
        return false;
    };
    let u = Type::integer("u64");
    let mut inputs = vec![Type::Ptr, u.clone()];
    if write {
        inputs.push(u.clone());
    }
    let outputs = if write { vec![] } else { vec![u.clone()] };
    if !signature(f, &inputs, &outputs) {
        return false;
    }
    let b = &f.blocks[0];
    let [address, mem] = b.steps.as_slice() else {
        return false;
    };
    let p = params(b);
    let Some(ptr) = result(address, &Type::Ptr) else {
        return false;
    };
    if !matches!(&address.op, Op::Call(n) if stride(m, n) == Some(8)) || address.args != p[..2] {
        return false;
    }
    if write {
        mem.out.is_empty()
            && matches!(&mem.op, Op::Store(t) if t == &u)
            && mem.args == [ptr, p[2].clone()]
            && matches!(&b.term, Term::Ret(v) if v.is_empty())
    } else {
        let Some(v) = result(mem, &u) else {
            return false;
        };
        matches!(&mem.op, Op::Load(t) if t == &u)
            && mem.args == [ptr]
            && matches!(&b.term, Term::Ret(vs) if vs == &[v])
    }
}

/// Shadow the incoming cursor before constructing the loop carry tuple.
/// Let empty shifts execute the ordinary header without resolving pointers.
pub fn emit(out: &mut String, m: &Module, f: &Function, b: &Block) {
    if let Some(args) = conditional_or(m, f, b) {
        let [p, i, n, bit, mask] = args.each_ref().map(super::value);
        writeln!(out,"let {i}=if !TRACE && {i}<{n} && ctx.conditional_or({p},{i},{n},{bit},{mask}).is_some() {{{n}}}else{{{i}}};").unwrap();
        return;
    }

    let Some((cursor, bound, down, pointers)) = recognize(m, f, b) else {
        super::span::emit(out, m, f, b);
        return;
    };
    let ptrs = pointers
        .iter()
        .map(super::value)
        .collect::<Vec<_>>()
        .join(",");
    let cursor = super::value(&cursor);
    let bound = super::value(&bound);
    let active = if down { ">" } else { "<" };
    writeln!(out, "let {cursor}=if !TRACE && {cursor}{active}{bound} && ctx.shift_words(&[{ptrs}],{cursor},{bound},{down}) {{{bound}}} else {{{cursor}}};").unwrap();
}

fn recognize(m: &Module, f: &Function, b: &Block) -> Option<(Value, Value, bool, Vec<Value>)> {
    let u = Type::integer("u64");
    let [cmp] = b.steps.as_slice() else {
        return None;
    };
    let condition = result(cmp, &Type::Bool)?;
    let Term::If(test, yes, _) = &b.term else {
        return None;
    };
    if test != &condition || !matches!(&cmp.op, Op::Simple(s) if s == "lt") {
        return None;
    }
    let [left, right] = cmp.args.as_slice() else {
        return None;
    };
    let body = f.blocks.iter().find(|x| x.name == yes.target)?;
    // Identity transfer means body operands can be translated by parameter
    // position even if all block-local names differ.
    let hp = params(b);
    let bp = params(body);
    if yes.args != hp
        || body.params.len() != b.params.len()
        || !body
            .params
            .iter()
            .zip(&b.params)
            .all(|((_, a), (_, b))| a == b)
    {
        return None;
    }
    let Term::Go(back) = &body.term else {
        return None;
    };
    if back.target != b.name || back.args.len() != hp.len() {
        return None;
    }
    let [update, rest @ ..] = body.steps.as_slice() else {
        return None;
    };
    let next = result(update, &u)?;
    let down = match &update.op {
        Op::Simple(s) if s == "sub" => true,
        Op::Simple(s) if s == "add" => false,
        _ => return None,
    };
    let (cursor, bound) = if down { (right, left) } else { (left, right) };
    let index = hp.iter().position(|v| v == cursor)?;
    let bound_index = hp.iter().position(|v| v == bound)?;
    if index == bound_index
        || b.params[index].1 != u
        || b.params[bound_index].1 != u
        || update.args != [bp[index].clone(), uint(1)]
    {
        return None;
    }
    for (i, v) in back.args.iter().enumerate() {
        if v != if i == index { &next } else { &bp[i] } {
            return None;
        }
    }
    if rest.len() != 2 && rest.len() != 4 {
        return None;
    }
    let columns = rest.len() / 2;
    let mut pointers = vec![];
    for i in 0..columns {
        let read = &rest[i];
        let write = &rest[columns + i];
        let loaded = result(read, &u)?;
        if !matches!(&read.op, Op::Call(n) if access(m, n, false))
            || !matches!(&write.op, Op::Call(n) if access(m, n, true))
            || !write.out.is_empty()
        {
            return None;
        }
        let [pointer, source] = read.args.as_slice() else {
            return None;
        };
        let pi = bp.iter().position(|v| v == pointer)?;
        if body.params[pi].1 != Type::Ptr
            || source != &next
            || write.args != [pointer.clone(), bp[index].clone(), loaded]
        {
            return None;
        }
        pointers.push(hp[pi].clone());
    }
    Some((cursor.clone(), bound.clone(), down, pointers))
}

// Scan a word slice and OR the carried mask into every element selected
// by an invariant bit test. Both back edges must advance exactly one slot
// and carry every other parameter through unchanged.
fn conditional_or(m: &Module, f: &Function, b: &Block) -> Option<[Value; 5]> {
    let u = Type::integer("u64");
    let [cmp] = b.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, _) = &b.term else {
        return None;
    };
    let header = params(b);
    let [p, end, _, mask, bit, cursor] = header.as_slice() else {
        return None;
    };
    if yes.args != header
        || test != &result(cmp, &Type::Bool)?
        || !simple(cmp, "lt", &[cursor.clone(), end.clone()])
    {
        return None;
    }
    let body = f.blocks.iter().find(|x| x.name == yes.target)?;
    let [read, subset, zero, inc] = body.steps.as_slice() else {
        return None;
    };
    let Term::If(skip, again, update) = &body.term else {
        return None;
    };
    let src = params(body);
    let [base, _, _, _, selector, i] = src.as_slice() else {
        return None;
    };
    let old = result(read, &u)?;
    let next = result(inc, &u)?;
    if !matches!(&read.op,Op::Call(n) if access(m,n,false))
        || read.args != [base.clone(), i.clone()]
        || !simple(subset, "and", &[old.clone(), selector.clone()])
        || !simple(zero, "eq", &[result(subset, &u)?, uint(0)])
        || skip != &result(zero, &Type::Bool)?
        || !simple(inc, "add", &[i.clone(), uint(1)])
    {
        return None;
    }
    let mut skipped = src.clone();
    skipped[5] = next.clone();
    let mut taken = src;
    taken.extend([next, old]);
    if again.target != b.name || again.args != skipped || update.args != taken {
        return None;
    }
    let merge = f.blocks.iter().find(|x| x.name == update.target)?;
    let [combine, write] = merge.steps.as_slice() else {
        return None;
    };
    let Term::Go(back) = &merge.term else {
        return None;
    };
    let vars = params(merge);
    let [base, _, _, bits, _, i, j, prev] = vars.as_slice() else {
        return None;
    };
    let mut expected = vars[..5].to_vec();
    expected.push(j.clone());
    if !simple(combine, "or", &[prev.clone(), bits.clone()])
        || !matches!(&write.op,Op::Call(n) if access(m,n,true))
        || !write.out.is_empty()
        || write.args != [base.clone(), i.clone(), result(combine, &u)?]
        || back.target != b.name
        || back.args != expected
    {
        return None;
    }
    Some([
        p.clone(),
        cursor.clone(),
        end.clone(),
        bit.clone(),
        mask.clone(),
    ])
}
