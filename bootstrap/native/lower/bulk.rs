//! Recognize a unit-stride word loop by its typed operations and transfers.
//! Function names, block labels, variable names and initial values are free.
use super::{
    shift::{access, params, result, simple, uint},
    *,
};

pub(super) fn emit(out: &mut String, m: &Module, f: &Function, b: &Block) {
    if let Some((carry, summary)) = recognize(m, f, b, false) {
        writeln!(
            out,
            "let {carry}=if !TRACE {{ctx.{summary}.unwrap_or({carry})}} else {{{carry}}};"
        )
        .unwrap();
    }
}

// Reuse the same induction and address proof when other loops in the
// caller would also benefit from retaining the borrowed columns.
pub(super) fn column(m: &Module, f: &Function, head: &Block) -> Option<String> {
    let (cursor, summary) = recognize(m, f, head, true)?;
    Some(format!("let {cursor}=fuel.{summary}?;\n"))
}

fn recognize(m: &Module, f: &Function, head: &Block, borrowed: bool) -> Option<(String, String)> {
    let u = Type::integer("u64");
    let [cmp] = head.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, _) = &head.term else {
        return None;
    };
    let [cursor, bound] = cmp.args.as_slice() else {
        return None;
    };
    if test != &result(cmp, &Type::Bool)? || !matches!(&cmp.op, Op::Simple(op) if op == "lt") {
        return None;
    }
    let hp = params(head);
    let i = hp.iter().position(|v| v == cursor)?;
    let n = hp.iter().position(|v| v == bound)?;
    let target = |e: &Edge| f.blocks.iter().find(|b| b.name == e.target);
    let body = target(yes)?;
    let same_types = |b: &Block| {
        b.params
            .iter()
            .map(|p| &p.1)
            .eq(head.params.iter().map(|p| &p.1))
    };
    if i == n
        || head.params[i].1 != u
        || head.params[n].1 != u
        || yes.args != hp
        || !same_types(body)
    {
        return None;
    }
    let Term::Go(edge) = &body.term else {
        return None;
    };
    let bp = params(body);
    let args = format!("{},{}", value(cursor), value(bound));
    // At the backedge only the cursor and the optional reduction may change.
    let advance = |b: &Block, inc: &Step, update: Option<(usize, Value)>| -> Option<()> {
        let Term::Go(back) = &b.term else { return None };
        let mut expected = params(b);
        if !same_types(b) || !simple(inc, "add", &[expected[i].clone(), uint(1)]) {
            return None;
        }
        expected[i] = result(inc, &u)?;
        if let Some((index, v)) = update {
            expected[index] = v;
        }
        (back.target == head.name && back.args == expected).then_some(())
    };
    let position = |v: &Value, t: &Type| {
        bp.iter()
            .position(|x| x == v)
            .filter(|&j| body.params[j].1 == *t)
    };
    let read = |s: &Step| -> Option<String> {
        let [p, index] = s.args.as_slice() else {
            return None;
        };
        if index != &bp[i] || !matches!(&s.op, Op::Call(fun) if access(m, fun, false)) {
            return None;
        }
        Some(value(&hp[position(p, &Type::Ptr)?]))
    };
    let store =
        |s: &Step| matches!(&s.op, Op::Call(fun) if access(m, fun, true)) && s.out.is_empty();
    let reduction = |j: usize| {
        (j != i && j != n && head.params[j].1 == u)
            .then(|| format!("({},{})", value(cursor), value(&hp[j])))
    };
    match body.steps.as_slice() {
        [write, inc] if store(write) => {
            let [p, index, fill] = write.args.as_slice() else {
                return None;
            };
            if index != &bp[i] {
                return None;
            }
            let p = value(&hp[position(p, &Type::Ptr)?]);
            advance(body, inc, None)?;
            if fill == &bp[i] {
                return (!borrowed).then(|| (value(cursor), format!("fill_indices({p},{args})")));
            }
            let word = match fill {
                Value::Int(t, _) if Type::Int(*t) == u => value(fill),
                _ => value(&hp[position(fill, &u).filter(|&j| j != i)?]),
            };
            Some((value(cursor), format!("bulk_fill({p},{args},{word})")))
        }
        [load] if !borrowed => {
            let p = read(load)?;
            let mut expected = bp.clone();
            expected.push(result(load, &u)?);
            let bits = target(edge)?;
            // Reuse the exact induction proof, then bind its word and
            // accumulator to positions in this outer loop. The inner exit
            // drops only the word, preserving the updated accumulator.
            if edge.args != expected || !count::applies(f, bits) {
                return None;
            }
            let inner = params(bits);
            let [test] = bits.steps.as_slice() else {
                return None;
            };
            let Term::If(_, step, exit) = &bits.term else {
                return None;
            };
            if !simple(test, "lt", &[uint(0), inner.last()?.clone()])
                || exit.args != inner[..bp.len()]
            {
                return None;
            }
            let one = target(step)?;
            let [_, _, add] = one.steps.as_slice() else {
                return None;
            };
            let j = params(one)
                .iter()
                .position(|v| add.args.first() == Some(v))?;
            let next = target(exit)?;
            let [inc] = next.steps.as_slice() else {
                return None;
            };
            advance(next, inc, None)?;
            Some((
                reduction(j)?,
                format!("bulk_count({p},{args},{})", value(&hp[j])),
            ))
        }
        [a, b, invert @ .., op, eq, select, sum, write, inc] if !borrowed && store(write) => {
            let p = read(a)?;
            let q = read(b)?;
            let x = result(a, &u)?;
            let y = result(b, &u)?;
            let rhs = match invert {
                [] => y,
                [inv] if simple(inv, "inv", &[y]) => result(inv, &u)?,
                _ => return None,
            };
            let token = match &op.op {
                Op::Simple(s) if s == "or" => "|",
                Op::Simple(s) if s == "and" => "&",
                Op::Simple(s) if s == "xor" => "^",
                _ => return None,
            };
            let z = result(op, &u)?;
            let j = position(sum.args.first()?, &u)?;
            if op.args != [x.clone(), rhs]
                || !simple(eq, "eq", &[x, z.clone()])
                || !simple(
                    select,
                    "select",
                    &[result(eq, &Type::Bool)?, uint(0), uint(1)],
                )
                || !simple(sum, "add", &[bp[j].clone(), result(select, &u)?])
                || write.args != [a.args[0].clone(), bp[i].clone(), z]
            {
                return None;
            }
            let carry = reduction(j)?;
            advance(body, inc, Some((j, result(sum, &u)?)))?;
            let invert = !invert.is_empty();
            Some((
                carry,
                format!(
                    "bulk_zip::<{invert}>({p},{q},{args},{},|x,y|x{token}y)",
                    value(&hp[j])
                ),
            ))
        }
        _ => None,
    }
}
