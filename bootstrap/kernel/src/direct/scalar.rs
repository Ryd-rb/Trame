//! Exact costs of small straight-line scalar procedures. A value in Costs
//! certifies the absence of effects, input-dependent faults and back edges.
//! Declaration order rules out cycles. The bound includes all nested calls.
use super::*;

pub(super) struct Summary {
    pub ticks: usize,
    pub bits: u32,
}
pub(super) type Costs = BTreeMap<String, Summary>;
const INLINE_TICKS: usize = 56;
pub(super) const GROUP_TICKS: usize = 64;

// The only checked operations admitted are literal computations whose
// exact signed result exists. In particular, 0 - MIN remains a fault.
pub(super) fn fold(s: &Step) -> Option<i32> {
    let (Op::Simple(op), [Value::Int(l, a), Value::Int(r, b)]) = (&s.op, &s.args[..]) else {
        return None;
    };
    if !l.signed || l.width != 32 || l != r {
        return None;
    }
    let a = i32::try_from(a).ok()?;
    let b = i32::try_from(b).ok()?;
    match op.as_str() {
        "add" => a.checked_add(b),
        "sub" => a.checked_sub(b),
        "mul" => a.checked_mul(b),
        "div" => a.checked_div(b),
        "rem" => a.checked_rem(b),
        _ => None,
    }
}

pub(super) fn total(s: &Step, known: &Costs, masks: &mask::Masks) -> Option<usize> {
    let nested = match &s.op {
        Op::Call(name) => known.get(name)?.ticks,
        _ if masks.bounded(s) => 0,
        Op::Simple(op) => match op.as_str() {
            "addw" | "subw" | "mulw" | "and" | "or" | "xor" | "inv" | "lt" | "le" | "eq"
            | "select" => 0,
            _ if fold(s).is_some() => 0,
            _ => return None,
        },
        _ => return None,
    };
    // A call is itself an operation. The callee pays its own return.
    Some(nested + 1)
}

fn cost(f: &Function, known: &Costs) -> Option<Summary> {
    let [b] = &f.blocks[..] else { return None };
    if !matches!(&b.term, Term::Ret(_))
        || b.params.iter().any(|(_, t)| *t == Type::Ptr)
        || f.outputs.contains(&Type::Ptr)
    {
        return None;
    }
    let mut ticks = 1; // this return
    let mut masks = mask::Masks::default();
    for s in &b.steps {
        ticks += total(s, known, &masks)?;
        masks.record(s, known);
        if ticks > INLINE_TICKS {
            return None;
        }
    }
    let Term::Ret(values) = &b.term else {
        return None;
    };
    let bits = values.first().map_or(u32::MAX, |v| masks.bits(v));
    Some(Summary { ticks, bits })
}

// Track equality modulo eight for a pair of arbitrary inputs with the same
// three low bits. Bitwise and wrapping operations preserve this relation.
// AND with a mask in 0..7 strengthens it to full equality. An operation
// that may bring high bits down is allowed only on fully equal operands.
fn periodic(f: &Function) -> Option<&str> {
    let b = &f.blocks[0];
    let [(input, t)] = &b.params[..] else {
        return None;
    };
    if *t != Type::integer("i32") || f.outputs != [Type::integer("i32")] || b.steps.len() < 6 {
        return None;
    }
    let mut partial = std::collections::BTreeSet::from([input.as_str()]);
    let depends = |arg: &Value, set: &std::collections::BTreeSet<&str>| matches!(arg, Value::Local(name) if set.contains(name.as_str()));
    for s in &b.steps {
        let Op::Simple(op) = &s.op else { return None };
        if !s.args.iter().any(|a| depends(a, &partial)) {
            continue;
        }
        if op == "and"
            && s.args
                .iter()
                .any(|a| matches!(a, Value::Int(_, x) if *x >= 0.into() && *x <= 7.into()))
        {
            continue;
        }
        if !matches!(
            op.as_str(),
            "addw" | "subw" | "mulw" | "and" | "or" | "xor" | "inv"
        ) {
            return None;
        }
        partial.insert(&s.out[0].0);
    }
    let Term::Ret(values) = &b.term else {
        return None;
    };
    (!values.iter().any(|v| depends(v, &partial))).then_some(input)
}

// Emit both a charged entry and an arithmetic-only helper. The latter has
// no Run or memory argument. Its callers account for its full cost inside
// the same infallible prefix as surrounding operations. Insufficient fuel
// can only leave zero remaining ticks, no writes and Fault::Limit.
pub(super) fn emit(
    out: &mut String,
    f: &Function,
    params: &str,
    call: &str,
    ret: &str,
    known: &mut Costs,
) -> Result<bool> {
    let Some(summary) = cost(f, known) else {
        return Ok(false);
    };
    let ticks = summary.ticks;
    let id = &f.name;
    let body = &f.blocks[0];
    let Term::Ret(values) = &body.term else {
        unreachable!()
    };
    writeln!(
        out,
        "#[inline(always)]\nfn f_{id}(r:&mut Run<'_,'_>{params})->Result<{ret},Fault>{{r.take({ticks})?;Ok(s_{id}({}))}}
         #[inline(always)]\nfn s_{id}({})->{ret}{{",
        call.trim_start_matches(','),
        params.trim_start_matches(',')
    )
    .unwrap();
    let table = periodic(f);
    if let Some(name) = table {
        writeln!(out, "const fn eval(v_{name}:i32)->(i32,){{").unwrap();
    }
    // Independently check the emitted prefix accounting against the call
    // summary. An emitter change must never cause silently omitted ticks.
    if steps(out, &body.steps, known)? != ticks {
        return Err(format!("{id}: scalar instruction count mismatch"));
    }
    writeln!(out, "{} }}", args(values)).unwrap();
    if let Some(name) = table {
        out.push_str(include_str!("periodic.in.rs"));
        writeln!(out, "lookup(v_{name}) }}").unwrap();
    }
    known.insert(id.clone(), summary);
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_defined_signed_word_arithmetic_folds() {
        let bytes =
            b"!k2 (name demo entry calc const () decls :\n  fn calc i ::\n    return add 0 0\n)";
        let mut kernel = crate::expand(bytes).unwrap();
        let Decl::Function(mut function) = kernel.module.decls.remove(0) else {
            panic!()
        };
        let empty = Costs::new();
        let inputs = [
            i32::MIN,
            i32::MIN + 1,
            -2,
            -1,
            0,
            1,
            2,
            i32::MAX - 1,
            i32::MAX,
        ];
        for op in ["add", "sub", "mul", "div", "rem"] {
            for x in inputs {
                for y in inputs {
                    // Wider arithmetic distinguishes ordinary results, overflow,
                    // division by zero and the MIN / -1 quotient trap.
                    let wide = match op {
                        "add" => Some(i64::from(x) + i64::from(y)),
                        "sub" => Some(i64::from(x) - i64::from(y)),
                        "mul" => Some(i64::from(x) * i64::from(y)),
                        "div" | "rem" if y == 0 || (x == i32::MIN && y == -1) => None,
                        "div" => Some(i64::from(x) / i64::from(y)),
                        "rem" => Some(i64::from(x) % i64::from(y)),
                        _ => unreachable!(),
                    };
                    let expected = wide.and_then(|v| i32::try_from(v).ok());
                    let s = &mut function.blocks[0].steps[0];
                    s.op = Op::Simple(op.into());
                    for (arg, n) in s.args.iter_mut().zip([x, y]) {
                        let Value::Int(_, value) = arg else { panic!() };
                        *value = n.into();
                    }
                    assert_eq!(fold(s), expected, "{op} {x} {y}");
                    assert_eq!(
                        cost(&function, &empty).map(|v| v.ticks),
                        expected.map(|_| 2)
                    );
                }
            }
        }
        let s = &mut function.blocks[0].steps[0];
        let Value::Int(ty, _) = &mut s.args[0] else {
            panic!()
        };
        ty.width = 64;
        assert!(fold(s).is_none());
    }

    #[test]
    fn only_total_straight_line_scalar_calls_can_share_fuel() {
        let (kernel, native) = crate::compile(include_bytes!("../../tests/scalar.trame")).unwrap();
        let mut known = Costs::new();
        let expected = [
            ("bias", Some(3)),
            ("rotate", Some(4)),
            ("pair", Some(15)),
            ("duo", Some(34)),
            ("many", None),
            ("write_then_divide", None),
            ("increment", None),
            ("checked", None),
            ("overflow", None),
            ("shift", None),
            ("choose", None),
            ("key", Some(8)),
            ("wide", Some(7)),
            ("escape", Some(9)),
            ("upper", Some(8)),
            ("lane", Some(3)),
            ("pick", Some(8)),
            ("packed", None),
            ("bit", Some(7)),
            ("stray", None),
        ];
        assert_eq!(expected.len(), kernel.module.decls.len());
        for ((name, ticks), decl) in expected.iter().zip(&kernel.module.decls) {
            let Decl::Function(f) = decl else { panic!() };
            assert_eq!(f.name, *name);
            if matches!(*name, "key" | "wide" | "escape" | "upper") {
                assert_eq!(periodic(f).is_some(), matches!(*name, "key" | "wide"));
            }
            let summary = cost(f, &known);
            assert_eq!(summary.as_ref().map(|v| v.ticks), *ticks, "{name}");
            assert_eq!(native.contains(&format!("fn s_{name}(")), ticks.is_some());
            if let Some(info) = summary {
                known.insert(f.name.clone(), info);
            }
        }
        let block = native
            .split_once("fn f_many(")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(block.contains("r.take(35)?;") && block.contains("r.take(37)?;"));
        assert_eq!(block.matches("s_duo(").count(), 2);
    }
}
