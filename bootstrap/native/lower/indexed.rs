//! Recognize a d-ary sift over IDs and an inverse position array. Bind
//! every edge and both stores, including the final placement on a stop.
use super::{
    reads::pair_less,
    scans::read,
    shift::{params, result, simple, uint},
    sift::{edge, store},
    *,
};

fn place(m: &Module, call: &Step, args: &[Value]) -> Option<()> {
    let Op::Call(helper) = &call.op else {
        return None;
    };
    if !call.out.is_empty() || call.args != args {
        return None;
    }
    let [b] = &m.function(helper).ok()?.blocks[..] else {
        return None;
    };
    let [rank, assign, inverse] = &b.steps[..] else {
        return None;
    };
    let [ids, positions, i, id]: [Value; 4] = params(b).try_into().ok()?;
    let at = result(rank, &Type::integer("u64"))?;
    (simple(rank, "add", &[i.clone(), uint(1)])
        && store(m, assign, &ids, &i, &id)
        && store(m, inverse, &positions, &id, &at)
        && matches!(&b.term, Term::Ret(v) if v.is_empty()))
    .then_some(())
}

fn dest(args: &[Value], i: usize, id: &Value) -> [Value; 4] {
    [
        args[0].clone(),
        args[1].clone(),
        args[i].clone(),
        id.clone(),
    ]
}

// The last two parameters of the move are the new hole and the ID
// chosen to fill the previous one. All other parameters must survive.
fn finish(m: &Module, head: &Block, mov: &Block, put: &Block, i: usize) -> Option<()> {
    let [step] = &mov.steps[..] else { return None };
    let Term::Go(back) = &mov.term else {
        return None;
    };
    let mut args = params(mov);
    let other = args.pop()?;
    let next = args.pop()?;
    place(m, step, &dest(&args, i, &other))?;
    args[i] = next;
    let [last] = &put.steps[..] else { return None };
    if !edge(back, head, &args) || !matches!(&put.term, Term::Ret(v) if v.is_empty()) {
        return None;
    }
    place(m, last, &params(put))
}

fn up(m: &Module, f: &Function) -> Option<()> {
    let [head, parent, mov, put] = &f.blocks[..] else {
        return None;
    };
    let [root] = &head.steps[..] else { return None };
    let Term::If(test, stop, again) = &head.term else {
        return None;
    };
    let h = params(head);
    if h.len() != 7
        || !simple(root, "eq", &[h[4].clone(), uint(0)])
        || test != &result(root, &Type::Bool)?
        || !edge(stop, put, &dest(&h, 4, &h[5]))
        || !edge(again, parent, &h)
    {
        return None;
    }
    let [prev, div, load, key, less] = &parent.steps[..] else {
        return None;
    };
    let Term::If(test, yes, no) = &parent.term else {
        return None;
    };
    let mut p = params(parent);
    let u = Type::integer("u64");
    let j = result(div, &u)?;
    let other = read(m, load, &p[0], &j)?;
    let value = read(m, key, &p[2], &other)?;
    if !simple(prev, "sub", &[p[4].clone(), uint(1)])
        || !simple(div, "div", &[result(prev, &u)?, p[3].clone()])
        || test != &pair_less(m, less, &[p[6].clone(), p[5].clone(), value, other.clone()])?
        || !edge(no, put, &dest(&p, 4, &p[5]))
    {
        return None;
    }
    p.extend([j, other]);
    if !edge(yes, mov, &p) {
        return None;
    }
    finish(m, head, mov, put, 4)
}

fn down(m: &Module, f: &Function) -> Option<()> {
    let [entry, bound, head, children, mov, put] = &f.blocks[..] else {
        return None;
    };
    let [many] = &entry.steps[..] else {
        return None;
    };
    let Term::If(test, yes, no) = &entry.term else {
        return None;
    };
    let e = params(entry);
    if e.len() != 8
        || !simple(many, "le", &[uint(2), e[3].clone()])
        || test != &result(many, &Type::Bool)?
        || !edge(yes, bound, &e)
        || !edge(no, put, &dest(&e, 5, &e[6]))
    {
        return None;
    }
    let [prev, div] = &bound.steps[..] else {
        return None;
    };
    let Term::Go(begin) = &bound.term else {
        return None;
    };
    let u = Type::integer("u64");
    let mut b = params(bound);
    if !simple(prev, "sub", &[b[3].clone(), uint(2)])
        || !simple(div, "div", &[result(prev, &u)?, b[4].clone()])
    {
        return None;
    }
    b.insert(5, result(div, &u)?);
    let [parent] = &head.steps[..] else {
        return None;
    };
    let Term::If(test, yes, no) = &head.term else {
        return None;
    };
    let h = params(head);
    if !edge(begin, head, &b)
        || !simple(parent, "le", &[h[6].clone(), h[5].clone()])
        || test != &result(parent, &Type::Bool)?
        || !edge(yes, children, &h)
        || !edge(no, put, &dest(&h, 6, &h[7]))
    {
        return None;
    }
    let [mul, add, sub, partial, count, end, best, less] = &children.steps[..] else {
        return None;
    };
    let Term::If(test, yes, no) = &children.term else {
        return None;
    };
    let Op::Call(helper) = &best.op else {
        return None;
    };
    reads::minimum(m, m.function(helper).ok()?)?;
    let mut c = params(children);
    let start = result(add, &u)?;
    let left = result(sub, &u)?;
    let [(j, _), (other, _), (value, _)] = &best.out[..] else {
        return None;
    };
    let (other, value) = (Value::Local(other.clone()), Value::Local(value.clone()));
    if !simple(mul, "mul", &[c[4].clone(), c[6].clone()])
        || !simple(add, "add", &[result(mul, &u)?, uint(1)])
        || !simple(sub, "sub", &[c[3].clone(), start.clone()])
        || !simple(partial, "lt", &[left.clone(), c[4].clone()])
        || !simple(
            count,
            "select",
            &[result(partial, &Type::Bool)?, left, c[4].clone()],
        )
        || !simple(end, "add", &[start.clone(), result(count, &u)?])
        || best.args != [c[0].clone(), c[2].clone(), start, result(end, &u)?]
        || test != &pair_less(m, less, &[value, other.clone(), c[8].clone(), c[7].clone()])?
        || !edge(no, put, &dest(&c, 6, &c[7]))
    {
        return None;
    }
    c.extend([Value::Local(j.clone()), other]);
    if !edge(yes, mov, &c) {
        return None;
    }
    finish(m, head, mov, put, 6)
}

pub(super) fn emit(out: &mut String, m: &Module, f: &Function) -> Option<()> {
    let descending = match (f.inputs.len(), f.blocks.len()) {
        (7, 4) => {
            up(m, f)?;
            false
        }
        (8, 6) => {
            down(m, f)?;
            true
        }
        _ => return None,
    };
    let mut p = params(&f.blocks[0]);
    if !descending {
        p.insert(3, uint(0));
    }
    let args: [Value; 8] = p.try_into().ok()?;
    let [ids, positions, keys, size, degree, index, id, key] = args.each_ref().map(value);
    writeln!(out,"let Some({index})=fuel.indexed_sift::<{descending}>({ids},{positions},{keys},
        loan::Sift{{size:{size},degree:{degree},index:{index},id:{id},key:{key}}}) else{{return Ok(());}};").unwrap();
    Some(())
}
