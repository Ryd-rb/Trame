//! Specialize read-only graphs and operations with a single commit point.
//! Any declined access, integer fault or exhausted budget replays the original
//! function from its first tick. Speculation cannot mutate caller state.
use super::*;

pub(super) fn scalar(step: &Step) -> bool {
    if step.out.iter().any(|(_, t)| *t == Type::Ptr) {
        return false;
    }
    match &step.op {
        Op::Simple(op) => matches!(
            op.as_str(),
            "add"
                | "sub"
                | "mul"
                | "div"
                | "rem"
                | "addw"
                | "subw"
                | "mulw"
                | "shl"
                | "lsr"
                | "asr"
                | "and"
                | "or"
                | "xor"
                | "le"
                | "lt"
                | "eq"
                | "inv"
                | "select"
        ),
        Op::Bits(_) | Op::Cast(_) => true,
        _ => false,
    }
}

fn leaf(f: &Function) -> bool {
    let [b] = f.blocks.as_slice() else {
        return false;
    };
    !f.inputs.contains(&Type::Ptr)
        && !f.outputs.contains(&Type::Ptr)
        && matches!(b.term, Term::Ret(_))
        && b.steps.iter().all(scalar)
}

// Permit one wrapper around a checked word load. A tree may compute
// its field index in a scalar leaf, or in the wrapper itself. Reject
// deeper wrappers and pointer uses other than forwarding to a read.
fn block_reads(m: &Module, b: &Block, wrappers: bool) -> Option<bool> {
    let mut reads = false;
    for step in &b.steps {
        if let Op::Call(func) = &step.op {
            if shift::access(m, func, false) {
                reads = true;
                continue;
            }
            let callee = m.function(func).ok()?;
            if leaf(callee) {
                continue;
            }
            if !wrappers || callee.outputs.contains(&Type::Ptr) {
                return None;
            }
            let [inner] = callee.blocks.as_slice() else {
                return None;
            };
            if !matches!(inner.term, Term::Ret(_)) || !block_reads(m, inner, false)? {
                return None;
            }
            reads = true;
        } else if !scalar(step)
            || step.args.iter().any(|v| matches!(v,Value::Local(id) if b.params.iter().any(|(n,t)| n==id && *t==Type::Ptr)))
        {
            return None;
        }
    }
    Some(reads)
}

pub(super) fn eligible(m: &Module, f: &Function) -> bool {
    if f.blocks.len() <= 4 || f.outputs.contains(&Type::Ptr) || !f.inputs.contains(&Type::Ptr) {
        return false;
    }
    let mut reads = false;
    for b in &f.blocks {
        if count::applies(f, b) {
            return false;
        }
        let Some(found) = block_reads(m, b, true) else {
            return false;
        };
        reads |= found;
    }
    reads
}

// A commit block must end the function. Every address, arithmetic result,
// read and tick guard is resolved before the first private word changes.
// Do not carry more than one exclusive slice on any edge, and do not load
// from it after a deferred store. Nested walks must have their own checked
// read-only lowering, with no mutable access at any depth.
fn terminal(m: &Module, f: &Function) -> bool {
    if f.inputs.iter().filter(|t| **t == Type::Ptr).count() != 1 || f.outputs.contains(&Type::Ptr) {
        return false;
    }
    let mut stores = 0;
    let mut walk = false;
    for b in &f.blocks {
        if b.params.iter().filter(|(_, t)| *t == Type::Ptr).count() > 1 || count::applies(f, b) {
            return false;
        }
        let mut wrote = false;
        for s in &b.steps {
            if let Op::Call(func)=&s.op {
                if shift::access(m,func,true){
                    if !s.out.is_empty() || !matches!(b.term,Term::Ret(_)){return false;}
                    stores+=1;
                    wrote=true;
                    continue
                }
                if wrote{return false;}
                if shift::access(m,func,false){continue}
                let Ok(callee)=m.function(func) else{return false;};
                if leaf(callee){continue}
                if !eligible(m,callee) || !direct(&mut String::new(),m,callee,Mode::Read){return false}
                walk=true;
            }else if !scalar(s)||s.args.iter().any(|v| matches!(v,Value::Local(id) if b.params.iter().any(|(n,t)|n==id && *t==Type::Ptr))) {
                return false
            }
        }
    }
    stores > 0 && (walk || stores >= 2)
}

pub(super) fn ty_for(t: &Type, mode: Mode) -> String {
    if matches!(t, Type::Ptr) {
        if mode == Mode::Commit {
            "&mut [[u8;8]]".into()
        } else {
            "&[[u8;8]]".into()
        }
    } else {
        ty(t)
    }
}

// Only a terminal top-level block has a commit buffer. Eligibility has
// already limited inlining to one load wrapper and its scalar leaves.
// The parent pays the call, the callee pays every step and its return.
fn inline_body(body: &mut String, m: &Module, b: &Block, mut commit: Option<&mut String>) -> usize {
    let mut cost = 1 + b.steps.len();
    let assign = |step: &Step| tuple(step.out.iter().map(|(n, _)| name(n)));
    for (i, step) in b.steps.iter().enumerate() {
        let lhs = assign(step);
        if let Op::Call(func) = &step.op {
            if shift::access(m, func, false) {
                // A successful word access has exactly seven internal ticks.
                // A complete slice element proves both multiplication and offset.
                cost += 7;
                writeln!(body,"let {lhs}=(u64::from_le_bytes(*{}.get(usize::try_from({}).map_err(|_|Fault::Access)?).ok_or(Fault::Access)?),);",value(&step.args[0]),value(&step.args[1])).unwrap();
            } else if shift::access(m, func, true) {
                cost += 7;
                let p = value(&step.args[0]);
                let index = value(&step.args[1]);
                let data = value(&step.args[2]);
                writeln!(body,"let address_{i}=usize::try_from({index}).map_err(|_|Fault::Access)?; if address_{i}>={p}.len(){{return Err(Fault::Access)}}").unwrap();
                writeln!(
                    commit.as_mut().expect("store outside a terminal block"),
                    "{p}[address_{i}]={data}.to_le_bytes();"
                )
                .unwrap();
            } else if m.function(func).unwrap().blocks.len() != 1 {
                let args = step.args.iter().map(value).collect::<Vec<_>>().join(",");
                writeln!(
                    body,
                    "let ({lhs},credit_{i})=read_{}(fuel,{args})?;fuel=credit_{i};",
                    name(func)
                )
                .unwrap();
            } else {
                let single = &m.function(func).unwrap().blocks[0];
                let Term::Ret(ret) = &single.term else {
                    unreachable!()
                };
                let vars = tuple(single.params.iter().map(|(id, _)| name(id)));
                writeln!(body, "let {lhs}={{let {vars}={};", arguments(&step.args)).unwrap();
                cost += inline_body(body, m, single, None);
                writeln!(body, "{} }};", arguments(ret)).unwrap();
            }
        } else {
            writeln!(body, "let {lhs}={};", expression(step)).unwrap();
        }
    }
    cost
}

pub(super) fn steps_for(out: &mut String, m: &Module, b: &Block) {
    let mut body = String::new();
    let mut commit = String::new();
    let cost = inline_body(&mut body, m, b, Some(&mut commit));
    writeln!(
        out,
        "fuel=fuel.checked_sub({cost}u64).ok_or(Fault::Limit)?;\n{body}{commit}"
    )
    .unwrap();
}

// Strict lexicographic comparison of two (u64 key, u64 id) pairs.
// In particular, equal pairs must keep the first index.
pub(super) fn pair_order(b: &Block) -> Option<()> {
    use shift::{params, result, simple};
    let [a, x, b_key, y]: [Value; 4] = params(b).try_into().ok()?;
    if b.params.iter().any(|(_, t)| *t != Type::integer("u64")) {
        return None;
    }
    let [lower, same, earlier, tie, test] = &b.steps[..] else {
        return None;
    };
    let flag = |step: &Step| result(step, &Type::Bool);
    if !simple(lower, "lt", &[a.clone(), b_key.clone()])
        || !simple(same, "eq", &[a, b_key])
        || !simple(earlier, "lt", &[x, y])
        || !simple(tie, "and", &[flag(same)?, flag(earlier)?])
        || !simple(test, "or", &[flag(lower)?, flag(tie)?])
        || !matches!(&b.term,Term::Ret(v) if v==&[flag(test)?])
    {
        return None;
    }
    Some(())
}

pub(super) fn pair_less(m: &Module, s: &Step, args: &[Value]) -> Option<Value> {
    let Op::Call(helper) = &s.op else { return None };
    if s.args != args {
        return None;
    }
    pair_order(loan::leaf(m, helper)?)?;
    shift::result(s, &Type::Bool)
}

// Prove the seed, counted reduction and final projection together. This
// allows a single slice check for the consecutive ids. The indirect key
// reads still require a dynamic check for every id.
pub(super) fn minimum(m: &Module, f: &Function) -> Option<[Value; 4]> {
    use scans::read;
    use shift::{params, result, simple, uint};
    let [entry, head, body, done] = &f.blocks[..] else {
        return None;
    };
    let [first, key, inc] = &entry.steps[..] else {
        return None;
    };
    let Term::Go(begin) = &entry.term else {
        return None;
    };
    let [ids, keys, start, end]: [Value; 4] = params(entry).try_into().ok()?;
    let u = Type::integer("u64");
    let id = read(m, first, &ids, &start)?;
    let rank = read(m, key, &keys, &id)?;
    if !simple(inc, "add", &[start.clone(), uint(1)])
        || begin.target != head.name
        || begin.args
            != [
                ids.clone(),
                keys.clone(),
                result(inc, &u)?,
                end.clone(),
                start.clone(),
                id,
                rank,
            ]
    {
        return None;
    }
    let [cmp] = &head.steps[..] else { return None };
    let Term::If(test, visit, stop) = &head.term else {
        return None;
    };
    let args = params(head);
    if !simple(cmp, "lt", &args[2..4])
        || test != &result(cmp, &Type::Bool)?
        || visit.target != body.name
        || visit.args != args
        || stop.target != done.name
        || stop.args != args[4..]
        || !done.steps.is_empty()
        || !matches!(&done.term,Term::Ret(v) if *v==params(done))
    {
        return None;
    }
    let [other, value_at, take, index, winner, low, step] = &body.steps[..] else {
        return None;
    };
    let Term::Go(back) = &body.term else {
        return None;
    };
    let mut args = params(body);
    let x = read(m, other, &args[0], &args[2])?;
    let a = read(m, value_at, &args[1], &x)?;
    let take = pair_less(
        m,
        take,
        &[a.clone(), x.clone(), args[6].clone(), args[5].clone()],
    )?;
    for (i, sel, candidate) in [(4, index, args[2].clone()), (5, winner, x), (6, low, a)] {
        if !simple(sel, "select", &[take.clone(), candidate, args[i].clone()]) {
            return None;
        }
        args[i] = result(sel, &u)?;
    }
    if !simple(step, "add", &[args[2].clone(), uint(1)]) {
        return None;
    }
    args[2] = result(step, &u)?;
    if back.target != head.name || back.args != args {
        return None;
    }
    Some([ids, keys, start, end])
}

pub(super) fn indirect_min(out: &mut String, m: &Module, f: &Function) -> Option<()> {
    let [ids, keys, start, end] = minimum(m, f)?.each_ref().map(value);
    writeln!(
        out,
        "if let Some(result)=fuel.indirect_min({ids},{keys},{start},{end}){{return Ok(result);}}"
    )
    .unwrap();
    Some(())
}

// Verify the midpoint, tie direction and both interval updates. The
// contents need not be sorted: the runtime visits the same midpoints.
pub(super) fn partition(m: &Module, f: &Function, g: &structure::Group) -> Option<String> {
    use shift::{params, result, simple, uint};
    let [first, next] = &g.body[..] else {
        return None;
    };
    let (h, b) = (&f.blocks[first.head], &f.blocks[next.head]);
    let [more] = &h.steps[..] else { return None };
    let Term::If(test, visit, stop) = &h.term else {
        return None;
    };
    let entry = params(h);
    let done = f.blocks.iter().find(|t| t.name == stop.target)?;
    if entry.len() != 6
        || !simple(more, "lt", &entry[4..6])
        || test != &result(more, &Type::Bool)?
        || !sift::edge(visit, b, &entry)
        || stop.args != entry[4..5]
        || !done.steps.is_empty()
        || !matches!(&done.term,Term::Ret(v) if *v==params(done))
    {
        return None;
    }
    let [
        sum,
        half,
        load,
        lt,
        eq,
        mode,
        tie,
        choice,
        after,
        left,
        right,
    ] = &b.steps[..]
    else {
        return None;
    };
    let Term::Go(back) = &b.term else { return None };
    let mut args = params(b);
    let u = Type::integer("u64");
    let bool_result = |s: &Step| result(s, &Type::Bool);
    let mid = result(half, &u)?;
    let key = result(load, &u)?;
    let take = bool_result(choice)?;
    if !simple(sum, "add", &args[4..6])
        || !simple(half, "div", &[result(sum, &u)?, uint(2)])
        || load.args != [args[0].clone(), args[1].clone(), mid.clone()]
        || !simple(lt, "lt", &[key.clone(), args[2].clone()])
        || !simple(eq, "eq", &[key, args[2].clone()])
        || !simple(mode, "eq", &[args[3].clone(), uint(1)])
        || !simple(tie, "and", &[bool_result(mode)?, bool_result(eq)?])
        || !simple(choice, "or", &[bool_result(lt)?, bool_result(tie)?])
        || !simple(after, "add", &[mid.clone(), uint(1)])
        || !simple(
            left,
            "select",
            &[take.clone(), result(after, &u)?, args[4].clone()],
        )
        || !simple(right, "select", &[take, args[5].clone(), mid])
    {
        return None;
    }
    args[4] = result(left, &u)?;
    args[5] = result(right, &u)?;
    if !sift::edge(back, h, &args) {
        return None;
    }

    let Op::Call(helper) = &load.op else {
        return None;
    };
    let [access] = &m.function(helper).ok()?.blocks[..] else {
        return None;
    };
    let [add, read] = &access.steps[..] else {
        return None;
    };
    let Op::Call(field) = &read.op else {
        return None;
    };
    let columns::Row { width, header } = columns::layout_of(m, field, false)?;
    let [p, row, index]: [Value; 3] = params(access).try_into().ok()?;
    let Value::Int(_, skip) = add.args.get(1)? else {
        return None;
    };
    let skip = u64::try_from(skip).ok()?;
    let offset = header.unwrap_or(0).checked_add(skip)?;
    if offset >= width
        || !simple(add, "add", &[index, uint(skip)])
        || read.args != [p, row, result(add, &u)?]
        || !matches!(&access.term,Term::Ret(v) if v==&[result(read,&u)?])
    {
        return None;
    }
    // Two header ticks, ten scalar operations, a call through the
    // offset wrapper and field loader (18 or 19), then a backedge.
    let cost = 31 + usize::from(header.is_some());
    let actuals = entry.iter().map(value).collect::<Vec<_>>().join(",");
    Some(format!(
        "if let Some(i)=fuel.partition::<{width},{offset},{cost}>({actuals})?{{return Ok((i,));}}\n"
    ))
}

// A single read-only body with an invariant limit and an exact unit
// increment always takes the same number of steps per successful pass.
// On any failed read or scalar operation the original loop below resumes
// from its incoming tuple, including the original credit. All carried
// references are shared, so the speculative tuple cannot escape a write.
pub(super) fn counted(out: &mut String, m: &Module, f: &Function, h: &Block) -> Option<()> {
    use super::shift::{params, result, simple, uint};
    let [cmp] = &h.steps[..] else { return None };
    let Term::If(test, visit, _) = &h.term else {
        return None;
    };
    let [lo, hi] = &cmp.args[..] else { return None };
    let start = params(h);
    if test != &result(cmp, &Type::Bool)? || !simple(cmp, "lt", &cmp.args) || visit.args != start {
        return None;
    }
    let i = start.iter().position(|v| v == lo)?;
    let n = start.iter().position(|v| v == hi)?;
    let u = Type::integer("u64");
    if i == n || h.params[i].1 != u {
        return None;
    }
    let body = f.blocks.iter().find(|b| b.name == visit.target)?;
    let Term::Go(back) = &body.term else {
        return None;
    };
    let inner = params(body);
    if back.target != h.name || back.args[n] != inner[n] || !block_reads(m, body, false)? {
        return None;
    }
    let step = body.steps.last()?;
    if !simple(step, "add", &[inner[i].clone(), uint(1)]) || back.args[i] != result(step, &u)? {
        return None;
    }
    let mut operations = String::new();
    let cost = 2 + inline_body(&mut operations, m, body, None);
    let (begin, end) = (value(lo), value(hi));
    let (initial, bind, next) = (arguments(&start), arguments(&inner), arguments(&back.args));
    writeln!(
        out,
        "let {initial}=if {begin}<{end} {{
        fuel.counted::<{cost},_>({end}-{begin},|| {{
            let mut carried={initial};
            for _ in {begin}..{end} {{
                let {bind}=carried;
                {operations}
                carried={next};
            }}
            Ok(carried)
        }}).unwrap_or({initial})
    }}else{{{initial}}};"
    )
    .unwrap();
    Some(())
}

pub(super) fn emit(out: &mut String, m: &Module, f: &Function, results: &str) {
    let mode = if eligible(m, f) {
        Mode::Read
    } else if terminal(m, f) {
        Mode::Commit
    } else {
        return;
    };
    let mut fast = String::new();
    if !direct(&mut fast, m, f, mode) {
        return;
    }
    let id = name(&f.name);
    let params = &f.blocks[0].params;
    let mut call = String::new();
    let mut fallback = String::new();
    let mut sig = String::new();
    let mut original = String::new();
    let view = if mode == Mode::Commit {
        "commit_span"
    } else {
        "read_span"
    };
    out.push_str("let credit=ctx.remaining; if !TRACE");
    for (n, t) in params {
        let arg = name(n);
        write!(sig, ",{arg}:{}", ty_for(t, mode)).unwrap();
        write!(original, ",{arg}:{}", ty(t)).unwrap();
        write!(fallback, ",{arg}").unwrap();
        if *t == Type::Ptr {
            write!(out, " && let Some(base_{arg})=ctx.{view}({arg})").unwrap();
            write!(call, ",base_{arg}").unwrap();
        } else {
            write!(call, ",{arg}").unwrap();
        }
    }
    writeln!(out," && let Ok((answer,remaining))=read_{id}(credit{call}) {{
        ctx.remaining=remaining; return Ok(answer);
    }}
    original_{id}(ctx{fallback}) }}
    fn read_{id}(mut fuel:u64{sig})->Result<({results},u64),Fault>{{
        #[allow(dead_code)] const TRACE:bool=false;
        {fast}
    }}
    #[cold] #[inline(never)] fn original_{id}<const TRACE:bool>(ctx:&mut Machine<'_, '_, TRACE>{original})->Result<{results},Fault>{{").unwrap();
}
