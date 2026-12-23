//! Borrow disjoint word columns once for graphs that only forward pointers
//! or pass them to exact checked index helpers. Infer read/write requirements
//! backwards through every call and edge, including loop-carried parameters.
use super::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Rights {
    read: bool,
    write: bool,
}

impl Rights {
    fn include(&mut self, other: Self) -> bool {
        let old = *self;
        self.read |= other.read;
        self.write |= other.write;
        *self != old
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct Graph(Vec<Vec<Rights>>);

impl Graph {
    pub(super) fn shared(&self, block: usize) -> bool {
        self.0[block].iter().all(|r| !r.write)
    }

    pub(super) fn ty(&self, block: usize, param: usize, t: &Type) -> String {
        if *t != Type::Ptr {
            ty(t)
        } else if self.0[block][param].write {
            "&mut [[u8;8]]".into()
        } else {
            "&[[u8;8]]".into()
        }
    }
}

type Memo = BTreeMap<String, Option<Graph>>;
pub(super) struct Plan(BTreeMap<String, Graph>, BTreeSet<String>);

impl Plan {
    pub(super) fn inline(&self, f: &Function) -> bool {
        self.1.contains(&f.name)
    }
    pub(super) fn contains(&self, f: &Function) -> bool {
        self.0.contains_key(&f.name)
    }
}

fn analyze<'a>(m: &Module, f: &Function, memo: &'a mut Memo) -> Option<&'a Graph> {
    if !memo.contains_key(&f.name) {
        let result = eligible(m, f, memo);
        memo.insert(f.name.clone(), result);
    }
    memo[&f.name].as_ref()
}

fn pointer(b: &Block, v: &Value) -> Option<usize> {
    let Value::Local(id) = v else { return None };
    b.params
        .iter()
        .position(|(n, t)| n == id && *t == Type::Ptr)
}

// Keep existing whole-loop kernels ahead of general array code. A caller
// also declines if a transitive dependency has a more specific lowering.
fn has_kernel(m: &Module, f: &Function, groups: &[structure::Group]) -> bool {
    let mut probe = String::new();
    sift::emit(&mut probe, m, f);
    for g in groups.iter().filter(|g| !g.body.is_empty()) {
        let b = &f.blocks[g.head];
        shift::emit(&mut probe, m, f, b);
        bulk::emit(&mut probe, m, f, b);
        scans::emit(&mut probe, m, f, b);
        if !probe.is_empty() || count::applies(f, b) || has_kernel(m, f, &g.body) {
            return true;
        }
    }
    !probe.is_empty()
}

fn eligible(m: &Module, f: &Function, memo: &mut Memo) -> Option<Graph> {
    if f.inputs.iter().filter(|t| **t == Type::Ptr).count() > 6 || f.outputs.contains(&Type::Ptr) {
        return None;
    }
    let (groups, ids) = layout(f)?;
    if has_kernel(m, f, &groups) {
        return None;
    }
    let mut rights: Vec<_> = f
        .blocks
        .iter()
        .map(|b| vec![Rights::default(); b.params.len()])
        .collect();
    let mut flows = Vec::new();
    for (i, b) in f.blocks.iter().enumerate() {
        for s in &b.steps {
            if s.out.iter().any(|(_, t)| *t == Type::Ptr) {
                return None;
            }
            match &s.op {
                Op::Call(id) => {
                    let write = s.out.is_empty();
                    if shift::access(m, id, write) {
                        let k = pointer(b, &s.args[0])?;
                        rights[i][k].include(Rights {
                            read: !write,
                            write,
                        });
                    } else {
                        let callee = analyze(m, m.function(id).ok()?, memo)?;
                        let mut seen = BTreeSet::new();
                        for (arg, &need) in s.args.iter().zip(&callee.0[0]) {
                            if let Some(k) = pointer(b, arg) {
                                if !seen.insert(k) {
                                    return None;
                                }
                                rights[i][k].include(need);
                            }
                        }
                    }
                }
                Op::Simple(_) | Op::Bits(_) | Op::Cast(_)
                    if s.args.iter().all(|v| pointer(b, v).is_none()) => {}
                _ => return None,
            }
        }
        let mut edge = |e: &Edge| -> Option<()> {
            let j = ids[e.target.as_str()];
            let mut seen = BTreeSet::new();
            for (p, v) in e.args.iter().enumerate() {
                if let Some(k) = pointer(b, v) {
                    if !seen.insert(k) {
                        return None;
                    }
                    flows.push((i, k, j, p));
                }
            }
            Some(())
        };
        match &b.term {
            Term::Go(e) => edge(e)?,
            Term::If(_, a, b) => {
                edge(a)?;
                edge(b)?;
            }
            Term::Ret(_) => {}
            _ => return None,
        }
    }
    // At most two bits per parameter can change. Order is an optimization
    // only: joins receive the union even on paths never seen in a profile.
    loop {
        let mut changed = false;
        for &(i, k, j, p) in flows.iter().rev() {
            let need = rights[j][p];
            changed |= rights[i][k].include(need);
        }
        if !changed {
            break;
        }
    }
    Some(Graph(rights))
}

// A few branches around one word still fit the inline scalar path.
// Exclude loops and any helper beyond the short arithmetic/access chain.
fn accessor(m: &Module, f: &Function, bound: Bound) -> bool {
    if bound.steps > 64 || f.blocks.len() > 8 {
        return false;
    }
    small(f)
        || (f.blocks.iter().flat_map(|b| &b.steps).all(|s| match &s.op {
            Op::Call(id) => {
                loan::leaf(m, id).is_some()
                    || shift::access(m, id, s.out.is_empty())
                    || m.function(id)
                        .is_ok_and(|callee| scans::circular_helper(callee).is_some())
            }
            _ => true,
        }) && layout(f).is_some_and(|(groups, _)| groups.iter().all(|g| g.body.is_empty())))
}

pub(super) fn plan(sink: &mut impl Write, m: &Module, bounds: &BTreeMap<String, Bound>) -> Plan {
    let mut graphs = BTreeMap::new();
    let mut inline = BTreeSet::new();
    if !m
        .decls
        .iter()
        .any(|d| matches!(d,Decl::Function(f) if shift::access(m,&f.name,f.outputs.is_empty())))
    {
        return Plan(graphs, inline);
    }
    let mut memo = Memo::new();
    let mut roots = BTreeSet::new();
    for d in &m.decls {
        let Decl::Function(f) = d else { unreachable!() };
        // A small single-buffer access already inlines through read_word
        // or write_word. Passing the whole machine to an opaque fallback
        // would force the outer loop to reload its grants after every call.
        let pointers = f.inputs.iter().filter(|t| **t == Type::Ptr).count();
        if pointers == 1 && accessor(m, f, bounds[&f.name]) {
            if f.blocks
                .iter()
                .flat_map(|b| &b.steps)
                .any(|s| matches!(&s.op,Op::Call(id) if shift::access(m,id,s.out.is_empty())))
            {
                inline.insert(f.name.clone());
            }
            continue;
        }
        if pointers != 0
            && bounds[&f.name].steps <= loan::MAX_PREFIX
            && let Some(graph) = analyze(m, f, &mut memo)
            && graph.0[0].iter().any(|r| r.write || r.read)
        {
            roots.insert(f.name.as_str());
        }
    }
    let mut pending = roots.iter().copied().collect::<Vec<_>>();
    let mut out = String::new();
    let mut hot = String::new();
    while let Some(id) = pending.pop() {
        let Some(Some(graph)) = memo.remove(id) else {
            continue;
        };
        let f = m.function(id).unwrap();
        for s in f.blocks.iter().flat_map(|b| &b.steps) {
            if let Op::Call(target) = &s.op
                && loan::leaf(m, target).is_none()
                && field(m, s, target).is_none()
            {
                pending.push(target);
            }
        }
        out.clear();
        hot.clear();
        let reduction = reads::indirect_min(&mut hot, m, f).is_some()
            || packed::prefixes(&mut hot, m, f).is_some();
        if reduction || inline_borrow(f, bounds[id]) {
            out.push_str("#[inline(always)]\n");
        }
        write!(out, "fn column_{}(fuel:&mut loan::Fuel", name(id)).unwrap();
        for (i, (n, t)) in f.blocks[0].params.iter().enumerate() {
            write!(out, ",{}:{}", name(n), graph.ty(0, i, t)).unwrap();
        }
        let results = tuple(f.outputs.iter().map(ty));
        writeln!(
            out,
            ")->Result<{results},Fault>{{ #[allow(dead_code)] const TRACE:bool=false;"
        )
        .unwrap();
        if reduction {
            out.push_str(&hot);
            out.push_str("loan::separate(||{\n");
        }
        assert!(direct(&mut out, m, f, Mode::Columns(&graph)));
        if reduction {
            out.push_str("})\n");
        }
        out.push_str("}\n");
        sink.write_str(&out).unwrap();
        if roots.contains(id) {
            graphs.insert(id.to_owned(), graph);
        }
    }
    Plan(graphs, inline)
}

pub(super) fn emit(out: &mut String, plan: &Plan, f: &Function, results: &str) {
    let Some(graph) = plan.0.get(&f.name) else {
        return;
    };
    let id = name(&f.name);
    let (mut signature, mut args, mut actuals) = (String::new(), String::new(), String::new());
    let (mut regions, mut bases, mut views) = (String::new(), String::new(), String::new());
    for ((n, t), need) in f.blocks[0].params.iter().zip(&graph.0[0]) {
        let arg = name(n);
        write!(signature, ",{arg}:{}", ty(t)).unwrap();
        write!(args, ",{arg}").unwrap();
        if *t == Type::Ptr {
            let view = if need.write {
                format!("exclusive_column({})", need.read)
            } else {
                "shared_column()".into()
            };
            write!(regions, "region_{arg},").unwrap();
            write!(bases, "{arg},").unwrap();
            write!(views, " && let Some(view_{arg})=region_{arg}.{view}").unwrap();
            write!(actuals, ",view_{arg}").unwrap();
        } else {
            write!(actuals, ",{arg}").unwrap();
        }
    }
    loan::begin(out);
    writeln!(out,"if !TRACE && let Some([{regions}])=ctx.columns([{bases}]){views} {{
            let answer=column_{id}(&mut fuel{actuals});
            return fuel.finish(answer,&mut ctx.remaining);
        }}
        ordinary_column_{id}(ctx{args}) }}
        #[cold] #[inline(never)] fn ordinary_column_{id}<const TRACE:bool>(ctx:&mut Machine<'_, '_, TRACE>{signature})->Result<{results},Fault>{{").unwrap();
}

// Match (id - 1) * width + field followed by a checked slot read or
// write. The ordinary call graph remains available for dynamic fields.
fn field(m: &Module, call: &Step, id: &str) -> Option<(u64, u64)> {
    use shift::{params, result, simple, uint};
    let Value::Int(_, offset) = call.args.get(2)? else {
        return None;
    };
    let offset = u64::try_from(offset).ok()?;
    let [wrapper] = &m.function(id).ok()?.blocks[..] else {
        return None;
    };
    let [index, access] = &wrapper.steps[..] else {
        return None;
    };
    let (Op::Call(helper), Op::Call(word)) = (&index.op, &access.op) else {
        return None;
    };
    let Term::Ret(answer) = &wrapper.term else {
        return None;
    };
    let p = params(wrapper);
    let write = call.out.is_empty();
    let u = Type::integer("u64");
    if p.len() != 3 + usize::from(write)
        || index.args != p[1..3]
        || !shift::access(m, word, write)
        || access.args[..2] != [p[0].clone(), result(index, &u)?]
        || access.args[2..] != p[3..]
        || (write && !answer.is_empty())
        || (!write && answer != &[result(access, &u)?])
    {
        return None;
    }
    let [b] = &m.function(helper).ok()?.blocks[..] else {
        return None;
    };
    let [sub, mul, add] = &b.steps[..] else {
        return None;
    };
    let [row, column]: [Value; 2] = params(b).try_into().ok()?;
    let Value::Int(_, width) = mul.args.get(1)? else {
        return None;
    };
    let width = u64::try_from(width).ok()?;
    (offset < width
        && width <= 64
        && simple(sub, "sub", &[row, uint(1)])
        && simple(mul, "mul", &[result(sub, &u)?, uint(width)])
        && simple(add, "add", &[result(mul, &u)?, column])
        && matches!(&b.term, Term::Ret(v) if v == &[result(add,&u)?]))
    .then_some((width, offset))
}

pub(super) fn access(out: &mut String, m: &Module, s: &Step, id: &str, prior: &mut usize) -> bool {
    let write = s.out.is_empty();
    let (i, end) = if shift::access(m, id, write) {
        let p = value(&s.args[0]);
        let i = value(&s.args[1]);
        writeln!(
            out,
            "if {i}>={p}.len() as u64 {{return Err(fuel.bad_slot({prior},{i},{p}.len()))}}"
        )
        .unwrap();
        (format!("{i} as usize"), 1)
    } else if let Some((width, offset)) = field(m, s, id) {
        let p = value(&s.args[0]);
        let row = value(&s.args[1]);
        writeln!(
            out,
            "let field_index=fuel.field::<{width},{offset}>({row},{p}.len(),{prior})?;"
        )
        .unwrap();
        // Wrapper call, index call, subtraction, multiply, add, return.
        *prior += 6;
        ("field_index".to_owned(), 2)
    } else {
        return false;
    };
    let p = value(&s.args[0]);
    // Caller, nested call, multiply, cast, off, return, access, return.
    // At seven ticks a store has changed memory even if its return fails.
    if write {
        writeln!(
            out,
            "fuel.pay({})?; {p}[{i}]={}.to_le_bytes();",
            *prior + 7,
            value(s.args.last().unwrap())
        )
        .unwrap();
        *prior = end;
    } else {
        writeln!(
            out,
            "let {}=u64::from_le_bytes({p}[{i}]);",
            name(&s.out[0].0)
        )
        .unwrap();
        *prior += 7 + end;
    }
    true
}
