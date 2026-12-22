//! Exact counted loop idioms. Recognition sees typed values and transfers,
//! including unchanged carries, independent of all function and site names.
use super::{
    shift::{params, result, simple, uint},
    *,
};

struct Reduction {
    word: String,
    counter: String,
    span: Option<String>,
    iterations: String,
    terminal: String,
    cost: usize,
}

pub(super) fn emit(out: &mut String, f: &Function, b: &Block) {
    let Some(Reduction {
        word,
        counter,
        span,
        iterations,
        terminal,
        cost,
    }) = recognize(f, b)
    else {
        return;
    };
    let mut names = format!("{word},{counter}");
    let mut values = format!("{terminal},sum");
    let mut extra = String::new();
    if let Some(size) = span {
        names.push_str(&format!(",{size}"));
        values.push_str(",scaled");
        // This form only matches width >= 2. At most 63 doublings.
        extra = format!("&& let Some(scaled)={size}.checked_mul(1u64<<steps)");
    }
    writeln!(
        out,
        "let ({names})=if !TRACE {{
        let steps:u32={iterations};
        let cost={cost}u64*u64::from(steps);
        if cost<=ctx.remaining && let Some(sum)={counter}.checked_add(u64::from(steps)) {extra} {{
            ctx.remaining-=cost; ({values})
        }}else{{({names})}}
    }}else{{({names})}};"
    )
    .unwrap();
}

pub(super) fn applies(f: &Function, b: &Block) -> bool {
    recognize(f, b).is_some()
}

fn recognize(f: &Function, b: &Block) -> Option<Reduction> {
    let u = Type::integer("u64");
    let [cmp] = b.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, no) = &b.term else {
        return None;
    };
    if test != &result(cmp, &Type::Bool)? {
        return None;
    }
    let [left, right] = cmp.args.as_slice() else {
        return None;
    };
    let (word, body, log) = if simple(cmp, "lt", &[uint(0), right.clone()]) {
        (right, yes, false)
    } else if simple(cmp, "eq", &[left.clone(), uint(0)]) {
        (left, no, false)
    } else if simple(cmp, "le", &[uint(2), right.clone()]) {
        (right, yes, true)
    } else {
        return None;
    };
    let step = f.blocks.iter().find(|x| x.name == body.target)?;
    let args = params(b);
    let ip = args.iter().position(|v| v == word)?;
    if b.params[ip].1 != u
        || body.args != args
        || !step
            .params
            .iter()
            .map(|p| &p.1)
            .eq(b.params.iter().map(|p| &p.1))
    {
        return None;
    }
    let Term::Go(back) = &step.term else {
        return None;
    };
    if back.target != b.name {
        return None;
    }
    let src = params(step);
    let input = &src[ip];
    let mut expect = src.clone();
    let w = value(word);
    let (iterations, terminal, inc, dup) = match step.steps.as_slice() {
        [half, inc] if !log && simple(half, "div", &[input.clone(), uint(2)]) => {
            expect[ip] = result(half, &u)?;
            (
                format!("64u32-{w}.leading_zeros()"),
                "0u64".into(),
                inc,
                None,
            )
        }
        [half, inc, twice] if log && simple(half, "div", &[input.clone(), uint(2)]) => {
            expect[ip] = result(half, &u)?;
            (
                format!("63u32.saturating_sub({w}.leading_zeros())"),
                format!("{w}>>steps"),
                inc,
                Some(twice),
            )
        }
        [less, rest, inc] if !log && simple(less, "sub", &[input.clone(), uint(1)]) => {
            if !simple(rest, "and", &[input.clone(), result(less, &u)?]) {
                return None;
            }
            expect[ip] = result(rest, &u)?;
            (format!("{w}.count_ones()"), "0u64".into(), inc, None)
        }
        _ => return None,
    };
    let update = |op: &Step, name: &str, k: u64| -> Option<usize> {
        let target = op.args.first()?;
        let i = src.iter().position(|v| v == target)?;
        (i != ip && step.params[i].1 == u && simple(op, name, &[target.clone(), uint(k)]))
            .then_some(i)
    };
    let i = update(inc, "add", 1)?;
    expect[i] = result(inc, &u)?;
    let span = if let Some(op) = dup {
        let j = update(op, "mul", 2)?;
        if j == i {
            return None;
        }
        expect[j] = result(op, &u)?;
        Some(value(&args[j]))
    } else {
        None
    };
    if back.args != expect {
        return None;
    }
    Some(Reduction {
        word: w,
        counter: value(&args[i]),
        span,
        iterations,
        terminal,
        cost: 3 + step.steps.len(),
    })
}
