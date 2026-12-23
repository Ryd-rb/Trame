//! Reductions of consecutively stored words. Verify each helper, branch,
//! carry and return. Partial words retain their checked masking path.
use super::*;
use shift::{params, result, simple, uint};

fn number(s: &Step) -> Option<Value> {
    result(s, &Type::integer("u64"))
}

fn full_word(m: &Module, call: &Step) -> Option<()> {
    let Op::Call(helper) = &call.op else {
        return None;
    };
    let f = m.function(helper).ok()?;
    let [entry, whole, tail] = &f.blocks[..] else {
        return None;
    };
    let [cmp] = &entry.steps[..] else { return None };
    let [x, width]: [Value; 2] = params(entry).try_into().ok()?;
    let Term::If(test, yes, no) = &entry.term else {
        return None;
    };
    if !simple(cmp, "le", &[uint(64), width.clone()])
        || test != &result(cmp, &Type::Bool)?
        || yes.target != whole.name
        || yes.args != [x.clone()]
        || !whole.steps.is_empty()
        || !matches!(&whole.term,Term::Ret(v) if *v==params(whole))
        || no.target != tail.name
        || no.args != [x, width]
    {
        return None;
    }
    let [cast, power, mask, keep] = &tail.steps[..] else {
        return None;
    };
    let args = params(tail);
    if !matches!(&cast.op,Op::Cast(t) if Type::Int(*t)==Type::integer("u8"))
        || cast.args != args[1..]
        || !simple(
            power,
            "shl",
            &[uint(1), result(cast, &Type::integer("u8"))?],
        )
        || !simple(mask, "sub", &[number(power)?, uint(1)])
        || !simple(keep, "and", &[args[0].clone(), number(mask)?])
        || !matches!(&tail.term,Term::Ret(v) if v==&[number(keep)?])
    {
        return None;
    }
    Some(())
}

// A complete word costs 18 ticks with the outer call. Its optional
// inversion still precedes masking. A partial input must decline.
fn word(m: &Module, s: &Step, args: &[Value]) -> Option<Value> {
    let Op::Call(id) = &s.op else { return None };
    let [b] = &m.function(id).ok()?.blocks[..] else {
        return None;
    };
    let [p, n, i, ones]: [Value; 4] = params(b).try_into().ok()?;
    let [load, invert, select, mul, sub, trim] = &b.steps[..] else {
        return None;
    };
    let data = scans::read(m, load, &p, &i)?;
    if s.args != args
        || !simple(invert, "inv", std::slice::from_ref(&data))
        || !simple(select, "select", &[ones, data, number(invert)?])
        || !simple(mul, "mul", &[i, uint(64)])
        || !simple(sub, "sub", &[n, number(mul)?])
        || trim.args != [number(select)?, number(sub)?]
        || !matches!(&b.term,Term::Ret(v) if v==&[number(trim)?])
    {
        return None;
    }
    full_word(m, trim)?;
    number(s)
}

fn weight(m: &Module, s: &Step, word: Value) -> Option<Value> {
    if !matches!(&s.op,Op::Call(id) if bits::population(m,id)) || s.args != [word] {
        return None;
    }
    number(s)
}

// Eight inclusive population prefixes. The first seven are packed as
// nine-bit fields, and the final total is returned separately.
pub(super) fn prefixes(out: &mut String, m: &Module, f: &Function) -> Option<()> {
    let [entry, head, count, boundary, field, done] = &f.blocks[..] else {
        return None;
    };
    let [mul] = &entry.steps[..] else { return None };
    let Term::Go(begin) = &entry.term else {
        return None;
    };
    let p = params(entry);
    if p.len() != 4
        || !simple(mul, "mul", &[p[3].clone(), uint(8)])
        || begin.target != head.name
        || begin.args.len() != 7
        || begin.args[..3] != p[..3]
        || begin.args[3..] != [number(mul)?, uint(0), uint(0), uint(0)]
    {
        return None;
    }
    let [cmp] = &head.steps[..] else { return None };
    let Term::If(test, yes, no) = &head.term else {
        return None;
    };
    let a = params(head);
    if !simple(cmp, "lt", &[a[3].clone(), a[2].clone()])
        || test != &result(cmp, &Type::Bool)?
        || yes.target != count.name
        || no.target != boundary.name
        || yes.args != a
        || no.args != a
    {
        return None;
    }
    let [load, pop, add] = &count.steps[..] else {
        return None;
    };
    let Term::Go(join) = &count.term else {
        return None;
    };
    let mut a = params(count);
    let bits = word(
        m,
        load,
        &[a[0].clone(), a[1].clone(), a[3].clone(), Value::Bool(true)],
    )?;
    if !simple(add, "add", &[a[5].clone(), weight(m, pop, bits)?]) {
        return None;
    }
    a[5] = number(add)?;
    if join.target != boundary.name || join.args != a {
        return None;
    }
    let [last] = &boundary.steps[..] else {
        return None;
    };
    let Term::If(test, finish, put) = &boundary.term else {
        return None;
    };
    let a = params(boundary);
    if !simple(last, "eq", &[a[4].clone(), uint(7)])
        || test != &result(last, &Type::Bool)?
        || finish.target != done.name
        || finish.args != a[5..]
        || !done.steps.is_empty()
        || !matches!(&done.term,Term::Ret(v) if *v==params(done))
        || put.target != field.name
        || put.args != a
    {
        return None;
    }
    let [offset, cast, place, merge, ni, nj] = &field.steps[..] else {
        return None;
    };
    let Term::Go(back) = &field.term else {
        return None;
    };
    let mut a = params(field);
    if !simple(offset, "mul", &[a[4].clone(), uint(9)])
        || !matches!(&cast.op,Op::Cast(t) if Type::Int(*t)==Type::integer("u8"))
        || cast.args != [number(offset)?]
        || !simple(
            place,
            "shl",
            &[a[5].clone(), result(cast, &Type::integer("u8"))?],
        )
        || !simple(merge, "or", &[a[6].clone(), number(place)?])
        || !simple(ni, "add", &[a[3].clone(), uint(1)])
        || !simple(nj, "add", &[a[4].clone(), uint(1)])
    {
        return None;
    }
    a[3] = number(ni)?;
    a[4] = number(nj)?;
    a[6] = number(merge)?;
    if back.target != head.name || back.args != a {
        return None;
    }
    let [words, n, len, block]: [Value; 4] = p.try_into().ok()?;
    let [words, n, len, block] = [&words, &n, &len, &block].map(value);
    writeln!(
        out,
        "if let Some(result)=fuel.prefixes({words},{n},{len},{block})?{{return Ok(result);}}"
    )
    .unwrap();
    Some(())
}

pub(super) fn select(m: &Module, f: &Function, h: &Block) -> Option<String> {
    let [load, pop, cmp] = &h.steps[..] else {
        return None;
    };
    let Term::If(test, yes, no) = &h.term else {
        return None;
    };
    let [p, n, i, k, ones]: [Value; 5] = params(h).try_into().ok()?;
    let bits = word(m, load, &[p.clone(), n.clone(), i.clone(), ones.clone()])?;
    let count = weight(m, pop, bits.clone())?;
    if !simple(cmp, "lt", &[k.clone(), count.clone()])
        || test != &result(cmp, &Type::Bool)?
        || yes.args != [i.clone(), bits, k.clone()]
        || no.args
            != [
                p.clone(),
                n.clone(),
                i.clone(),
                k.clone(),
                ones.clone(),
                count,
            ]
    {
        return None;
    }
    let advance = f.blocks.iter().find(|b| b.name == no.target)?;
    let [sub, inc] = &advance.steps[..] else {
        return None;
    };
    let Term::Go(back) = &advance.term else {
        return None;
    };
    let mut a = params(advance);
    if !simple(sub, "sub", &[a[3].clone(), a[5].clone()])
        || !simple(inc, "add", &[a[2].clone(), uint(1)])
    {
        return None;
    }
    a[3] = number(sub)?;
    a[2] = number(inc)?;
    if back.target != h.name || back.args != a[..5] {
        return None;
    }
    let hit = f.blocks.iter().find(|b| b.name == yes.target)?;
    let [base, within, add] = &hit.steps[..] else {
        return None;
    };
    let Op::Call(id) = &within.op else {
        return None;
    };
    let Term::Ret(ret) = &hit.term else {
        return None;
    };
    let [status, pos] = &ret[..] else { return None };
    let a = params(hit);
    if !simple(base, "mul", &[a[0].clone(), uint(64)])
        || within.args != a[1..]
        || !simple(add, "add", &[number(base)?, number(within)?])
        || pos != &number(add)?
        || !matches!(status, Value::Int(_, _))
    {
        return None;
    }
    bits::nth(m, m.function(id).ok()?)?;
    let [p, n, i, k, ones, status] = [&p, &n, &i, &k, &ones, status].map(value);
    Some(format!(
        "if let Some(position)=fuel.select_full({p},{n},{i},{k},{ones})?{{return Ok(({status},position,));}}\n"
    ))
}
