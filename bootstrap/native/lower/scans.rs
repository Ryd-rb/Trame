//! Whole iterations over shared words. The incoming values are shadowed
//! once before the ordinary loop. The exit and any match run as written.
use super::shift::{access, params, result, simple, uint};
use super::*;

fn target<'a>(f: &'a Function, e: &Edge) -> Option<&'a Block> {
    f.blocks.iter().find(|b| b.name == e.target)
}

pub(super) fn read(m: &Module, step: &Step, p: &Value, i: &Value) -> Option<Value> {
    if !matches!(&step.op, Op::Call(id) if access(m,id,false))
        || step.args != [p.clone(), i.clone()]
    {
        return None;
    }
    result(step, &Type::integer("u64"))
}

// Require the two inner blocks to be reached only along this path. An
// alternative entry or edge into either block declines the optimization.
fn single_entry(f: &Function, b: &Block) -> bool {
    f.blocks
        .iter()
        .map(|block| match &block.term {
            Term::Go(edge) => usize::from(edge.target == b.name),
            Term::If(_, a, c) => usize::from(a.target == b.name) + usize::from(c.target == b.name),
            _ => 0,
        })
        .sum::<usize>()
        == 1
        && f.blocks[0].name != b.name
}

// Resolve each block's identifiers locally and check every skipped transfer.
fn first(m: &Module, f: &Function, h: &Block) -> Option<[Value; 4]> {
    let u = Type::integer("u64");
    let [cmp] = h.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, _) = &h.term else {
        return None;
    };
    let header = params(h);
    let [base, n, needle, cursor] = header.as_slice() else {
        return None;
    };
    if test != &result(cmp, &Type::Bool)?
        || !simple(cmp, "lt", &[cursor.clone(), n.clone()])
        || yes.args != header
    {
        return None;
    }
    let body = target(f, yes)?;
    if !single_entry(f, body) {
        return None;
    }
    let [load, eq] = body.steps.as_slice() else {
        return None;
    };
    let Term::If(hit, _, miss) = &body.term else {
        return None;
    };
    let incoming = params(body);
    let [p, _, x, i] = incoming.as_slice() else {
        return None;
    };
    let old = read(m, load, p, i)?;
    if !simple(eq, "eq", &[x.clone(), old])
        || hit != &result(eq, &Type::Bool)?
        || miss.args != incoming
    {
        return None;
    }
    let next = target(f, miss)?;
    if !single_entry(f, next) {
        return None;
    }
    let [inc] = next.steps.as_slice() else {
        return None;
    };
    let Term::Go(back) = &next.term else {
        return None;
    };
    let mut args = params(next);
    if args.len() != 4 || !simple(inc, "add", &[args[3].clone(), uint(1)]) {
        return None;
    }
    args[3] = result(inc, &u)?;
    if back.target != h.name || back.args != args {
        return None;
    }
    Some([base.clone(), n.clone(), needle.clone(), cursor.clone()])
}

fn frontier(m: &Module, f: &Function, h: &Block) -> Option<[Value; 7]> {
    let u = Type::integer("u64");
    let [cmp] = h.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, _) = &h.term else {
        return None;
    };
    let header = params(h);
    let [_, _, n, i, _, _, _] = header.as_slice() else {
        return None;
    };
    if test != &result(cmp, &Type::Bool)?
        || !simple(cmp, "lt", &[i.clone(), n.clone()])
        || yes.args != header
    {
        return None;
    }
    let body = target(f, yes)?;
    if !single_entry(f, body) {
        return None;
    }
    let [load, eq, inc] = body.steps.as_slice() else {
        return None;
    };
    let Term::If(active, candidate, skip) = &body.term else {
        return None;
    };
    let incoming = params(body);
    let [_, s, _, i, _, _, _] = incoming.as_slice() else {
        return None;
    };
    if !simple(eq, "eq", &[read(m, load, s, i)?, uint(1)])
        || active != &result(eq, &Type::Bool)?
        || !simple(inc, "add", &[i.clone(), uint(1)])
    {
        return None;
    }
    let j = result(inc, &u)?;
    let mut skipped = incoming.clone();
    skipped[3] = j.clone();
    let mut taken = incoming;
    taken.insert(4, j);
    if skip.target != h.name || skip.args != skipped || candidate.args != taken {
        return None;
    }
    let choose = target(f, candidate)?;
    if !single_entry(f, choose) {
        return None;
    }
    let [load, lt, inv, or] = choose.steps.as_slice() else {
        return None;
    };
    let Term::If(better, replace, keep) = &choose.term else {
        return None;
    };
    let p = params(choose);
    let [d, s, n, i, j, found, best, dist] = p.as_slice() else {
        return None;
    };
    let val = read(m, load, d, i)?;
    if !simple(lt, "lt", &[val.clone(), dist.clone()])
        || !simple(inv, "inv", std::slice::from_ref(found))
        || !simple(
            or,
            "or",
            &[result(lt, &Type::Bool)?, result(inv, &Type::Bool)?],
        )
        || better != &result(or, &Type::Bool)?
    {
        return None;
    }
    let back = |a, b, c| [d.clone(), s.clone(), n.clone(), j.clone(), a, b, c];
    if keep.target != h.name
        || replace.target != h.name
        || keep.args != back(found.clone(), best.clone(), dist.clone())
        || replace.args != back(Value::Bool(true), i.clone(), val)
    {
        return None;
    }
    header.try_into().ok()
}

pub(super) fn emit(out: &mut String, m: &Module, f: &Function, h: &Block) {
    if let Some(args) = first(m, f, h) {
        let [p, n, x, i] = args.each_ref().map(value);
        writeln!(
            out,
            "let {i}=crate::words::skip_misses({p},{n},{x},{i},&mut fuel);"
        )
        .unwrap();
    } else if let Some(args) = frontier(m, f, h) {
        let [d, s, n, i, found, best, dist] = args.each_ref().map(value);
        writeln!(out,"let ({i},{found},{best},{dist})=crate::words::scan_frontier({d},{s},{n},{i},({found},{best},{dist}),&mut fuel);").unwrap();
    }
}
