//! Whole iterations over shared words. The incoming values are shadowed
//! once before the ordinary loop. The exit and any match run as written.
use super::shift::{access, params, result, simple, uint};
use super::*;

fn target<'a>(f: &'a Function, e: &Edge) -> Option<&'a Block> {
    f.blocks.iter().find(|b| b.name == e.target)
}

pub(super) fn read(m: &Module, step: &Step, p: &Value, i: &Value) -> Option<Value> {
    if !matches!(&step.op, Op::Call(id) if access(m,id,false))
        || step.args != [p.clone(), i.clone()]
    {
        return None;
    }
    result(step, &Type::integer("u64"))
}

// Require the two inner blocks to be reached only along this path. An
// alternative entry or edge into either block declines the optimization.
fn single_entry(f: &Function, b: &Block) -> bool {
    f.blocks
        .iter()
        .map(|block| match &block.term {
            Term::Go(edge) => usize::from(edge.target == b.name),
            Term::If(_, a, c) => usize::from(a.target == b.name) + usize::from(c.target == b.name),
            _ => 0,
        })
        .sum::<usize>()
        == 1
        && f.blocks[0].name != b.name
}

// Prove the exact three operations and return for a checked successor
// that wraps to zero on equality with its second argument.
pub(super) fn successor(m: &Module, s: &Step, i: &Value, n: &Value) -> Option<Value> {
    use std::slice::from_ref;
    let Op::Call(id) = &s.op else { return None };
    let callee = m.function(id).ok()?;
    let [block] = &callee.blocks[..] else {
        return None;
    };
    let [step, end, select] = &block.steps[..] else {
        return None;
    };
    let formals = params(block);
    let [index, bound] = &formals[..] else {
        return None;
    };
    let u = Type::integer("u64");
    let j = result(step, &u)?;
    let wrap = result(end, &Type::Bool)?;
    let next = result(select, &u)?;
    if s.args != [i.clone(), n.clone()]
        || !simple(step, "add", &[index.clone(), uint(1)])
        || !simple(end, "eq", &[j.clone(), bound.clone()])
        || !simple(select, "select", &[wrap, uint(0), j])
        || !matches!(&block.term, Term::Ret(v) if v == from_ref(&next))
    {
        return None;
    }
    result(s, &u)
}

// A miss advances one record around a ring, reads the first word and
// increments the cursor. Check both exit arguments and their returns so
// the last successful load need not run again through the scalar path.
fn cyclic(m: &Module, f: &Function, h: &Block) -> Option<(u64, [Value; 5])> {
    let [compare] = &h.steps[..] else { return None };
    let Term::If(test, yes, empty) = &h.term else {
        return None;
    };
    let header = params(h);
    let [_, _, _, limit, cursor] = &header[..] else {
        return None;
    };
    if !simple(compare, "lt", &[cursor.clone(), limit.clone()])
        || test != &result(compare, &Type::Bool)?
        || yes.args != header
    {
        return None;
    }
    let visit = target(f, yes)?;
    let [advance, at, load, equals, inc] = &visit.steps[..] else {
        return None;
    };
    let Term::If(matched, hit, miss) = &visit.term else {
        return None;
    };
    let Op::Call(slot) = &at.op else { return None };
    let stride = super::shift::stride(m, slot)?;
    if !single_entry(f, visit) || !(8..=512).contains(&stride) || !stride.is_multiple_of(8) {
        return None;
    }
    let mut args = params(visit);
    let j = successor(m, advance, &args[2], &args[1])?;
    let u = Type::integer("u64");
    let found = target(f, hit)?;
    let full = target(f, empty)?;
    if hit.args != args[4..]
        || !found.steps.is_empty()
        || !matches!(&found.term,Term::Ret(v) if *v==params(found))
        || !empty.args.is_empty()
        || !full.steps.is_empty()
        || !matches!(&full.term,Term::Ret(v) if v==&[uint(0)])
    {
        return None;
    }
    if at.args != [args[0].clone(), j.clone()]
        || !matches!(&load.op,Op::Load(t) if t==&u)
        || load.args != [result(at, &Type::Ptr)?]
        || !simple(equals, "eq", &[result(load, &u)?, uint(0)])
        || matched != &result(equals, &Type::Bool)?
        || !simple(inc, "add", &[args[4].clone(), uint(1)])
    {
        return None;
    }
    args[2] = j;
    args[4] = result(inc, &u)?;
    if miss.target != h.name || miss.args != args {
        return None;
    }
    Some((stride / 8, header.try_into().ok()?))
}

// A terminal probe includes every return. Other probes only advance a
// subset of the loop and must continue at the original header inline.
pub(super) fn ring(m: &Module, f: &Function, g: &structure::Group) -> Option<(String, bool)> {
    if let Some((stride, args)) = cyclic(m, f, &f.blocks[g.head]) {
        let [base, cap, index, bound, cursor] = args.each_ref().map(value);
        return Some((
            format!(
                "if let Some(result)=fuel.skip_ring::<{stride}>(&words[{base}..],{cap},{index},{bound},{cursor})?{{return Ok((result,));}}\n"
            ),
            true,
        ));
    }
    row_tests(m, f, &g.body)
        .or_else(|| reverse(m, f, &f.blocks[g.head]).map(|code| (code, true)))
        .or_else(|| linked(m, f, &f.blocks[g.head]))
}

// Walk a link chosen by a short checked predicate on a key and a field.
// Return the complete stopping record only if the exit passes its ID
// and address through unchanged. All other exits keep the final header.
fn linked(m: &Module, f: &Function, h: &Block) -> Option<(String, bool)> {
    let [base, id, key]: [Value; 3] = params(h).try_into().ok()?;
    let [at, load, test] = &h.steps[..] else {
        return None;
    };
    let Term::If(done, reached, onward) = &h.term else {
        return None;
    };
    let Op::Call(helper) = &at.op else {
        return None;
    };
    let (bytes, one) = shift::record_stride(m, helper)?;
    let u = Type::integer("u64");
    let ptr = result(at, &Type::Ptr)?;
    let is_read = |s: &Step, addr: Value| matches!(&s.op,Op::Load(t) if t==&u) && s.args == [addr];
    if !(8..=512).contains(&bytes)
        || !bytes.is_multiple_of(8)
        || at.args != [base.clone(), id.clone()]
        || !is_read(load, ptr.clone())
        || !simple(test, "eq", &[result(load, &u)?, uint(0)])
        || done != &result(test, &Type::Bool)?
        || onward.args != [base.clone(), ptr.clone(), key.clone()]
    {
        return None;
    }
    let b = target(f, onward)?;
    let [p, q, k]: [Value; 3] = params(b).try_into().ok()?;
    let [off, data, pred, select, address, link] = &b.steps[..] else {
        return None;
    };
    let Term::Go(back) = &b.term else { return None };
    let Op::Call(callee) = &pred.op else {
        return None;
    };
    let predicate = loan::leaf(m, callee)?;
    let Term::Ret(answer) = &predicate.term else {
        return None;
    };
    let field = |v: &Value| {
        let Value::Int(_, x) = v else { return None };
        let offset = u64::try_from(x).ok()?;
        (offset < bytes && offset.is_multiple_of(8)).then_some(offset / 8)
    };
    let index = field(off.args.get(1)?)?;
    let [cond, left, right] = &select.args[..] else {
        return None;
    };
    if !single_entry(f, b)
        || !simple(off, "off", &[q.clone(), off.args[1].clone()])
        || !is_read(data, result(off, &Type::Ptr)?)
        || pred.args != [k.clone(), result(data, &u)?]
        || cond != &result(pred, &Type::Bool)?
        || !matches!(&select.op,Op::Simple(op) if op=="select")
        || !simple(
            address,
            "off",
            &[q, result(select, &Type::integer("i128"))?],
        )
        || !is_read(link, result(address, &Type::Ptr)?)
        || back.target != h.name
        || back.args != [p, result(link, &u)?, k]
    {
        return None;
    }
    let (left, right) = (field(left)?, field(right)?);
    // Five for the slot plus an optional subtraction, three more in
    // the header, then seven sites and the predicate body and return.
    let cost = 16 + usize::from(one) + predicate.steps.len();
    let end = target(f, reached)?;
    let direct = reached.args == [id.clone(), ptr]
        && end.steps.is_empty()
        && matches!(&end.term, Term::Ret(v) if *v==params(end));
    let [base, id, key] = [&base, &id, &key].map(value);
    let formals = tuple(predicate.params.iter().map(|(n, _)| name(n)));
    let mut out = format!(
        "let ({id},stopping_record)=fuel.follow::<{},{one},{cost}>(&words[{base}..],{id},|row|{{
        if u64::from_le_bytes(row[0])==0 {{return Ok(None)}}
        let {formals}=({key},u64::from_le_bytes(row[{index}]));\n",
        bytes / 8
    );
    for step in &predicate.steps {
        let lhs = tuple(step.out.iter().map(|(n, _)| name(n)));
        writeln!(out, "let {lhs}={};", expression(step)).unwrap();
    }
    writeln!(
        out,
        "let side=if {} {{{left}}}else{{{right}}};
        Ok(Some(u64::from_le_bytes(row[side])))}})?;",
        value(&answer[0])
    )
    .unwrap();
    if direct {
        let ticks = 9 + usize::from(one);
        writeln!(
            out,
            "if let Some(row)=stopping_record {{fuel.defer({ticks});return Ok(({id},{base}+row));}}"
        )
        .unwrap();
    }
    Some((out, direct))
}

// A circular address helper subtracts to the end and then either wraps
// or adds the logical offset. Both paths cost six including the call.
fn circular_index(m: &Module, call: &Step, args: &[Value]) -> Option<Value> {
    let Op::Call(id) = &call.op else { return None };
    if call.args != args {
        return None;
    }
    circular_helper(m.function(id).ok()?)?;
    result(call, &Type::integer("u64"))
}

pub(super) fn circular_helper(f: &Function) -> Option<[Value; 3]> {
    let [entry, _, _] = &f.blocks[..] else {
        return None;
    };
    let [sub, cmp] = &entry.steps[..] else {
        return None;
    };
    let Term::If(test, wrap, straight) = &entry.term else {
        return None;
    };
    let [c, h, k]: [Value; 3] = params(entry).try_into().ok()?;
    let u = Type::integer("u64");
    let span = result(sub, &u)?;
    if !simple(sub, "sub", &[c.clone(), h.clone()])
        || !simple(cmp, "le", &[span.clone(), k.clone()])
        || test != &result(cmp, &Type::Bool)?
        || wrap.args != [k.clone(), span]
        || straight.args != [h.clone(), k.clone()]
    {
        return None;
    }
    for (edge, op) in [(wrap, "sub"), (straight, "add")] {
        let b = target(f, edge)?;
        let [step] = &b.steps[..] else { return None };
        let Term::Ret(answer) = &b.term else {
            return None;
        };
        if !simple(step, op, &params(b)) || answer != &[result(step, &u)?] {
            return None;
        }
    }
    Some([c, h, k])
}

// For h <= c, k < c-h proves h+k fits, and the other arm proves
// k-(c-h) fits. Both paths cost five ticks without the caller.
pub(super) fn circular(out: &mut String, f: &Function, borrowed: bool) -> bool {
    let Some(args) = circular_helper(f) else {
        return false;
    };
    let [c, h, k] = args.each_ref().map(value);
    if borrowed {
        writeln!(
            out,
            "if {h}>{c} {{return Err(fuel.fail(0,Fault::Integer));}}
            fuel.defer(5);"
        )
        .unwrap();
    } else {
        writeln!(
            out,
            "if !TRACE && ctx.remaining>=5 && {h}<={c} {{ctx.remaining-=5;"
        )
        .unwrap();
    }
    writeln!(
        out,
        "let tail={c}.wrapping_sub({h});
        return Ok((if {k}>=tail {{{k}.wrapping_sub(tail)}}else{{{h}.wrapping_add({k})}},));"
    )
    .unwrap();
    if !borrowed {
        out.push_str("}\n");
    }
    true
}

// A backwards scan discards records while a field satisfies an ordered
// predicate. Require the exact counter, each argument and both returns.
fn reverse(m: &Module, f: &Function, h: &Block) -> Option<String> {
    let [present] = &h.steps[..] else { return None };
    let Term::If(test, yes, no) = &h.term else {
        return None;
    };
    let header = params(h);
    let [p, cap, head, n, x] = &header[..] else {
        return None;
    };
    if !simple(present, "lt", &[uint(0), n.clone()])
        || test != &result(present, &Type::Bool)?
        || yes.args != header
        || no.args != std::slice::from_ref(n)
    {
        return None;
    }
    let done = target(f, no)?;
    if !done.steps.is_empty() || !matches!(&done.term,Term::Ret(v) if *v == params(done)) {
        return None;
    }
    let b = target(f, yes)?;
    let [dec, ring, at, off, load, cmp] = &b.steps[..] else {
        return None;
    };
    let Term::If(remove, back, keep) = &b.term else {
        return None;
    };
    let Op::Call(slot) = &at.op else { return None };
    let bytes = shift::stride(m, slot)?;
    let [base, Value::Int(_, delta)] = &off.args[..] else {
        return None;
    };
    let field = u64::try_from(delta).ok()?;
    if !single_entry(f, b)
        || !(8..=512).contains(&bytes)
        || !bytes.is_multiple_of(8)
        || field >= bytes
        || !field.is_multiple_of(8)
    {
        return None;
    }
    let u = Type::integer("u64");
    let mut args = params(b);
    let k = result(dec, &u)?;
    let i = circular_index(m, ring, &[args[1].clone(), args[2].clone(), k.clone()])?;
    if !simple(dec, "sub", &[args[3].clone(), uint(1)])
        || at.args != [args[0].clone(), i]
        || !matches!(&off.op, Op::Simple(op) if op == "off")
        || base != &result(at, &Type::Ptr)?
        || !matches!(&load.op,Op::Load(t) if t==&u)
        || load.args != [result(off, &Type::Ptr)?]
        || remove != &result(cmp, &Type::Bool)?
        || keep.target != done.name
        || keep.args != [args[3].clone()]
    {
        return None;
    }
    let val = result(load, &u)?;
    let predicate = if simple(cmp, "lt", &[args[4].clone(), val.clone()]) {
        format!("{}<word", value(x))
    } else if simple(cmp, "lt", &[val, args[4].clone()]) {
        format!("word<{}", value(x))
    } else {
        return None;
    };
    args[3] = k;
    if back.target != h.name || back.args != args {
        return None;
    }
    let [p, cap, head, n] = [p, cap, head, n].map(value);
    Some(format!(
        "if let Some(left)=fuel.reverse_rows::<{},{}>(&words[{p}..],{cap},{head},{n},|word|{predicate})?{{return Ok((left,));}}\n",
        bytes / 8,
        field / 8
    ))
}

// A terminal edge can return constants, the current index and distance,
// or one loaded field of the current row. Map block-local names through
// the actual transfer. Anything else leaves this exit to ordinary code.
fn row_exit(f: &Function, e: &Edge, args: &[Value], bytes: u64) -> Option<(String, usize)> {
    let b = target(f, e)?;
    let Term::Ret(answer) = &b.term else {
        return None;
    };
    let locals = params(b);
    let source = |v: &Value| e.args.get(locals.iter().position(|x| x == v)?);
    let extra = match &b.steps[..] {
        [] => None,
        [off, load] => {
            let [ptr, Value::Int(_, delta)] = &off.args[..] else {
                return None;
            };
            let offset = u64::try_from(delta).ok()?;
            let u = Type::integer("u64");
            if source(ptr)? != args.get(5)?
                || !matches!(&off.op,Op::Simple(op) if op=="off")
                || !offset.is_multiple_of(8)
                || offset >= bytes
                || !matches!(&load.op,Op::Load(t) if t==&u)
                || load.args != [result(off, &Type::Ptr)?]
            {
                return None;
            }
            Some((result(load, &u)?, offset / 8))
        }
        _ => return None,
    };
    let mut values = Vec::new();
    for v in answer {
        values.push(if !matches!(v, Value::Local(_)) {
            value(v)
        } else if let Some((name, index)) = &extra
            && v == name
        {
            format!("u64::from_le_bytes(row[{index}])")
        } else {
            let actual = source(v)?;
            if actual == args.get(3)? {
                "slot".into()
            } else if actual == args.get(4)? {
                "distance".into()
            } else {
                return None;
            }
        });
    }
    Some((tuple(values.into_iter()), b.steps.len() + 1))
}

// A chain of short-circuit comparisons can visit each complete record
// once. Generate the actual predicates from the typed field, operand and
// edge at each site. A failed predicate leaves the entire row for the
// ordinary graph, including its original exit arguments.
fn row_tests(m: &Module, f: &Function, body: &[structure::Group]) -> Option<(String, bool)> {
    if !(3..=10).contains(&body.len()) || body.iter().any(|g| !g.body.is_empty()) {
        return None;
    }
    let (last, tests) = body.split_last()?;
    let first = &f.blocks[tests[0].head];
    let [base, cap, key, index, cursor]: [Value; 5] = params(first).try_into().ok()?;
    let u = Type::integer("u64");
    let [at, _, _] = &first.steps[..] else {
        return None;
    };
    let Op::Call(id) = &at.op else { return None };
    let stride = super::shift::stride(m, id)?;
    if at.args != [base.clone(), index.clone()]
        || !(8..=512).contains(&stride)
        || !stride.is_multiple_of(8)
    {
        return None;
    }
    let mut guards = String::new();
    let mut exits = Some(String::new());
    for (i, g) in tests.iter().enumerate() {
        let b = &f.blocks[g.head];
        let mut args = params(b);
        let (offset, addr, load, cmp) = if i == 0 {
            let q = result(at, &Type::Ptr)?;
            args.push(q.clone());
            (0, q, &b.steps[1], &b.steps[2])
        } else {
            let [off, load, cmp] = &b.steps[..] else {
                return None;
            };
            let [p, Value::Int(_, x)] = &off.args[..] else {
                return None;
            };
            let bytes = u64::try_from(x).ok()?;
            if !matches!(&off.op, Op::Simple(op) if op == "off")
                || p != args.get(5)?
                || bytes >= stride
                || !bytes.is_multiple_of(8)
            {
                return None;
            }
            (bytes / 8, result(off, &Type::Ptr)?, load, cmp)
        };
        let Term::If(test, yes, no) = &b.term else {
            return None;
        };
        let next = &f.blocks[body[i + 1].head];
        let (advance, stop, when) = match (yes.target == next.name, no.target == next.name) {
            (true, false) => (yes, no, true),
            (false, true) => (no, yes, false),
            _ => return None,
        };
        let exit = row_exit(f, stop, &args, stride);
        if i + 1 == tests.len() {
            args.pop();
        }
        let [left, right] = &cmp.args[..] else {
            return None;
        };
        if !single_entry(f, next)
            || advance.args != args
            || !matches!(&load.op,Op::Load(t) if t==&u)
            || load.args != [addr]
            || left != &result(load, &u)?
            || test != &result(cmp, &Type::Bool)?
        {
            return None;
        }
        let Op::Simple(op) = &cmp.op else { return None };
        let relation = match op.as_str() {
            "eq" => "==",
            "lt" => "<",
            "le" => "<=",
            _ => return None,
        };
        let rhs = if right == &args[4] {
            "distance".into()
        } else if right == &args[2] {
            value(&key)
        } else if right == &args[1] {
            value(&cap)
        } else if matches!(right, Value::Int(_, _)) {
            value(right)
        } else {
            return None;
        };
        let check = format!("if (u64::from_le_bytes(row[{offset}]) {relation} {rhs}) != {when}");
        writeln!(guards, "{check} {{return false;}}").unwrap();
        if let (Some(code), Some((answer, steps))) = (&mut exits, exit) {
            let ticks = 8 + 4 * i + steps;
            writeln!(code, "{check} {{return Some(({answer},{ticks}));}}").unwrap();
        } else {
            exits = None;
        }
    }
    let step = &f.blocks[last.head];
    let [add, range, forward] = &step.steps[..] else {
        return None;
    };
    let Term::If(more, back, exhausted) = &step.term else {
        return None;
    };
    let mut args = params(step);
    let n = result(add, &u)?;
    if !simple(add, "add", &[args[4].clone(), uint(1)])
        || !simple(range, "lt", &[n.clone(), args[1].clone()])
        || more != &result(range, &Type::Bool)?
    {
        return None;
    }
    args[3] = successor(m, forward, &args[3], &args[1])?;
    args[4] = n;
    if back.target != first.name || back.args != args {
        return None;
    }
    // Five for the initial slot, then load, comparison and branch. Each
    // additional field takes four. Increment, limit, successor and branch
    // take eight. The final wrap or exit is never elided.
    let cost = 16 + 4 * (tests.len() - 1);
    let width = stride / 8;
    let [base, cap, index, cursor] = [&base, &cap, &index, &cursor].map(value);
    // At most three ticks after a stopping test. The next comparison
    // costs four and advancing costs eight. A full pass with the final
    // constant return therefore bounds every early exit.
    if let Some(exits) = exits
        && let Some((full, 1)) = row_exit(f, exhausted, &[], stride)
    {
        return Some((
            format!(
                "if let Some(result)=fuel.resolve_rows::<{width},{cost},_>(&words[{base}..],{cap},{index},{cursor},{full},|row,slot,distance|{{{exits}None}})?{{return Ok(result);}}\n"
            ),
            true,
        ));
    }
    Some((
        format!(
            "let ({index},{cursor})=fuel.test_rows::<{width},{cost}>(&words[{base}..],{cap},{index},{cursor},|row,distance|{{{guards}true}})?;\n"
        ),
        false,
    ))
}

// Resolve each block's identifiers locally and check every skipped transfer.
fn first(m: &Module, f: &Function, h: &Block) -> Option<[Value; 4]> {
    let u = Type::integer("u64");
    let [cmp] = h.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, _) = &h.term else {
        return None;
    };
    let header = params(h);
    let [base, n, needle, cursor] = header.as_slice() else {
        return None;
    };
    if test != &result(cmp, &Type::Bool)?
        || !simple(cmp, "lt", &[cursor.clone(), n.clone()])
        || yes.args != header
    {
        return None;
    }
    let body = target(f, yes)?;
    if !single_entry(f, body) {
        return None;
    }
    let [load, eq] = body.steps.as_slice() else {
        return None;
    };
    let Term::If(hit, _, miss) = &body.term else {
        return None;
    };
    let incoming = params(body);
    let [p, _, x, i] = incoming.as_slice() else {
        return None;
    };
    let old = read(m, load, p, i)?;
    if !simple(eq, "eq", &[x.clone(), old])
        || hit != &result(eq, &Type::Bool)?
        || miss.args != incoming
    {
        return None;
    }
    let next = target(f, miss)?;
    if !single_entry(f, next) {
        return None;
    }
    let [inc] = next.steps.as_slice() else {
        return None;
    };
    let Term::Go(back) = &next.term else {
        return None;
    };
    let mut args = params(next);
    if args.len() != 4 || !simple(inc, "add", &[args[3].clone(), uint(1)]) {
        return None;
    }
    args[3] = result(inc, &u)?;
    if back.target != h.name || back.args != args {
        return None;
    }
    Some([base.clone(), n.clone(), needle.clone(), cursor.clone()])
}

fn frontier(m: &Module, f: &Function, h: &Block) -> Option<[Value; 7]> {
    let u = Type::integer("u64");
    let [cmp] = h.steps.as_slice() else {
        return None;
    };
    let Term::If(test, yes, _) = &h.term else {
        return None;
    };
    let header = params(h);
    let [_, _, n, i, _, _, _] = header.as_slice() else {
        return None;
    };
    if test != &result(cmp, &Type::Bool)?
        || !simple(cmp, "lt", &[i.clone(), n.clone()])
        || yes.args != header
    {
        return None;
    }
    let body = target(f, yes)?;
    if !single_entry(f, body) {
        return None;
    }
    let [load, eq, inc] = body.steps.as_slice() else {
        return None;
    };
    let Term::If(active, candidate, skip) = &body.term else {
        return None;
    };
    let incoming = params(body);
    let [_, s, _, i, _, _, _] = incoming.as_slice() else {
        return None;
    };
    if !simple(eq, "eq", &[read(m, load, s, i)?, uint(1)])
        || active != &result(eq, &Type::Bool)?
        || !simple(inc, "add", &[i.clone(), uint(1)])
    {
        return None;
    }
    let j = result(inc, &u)?;
    let mut skipped = incoming.clone();
    skipped[3] = j.clone();
    let mut taken = incoming;
    taken.insert(4, j);
    if skip.target != h.name || skip.args != skipped || candidate.args != taken {
        return None;
    }
    let choose = target(f, candidate)?;
    if !single_entry(f, choose) {
        return None;
    }
    let [load, lt, inv, or] = choose.steps.as_slice() else {
        return None;
    };
    let Term::If(better, replace, keep) = &choose.term else {
        return None;
    };
    let p = params(choose);
    let [d, s, n, i, j, found, best, dist] = p.as_slice() else {
        return None;
    };
    let val = read(m, load, d, i)?;
    if !simple(lt, "lt", &[val.clone(), dist.clone()])
        || !simple(inv, "inv", std::slice::from_ref(found))
        || !simple(
            or,
            "or",
            &[result(lt, &Type::Bool)?, result(inv, &Type::Bool)?],
        )
        || better != &result(or, &Type::Bool)?
    {
        return None;
    }
    let back = |a, b, c| [d.clone(), s.clone(), n.clone(), j.clone(), a, b, c];
    if keep.target != h.name
        || replace.target != h.name
        || keep.args != back(found.clone(), best.clone(), dist.clone())
        || replace.args != back(Value::Bool(true), i.clone(), val)
    {
        return None;
    }
    header.try_into().ok()
}

pub(super) fn emit(out: &mut String, m: &Module, f: &Function, h: &Block) {
    if let Some(args) = first(m, f, h) {
        let [p, n, x, i] = args.each_ref().map(value);
        writeln!(
            out,
            "let {i}=crate::words::skip_misses({p},{n},{x},{i},&mut fuel);"
        )
        .unwrap();
    } else if let Some(args) = frontier(m, f, h) {
        let [d, s, n, i, found, best, dist] = args.each_ref().map(value);
        writeln!(out,"let ({i},{found},{best},{dist})=crate::words::scan_frontier({d},{s},{n},{i},({found},{best},{dist}),&mut fuel);").unwrap();
    }
}
