//! Collapse complete iterations of two-block bit recurrences at loop entry.
//! The final header still runs, including its original exit arguments.
use super::{
    shift::{params, result, simple},
    *,
};

fn unsigned(b: &Block, i: usize) -> Option<Int> {
    let Type::Int(t) = b.params[i].1 else {
        return None;
    };
    (!t.signed).then_some(t)
}

fn literal(t: Int, n: u16) -> Value {
    Value::Int(t, n.into())
}

fn shift(s: &Step, op: &str, x: &Value) -> Option<u16> {
    let [a, Value::Int(t, k)] = &s.args[..] else {
        return None;
    };
    if a != x || t.signed || t.width != 8 || !matches!(&s.op, Op::Simple(v) if v == op) {
        return None;
    }
    u16::try_from(k).ok()
}

pub(super) fn fold(f: &Function, head: &Block) -> Option<String> {
    let Term::If(test, _, enter) = &head.term else {
        return None;
    };
    let cmp = head.steps.last()?;
    if test != &result(cmp, &Type::Bool)? || enter.args != params(head) {
        return None;
    }
    // Validation fixes the body's parameter types. Require a simultaneous
    // identity transfer into it and reconstruct *every* backedge argument.
    let body = f.blocks.iter().find(|b| b.name == enter.target)?;
    let Term::Go(back) = &body.term else {
        return None;
    };
    let [ops @ .., inc] = &body.steps[..] else {
        return None;
    };
    if back.target != head.name {
        return None;
    }
    let src = params(body);
    let input = |s: &Step| src.iter().position(|v| Some(v) == s.args.first());
    let i = input(ops.first()?)?;
    let j = input(inc)?;
    let w = unsigned(head, i)?;
    let c = unsigned(head, j)?;
    if i == j || !simple(inc, "add", &[src[j].clone(), literal(c, 1)]) {
        return None;
    }
    let mut next = src.clone();
    next[j] = result(inc, &Type::Int(c))?;
    let x = value(&enter.args[i]);
    let n = value(&enter.args[j]);
    let mut names = format!("{x},{n}");
    let mut terminal = String::from("0,sum");
    let mut guard = String::new();
    let zero = || simple(cmp, "eq", &[enter.args[i].clone(), literal(w, 0)]);
    let word = &Type::Int(w);
    let rounds = match (&head.steps[..], ops) {
        ([_], [sub, clear]) if zero() => {
            // The original u64/u64 reduction already handles this case.
            if (w.width == 64 && c.width == 64)
                || !simple(sub, "sub", &[src[i].clone(), literal(w, 1)])
                || !simple(clear, "and", &[src[i].clone(), result(sub, word)?])
            {
                return None;
            }
            next[i] = result(clear, word)?;
            format!("{x}.count_ones()")
        }
        ([_], [right]) if zero() => {
            let k = shift(right, "lsr", &src[i])?;
            if k == 0 || k >= w.width {
                return None;
            }
            next[i] = result(right, word)?;
            format!("({}u32-{x}.leading_zeros()).div_ceil({k})", w.width)
        }
        ([low, _], [right]) => {
            if !simple(low, "and", &[enter.args[i].clone(), literal(w, 1)])
                || !simple(cmp, "eq", &[result(low, word)?, literal(w, 1)])
                || shift(right, "lsr", &src[i])? != 1
            {
                return None;
            }
            // Zero never reaches the set-bit exit. Its original loop may
            // hit an integer fault or a budget stop, so keep it intact.
            guard = format!(" && {x}!=0");
            next[i] = result(right, word)?;
            terminal = format!("{x}>>rounds,sum");
            format!("{x}.trailing_zeros()")
        }
        ([_], [low, left, append, right]) => {
            let a = input(left)?;
            let k = shift(right, "lsr", &src[i])?;
            let operation = match k {
                1 => "reverse_bits",
                8 if w.width > 8 => "swap_bytes",
                _ => return None,
            };
            let rounds = w.width / k;
            if a == i
                || a == j
                || unsigned(head, a)? != w
                || !simple(cmp, "eq", &[enter.args[j].clone(), literal(c, rounds)])
                || !simple(low, "and", &[src[i].clone(), literal(w, (1 << k) - 1)])
                || shift(left, "shl", &src[a])? != k
                || !simple(append, "or", &[result(left, word)?, result(low, word)?])
            {
                return None;
            }
            // Starting at zero, a full word of shifts discards the old
            // accumulator and appends every chunk in reverse order.
            guard = format!(" && {n}==0");
            next[i] = result(right, word)?;
            next[a] = result(append, word)?;
            names.push_str(&format!(",{}", value(&enter.args[a])));
            terminal.push_str(&format!(",{x}.{operation}()"));
            format!("{rounds}u32")
        }
        _ => return None,
    };
    if back.args != next {
        return None;
    }
    // At most 128 increments, representable even in u8. If the last sum
    // fits, every intermediate sum fits. All other operations are total
    // on this path. A short budget can therefore stop at its exact limit.
    let cost = head.steps.len() + body.steps.len() + 2;
    let ty = integer(&c);
    Some(format!(
        "let ({names})=if !TRACE{guard} {{
            let rounds={rounds};
            if let Some(sum)={n}.checked_add(rounds as {ty}) {{
                if rounds!=0 {{ctx.charge({cost}*u64::from(rounds),false)?;}}
                ({terminal})
            }}else{{({names})}}
        }}else{{({names})}};\n"
    ))
}
