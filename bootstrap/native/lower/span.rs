//! Fold predicated read/modify/write loops over a
//! contiguous span. The update code is generated from verified scalar IR.
//! No recognition by function name, module, contract or data values.
use super::{
    shift::{access, params, result, simple, uint},
    *,
};

fn body<'a>(f: &'a Function, e: &Edge) -> Option<&'a Block> {
    f.blocks.iter().find(|b| b.name == e.target)
}

fn store(m: &Module, s: &Step) -> bool {
    s.out.is_empty() && matches!(&s.op,Op::Call(n) if access(m,n,true))
}

fn bindings(b: &Block) -> String {
    tuple(b.params.iter().map(|(n, _)| name(n)))
}

fn scalars(out: &mut String, steps: &[Step]) -> Option<()> {
    for s in steps {
        if !pure(s) {
            return None;
        }
        let lhs = tuple(s.out.iter().map(|(n, _)| name(n)));
        writeln!(out, "let {lhs}={};", expression(s)).unwrap();
    }
    Some(())
}

fn recognize(m: &Module, f: &Function, h: &Block) -> Option<String> {
    let u = Type::integer("u64");
    let [cmp] = h.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, _) = &h.term else {
        return None;
    };
    let [index, bound] = cmp.args.as_slice() else {
        return None;
    };
    let hp = params(h);
    let ip = hp.iter().position(|v| v == index)?;
    let np = hp.iter().position(|v| v == bound)?;
    if ip == np
        || h.params[ip].1 != u
        || h.params[np].1 != u
        || !simple(cmp, "lt", &cmp.args)
        || test != &result(cmp, &Type::Bool)?
        || yes.args != hp
    {
        return None;
    }
    let b = body(f, yes)?;
    let [first, middle @ .., inc] = b.steps.as_slice() else {
        return None;
    };
    let bp = params(b);
    if !b
        .params
        .iter()
        .map(|p| &p.1)
        .eq(h.params.iter().map(|p| &p.1))
    {
        return None;
    }
    let pp = bp.iter().position(|v| first.args.first() == Some(v))?;
    if b.params[pp].1 != Type::Ptr || !simple(inc, "add", &[bp[ip].clone(), uint(1)]) {
        return None;
    }
    let mut next = bp.clone();
    next[ip] = result(inc, &u)?;
    let (ptr, i, n) = (value(&hp[pp]), value(index), value(bound));
    let Term::If(condition, yes, no) = &b.term else {
        return None;
    };
    if !matches!(&first.op,Op::Call(n) if access(m,n,false))
        || first.args != [bp[pp].clone(), bp[ip].clone()]
    {
        return None;
    }
    let (skip, change, invert) = if yes.target == h.name {
        (yes, no, "")
    } else {
        (no, yes, "!")
    };
    if skip.target != h.name || skip.args != next {
        return None;
    }
    let c = body(f, change)?;
    let [compute @ .., put] = c.steps.as_slice() else {
        return None;
    };
    let Term::Go(back) = &c.term else { return None };
    if !store(m, put) || put.args.len() != 3 || back.target != h.name {
        return None;
    }
    // Translate each required edge value to the preceding block.
    // Updated carried values from the conditional arm are forbidden.
    let cp = params(c);
    let origin = |arg: &Value| change.args.get(cp.iter().position(|v| v == arg)?);
    if origin(&put.args[0])? != &bp[pp]
        || origin(&put.args[1])? != &bp[ip]
        || back.args.len() != next.len()
        || !back
            .args
            .iter()
            .zip(&next)
            .all(|(a, v)| origin(a) == Some(v))
    {
        return None;
    }
    let mut kernel = format!(
        "|lane,old| {{ let {}={}; let {}=lane; let {}=old;\n",
        bindings(b),
        arguments(&hp),
        value(&bp[ip]),
        value(&result(first, &u)?)
    );
    scalars(&mut kernel, middle)?;
    // lane < n. The increment is infallible, including n == u64::MAX.
    writeln!(
        kernel,
        "let {}=lane.wrapping_add(1); if {invert}{} {{return None}} let {}={};",
        value(&next[ip]),
        value(condition),
        bindings(c),
        arguments(&change.args)
    )
    .unwrap();
    scalars(&mut kernel, compute)?;
    write!(kernel, "Some({}) }}", value(&put.args[2])).unwrap();
    // Count each source terminator + 7 internal steps per helper.
    let base = 2 + b.steps.len() + 1 + 7;
    let extra = c.steps.len() + 1 + 7;
    let probe = format!("ctx.map_span::<{base},{extra}>({ptr},{i},{n},{kernel})");
    Some(format!(
        "let {i}=if !TRACE && {i}<{n} && {probe}.is_some() {{{n}}}else{{{i}}};"
    ))
}

pub(super) fn emit(out: &mut String, m: &Module, f: &Function, b: &Block) {
    if let Some(code) = recognize(m, f, b) {
        writeln!(out, "{code}").unwrap();
    }
}
