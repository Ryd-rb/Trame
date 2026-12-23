//! Lower read-only record searches by retaining the source expressions
//! for comparisons, link choice, loop state and both result projections.
use super::{
    scans::read,
    shift::{params, result, simple, uint},
    *,
};

// The byte version is a complete, one-based row address and a single
// word load. Restrict its use to whole rows with checked field numbers.
fn byte_width(m: &Module, id: &str) -> Option<u64> {
    let [get] = &m.function(id).ok()?.blocks[..] else {
        return None;
    };
    let [address, load] = &get.steps[..] else {
        return None;
    };
    let Op::Call(helper) = &address.op else {
        return None;
    };
    let u = Type::integer("u64");
    let ptr = result(address, &Type::Ptr)?;
    if address.args != params(get)
        || !matches!(&load.op,Op::Load(t) if t==&u)
        || load.args != [ptr]
        || !matches!(&get.term,Term::Ret(v) if v==&[result(load,&u)?])
    {
        return None;
    }
    let [b] = &m.function(helper).ok()?.blocks[..] else {
        return None;
    };
    let [p, i, field]: [Value; 3] = params(b).try_into().ok()?;
    let [sub, scale, part, add, cast, off] = &b.steps[..] else {
        return None;
    };
    let Value::Int(_, bytes) = scale.args.get(1)? else {
        return None;
    };
    let bytes = u64::try_from(bytes).ok()?;
    let signed = Type::integer("i128");
    ((8..=512).contains(&bytes)
        && bytes.is_multiple_of(8)
        && simple(sub, "sub", &[i, uint(1)])
        && simple(scale, "mul", &[result(sub, &u)?, uint(bytes)])
        && simple(part, "mul", &[field, uint(8)])
        && simple(add, "add", &[result(scale, &u)?, result(part, &u)?])
        && matches!(&cast.op,Op::Cast(t) if Type::Int(*t)==signed)
        && cast.args == [result(add, &u)?]
        && simple(off, "off", &[p, result(cast, &signed)?])
        && matches!(&b.term,Term::Ret(v) if v==&[result(off,&Type::Ptr)?]))
    .then_some(bytes / 8)
}

fn exit(f: &Function, e: &Edge) -> Option<String> {
    let target = f.blocks.iter().find(|b| b.name == e.target)?;
    let Term::Ret(v) = &target.term else {
        return None;
    };
    if !target.steps.is_empty() {
        return None;
    }
    let bind = arguments(&params(target));
    Some(format!(
        "{{let {bind}={}; {} }}",
        arguments(&e.args),
        arguments(v)
    ))
}

// A repeat of the same ID proves a cycle only if both the stop test and
// the next ID depend solely on that ID, the row and unchanged inputs.
// Other carried values can still affect either result.
type Stable = BTreeSet<String>;
fn known(stable: &Stable, v: &Value) -> bool {
    !matches!(v,Value::Local(id) if !stable.contains(id))
}

struct Rows<'a> {
    access: &'a str,
    width: u64,
    cost: usize,
}

impl Rows<'_> {
    fn field(&self, v: &Value) -> bool {
        matches!(v,Value::Int(_,n) if u64::try_from(n).is_ok_and(|i|i<self.width))
    }

    fn steps(&self, out: &mut String, b: &Block, stable: &mut Stable) -> Option<usize> {
        let fields = params(b);
        let mut inside = BTreeSet::new();
        let mut cost = 0;
        for s in &b.steps {
            let [(label, ty)] = &s.out[..] else {
                return None;
            };
            let dst = name(label);
            match &s.op {
                Op::Call(callee) if callee == self.access => {
                    let [p, id, field] = &s.args[..] else {
                        return None;
                    };
                    if p != &fields[0]
                        || id != &fields[1]
                        || *ty != Type::integer("u64")
                        || !(self.field(field)
                            || matches!(field,Value::Local(v) if inside.contains(v)))
                    {
                        return None;
                    }
                    writeln!(
                        out,
                        "let {dst}=u64::from_le_bytes(row[{} as usize]);",
                        value(field)
                    )
                    .unwrap();
                    cost += self.cost;
                }
                Op::Simple(op)
                    if matches!(
                        op.as_str(),
                        "eq" | "lt" | "le" | "and" | "or" | "xor" | "select"
                    ) =>
                {
                    if op == "select" && s.args[1..].iter().all(|v| self.field(v)) {
                        inside.insert(label.clone());
                    }
                    writeln!(out, "let ({dst},)={};", expression(s)).unwrap();
                    cost += 1;
                }
                _ => return None,
            }
            if s.args.iter().all(|v| known(stable, v)) {
                stable.insert(label.clone());
            }
        }
        Some(cost)
    }
}

pub(super) fn probe(m: &Module, f: &Function, g: &structure::Group, bytes: bool) -> Option<String> {
    let [a, b, c] = &g.body[..] else { return None };
    let [head, cmp, advance] = [a, b, c].map(|group| &f.blocks[group.head]);
    let [nil] = &head.steps[..] else { return None };
    let Term::If(zero, miss, test) = &head.term else {
        return None;
    };
    let Term::If(found, hit, down) = &cmp.term else {
        return None;
    };
    let Term::Go(back) = &advance.term else {
        return None;
    };
    let h = params(head);
    let compare = params(cmp);
    let link = params(advance);
    if head.params.len() < 2
        || head.params[0].1 != Type::Ptr
        || head.params[1].1 != Type::integer("u64")
        || head.params[2..].iter().any(|(_, t)| *t == Type::Ptr)
        || !simple(nil, "eq", &[h[1].clone(), uint(0)])
        || zero != &result(nil, &Type::Bool)?
        || !sift::edge(test, cmp, &h)
        || down.target != advance.name
        || down.args.get(..2)? != &compare[..2]
        || back.target != head.name
        || back.args[0] != link[0]
    {
        return None;
    }
    let Op::Call(access) = &cmp.steps.first()?.op else {
        return None;
    };
    let (width, cost) = if bytes {
        // Call, address call with six steps and a return, load, return.
        (byte_width(m, access)?, 11)
    } else {
        // Call, field call with three steps and a return, read, return.
        let columns::Row {
            width,
            header: None,
        } = columns::layout_of(m, access, false)?
        else {
            return None;
        };
        (width, 15)
    };
    let rows = Rows {
        access,
        width,
        cost,
    };
    let mut stable = Stable::new();
    for (j, arg) in compare.iter().enumerate() {
        if j == 1
            || down
                .args
                .iter()
                .zip(&link)
                .any(|(x, y)| x == arg && y == &back.args[j])
        {
            stable.insert(cmp.params[j].0.clone());
        }
    }
    let mut visit = String::new();
    let compare_cost = rows.steps(&mut visit, cmp, &mut stable)?;
    if !known(&stable, found) {
        return None;
    }
    let mut next = Stable::new();
    for (arg, (id, _)) in down.args.iter().zip(&advance.params) {
        if known(&stable, arg) {
            next.insert(id.clone());
        }
    }
    let mut choose = String::new();
    let step_cost = rows.steps(&mut choose, advance, &mut next)?;
    if !known(&next, &back.args[1]) {
        return None;
    }

    let words = if bytes {
        format!("&words[{}..]", value(&h[0]))
    } else {
        value(&h[0])
    };
    let args = arguments(&h);
    let end = exit(f, miss)?;
    let yes = exit(f, hit)?;
    // Two header sites, the compare and its branch. The selected path
    // then pays either a single return or the child steps and backedge.
    let stop = 4 + compare_cost;
    let full = stop + step_cost;
    let bindings = arguments(&compare);
    let child = arguments(&link);
    let branch = arguments(&down.args);
    let carry = arguments(&back.args);
    let zero = value(zero);
    let found = value(found);
    Some(format!(
        "if let Some(answer)=fuel.walk_rows::<{width},{full},{stop},_,_>(
            {words},{args},|state|state.1,
            |state|{{let {args}=state;let {zero}=true;{end}}},
            |row,state|{{let {bindings}=state;{visit}
                if {found} {{ std::ops::ControlFlow::Break({yes}) }}
                else {{ let {child}={branch}; {choose}
                    std::ops::ControlFlow::Continue({carry}) }}
            }})?{{return Ok(answer)}}\n"
    ))
}

// Prove the checked address prefix + 2 * id, including the call and
// return. The second word is checked separately in the caller.
fn pair_address(m: &Module, step: &Step, prefix: &Value, id: &Value) -> Option<Value> {
    let Op::Call(helper) = &step.op else {
        return None;
    };
    let b = loan::leaf(m, helper)?;
    let [base, index]: [Value; 2] = params(b).try_into().ok()?;
    let [mul, add] = &b.steps[..] else {
        return None;
    };
    let u = Type::integer("u64");
    let slot = result(add, &u)?;
    if step.args != [prefix.clone(), id.clone()]
        || !simple(mul, "mul", &[index, uint(2)])
        || !simple(add, "add", &[base, result(mul, &u)?])
        || !matches!(&b.term,Term::Ret(v) if v==std::slice::from_ref(&slot))
    {
        return None;
    }
    result(step, &u)
}

// Preserve the two actual result projections, including arbitrary
// constant tags and duplicated or reordered scalar return fields.
fn project(f: &Function, edge: &Edge, args: &[Value], bindings: &str) -> Option<String> {
    let b = f.blocks.iter().find(|b| b.name == edge.target)?;
    let Term::Ret(v) = &b.term else { return None };
    if !b.steps.is_empty() || edge.args != args {
        return None;
    }
    let lhs = tuple(b.params.iter().map(|(n, _)| name(n)));
    Some(format!(
        "let {lhs}={bindings}; return Ok({});",
        arguments(v)
    ))
}

// A one-based chain of pairs, with the payload bounded by the prefix.
// Only completed, valid searches can bypass the original loop. A failed
// guard has no optimized continuation, so its target can be arbitrary.
pub(super) fn pair_chain(m: &Module, f: &Function, g: &structure::Group) -> Option<String> {
    let [a, b, c, d] = &g.body[..] else {
        return None;
    };
    let [head, guard, load, test] = [a, b, c, d].map(|group| &f.blocks[group.head]);
    let h = params(head);
    let [_, _, _, _, _, _, id, seen] = &h[..] else {
        return None;
    };
    let [nil] = &head.steps[..] else { return None };
    let Term::If(done, miss, step) = &head.term else {
        return None;
    };
    if !simple(nil, "eq", &[id.clone(), uint(0)])
        || done != &result(nil, &Type::Bool)?
        || !sift::edge(step, guard, &h)
    {
        return None;
    }
    let absent = project(f, miss, std::slice::from_ref(seen), "(length,)")?;
    let bounded = params(guard);
    let [_, _, cap, _, _, limit, id, seen] = &bounded[..] else {
        return None;
    };
    let [inside, more, both] = &guard.steps[..] else {
        return None;
    };
    let Term::If(valid, advance, _) = &guard.term else {
        return None;
    };
    if !simple(inside, "le", &[id.clone(), cap.clone()])
        || !simple(more, "lt", &[seen.clone(), limit.clone()])
        || !simple(
            both,
            "and",
            &[result(inside, &Type::Bool)?, result(more, &Type::Bool)?],
        )
        || valid != &result(both, &Type::Bool)?
        || !sift::edge(advance, load, &bounded)
    {
        return None;
    }
    let mut fields = params(load);
    let [p, prefix, cap, _, _, _, id, _] = &fields[..] else {
        return None;
    };
    let [base, inc, x, y, first, last, and] = &load.steps[..] else {
        return None;
    };
    let Term::If(ok, check, _) = &load.term else {
        return None;
    };
    let at = pair_address(m, base, prefix, id)?;
    let slot = result(inc, &Type::integer("u64"))?;
    let key = read(m, x, p, &at)?;
    let next = read(m, y, p, &slot)?;
    if !simple(inc, "add", &[at, uint(1)])
        || !simple(first, "lt", &[key.clone(), prefix.clone()])
        || !simple(last, "le", &[next.clone(), cap.clone()])
        || !simple(
            and,
            "and",
            &[result(first, &Type::Bool)?, result(last, &Type::Bool)?],
        )
        || ok != &result(and, &Type::Bool)?
    {
        return None;
    }
    fields.extend([key, slot, next]);
    if !sift::edge(check, test, &fields) {
        return None;
    }
    let [p, n, cap, link, needle, limit, id, seen, key, pos, next]: [Value; 11] =
        params(test).try_into().ok()?;
    let [eq, inc] = &test.steps[..] else {
        return None;
    };
    let Term::If(hit, found, back) = &test.term else {
        return None;
    };
    let length = result(inc, &Type::integer("u64"))?;
    if !simple(eq, "eq", &[key, needle.clone()])
        || !simple(inc, "add", &[seen, uint(1)])
        || hit != &result(eq, &Type::Bool)?
        || !sift::edge(
            back,
            head,
            &[p, n, cap, pos, needle, limit, next.clone(), length.clone()],
        )
    {
        return None;
    }
    let found = project(f, found, &[id, link, next, length], "(id,link,next,length)")?;
    let p = value(&h[0]);
    let fields = h[1..].iter().map(value).collect::<Vec<_>>().join(",");
    Some(format!(
        "if let Some((id,link,next,length))=fuel.pair_chain({p},[{fields}]){{
        if id==0 {{{absent}}}else{{{found}}}
    }}\n"
    ))
}

// Follow x = table[x] until the first fixed point. Only x and the
// remaining visit count can change. Return to the actual success edge
// with all header locals, even if it inspects the final counter.
pub(super) fn fixed_point(
    m: &Module,
    f: &Function,
    g: &structure::Group,
) -> Option<(String, usize)> {
    let [first, second] = &g.body[..] else {
        return None;
    };
    let (h, b) = (&f.blocks[first.head], &f.blocks[second.head]);
    let [load, eq] = &h.steps[..] else {
        return None;
    };
    let [p, index] = &load.args[..] else {
        return None;
    };
    let y = read(m, load, p, index)?;
    let Term::If(test, stop, advance) = &h.term else {
        return None;
    };
    if !simple(eq, "eq", &[index.clone(), y.clone()]) || test != &result(eq, &Type::Bool)? {
        return None;
    }
    let mut header = params(h);
    let at = header.iter().position(|v| v == index)?;
    header[at] = y.clone();
    if !sift::edge(advance, b, &header) {
        return None;
    }
    let [inside, dec, positive, valid] = &b.steps[..] else {
        return None;
    };
    let Term::If(cond, back, _) = &b.term else {
        return None;
    };
    let mut fields = params(b);
    let bound = fields.iter().position(|v| Some(v) == inside.args.get(1))?;
    let left = fields.iter().position(|v| Some(v) == dec.args.first())?;
    let n = result(dec, &Type::integer("u64"))?;
    if at == bound
        || at == left
        || bound == left
        || !simple(inside, "lt", &[fields[at].clone(), fields[bound].clone()])
        || !simple(dec, "sub", &[fields[left].clone(), uint(1)])
        || !simple(positive, "lt", &[uint(0), n.clone()])
        || !simple(
            valid,
            "and",
            &[result(inside, &Type::Bool)?, result(positive, &Type::Bool)?],
        )
        || cond != &result(valid, &Type::Bool)?
    {
        return None;
    }
    fields[left] = n;
    if !sift::edge(back, h, &fields) {
        return None;
    }
    let join = f
        .blocks
        .iter()
        .position(|block| block.name == stop.target)?;
    let [p, x, y, flag, n, count] = [p, index, &y, test, &header[bound], &header[left]].map(value);
    let args = arguments(&stop.args);
    Some((
        format!(
            "if let Some(({x},{count}))=fuel.fixed_point({p},{n},{x},{count}){{
        let {y}={x}; let {flag}=true; break 'join_{join} {args};}}\n"
        ),
        join,
    ))
}
