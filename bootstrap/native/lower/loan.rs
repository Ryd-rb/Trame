//! Lower a closed, single-allocation record walk to a borrowed word slice.
//! Keep byte offsets through calls and joins. In contrast to read-only
//! speculation, faults after a store must return the precise committed prefix.
use super::*;

// Bound both the pending clock and the work attempted with short fuel.
pub(super) const MAX_PREFIX: usize = 8192;

#[derive(Clone, Copy, Default)]
struct Effects {
    records: bool,
    writes: bool,
}

type Memo = BTreeMap<String, Option<Effects>>;
pub(super) struct Plan(BTreeMap<String, Effects>);

// module() has already checked all signatures and bounded the acyclic
// call graph. Without another pointer argument, allocation, import or
// static, every derived pointer has the original allocation identity.
fn analyze(m: &Module, f: &Function, memo: &mut Memo) -> Option<Effects> {
    if let Some(result) = memo.get(&f.name) {
        return *result;
    }
    let result = eligible(m, f, memo);
    memo.insert(f.name.clone(), result);
    result
}

fn eligible(m: &Module, f: &Function, memo: &mut Memo) -> Option<Effects> {
    if f.inputs.iter().filter(|t| **t == Type::Ptr).count() > 1 {
        return None;
    }
    layout(f)?;
    let mut effects = Effects::default();
    for b in &f.blocks {
        for step in &b.steps {
            match &step.op {
                Op::Load(t) | Op::Store(t) if *t == Type::integer("u64") => {
                    let store = matches!(step.op, Op::Store(_));
                    effects.writes |= store;
                    // Plain word arrays already have separate bulk, shift
                    // and scan lowerings. Select records with direct fields.
                    effects.records |= !shift::access(m, &f.name, store);
                }
                Op::Call(id) => {
                    let callee = analyze(m, m.function(id).ok()?, memo)?;
                    effects.records |= callee.records;
                    effects.writes |= callee.writes;
                }
                Op::Simple(_) | Op::Cast(_) | Op::Bits(_) => {}
                _ => return None,
            }
        }
    }
    Some(effects)
}

pub(super) fn ty_for(t: &Type) -> String {
    if *t == Type::Ptr { "u64".into() } else { ty(t) }
}

pub(super) fn plan(sink: &mut impl Write, m: &Module, bounds: &BTreeMap<String, Bound>) -> Plan {
    let mut roots = BTreeMap::new();
    let mut memo = Memo::new();
    for d in &m.decls {
        let Decl::Function(f) = d else { unreachable!() };
        if f.inputs.contains(&Type::Ptr)
            && bounds[&f.name].steps <= MAX_PREFIX
            && !f.outputs.contains(&Type::Ptr)
            && let Some(effects) = analyze(m, f, &mut memo)
            && effects.records
        {
            roots.insert(f.name.clone(), effects);
        }
    }
    let mut pending = roots.keys().map(String::as_str).collect::<Vec<_>>();
    let mut out = String::new();
    while let Some(id) = pending.pop() {
        let Some(Some(effects)) = memo.remove(id) else {
            continue;
        };
        let f = m.function(id).unwrap();
        for s in f.blocks.iter().flat_map(|b| &b.steps) {
            if let Op::Call(callee) = &s.op {
                pending.push(callee);
            }
        }
        out.clear();
        if f.blocks.len() <= 3 {
            out.push_str("#[inline(always)]\n");
        }
        write!(out, "fn loan_{}(fuel:&mut loan::Fuel", name(id)).unwrap();
        if f.inputs.contains(&Type::Ptr) {
            let access = if effects.writes { "mut " } else { "" };
            write!(out, ",words:&{access}[[u8;8]]").unwrap();
        }
        for (n, t) in &f.blocks[0].params {
            write!(out, ",{}:{}", name(n), ty_for(t)).unwrap();
        }
        let results = tuple(f.outputs.iter().map(ty_for));
        writeln!(
            out,
            ")->Result<{results},Fault>{{ #[allow(dead_code)] const TRACE:bool=false;"
        )
        .unwrap();
        assert!(direct(&mut out, m, f, Mode::Loan));
        out.push_str("}\n");
        sink.write_str(&out).unwrap();
    }
    Plan(roots)
}

pub(super) fn emit(out: &mut String, plan: &Plan, f: &Function, results: &str) {
    let Some(effects) = plan.0.get(&f.name) else {
        return;
    };
    let view = if effects.writes {
        "write_view"
    } else {
        "word_view"
    };
    let id = name(&f.name);
    let mut actuals = String::new();
    let mut signature = String::new();
    let mut args = String::new();
    let mut pointer = String::new();
    for (n, t) in &f.blocks[0].params {
        let arg = name(n);
        write!(signature, ",{arg}:{}", ty(t)).unwrap();
        write!(args, ",{arg}").unwrap();
        if *t == Type::Ptr {
            pointer = arg;
            actuals.push_str(",0");
        } else {
            write!(actuals, ",{arg}").unwrap();
        }
    }
    // The full physical length is needed even for off without a later
    // access. Never silently truncate a trailing byte to a word boundary.
    writeln!(out, "let mut fuel=loan::Fuel::new(ctx.remaining);
        if !TRACE && ctx.region({pointer}).is_ok_and(|r| r.bytes().len().is_multiple_of(8))
            && let Some(words)=ctx.{view}({pointer}) {{
            let answer=loan_{id}(&mut fuel,words{actuals});
            return fuel.finish(answer,&mut ctx.remaining);
        }}
        ordinary_{id}(ctx{args}) }}
        #[cold] #[inline(never)] fn ordinary_{id}<const TRACE:bool>(ctx:&mut Machine<'_, '_, TRACE>{signature})->Result<{results},Fault>{{").unwrap();
}

// Accumulate completed operations across forward edges and nested calls.
// A failure debits only the earlier prefix. Count the call before entering
// its callee. Check credit before each write, backedge and final return.
pub(super) fn steps_for(out: &mut String, m: &Module, b: &Block, mode: Mode) {
    let mut prior = 0;
    for s in &b.steps {
        let lhs = tuple(s.out.iter().map(|(id, _)| name(id)));
        let arg = |i: usize| value(&s.args[i]);
        let on_error = format!("map_err(|why|fuel.fail({prior},why))?");
        match &s.op {
            Op::Call(id) => {
                if matches!(mode, Mode::Columns(_)) && columns::access(out, m, s, id, &mut prior) {
                    continue;
                }
                writeln!(out, "fuel.defer({});", prior + 1).unwrap();
                let prefix = if mode == Mode::Loan { "loan" } else { "column" };
                write!(out, "let {lhs}={prefix}_{}(fuel", name(id)).unwrap();
                if mode == Mode::Loan && m.function(id).unwrap().inputs.contains(&Type::Ptr) {
                    out.push_str(",words");
                }
                for a in &s.args {
                    write!(out, ",{}", value(a)).unwrap();
                }
                out.push_str(")?;\n");
                prior = 0;
                continue;
            }
            Op::Simple(op) if op == "off" => {
                writeln!(
                    out,
                    "let {lhs}=(loan::offset(words,{},{}).{on_error},);",
                    arg(0),
                    arg(1)
                )
                .unwrap();
            }
            Op::Simple(op) if op == "pos" => writeln!(out, "let {lhs}=({},);", arg(0)).unwrap(),
            Op::Load(_) => {
                writeln!(
                    out,
                    "let {lhs}=(u64::from_le_bytes(words[loan::index(words,{}).{on_error}]),);",
                    arg(0)
                )
                .unwrap();
            }
            Op::Store(_) => {
                writeln!(
                    out,
                    "let address=loan::index(words,{}).{on_error};
                    fuel.pay({})?; words[address]={}.to_le_bytes();",
                    arg(0),
                    prior + 1,
                    arg(1)
                )
                .unwrap();
                prior = 0;
                continue;
            }
            _ => writeln!(out, "let {lhs}={};", scalar_or_machine(s, Some(prior))).unwrap(),
        }
        prior += 1;
    }
    writeln!(out, "fuel.defer({});", prior + 1).unwrap();
}
