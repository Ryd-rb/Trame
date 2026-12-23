//! Lower a closed, single-allocation record walk to a borrowed word slice.
//! Keep word indices through calls and joins. Faults after a store must
//! return the precise committed prefix.
use super::*;

// Bound both the pending clock and the work attempted with short fuel.
pub(super) const MAX_PREFIX: usize = 8192;

pub(super) fn begin(out: &mut String) {
    writeln!(
        out,
        "const _:()=assert!(loan::Fuel::WINDOW>={MAX_PREFIX});
        let mut fuel=loan::Fuel::new(ctx.remaining);"
    )
    .unwrap();
}

#[derive(Clone, Copy, Default)]
struct Effects {
    records: bool,
    writes: bool,
}

type Memo = BTreeMap<String, Option<Effects>>;
pub(super) struct Plan(BTreeMap<String, Effects>);

impl Plan {
    pub(super) fn contains(&self, f: &Function) -> bool {
        self.0.contains_key(&f.name)
    }
}

// Induction over the typed graph starts at a zero-offset grant. Every
// pointer result is a checked off, a selection, or comes from an eligible
// helper. An unknown integer input is never assumed to be word-aligned.
fn word_offsets(b: &Block) -> bool {
    let mut multiples = BTreeSet::new();
    for s in &b.steps {
        let aligned = |v: &Value| match v {
            Value::Local(n) => multiples.contains(n.as_str()),
            Value::Int(_, x) => x.trailing_zeros().is_none_or(|zeros| zeros >= 3),
            Value::Bool(_) => false,
        };
        let multiple = match &s.op {
            Op::Simple(op) => match op.as_str() {
                "off" if !aligned(&s.args[1]) => return false,
                "pos" => true,
                "mul" | "mulw" | "and" => s.args.iter().any(aligned),
                "add" | "addw" | "sub" | "subw" | "or" | "xor" => s.args.iter().all(aligned),
                "select" => s.args[1..].iter().all(aligned),
                _ => false,
            },
            Op::Cast(_) | Op::Bits(_) => aligned(&s.args[0]),
            _ => false,
        };
        if multiple && let [(n, Type::Int(_))] = &s.out[..] {
            multiples.insert(n.as_str());
        }
    }
    true
}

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
        if !word_offsets(b) {
            return None;
        }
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
    if *t == Type::Ptr {
        "usize".into()
    } else {
        ty(t)
    }
}

// A public loan starts at zero. Track every potentially shifted pointer
// through block parameters (including backedges) and call arguments. Mark
// all instruction results as unknown, even when some would remain zero.
// The only entry points to these private helpers are the loans below.
fn shifted_entries<'a>(m: &'a Module, functions: &BTreeSet<&str>) -> BTreeSet<&'a str> {
    type Node<'a> = (&'a str, &'a str, &'a str);
    let mut users = BTreeMap::<Node, Vec<Node>>::new();
    let mut work = Vec::new();
    for &id in functions {
        let f = m.function(id).unwrap();
        let blocks: BTreeMap<_, _> = f.blocks.iter().map(|b| (b.name.as_str(), b)).collect();
        for b in &f.blocks {
            let here = |name| (f.name.as_str(), b.name.as_str(), name);
            let mut forward = |target: &'a Function, block: &'a Block, args: &'a [Value]| {
                for ((name, ty), v) in block.params.iter().zip(args) {
                    if *ty == Type::Ptr
                        && let Value::Local(src) = v
                    {
                        users.entry(here(src.as_str())).or_default().push((
                            target.name.as_str(),
                            block.name.as_str(),
                            name.as_str(),
                        ));
                    }
                }
            };
            for step in &b.steps {
                for (n, t) in &step.out {
                    if *t == Type::Ptr {
                        work.push(here(n.as_str()));
                    }
                }
                if let Op::Call(name) = &step.op {
                    let target = m.function(name).unwrap();
                    forward(target, &target.blocks[0], &step.args);
                }
            }
            let mut edge = |e: &'a Edge| forward(f, blocks[e.target.as_str()], &e.args);
            match &b.term {
                Term::Go(e) => edge(e),
                Term::If(_, a, c) => {
                    edge(a);
                    edge(c);
                }
                _ => {}
            }
        }
    }
    let mut shifted = BTreeSet::new();
    let mut visited = BTreeSet::new();
    while let Some(node) = work.pop() {
        if visited.insert(node) {
            // A temporary produced in the entry block can shift a callee
            // without changing this function's own pointer parameter.
            let entry = &m.function(node.0).unwrap().blocks[0];
            if entry.name == node.1
                && entry
                    .params
                    .iter()
                    .any(|(n, t)| n == node.2 && *t == Type::Ptr)
            {
                shifted.insert(node.0);
            }
            if let Some(next) = users.get(&node) {
                work.extend(next);
            }
        }
    }
    shifted
}

// A probe with complete exits can finish a function directly or
// deliver its exact edge arguments to a verified continuation.
// On decline isolate only the old loop and its successors. Preserve every
// incoming argument, including a shifted base and pending entry ticks.
pub(super) fn outline(m: &Module, f: &Function, mode: Mode) -> Option<String> {
    let (groups, ids) = layout(f)?;
    let mut loops = groups.iter().filter(|g| !g.body.is_empty());
    let g = loops.next()?;
    if loops.next().is_some() || g.body.iter().any(|b| !b.body.is_empty()) {
        return None;
    }
    let (mut probe, continuation) = match mode {
        Mode::Loan => {
            if let Some(code) = walks::probe(m, f, g, true) {
                (code, None)
            } else {
                let (probe, true) = scans::ring(m, f, g)? else {
                    return None;
                };
                (probe, None)
            }
        }
        Mode::Columns(graph) => {
            if let Some(code) = bits::walk(m, f, g).or_else(|| reads::partition(m, f, g)) {
                (code, None)
            } else if graph.shared(g.head) {
                if let Some(code) =
                    walks::pair_chain(m, f, g).or_else(|| walks::probe(m, f, g, false))
                {
                    (code, None)
                } else {
                    let (code, join) = walks::fixed_point(m, f, g)?;
                    (code, Some(join))
                }
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let header = g.head;
    // Keep an exit shared by the entry and the loop in both graphs.
    // The hot graph stops at the header. The recovery graph starts there.
    let reachable = |entry: usize, stop: Option<usize>| {
        let mut live = vec![false; f.blocks.len()];
        let mut todo = vec![entry];
        while let Some(i) = todo.pop() {
            if std::mem::replace(&mut live[i], true) || Some(i) == stop {
                continue;
            }
            match &f.blocks[i].term {
                Term::Go(e) => todo.push(ids[e.target.as_str()]),
                Term::If(_, a, b) => todo.extend([ids[a.target.as_str()], ids[b.target.as_str()]]),
                Term::Ret(_) => {}
                _ => unreachable!(),
            }
        }
        live
    };
    let mut hot = reachable(0, Some(header));
    if let Some(join) = continuation {
        let tail = reachable(join, None);
        if g.body.iter().any(|b| tail[b.head]) {
            return None;
        }
        for (active, more) in hot.iter_mut().zip(tail) {
            *active |= more;
        }
    }
    let cold = reachable(header, None);
    let mut path = vec![];
    let mut fallback = vec![];
    for group in groups {
        let head = group.head;
        if hot[head] {
            path.push(structure::Group { head, body: vec![] });
        }
        if cold[head] {
            fallback.push(group);
        }
    }
    let mut flow = Flow::new(f, &ids, mode);
    if !hot[header] || fallback.first()?.head != header || flow.prefixes[header].is_some() {
        return None;
    }
    let mut recovery = Flow::new(f, &ids, mode);
    recovery.recovery = true;
    probe.push_str("return loan::separate(|| {\n");
    emit_groups(&mut probe, m, f, &fallback, &ids, &mut recovery, mode);
    probe.push_str("});\n");
    flow.terminal = Some((header, probe));
    let mut out = String::new();
    emit_groups(&mut out, m, f, &path, &ids, &mut flow, mode);
    Some(out)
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
    let mut functions = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if !functions.insert(id) {
            continue;
        }
        let f = m.function(id).unwrap();
        for b in &f.blocks {
            for (i, s) in b.steps.iter().enumerate() {
                if let Op::Call(callee) = &s.op
                    && adjacent(m, &b.steps[i..]).is_none()
                    && leaf(m, callee).is_none()
                {
                    pending.push(callee);
                }
            }
        }
    }
    let shifted = shifted_entries(m, &functions);
    let mut out = String::new();
    for id in functions {
        let effects = memo[id].unwrap();
        let f = m.function(id).unwrap();
        out.clear();
        let outlined = if effects.writes {
            None
        } else {
            outline(m, f, Mode::Loan)
        };
        if inline_borrow(f, bounds[id]) || (outlined.is_some() && bounds[id].steps <= 128) {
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
        if !shifted.contains(id)
            && let Some((n, _)) = f.blocks[0].params.iter().find(|(_, t)| *t == Type::Ptr)
        {
            let p = name(n);
            writeln!(out, "debug_assert_eq!({p},0); let {p}=0usize;").unwrap();
        }
        if let Some(body) = outlined {
            out.push_str(&body);
        } else {
            assert!(direct(&mut out, m, f, Mode::Loan));
        }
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
    begin(out);
    writeln!(out, "if !TRACE && ctx.region({pointer}).is_ok_and(|r| r.bytes().len().is_multiple_of(8))
            && let Some(words)=ctx.{view}({pointer}) {{
            let answer=loan_{id}(&mut fuel,words{actuals});
            return fuel.finish(answer,&mut ctx.remaining);
        }}
        ordinary_{id}(ctx{args}) }}
        #[cold] #[inline(never)] fn ordinary_{id}<const TRACE:bool>(ctx:&mut Machine<'_, '_, TRACE>{signature})->Result<{results},Fault>{{").unwrap();
}

// Merge off and an immediate access. A small helper may compute a scalar
// prefix and return exactly the address from its final off. Its call,
// checked arithmetic and return remain distinct source instructions.
struct Address<'a> {
    offset: &'a Step,
    helper: Option<(&'a Block, &'a [Step])>,
    record: Option<(u64, bool)>,
}

fn adjacent<'a>(m: &'a Module, tail: &'a [Step]) -> Option<Address<'a>> {
    let [at, access, ..] = tail else { return None };
    if !matches!(access.op, Op::Load(_) | Op::Store(_))
        || access.args[0] != shift::result(at, &Type::Ptr)?
    {
        return None;
    }
    let (offset, helper) = if let Op::Call(id) = &at.op {
        let [b] = &m.function(id).ok()?.blocks[..] else {
            return None;
        };
        let (off, prefix) = b.steps.split_last()?;
        let Term::Ret(ret) = &b.term else { return None };
        if prefix.len() > 6
            || !prefix.iter().all(reads::scalar)
            || ret != &[shift::result(off, &Type::Ptr)?]
        {
            return None;
        }
        (off, Some((b, prefix)))
    } else {
        (at, None)
    };
    if !matches!(&offset.op, Op::Simple(op) if op=="off") {
        return None;
    }
    let record = if let Op::Call(id) = &at.op {
        shift::record_stride(m, id)
            .filter(|(bytes, _)| (8..=512).contains(bytes) && bytes.is_multiple_of(8))
            .map(|(bytes, bias)| (bytes / 8, bias))
    } else {
        None
    };
    Some(Address {
        offset,
        helper,
        record,
    })
}

// With a nonnegative u64 byte delta the word displacement is at most
// 2^61 - 1. Adding a live base word index fits in u64 on every host.
fn short_field(steps: &[Step], delta: &Value) -> bool {
    let fits = |v: &Value| matches!(v, Value::Int(_, x) if u64::try_from(x).is_ok());
    fits(delta)
        || steps.last().is_some_and(|s| {
            matches!(&s.op,Op::Simple(op) if op=="select")
                && shift::result(s, &Type::integer("i128")).as_ref() == Some(delta)
                && s.args[1..].iter().all(fits)
        })
}

impl Address<'_> {
    fn index(&self, out: &mut String, preceding: &[Step], at: &Step, p: &str, prior: &mut usize) {
        if let Some((stride, one)) = self.record {
            writeln!(
                out,
                "let {p}=fuel.record::<{stride},{one}>({},{},words.len(),{prior})?;",
                value(&at.args[0]),
                value(&at.args[1]),
            )
            .unwrap();
            *prior += 6 + usize::from(one);
            return;
        }
        let mut before = *prior;
        out.push_str("let displacement={\n");
        if let Some((helper, prefix)) = self.helper {
            let formals = tuple(helper.params.iter().map(|(n, _)| name(n)));
            writeln!(out, "let {formals}={};", arguments(&at.args)).unwrap();
            before += 1;
            for s in prefix {
                let lhs = tuple(s.out.iter().map(|(n, _)| name(n)));
                writeln!(out, "let {lhs}={};", scalar_or_machine(s, Some(before))).unwrap();
                before += 1;
            }
        }
        let fields = self.helper.map_or(preceding, |(_, prefix)| prefix);
        let base = value(&self.offset.args[0]);
        let delta = value(&self.offset.args[1]);
        if short_field(fields, &self.offset.args[1]) {
            writeln!(out, "({base} as u64+(({delta} as u64)>>3)) as i128 }};").unwrap();
        } else {
            writeln!(out, "loan::position({base},{delta}) }};").unwrap();
        }
        let until_access = 1 + usize::from(self.helper.is_some());
        writeln!(
            out,
            "let {p}=fuel.access_at(displacement,words.len(),{before},{until_access})?;"
        )
        .unwrap();
        *prior = before + until_access + 1;
    }

    fn emit(&self, out: &mut String, block: &Block, i: usize, prior: &mut usize) {
        let at = &block.steps[i];
        let access = &block.steps[i + 1];
        let p = name(&at.out[0].0);
        self.index(out, &block.steps[..i], at, &p, prior);
        if matches!(access.op, Op::Store(_)) {
            writeln!(
                out,
                "fuel.pay({prior})?;words[{p}]={}.to_le_bytes();",
                value(&access.args[1])
            )
            .unwrap();
            *prior = 0;
        } else {
            writeln!(
                out,
                "let {}=u64::from_le_bytes(words[{p}]);",
                name(&access.out[0].0)
            )
            .unwrap();
        }
    }
}

// Keep short scalar helpers on the caller's static prefix. A new lexical
// scope binds every argument simultaneously, even for shadowed names.
pub(super) fn leaf<'a>(m: &'a Module, id: &str) -> Option<&'a Block> {
    let f = m.function(id).ok()?;
    let [b] = &f.blocks[..] else { return None };
    (!f.inputs.contains(&Type::Ptr)
        && b.steps.len() <= 6
        && b.steps.iter().all(reads::scalar)
        && matches!(b.term, Term::Ret(_)))
    .then_some(b)
}

fn emit_leaf(out: &mut String, b: &Block, caller: &Step, prior: &mut usize) {
    let Term::Ret(answer) = &b.term else {
        unreachable!()
    };
    let lhs = tuple(caller.out.iter().map(|(n, _)| name(n)));
    if reads::pair_order(b).is_some() {
        let [a, x, b, y]: [String; 4] = caller
            .args
            .iter()
            .map(value)
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        writeln!(
            out,
            "let {lhs}=(loan::key_pair({a},{x})<loan::key_pair({b},{y}),);"
        )
        .unwrap();
        *prior += 7;
        return;
    }
    let params = tuple(b.params.iter().map(|(n, _)| name(n)));
    writeln!(out, "let {lhs}={{let {params}={};", arguments(&caller.args)).unwrap();
    *prior += 1;
    for s in &b.steps {
        let lhs = tuple(s.out.iter().map(|(n, _)| name(n)));
        writeln!(out, "let {lhs}={};", scalar_or_machine(s, Some(*prior))).unwrap();
        *prior += 1;
    }
    writeln!(out, "{} }};", arguments(answer)).unwrap();
    *prior += 1;
}

// An incoming prefix belongs to the unique predecessor. Include the
// terminator in the outgoing prefix. Only the selected edge will pay it.
pub(super) fn steps_for(
    out: &mut String,
    m: &Module,
    b: &Block,
    mode: Mode,
    mut prior: usize,
) -> usize {
    let mut done = 0;
    let mut grouped = false;
    for (i, s) in b.steps.iter().enumerate() {
        if i < done {
            continue;
        }
        if mode == Mode::Loan && !grouped && matches!(&b.term,Term::Ret(v) if v.is_empty()) {
            grouped = stores::fields(out, &b.steps[i..], prior).is_some();
        }
        if mode == Mode::Loan
            && let Some(address) = adjacent(m, &b.steps[i..])
        {
            address.emit(out, b, i, &mut prior);
            done = i + 2;
            continue;
        }
        if matches!(mode, Mode::Columns(_)) && s.out.is_empty() {
            done = i + stores::columns(out, m, &b.steps[i..], &mut prior);
            if done > i {
                continue;
            }
        }
        let lhs = tuple(s.out.iter().map(|(id, _)| name(id)));
        let arg = |i: usize| value(&s.args[i]);
        let on_error = format!("map_err(|why|fuel.fail({prior},why))?");
        match &s.op {
            Op::Call(id) => {
                if matches!(mode, Mode::Columns(_)) && columns::access(out, m, s, id, &mut prior) {
                    continue;
                }
                if let Some(block) = leaf(m, id) {
                    emit_leaf(out, block, s, &mut prior);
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
            Op::Simple(op) if op == "pos" => {
                writeln!(out, "let {lhs}=(({} as u64)<<3,);", arg(0)).unwrap()
            }
            Op::Load(_) => {
                writeln!(
                    out,
                    "let {lhs}=(u64::from_le_bytes(*words.get({}).ok_or_else(||fuel.fail({prior},Fault::Access))?),);",
                    arg(0)
                )
                .unwrap();
            }
            Op::Store(_) => {
                writeln!(
                    out,
                    "let address=words.get_mut({}).ok_or_else(||fuel.fail({prior},Fault::Access))?;
                    fuel.pay({})?; *address={}.to_le_bytes();",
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
    // The recognized suffix ends in a store. Both paths then owe
    // exactly the same return tick, with no escaping local results.
    if grouped {
        assert_eq!(prior, 0);
        out.push_str("Ok(())})?;\n");
    }
    prior + 1
}
