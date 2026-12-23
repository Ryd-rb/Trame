//! Recognize complete typed word idioms. The normal graph remains the trace
//! implementation. No routine name or profile count selects a shortcut.
use super::{
    shift::{params, result, simple, uint},
    *,
};

// Each successful step changes precisely one bit of the cursor. The
// generated call covers the loop and the final return. Preserve the
// caller's actual return tuple, including constants and projections.
pub(super) fn walk(m: &Module, f: &Function, g: &structure::Group) -> Option<String> {
    let head = &f.blocks[g.head];
    let Term::If(test, yes, no) = &head.term else {
        return None;
    };
    let done = f.blocks.iter().find(|b| b.name == no.target)?;
    let Term::Ret(answer) = &done.term else {
        return None;
    };
    if !done.steps.is_empty() {
        return None;
    }
    let u = Type::integer("u64");
    let ret = arguments(answer);
    match &g.body[..] {
        [_] => {
            let [load, add, write, inc, set, more] = &head.steps[..] else {
                return None;
            };
            let [p, n, i, x]: [Value; 4] = params(head).try_into().ok()?;
            let y = scans::read(m, load, &p, &i)?;
            let next = result(set, &u)?;
            if !simple(add, "addw", &[y, x.clone()])
                || !sift::store(m, write, &p, &i, &result(add, &u)?)
                || !simple(inc, "add", &[i.clone(), uint(1)])
                || !simple(set, "or", &[i.clone(), result(inc, &u)?])
                || !simple(more, "lt", &[next.clone(), n.clone()])
                || test != &result(more, &Type::Bool)?
                || !sift::edge(yes, head, &[p.clone(), n.clone(), next, x.clone()])
                || !no.args.is_empty()
            {
                return None;
            }
            let args = [p, n, i, x].each_ref().map(value).join(",");
            Some(format!(
                "if fuel.set_low_walk({args})?{{return Ok({ret});}}\n"
            ))
        }
        [_, body] => {
            let take = &f.blocks[body.head];
            let [more] = &head.steps[..] else { return None };
            let [prev, load, add, clear] = &take.steps[..] else {
                return None;
            };
            let Term::Go(back) = &take.term else {
                return None;
            };
            let [p, end, sum]: [Value; 3] = params(head).try_into().ok()?;
            let [words, j, acc]: [Value; 3] = params(take).try_into().ok()?;
            let at = result(prev, &u)?;
            let word = scans::read(m, load, &words, &at)?;
            if !simple(more, "lt", &[uint(0), end.clone()])
                || test != &result(more, &Type::Bool)?
                || !sift::edge(yes, take, &params(head))
                || no.args != std::slice::from_ref(&sum)
                || !simple(prev, "sub", &[j.clone(), uint(1)])
                || !simple(add, "addw", &[acc, word])
                || !simple(clear, "and", &[j, at])
                || !sift::edge(back, head, &[words, result(clear, &u)?, result(add, &u)?])
            {
                return None;
            }
            let args = [p, end, sum].each_ref().map(value).join(",");
            let result = name(&done.params.first()?.0);
            Some(format!(
                "if let Some({result})=fuel.clear_low_walk({args})?{{return Ok({ret});}}\n"
            ))
        }
        _ => None,
    }
}

struct Steps<'a>(std::slice::Iter<'a, Step>);

impl Steps<'_> {
    fn take(&mut self, op: &str, args: &[Value]) -> Option<Value> {
        let s = self.0.next()?;
        if !simple(s, op, args) {
            return None;
        }
        let [(n, _)] = &s.out[..] else { return None };
        Some(Value::Local(n.clone()))
    }

    fn right(&mut self, x: &Value, n: u8) -> Option<Value> {
        let Type::Int(t) = Type::integer("u8") else {
            unreachable!()
        };
        self.take("lsr", &[x.clone(), Value::Int(t, n.into())])
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    Population,
    Leading,
}

fn recognize(f: &Function) -> Option<Word> {
    let [b] = &f.blocks[..] else { return None };
    let u = Type::integer("u64");
    if f.inputs != [u.clone()] || f.outputs != [u] {
        return None;
    }
    let x = params(b).pop()?;
    let mut steps = Steps(b.steps.iter());
    let (word, answer) = match b.steps.len() {
        12 => {
            // Each pair counts at most two ones. The following nibbles
            // count at most four, and each byte at most eight. No checked
            // operation can overflow. The horizontal multiply wraps.
            let half = steps.right(&x, 1)?;
            let odd = steps.take("and", &[half, uint(0x5555_5555_5555_5555)])?;
            let pairs = steps.take("sub", &[x, odd])?;
            let mask = uint(0x3333_3333_3333_3333);
            let lo = steps.take("and", &[pairs.clone(), mask.clone()])?;
            let high = steps.right(&pairs, 2)?;
            let hi = steps.take("and", &[high, mask])?;
            let four = steps.take("add", &[lo, hi])?;
            let shifted = steps.right(&four, 4)?;
            let sum = steps.take("add", &[four, shifted])?;
            let eight = steps.take("and", &[sum, uint(0x0f0f_0f0f_0f0f_0f0f)])?;
            let packed = steps.take("mulw", &[eight, uint(0x0101_0101_0101_0101)])?;
            (Word::Population, steps.right(&packed, 56)?)
        }
        29 => {
            // Subtract the binary digits of the highest set-bit index
            // from 63. Zero retains 63, as does a single low bit.
            let mut x = x;
            let mut bit = uint(63);
            for n in [32, 16, 8, 4, 2, 1] {
                let high = steps.right(&x, n)?;
                let upper = steps.take("lt", &[uint(0), high.clone()])?;
                if n != 1 {
                    x = steps.take("select", &[upper.clone(), high, x])?;
                }
                let delta = steps.take("select", &[upper, uint(n.into()), uint(0)])?;
                bit = steps.take("sub", &[bit, delta])?;
            }
            (Word::Leading, bit)
        }
        _ => return None,
    };
    (steps.0.next().is_none() && matches!(&b.term,Term::Ret(v) if v==&[answer])).then_some(word)
}

// Verify the loop, the carried previous word, and the full population
// helper used to count the low zeros after exactly k low-bit removals.
pub(super) fn nth(m: &Module, f: &Function) -> Option<()> {
    let [entry, head, skip, found] = &f.blocks[..] else {
        return None;
    };
    let u = Type::integer("u64");
    if f.inputs != [u.clone(), u.clone()]
        || f.outputs != [u.clone()]
        || !entry.steps.is_empty()
        || !matches!(&entry.term,Term::Go(e)
            if e.target==head.name && e.args==params(entry))
    {
        return None;
    }
    let [sub, eq] = &head.steps[..] else {
        return None;
    };
    let Term::If(test, yes, no) = &head.term else {
        return None;
    };
    let p = params(head);
    let prev = result(sub, &u)?;
    if !simple(sub, "sub", &[p[0].clone(), uint(1)])
        || !simple(eq, "eq", &[p[1].clone(), uint(0)])
        || test != &result(eq, &Type::Bool)?
        || yes.target != found.name
        || yes.args != [p[0].clone(), prev.clone()]
        || no.target != skip.name
        || no.args != [p[0].clone(), prev, p[1].clone()]
    {
        return None;
    }
    let [clear, dec] = &skip.steps[..] else {
        return None;
    };
    let Term::Go(back) = &skip.term else {
        return None;
    };
    let q = params(skip);
    if !simple(clear, "and", &q[..2])
        || !simple(dec, "sub", &[q[2].clone(), uint(1)])
        || back.target != head.name
        || back.args != [result(clear, &u)?, result(dec, &u)?]
    {
        return None;
    }
    let [inv, mask, call] = &found.steps[..] else {
        return None;
    };
    let Op::Call(id) = &call.op else { return None };
    let Term::Ret(answer) = &found.term else {
        return None;
    };
    let r = params(found);
    if !simple(inv, "inv", &r[..1])
        || !simple(mask, "and", &[r[1].clone(), result(inv, &u)?])
        || recognize(m.function(id).ok()?) != Some(Word::Population)
        || call.args != [result(mask, &u)?]
        || answer != &[result(call, &u)?]
    {
        return None;
    }
    Some(())
}

pub(super) fn population(m: &Module, id: &str) -> bool {
    m.function(id)
        .is_ok_and(|f| recognize(f) == Some(Word::Population))
}

// A loan already holds the credit. At a public entry the fast path must
// also decline tracing and retain scalar behavior for partial budgets.
pub(super) fn emit(out: &mut String, m: &Module, f: &Function, borrowed: bool) -> bool {
    if let Some(word) = recognize(f) {
        let b = &f.blocks[0];
        let x = name(&b.params[0].0);
        let result = match word {
            Word::Population => format!("{x}.count_ones()"),
            Word::Leading => format!("({x}|1).leading_zeros()"),
        };
        let cost = b.steps.len() + 1;
        if borrowed {
            writeln!(
                out,
                "fuel.defer({cost}); return Ok((u64::from({result}),));"
            )
            .unwrap();
        } else {
            writeln!(out,"if !TRACE && ctx.remaining>={cost} {{ctx.remaining-={cost}; return Ok((u64::from({result}),));}}").unwrap();
        }
        true
    } else if nth(m, f).is_some() {
        let p = params(&f.blocks[0]);
        let (x, k) = (value(&p[0]), value(&p[1]));
        if borrowed {
            writeln!(out, "return fuel.nth_set({x},{k});").unwrap();
        } else {
            out.push_str("if !TRACE {");
            loan::begin(out);
            writeln!(
                out,
                "let answer=fuel.nth_set({x},{k}); return fuel.finish(answer,&mut ctx.remaining);}}"
            )
            .unwrap();
        }
        true
    } else {
        false
    }
}
