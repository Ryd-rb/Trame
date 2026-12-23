//! Compile a finite predicate over a fetched byte to a constant table.
//! Only complete, in-bounds *taken* iterations are folded. The first
//! non-match, end of input, or incomplete iteration runs the original IR.
use super::{
    shift::{params, result, simple, uint},
    *,
};

// Emit the same expressions as the scalar backend inside a const block.
// No host character predicates or second arithmetic interpreter. Only
// total scalar operations and straight-line calls have a fixed cost.
fn predicate(out: &mut String, m: &Module, steps: &[Step], cost: &mut usize) -> Option<()> {
    for step in steps {
        if *cost >= 96 {
            return None;
        }
        *cost += 1;
        let [(id, _)] = step.out.as_slice() else {
            return None;
        };
        write!(out, "let ({},)=", name(id)).unwrap();
        if let Op::Call(callee) = &step.op {
            let f = m.function(callee).ok()?;
            let [b] = f.blocks.as_slice() else {
                return None;
            };
            let Term::Ret(ret) = &b.term else { return None };
            *cost += 1; // callee return
            let bindings = tuple(b.params.iter().map(|(n, _)| name(n)));
            writeln!(out, "{{let {bindings}={};", arguments(&step.args)).unwrap();
            predicate(out, m, &b.steps, cost)?;
            writeln!(out, "{} }};", arguments(ret)).unwrap();
        } else if pure(step) {
            writeln!(out, "{};", expression(step)).unwrap();
        } else {
            return None;
        }
    }
    Some(())
}

fn recognize(m: &Module, f: &Function, b: &Block, mode: Mode) -> Option<String> {
    let [get, rest @ ..] = b.steps.as_slice() else {
        return None;
    };
    let Op::Call(callee) = &get.op else {
        return None;
    };
    let Term::If(test, yes, _) = &b.term else {
        return None;
    };
    let hp = params(b);
    if get.args != hp || yes.args != hp || !bytes::reader(m.function(callee).ok()?) {
        return None;
    }
    // Exclude dynamic captures. Validation enforces SSA within each block.
    if rest
        .iter()
        .flat_map(|s| &s.args)
        .chain([test])
        .any(|arg| hp.contains(arg))
    {
        return None;
    }
    let step = f.blocks.iter().find(|x| x.name == yes.target)?;
    let [inc] = step.steps.as_slice() else {
        return None;
    };
    let Term::Go(back) = &step.term else {
        return None;
    };
    let mut next = params(step);
    if !simple(inc, "add", &[next[2].clone(), uint(1)]) {
        return None;
    }
    next[2] = result(inc, &Type::integer("u64"))?;
    if back.target != b.name || back.args != next {
        return None;
    }
    let ch = value(&result(get, &Type::integer("u16"))?);
    let (ptr, len, i) = (value(&hp[0]), value(&hp[1]), value(&hp[2]));
    let mut cost = 1 + 7 + 1 + 2; // reader call + body, if, add + back edge
    let mut expr = String::new();
    predicate(&mut expr, m, rest, &mut cost)?;
    if cost > 96 {
        return None;
    }
    let branch = value(test);
    let probe = match mode {
        Mode::Scalar { .. } => format!("ctx.scan_prefix::<{cost}>({ptr},{len},{i},&CLASS)"),
        Mode::Bytes => format!("bytes::skip_prefix::<{cost}>({ptr},{len},{i},&CLASS,&mut fuel)"),
        _ => return None,
    };
    Some(format!(
        "let {i}=if !TRACE {{
        const CLASS:[bool;256]={{
           let mut table=[false;256]; let mut ix=0usize;
           while ix<256 {{
              let {ch}=ix as u16;
              {expr}
              table[ix]={branch}; ix+=1;
           }}
           table
        }};
        {probe}
    }}else{{{i}}};"
    ))
}

pub(super) fn emit(out: &mut String, m: &Module, f: &Function, b: &Block, mode: Mode) {
    if let Some(code) = recognize(m, f, b, mode) {
        writeln!(out, "{code}").unwrap();
    }
}
