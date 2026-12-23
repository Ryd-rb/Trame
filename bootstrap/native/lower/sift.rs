//! Check each operation, helper and successor of a complete word sift.
use super::{
    scans::read,
    shift::{access, params, result, simple, uint},
    *,
};

// A sift may change storage before the loop exits, so validate the whole
// function including both directions, the helper bodies and terminal write.
pub(super) fn edge(e: &Edge, target: &Block, values: &[Value]) -> bool {
    e.target == target.name && e.args == values
}
pub(super) fn store(m: &Module, s: &Step, p: &Value, i: &Value, x: &Value) -> bool {
    s.out.is_empty()
        && matches!(&s.op,Op::Call(id) if access(m,id,true))
        && s.args == [p.clone(), i.clone(), x.clone()]
}
fn last(m: &Module, b: &Block) -> bool {
    matches!((&b.steps[..],&b.term,params(b).as_slice()),([s],Term::Ret(v),[p,i,x]) if v.is_empty() && store(m,s,p,i,x))
}

fn up(m: &Module, f: &Function) -> Option<()> {
    let u = Type::integer("u64");
    let [h, parent, mov, put] = f.blocks.as_slice() else {
        return None;
    };
    if !last(m, put) {
        return None;
    }
    let [root] = h.steps.as_slice() else {
        return None;
    };
    let Term::If(test, done, again) = &h.term else {
        return None;
    };
    let initial = params(h);
    let [_, i, _] = initial.as_slice() else {
        return None;
    };
    if test != &result(root, &Type::Bool)?
        || !simple(root, "eq", &[i.clone(), uint(0)])
        || !edge(done, put, &initial)
        || !edge(again, parent, &initial)
    {
        return None;
    }

    let [sub, div, load, lt] = parent.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, no) = &parent.term else {
        return None;
    };
    let incoming = params(parent);
    let [p, i, x] = incoming.as_slice() else {
        return None;
    };
    let j = result(div, &u)?;
    let y = read(m, load, p, &j)?;
    if !simple(sub, "sub", &[i.clone(), uint(1)])
        || !simple(div, "div", &[result(sub, &u)?, uint(2)])
        || !simple(lt, "lt", &[x.clone(), y.clone()])
        || test != &result(lt, &Type::Bool)?
        || !edge(no, put, &incoming)
    {
        return None;
    }
    let mut args = incoming;
    args.extend([j, y]);
    if !edge(yes, mov, &args) {
        return None;
    }

    let [write] = mov.steps.as_slice() else {
        return None;
    };
    let Term::Go(back) = &mov.term else {
        return None;
    };
    let all = params(mov);
    let [p, i, x, j, y] = all.as_slice() else {
        return None;
    };
    (store(m, write, p, i, y) && edge(back, h, &[p.clone(), j.clone(), x.clone()])).then_some(())
}

fn down(m: &Module, f: &Function) -> Option<()> {
    let u = Type::integer("u64");
    let [h, child, both, chosen, mov, put] = f.blocks.as_slice() else {
        return None;
    };
    if !last(m, put) {
        return None;
    }
    let [mul, add, lt] = h.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, no) = &h.term else {
        return None;
    };
    let initial = params(h);
    let [p, n, i, x] = initial.as_slice() else {
        return None;
    };
    let left = result(add, &u)?;
    if !simple(mul, "mul", &[i.clone(), uint(2)])
        || !simple(add, "add", &[result(mul, &u)?, uint(1)])
        || !simple(lt, "lt", &[left.clone(), n.clone()])
        || test != &result(lt, &Type::Bool)?
        || !edge(no, put, &[p.clone(), i.clone(), x.clone()])
    {
        return None;
    }
    let mut args = initial;
    args.push(left);
    if !edge(yes, child, &args) {
        return None;
    }

    let [load, add, lt] = child.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, no) = &child.term else {
        return None;
    };
    let incoming = params(child);
    let [p, n, _, _, left] = incoming.as_slice() else {
        return None;
    };
    let y = read(m, load, p, left)?;
    let right = result(add, &u)?;
    if !simple(add, "add", &[left.clone(), uint(1)])
        || !simple(lt, "lt", &[right.clone(), n.clone()])
        || test != &result(lt, &Type::Bool)?
    {
        return None;
    }
    let mut args = incoming;
    args.push(y);
    if !edge(no, chosen, &args) {
        return None;
    }
    args.push(right);
    if !edge(yes, both, &args) {
        return None;
    }

    let [load, lt, index, value] = both.steps.as_slice() else {
        return None;
    };
    let Term::Go(to) = &both.term else {
        return None;
    };
    let incoming = params(both);
    let [p, _, _, _, left, y, right] = incoming.as_slice() else {
        return None;
    };
    let z = read(m, load, p, right)?;
    let cmp = result(lt, &Type::Bool)?;
    let mut args = incoming[..4].to_vec();
    args.extend([result(index, &u)?, result(value, &u)?]);
    if !simple(lt, "lt", &[z.clone(), y.clone()])
        || !simple(index, "select", &[cmp.clone(), right.clone(), left.clone()])
        || !simple(value, "select", &[cmp, z, y.clone()])
        || !edge(to, chosen, &args)
    {
        return None;
    }

    let [lt] = chosen.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, no) = &chosen.term else {
        return None;
    };
    let incoming = params(chosen);
    let [p, _, i, x, _, y] = incoming.as_slice() else {
        return None;
    };
    if !simple(lt, "lt", &[y.clone(), x.clone()])
        || test != &result(lt, &Type::Bool)?
        || !edge(yes, mov, &incoming)
        || !edge(no, put, &[p.clone(), i.clone(), x.clone()])
    {
        return None;
    }

    let [write] = mov.steps.as_slice() else {
        return None;
    };
    let Term::Go(back) = &mov.term else {
        return None;
    };
    let incoming = params(mov);
    let [p, n, i, x, j, y] = incoming.as_slice() else {
        return None;
    };
    (store(m, write, p, i, y) && edge(back, h, &[p.clone(), n.clone(), j.clone(), x.clone()]))
        .then_some(())
}

pub(super) fn emit(out: &mut String, m: &Module, f: &Function) {
    if !f.outputs.is_empty()
        || f.inputs.first() != Some(&Type::Ptr)
        || f.inputs[1..].iter().any(|t| *t != Type::integer("u64"))
    {
        return;
    }
    let op = match f.inputs.len() {
        3 if up(m, f).is_some() => "sift_up",
        4 if down(m, f).is_some() => "sift_down",
        _ => return,
    };
    let args = params(&f.blocks[0])
        .iter()
        .map(value)
        .collect::<Vec<_>>()
        .join(",");
    writeln!(
        out,
        "if !TRACE && ctx.{op}({args}).is_some() {{return Ok(());}}"
    )
    .unwrap();
}
