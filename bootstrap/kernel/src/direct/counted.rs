//! Recognize a single ascending loop before choosing an affine shortcut
//! or a checked traversal of one initialized slice.
//! Declining a shape or a runtime guard must leave the ordinary loop untouched.
use super::*;

pub(super) fn guard(
    f: &Function,
    group: &structure::Group,
    ids: &BTreeMap<&str, usize>,
    loops: &[usize],
    known: &scalar::Costs,
) -> Option<String> {
    let [first, second] = group.body.as_slice() else {
        return None;
    };
    if first.head != group.head || !first.body.is_empty() || !second.body.is_empty() {
        return None;
    }
    let head = &f.blocks[first.head];
    let body = &f.blocks[second.head];
    let [cmp] = head.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, no) = &head.term else {
        return None;
    };
    let Term::Go(back) = &body.term else {
        return None;
    };
    let dest = ids[no.target.as_str()];
    let params: Vec<_> = head
        .params
        .iter()
        .map(|(n, _)| Value::Local(n.clone()))
        .collect();
    if !matches!(&cmp.op, Op::Simple(op) if op=="lt")
        || test != &Value::Local(cmp.out[0].0.clone())
        || yes.target != body.name
        || yes.args != params
        || back.args.len() != params.len()
        || body.params != head.params
        || back.target != head.name
        || no.args.contains(test)
        || dest == first.head
        || dest == second.head
        || loops.contains(&dest)
        || body.steps.len() > 64
    {
        return None;
    }
    let [index, bound] = cmp.args.as_slice() else {
        return None;
    };
    let id = params.iter().position(|v| v == index)?;
    let frozen = |v: &Value| {
        params
            .iter()
            .position(|p| p == v)
            .is_some_and(|p| &back.args[p] == v)
    };
    if head.params[id].1 != Type::integer("i32") || index == bound || !frozen(bound) {
        return None;
    }
    let (inc, ops) = body.steps.split_last()?;
    if !matches!(&inc.op,Op::Simple(n) if n=="add")
        || !matches!(&inc.args[..],[a,Value::Int(t,x)] if a==index && t.signed && t.width==32 && *x==1.into())
        || back.args[id] != Value::Local(inc.out[0].0.clone())
    {
        return None;
    }
    if ops.len() <= 2
        && let Some(code) = affine(head, &params, id, bound, ops, back)
    {
        return Some(code);
    }
    if ops.len() <= 32
        && let Some(code) = paired(head, &params, id, bound, ops, back)
    {
        return Some(code);
    }
    let mut step = 4usize; // two header instructions, increment and backedge
    let mut buffer = None;
    let mut inner = String::new();
    let mut i = 0;
    while i < ops.len() {
        let s = &ops[i];
        if matches!(&s.op,Op::Cast(t) if t.width==128) {
            let (ptr, sub, access_op) = word_access(ops.get(i..i + 4)?).ok()?;
            if !frozen(ptr) || sub != index || buffer.is_some_and(|v| v != ptr) {
                return None;
            }
            buffer = Some(ptr);
            access(&mut inner, access_op, "cell").ok()?;
            step += 4;
            i += 4;
        } else {
            // Use the ordinary scalar proof, including exact nested costs.
            // Prove each fragment independently, using no pre-access masks.
            let mut masks = mask::Masks::default();
            let start = i;
            let mut cost = 0usize;
            while i < ops.len() && !matches!(&ops[i].op,Op::Cast(t) if t.width==128) {
                cost += scalar::total(&ops[i], known, &masks)?;
                if cost > scalar::GROUP_TICKS {
                    return None;
                }
                masks.record(&ops[i], known);
                i += 1;
            }
            // An uncharged fragment returns its cost plus a terminator. Any
            // intermediate debit would invalidate this one-shot prepayment.
            if steps(&mut inner, &ops[start..i], known).ok()? != cost + 1 {
                return None;
            }
            step += cost;
        }
    }
    // With nonnegative i < bound <= i32::MAX, both the increment and the
    // widened address fit. Include the false header. Exit steps pay normally.
    let lo = val(index);
    let hi = val(bound);
    let vars = bindings(head);
    let buf = val(buffer?);
    // At most 64 body steps, each at most GROUP_TICKS. Even i32::MAX
    // iterations and the final two steps have a representable u64 debit.
    let next = inc.out[0].0.as_str();
    let again = args(&back.args);
    let out = args(&no.args);
    Some(format!(
        "if {lo}>=0 && {lo}<{hi} && ({hi} as usize)<=r.buffers[{buf}].len() {{
        let debit=2u64+(({hi}-{lo}) as u64)*{step};
        if *r.fuel>=debit {{
            *r.fuel-=debit;
            let mut state={vars};
            for cell in &mut r.buffers[{buf}][{lo} as usize..{hi} as usize]{{
                let {vars}=state;
                {inner}
                let v_{next}={lo}.wrapping_add(1);
                state={again};
            }}
            let {vars}=state;
            break 'exit_{dest} {out};
        }}
    }}\n"
    ))
}

fn output(step: &Step, ty: &Type) -> Option<Value> {
    let [(name, t)] = &step.out[..] else {
        return None;
    };
    (t == ty).then(|| Value::Local(name.clone()))
}

fn simple(step: &Step, op: &str) -> bool {
    matches!(&step.op, Op::Simple(name) if name==op)
}

fn other<'a>(step: &'a Step, arg: &Value) -> Option<&'a Value> {
    let [a, b] = &step.args[..] else { return None };
    if a == arg {
        Some(b)
    } else if b == arg {
        Some(a)
    } else {
        None
    }
}

// At most two scalar updates, hence no complete four-step word access.
// The shared recognizer already proved the +1 backedge and fixed bound.
fn affine(
    head: &Block,
    vars: &[Value],
    cursor: usize,
    limit: &Value,
    steps: &[Step],
    back: &Edge,
) -> Option<String> {
    let word = Type::integer("i32");
    let index = &vars[cursor];
    let pos = |v: &Value| vars.iter().position(|u| u == v);
    // No other changed loop parameters besides the counter and state.
    let mut changed = (0..vars.len()).filter(|&j| j != cursor && back.args[j] != vars[j]);
    let state = changed.next()?;
    if changed.next().is_some() || head.params[state].1 != word {
        return None;
    }
    let x = &vars[state];
    let invariant = |v: &Value| -> Option<String> {
        match v {
            Value::Int(t, _) if Type::Int(*t) == word => Some(val(v)),
            Value::Local(_) => {
                let j = pos(v)?;
                (j != cursor && j != state && head.params[j].1 == word).then(|| val(v))
            }
            _ => None,
        }
    };
    let (factor, bias) = match steps {
        [mul, add] if simple(mul, "mulw") && simple(add, "addw") => (
            invariant(other(mul, x)?)?,
            invariant(other(add, &output(mul, &word)?)?)?,
        ),
        [mul] if simple(mul, "mulw") => (invariant(other(mul, x)?)?, "0i32".to_string()),
        [add] if simple(add, "addw") => ("1i32".to_string(), invariant(other(add, x)?)?),
        _ => return None,
    };
    if back.args[state] != output(steps.last()?, &word)? {
        return None;
    }
    let (i, end, v) = (val(index), val(limit), val(x));
    // Two header ticks, wrapping operations, checked increment and backedge.
    // The final header and exit execute unchanged. i < end proves i+1 fits.
    // At most (2^32 - 1) * 6 ticks. There are no effects or other faults
    // inside these iterations, so exhausting the budget spends exactly it.
    let cost = 4 + steps.len();
    Some(format!(
        "let ({i},{v})={{
            let span=i64::from({end})-i64::from({i});
            if span>=16 {{
                let mut count=span as u64;
                r.take({cost}u64*count)?;
                let (mut value,mut scale,mut bias)=({v},{factor},{bias});
                if scale==1 {{
                    value=value.wrapping_add(bias.wrapping_mul(count as i32));
                }} else {{
                    while count!=0 {{
                        if count&1!=0 {{value=value.wrapping_mul(scale).wrapping_add(bias);}}
                        bias=bias.wrapping_mul(scale).wrapping_add(bias);
                        scale=scale.wrapping_mul(scale);
                        count>>=1;
                    }}
                }}
                ({end},value)
            }} else {{ ({i},{v}) }}
        }};\n"
    ))
}

// With one changing payload use the counter as the second coordinate.
// With two, the counter must not influence either result.
fn paired(
    head: &Block,
    vars: &[Value],
    cursor: usize,
    limit: &Value,
    ops: &[Step],
    back: &Edge,
) -> Option<String> {
    let mut changed = (0..vars.len()).filter(|&j| j != cursor && back.args[j] != vars[j]);
    let x = changed.next()?;
    let y = changed.next().unwrap_or(cursor);
    let word = Type::integer("i32");
    if changed.next().is_some() || head.params[x].1 != word || head.params[y].1 != word {
        return None;
    }
    let index = &vars[cursor];
    let increment = &back.args[cursor];
    let excluded = |v: &Value| v == increment || (y != cursor && v == index);
    if excluded(&back.args[x]) || (y != cursor && excluded(&back.args[y])) {
        return None;
    }

    // Prove affinity before sampling the basis. Check even unused steps
    // for faults or effects. SSA makes all other parameters invariant.
    let mut varying = vec![vars[x].clone(), vars[y].clone()];
    for op in ops {
        let [a, b] = op.args.as_slice() else {
            return None;
        };
        if excluded(a) || excluded(b) {
            return None;
        }
        let (left, right) = (varying.contains(a), varying.contains(b));
        match &op.op {
            Op::Simple(name) if matches!(name.as_str(), "addw" | "subw") => {}
            Op::Simple(name) if name == "mulw" && !(left && right) => {}
            _ => return None,
        }
        let out = output(op, &word)?;
        if left || right {
            varying.push(out);
        }
    }
    let mut body = String::new();
    if steps(&mut body, ops, &scalar::Costs::new()).ok()? != ops.len() + 1 {
        return None;
    }
    let (a, b, i, end) = (val(&vars[x]), val(&vars[y]), val(index), val(limit));
    let next_a = val(&back.args[x]);
    let (next_b, second) = if y == cursor {
        (format!("{i}.wrapping_add(1)"), "_")
    } else {
        (val(&back.args[y]), b.as_str())
    };
    // Two header steps, payload, checked increment and backedge. Even
    // 36 * (2^32 - 1) fits. The terminating header pays separately.
    let cost = 4 + ops.len();
    let helper = include_str!("power.in.rs");
    Some(format!(
        "let ({i},[{a},{second}])={{
            let trips=i64::from({end})-i64::from({i});
            if trips>=256 {{
                r.take((trips as u64)*{cost}u64)?;
                {helper}
                let pair=affine_power(trips as u64,[{a},{b}],|[{a},{b}]:[i32;2]|{{
                    {body}
                    [{next_a},{next_b}]
                }});
                ({end},pair)
            }} else {{ ({i},[{a},{b}]) }}
        }};\n"
    ))
}

#[cfg(test)]
mod tests {
    const CODE: &str = "!k2 (\nname demo\nentry 'advance'\nconst ()\ndecls :\n  fn advance i x a b start stop ::\n    for i start stop ::\n      set x ++ ** x a b\n    return x\n)\n";
    fn matched(text: &str) -> bool {
        crate::compile(text.as_bytes())
            .unwrap()
            .1
            .contains("let span=i64::from")
    }
    #[test]
    fn paired_requires_a_total_affine_backedge() {
        let matches = |body: &str| {
            let text = CODE.replace("set x ++ ** x a b", body);
            crate::compile(text.as_bytes())
                .unwrap()
                .1
                .contains("fn affine_power(")
        };
        assert!(matches("set x ++ ** x a i"));
        assert!(matches("set x ++ ** x a b\n      set b -- b x"));
        for body in [
            "set x ** x i",
            "set x ** ++ x a -- x b",
            "set x add x i",
            "set x ++ x i\n      set b -- b x",
            "set x ++ x b\n      set b i",
            "set x ++ x a\n      set a -- b x\n      set b -- x b",
            "set x ++ x b\n      set b ** x b",
            "set x ++ x b\n      set b div x b",
        ] {
            assert!(!matches(body), "{body}");
        }
    }

    #[test]
    fn exact_recurrences_only() {
        for expr in ["++ ** x a b", "++ b ** a x", "** x a", "++ x 7"] {
            assert!(matched(&CODE.replace("++ ** x a b", expr)), "{expr}");
        }
        for expr in [
            "add ** x a b",
            "++ mul x a b",
            "++ ** x a i",
            "++ ** x x b",
            "** x i",
            "++ x x",
            "++ a b",
        ] {
            assert!(!matched(&CODE.replace("++ ** x a b", expr)), "{expr}");
        }
        assert!(!matched(&CODE.replace(
            "x a b\n    return",
            "x a b\n      set a b\n    return"
        )));
    }
}
