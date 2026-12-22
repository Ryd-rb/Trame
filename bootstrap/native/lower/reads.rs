//! Specialize complete read-only subgraphs over validated word slices.
//! Any declined access, integer fault or exhausted budget replays the original
//! function from its first tick. Speculation cannot mutate caller state.
use super::*;

fn scalar(step: &Step) -> bool {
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

pub(super) fn eligible(m: &Module, f: &Function) -> bool {
    if f.blocks.len() <= 4 || f.outputs.contains(&Type::Ptr) || !f.inputs.contains(&Type::Ptr) {
        return false;
    }
    let mut reads = false;
    for b in &f.blocks {
        if count::applies(f, b) {
            return false;
        }
        for step in &b.steps {
            if let Op::Call(func) = &step.op
                && shift::access(m, func, false)
            {
                reads = true;
                continue;
            }
            // Edge transfers preserve each capability. Neither pointer
            // comparison nor pointer-to-integer conversion is a slice operation.
            if step.args.iter().any(|v| matches!(v,Value::Local(id) if b.params.iter().any(|(n,t)| n==id && *t==Type::Ptr))) {
                return false;
            }
            if let Op::Call(func) = &step.op {
                if !m.function(func).is_ok_and(leaf) {
                    return false;
                }
            } else if !scalar(step) {
                return false;
            }
        }
    }
    reads
}

pub(super) fn ty_for(t: &Type) -> String {
    if matches!(t, Type::Ptr) {
        "&[[u8;8]]".into()
    } else {
        ty(t)
    }
}

pub(super) fn steps_for(out: &mut String, m: &Module, b: &Block) {
    let mut body = String::new();
    let mut cost = 1 + b.steps.len();
    let assign = |step: &Step| tuple(step.out.iter().map(|(n, _)| name(n)));
    for step in &b.steps {
        let lhs = assign(step);
        if let Op::Call(func) = &step.op {
            if shift::access(m, func, false) {
                // A successful word access has exactly seven internal ticks.
                // A complete slice element proves both multiplication and offset.
                cost += 7;
                writeln!(body,"let {lhs}=(u64::from_le_bytes(*{}.get(usize::try_from({}).map_err(|_|Fault::Access)?).ok_or(Fault::Access)?),);",value(&step.args[0]),value(&step.args[1])).unwrap();
            } else {
                let single = &m.function(func).unwrap().blocks[0];
                cost += 1 + single.steps.len();
                let Term::Ret(ret) = &single.term else {
                    unreachable!()
                };
                let vars = tuple(single.params.iter().map(|(id, _)| name(id)));
                writeln!(body, "let {lhs}={{let {vars}={};", arguments(&step.args)).unwrap();
                for s in &single.steps {
                    writeln!(body, "let {}={};", assign(s), expression(s)).unwrap();
                }
                writeln!(body, "{} }};", arguments(ret)).unwrap();
            }
        } else {
            writeln!(body, "let {lhs}={};", expression(step)).unwrap();
        }
    }
    writeln!(
        out,
        "fuel=fuel.checked_sub({cost}u64).ok_or(Fault::Limit)?;\n{body}"
    )
    .unwrap();
}

pub(super) fn emit(out: &mut String, m: &Module, f: &Function, results: &str) {
    if !eligible(m, f) {
        return;
    }
    let mut fast = String::new();
    if !direct::<true>(&mut fast, m, f) {
        return;
    }
    let id = name(&f.name);
    let params = &f.blocks[0].params;
    let mut call = String::new();
    let mut fallback = String::new();
    let mut sig = String::new();
    let mut original = String::new();
    out.push_str("if !TRACE");
    for (n, t) in params {
        let arg = name(n);
        write!(sig, ",{arg}:{}", ty_for(t)).unwrap();
        write!(original, ",{arg}:{}", ty(t)).unwrap();
        write!(fallback, ",{arg}").unwrap();
        if *t == Type::Ptr {
            write!(out, " && let Some(base_{arg})=ctx.word_view({arg})").unwrap();
            write!(call, ",base_{arg}").unwrap();
        } else {
            write!(call, ",{arg}").unwrap();
        }
    }
    writeln!(out," && let Ok((answer,remaining))=read_{id}(ctx.limit-ctx.ticks{call}) {{
        ctx.ticks=ctx.limit-remaining; return Ok(answer);
    }}
    original_{id}(ctx{fallback}) }}
    fn read_{id}(mut fuel:u64{sig})->Result<({results},u64),Fault>{{
        #[allow(dead_code)] const TRACE:bool=false;
        {fast}
    }}
    #[cold] #[inline(never)] fn original_{id}<const TRACE:bool>(ctx:&mut Machine<'_, '_, TRACE>{original})->Result<{results},Fault>{{").unwrap();
}
