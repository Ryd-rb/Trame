//! Small, temporary backend for scalar, single-threaded, closed UM-S modules.
//! Generate checked expressions, simultaneous edge arguments and direct jumps.
//! Unsupported operations fail the build, including in otherwise dead code.
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};
use trame_systems_ir_provisional::{Module, Type, arithmetic::Int, ir::*};
#[path = "lower/bit_loops.rs"]
mod bit_loops;
#[path = "lower/bits.rs"]
mod bits;
#[path = "lower/bulk.rs"]
mod bulk;
#[path = "lower/bytes.rs"]
mod bytes;
#[path = "lower/columns.rs"]
mod columns;
#[path = "lower/count.rs"]
mod count;
#[path = "lower/indexed.rs"]
mod indexed;
#[path = "lower/loan.rs"]
mod loan;
#[path = "lower/packed.rs"]
mod packed;
#[path = "lower/reads.rs"]
mod reads;
#[path = "lower/records.rs"]
mod records;
#[path = "lower/scan.rs"]
mod scan;
#[path = "lower/scans.rs"]
mod scans;
#[path = "lower/shift.rs"]
mod shift;
#[path = "lower/sift.rs"]
mod sift;
#[path = "lower/span.rs"]
mod span;
#[path = "lower/stores.rs"]
mod stores;
#[path = "lower/structure.rs"]
mod structure;
#[path = "lower/walks.rs"]
mod walks;

fn integer(i: &Int) -> String {
    format!("{}{}", if i.signed { 'i' } else { 'u' }, i.width)
}
fn ty(t: &Type) -> String {
    match t {
        Type::Int(i) => integer(i),
        Type::Ptr => "Ptr".into(),
        Type::Bool => "bool".into(),
        _ => panic!("unsupported group type"),
    }
}

fn name(s: &str) -> String {
    assert!(
        s.is_ascii() && !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    );
    format!("v_{s}")
}
fn value(v: &Value) -> String {
    match v {
        Value::Local(n) => name(n),
        Value::Int(t, x) => format!("({x}{})", integer(t)),
        Value::Bool(v) => v.to_string(),
    }
}
fn tuple(items: impl Iterator<Item = String>) -> String {
    let mut s = String::from("(");
    for a in items {
        write!(s, "{a},").unwrap()
    }
    s.push(')');
    s
}
fn arguments(v: &[Value]) -> String {
    tuple(v.iter().map(value))
}
fn narrow(t: &Type) -> usize {
    match t {
        Type::Int(i) => (i.width / 8) as usize,
        Type::Bool => 1,
        _ => panic!("typed scalar required"),
    }
}

fn expression(s: &Step) -> String {
    scalar_or_machine(s, None)
}

fn scalar_or_machine(s: &Step, prefix: Option<usize>) -> String {
    // Signature and arity have already been checked by the UM-S validator.
    let a = s.args.iter().map(value).collect::<Vec<_>>();
    let x = || &a[0];
    let y = || &a[1];
    let error = |kind: &str| match prefix {
        Some(n) => format!("fuel.fail({n},Fault::{kind})"),
        None => format!("Fault::{kind}"),
    };
    let check = |kind: &str| match prefix {
        Some(_) => format!("ok_or_else(||{})?", error(kind)),
        None => format!("ok_or(Fault::{kind})?"),
    };
    let scalar = match &s.op {
        Op::Simple(op) => match op.as_str() {
            // Unsigned powers of two divide the word modulus. Keep the
            // checked path for zero, other divisors, signed words and traces.
            "rem"
                if matches!(s.args[1], Value::Local(_))
                    && matches!(&s.out[0].1, Type::Int(t) if !t.signed && t.width == 64) =>
            {
                format!(
                    "if !TRACE && {b}.is_power_of_two() {{ {a} & ({b} - 1) }} else {{ {a}.checked_rem({b}).{} }}",
                    check("Integer"),
                    a = x(),
                    b = y()
                )
            }
            "add" | "sub" | "mul" | "rem" | "div" => {
                format!("{}.checked_{op}({}).{}", x(), y(), check("Integer"))
            }
            "addw" | "subw" | "mulw" => format!("{}.wrapping_{}({})", x(), &op[..3], y()),
            "and" | "or" | "xor" | "lt" | "le" | "eq" => {
                let token = match op.as_str() {
                    "and" => "&",
                    "or" => "|",
                    "xor" => "^",
                    "lt" => "<",
                    "le" => "<=",
                    _ => "==",
                };
                format!("{} {token} {}", x(), y())
            }
            "inv" => format!("!{}", x()),
            "select" => format!("if {} {{ {} }} else {{ {} }}", x(), y(), a[2]),
            "shl" | "asr" => format!(
                "{}.checked_{}(u32::from({})).{}",
                x(),
                if op == "shl" { "shl" } else { "shr" },
                y(),
                check("Shift")
            ),
            "lsr" => {
                let Type::Int(t) = &s.out[0].1 else {
                    panic!("shift")
                };
                format!(
                    "({} as u{}).checked_shr(u32::from({})).{} as {}",
                    x(),
                    t.width,
                    y(),
                    check("Shift"),
                    integer(t)
                )
            }
            "off" => format!("ctx.off({},{})?", x(), y()),
            "pos" => format!("ctx.position({})?", x()),
            _ => panic!("unsupported operation {op}"),
        },
        Op::Cast(t) => format!(
            "{}::try_from({}).map_err(|_|{})?",
            integer(t),
            x(),
            error("Integer")
        ),
        Op::Bits(t) => format!("{} as {}", x(), integer(t)),
        Op::Call(f) => {
            let mut args = String::from("ctx");
            for arg in &a {
                write!(args, ",{arg}").unwrap()
            }
            return format!("{}({args})?", name(f));
        }
        Op::Load(Type::Bool) => format!(
            "match ctx.read::<1>({})?[0] {{0=>false,1=>true,_=>return Err(Fault::Boolean)}}",
            x()
        ),
        Op::Load(t) => format!(
            "{}::from_le_bytes(ctx.read::<{}>({})?)",
            ty(t),
            narrow(t),
            x()
        ),
        Op::Store(Type::Bool) => return format!("ctx.write({},[u8::from({})])?", x(), y()),
        Op::Store(t) => {
            return format!("ctx.write::<{}>({},{}.to_le_bytes())?", narrow(t), x(), y());
        }
        other => panic!("unavailable service or operation {other:?}"),
    };
    format!("({scalar},)")
}

fn edge(f: &Function, e: &Edge) -> String {
    let index = f.blocks.iter().position(|b| b.name == e.target).unwrap();
    let args = e.args.iter().map(value).collect::<Vec<_>>().join(",");
    format!("Block::B{index}({args})")
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode<'a> {
    Scalar { fold_bits: bool },
    Bytes,
    Read,
    Commit,
    Loan,
    Columns(&'a columns::Graph),
}
impl Mode<'_> {
    fn scalar(self) -> bool {
        matches!(self, Self::Scalar { .. })
    }
}
type Layout<'a> = (Vec<structure::Group>, BTreeMap<&'a str, usize>);
fn layout(f: &Function) -> Option<Layout<'_>> {
    let ids = f
        .blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (b.name.as_str(), i))
        .collect::<BTreeMap<_, _>>();
    let edges: Vec<_> = f
        .blocks
        .iter()
        .map(|b| match &b.term {
            Term::Go(e) => vec![ids[e.target.as_str()]],
            Term::If(_, y, n) => vec![ids[y.target.as_str()], ids[n.target.as_str()]],
            Term::Ret(_) => vec![],
            _ => panic!("unavailable terminator"),
        })
        .collect();
    Some((structure::layout(&edges)?, ids))
}
fn direct(out: &mut String, m: &Module, f: &Function, mode: Mode) -> bool {
    let Some((groups, ids)) = layout(f) else {
        return false;
    };
    if mode == Mode::Read && !groups.iter().any(|g| !g.body.is_empty()) {
        return false;
    }
    if matches!(mode, Mode::Loan | Mode::Columns(_))
        && (bits::emit(out, m, f, true) || scans::circular(out, f, true))
    {
        return true;
    }
    let mut flow = Flow::new(f, &ids, mode);
    emit_groups(out, m, f, &groups, &ids, &mut flow, mode);
    true
}

// A block with a unique predecessor can inherit its exact pending cost
// at compile time. All other incoming edges must update the common clock.
// Count entry as an edge, and count both arms even for a repeated target.
struct Flow {
    loops: Vec<usize>,
    prefixes: Vec<Option<usize>>,
    // At most one outer loop is replaced by a complete probe. Its cold
    // continuation starts at the same header and must not probe again.
    terminal: Option<(usize, String)>,
    recovery: bool,
}

impl Flow {
    fn new(f: &Function, ids: &BTreeMap<&str, usize>, mode: Mode) -> Self {
        let mut incoming = vec![0; f.blocks.len()];
        if matches!(mode, Mode::Loan | Mode::Columns(_)) {
            incoming[0] += 1;
            let mut visit = |e: &Edge| incoming[ids[e.target.as_str()]] += 1;
            for b in &f.blocks {
                match &b.term {
                    Term::Go(e) => visit(e),
                    Term::If(_, a, c) => {
                        visit(a);
                        visit(c);
                    }
                    _ => {}
                }
            }
        }
        Self {
            loops: Vec::new(),
            terminal: None,
            recovery: false,
            prefixes: incoming
                .into_iter()
                .map(|n| (n == 1).then_some(0))
                .collect(),
        }
    }
}

fn emit_groups(
    out: &mut String,
    m: &Module,
    f: &Function,
    groups: &[structure::Group],
    ids: &BTreeMap<&str, usize>,
    flow: &mut Flow,
    mode: Mode,
) {
    let bind = |h: usize| tuple(f.blocks[h].params.iter().map(|(n, _)| name(n)));
    let types = |h: usize| {
        tuple(f.blocks[h].params.iter().enumerate().map(|(i, (_, t))| {
            if let Mode::Columns(graph) = mode {
                graph.ty(h, i, t)
            } else if mode == Mode::Loan {
                loan::ty_for(t)
            } else if mode == Mode::Bytes {
                bytes::ty_for(t)
            } else if !mode.scalar() {
                reads::ty_for(t, mode)
            } else {
                ty(t)
            }
        }))
    };
    // A forward target receives exactly the tuple supplied by its selected
    // predecessor. A backwards edge updates all loop parameters atomically.
    for g in groups.iter().skip(1).rev() {
        let h = g.head;
        writeln!(out, "let {}:{}='join_{h}: {{", bind(h), types(h)).unwrap();
    }
    for (pos, g) in groups.iter().enumerate() {
        let h = g.head;
        if pos != 0 {
            out.push_str("};\n");
        }
        if let Some((head, code)) = &flow.terminal
            && h == *head
        {
            debug_assert!(g.body.is_empty() && flow.prefixes[h].is_none());
            out.push_str(code);
            continue;
        }
        if !g.body.is_empty() {
            // Probe the incoming tuple once. A declined probe leaves the
            // cursor intact. A successful one still executes the final header.
            if mode.scalar() || mode == Mode::Bytes {
                scan::emit(out, m, f, &f.blocks[h], mode);
            }
            if mode.scalar() {
                shift::emit(out, m, f, &f.blocks[h]);
                bulk::emit(out, m, f, &f.blocks[h]);
                if matches!(mode, Mode::Scalar { fold_bits: true })
                    && let Some(code) = bit_loops::fold(f, &f.blocks[h])
                {
                    out.push_str(&code);
                }
            } else if mode == Mode::Read {
                scans::emit(out, m, f, &f.blocks[h]);
            } else if mode == Mode::Loan && !flow.recovery {
                if let Some((code, _)) = scans::ring(m, f, g) {
                    out.push_str(&code);
                }
                if let Some(code) =
                    records::fill(m, f, &f.blocks[h]).or_else(|| records::updates(m, f, g))
                {
                    out.push_str(&code);
                }
            } else if let Mode::Columns(graph) = mode {
                if !graph.shared(h) {
                    if let Some(code) = bulk::column(m, f, &f.blocks[h]) {
                        out.push_str(&code);
                    }
                } else if let Some(code) = packed::select(m, f, &f.blocks[h]) {
                    out.push_str(&code);
                } else {
                    let _ = reads::counted(out, m, f, &f.blocks[h]);
                }
            }
            writeln!(
                out,
                "let mut carry_{h}={}; 'again_{h}: loop {{ let {}=carry_{h};",
                bind(h),
                bind(h)
            )
            .unwrap();
            flow.loops.push(h);
            emit_groups(out, m, f, &g.body, ids, flow, mode);
            flow.loops.pop();
            out.push_str("}\n");
            continue;
        }
        let b = &f.blocks[h];
        let mut cost = 0;
        if matches!(mode, Mode::Loan | Mode::Columns(_)) {
            cost = loan::steps_for(out, m, b, mode, flow.prefixes[h].unwrap_or(0));
            if matches!(b.term, Term::Ret(_)) {
                writeln!(out, "fuel.defer({cost});").unwrap();
            }
        } else if mode == Mode::Bytes {
            bytes::steps_for(out, b);
        } else if !mode.scalar() {
            reads::steps_for(out, m, b);
        } else {
            count::emit(out, f, b);
            steps(out, f, b);
        }
        let mut transfer = |e: &Edge| {
            let d = ids[e.target.as_str()];
            let args = arguments(&e.args);
            if flow.loops.contains(&d) {
                let pay = if cost != 0 {
                    format!("fuel.pay({cost})?; ")
                } else {
                    String::new()
                };
                format!("{pay}carry_{d}={args}; continue 'again_{d};")
            } else {
                let mut debit = String::new();
                if let Some(prefix) = &mut flow.prefixes[d] {
                    *prefix = cost;
                } else if cost != 0 {
                    write!(debit, "fuel.defer({cost}); ").unwrap();
                }
                format!("{debit}break 'join_{d} {args};")
            }
        };
        match &b.term {
            Term::Ret(v) if matches!(mode, Mode::Read | Mode::Commit | Mode::Bytes) => {
                writeln!(out, "return Ok(({},fuel));", arguments(v)).unwrap()
            }
            Term::Ret(v) => writeln!(out, "return Ok({});", arguments(v)).unwrap(),
            Term::Go(e) => writeln!(out, "{}", transfer(e)).unwrap(),
            Term::If(test, yes, no) if !mode.scalar() => writeln!(
                out,
                "if {} {{ {} }}else{{ {} }}",
                value(test),
                transfer(yes),
                transfer(no)
            )
            .unwrap(),
            Term::If(test, yes, no) => writeln!(
                out,
                "if ctx.branch({}){{ {} }}else{{ {} }}",
                value(test),
                transfer(yes),
                transfer(no)
            )
            .unwrap(),
            _ => panic!("unavailable terminator"),
        }
    }
}
fn small(f: &Function) -> bool {
    let operations = f.blocks.iter().map(|b| 1 + b.steps.len()).sum::<usize>();
    (f.blocks.len() == 1 && operations <= 32) || (f.blocks.len() <= 5 && operations <= 9)
}

// Keep short borrowed reductions in their caller. Otherwise the three
// returned words and the slice pairs can spill at each parent iteration.
fn inline_borrow(f: &Function, bound: Bound) -> bool {
    (f.blocks.len() <= 4 && bound.steps <= 64)
        || ((small(f) || f.blocks.len() <= 3) && bound.steps <= 256)
        || (f.outputs.len() >= 4 && f.blocks.len() <= 5 && bound.steps <= 192)
}

fn function(
    out: &mut String,
    m: &Module,
    f: &Function,
    byte_plan: &bytes::Plan,
    word_plans: Option<&(loan::Plan, columns::Plan)>,
) {
    let params = &f.blocks[0].params;
    let results = tuple(f.outputs.iter().map(ty));
    // Include the small checked callers around a read or a write. Inlining
    // only the straight-line access chain can make the enclosing operation
    // too large for LLVM to inline at the call site. Count terminators too.
    // The guest's tick, fault, branch and access sites remain in order.
    // Let the caller consume wide results directly. The ordinary path
    // still has a separate out-of-line body for each declined grant.
    let borrowed = word_plans.is_some_and(|(l, c)| l.contains(f) || c.contains(f));
    if small(f)
        || (borrowed && f.outputs.len() >= 3)
        || word_plans.is_some_and(|(_, c)| c.inline(f))
    {
        out.push_str("#[inline(always)]\n");
    } else if borrowed {
        out.push_str("#[inline]\n");
    }
    write!(
        out,
        "pub fn {}<const TRACE:bool>(ctx:&mut Machine<'_, '_, TRACE>",
        name(&f.name)
    )
    .unwrap();
    for (n, t) in params {
        write!(out, ",{}:{}", name(n), ty(t)).unwrap()
    }
    writeln!(out, ")-> Result<{results},Fault>{{").unwrap();
    // Specialize only the fully recognized slot + scalar access. Keep its
    // ordinary lowering intact for tracing and every declined precondition.
    let writing = params.len() == 3;
    if shift::access(m, &f.name, writing) {
        let args = params
            .iter()
            .map(|(n, _)| name(n))
            .collect::<Vec<_>>()
            .join(",");
        let (op, ret) = if writing {
            ("write_word", "v")
        } else {
            ("read_word", "(v,)")
        };
        writeln!(
            out,
            "if !TRACE && let Some(v)=ctx.{op}({args}) {{return Ok({ret});}}"
        )
        .unwrap();
        writeln!(out, "scalar_{}(ctx,{args}) }}", name(&f.name)).unwrap();
        // Keep the address of the complete machine local to the caller.
        // An opaque fallback forces even successful scalar loops to reload
        // invariant grants and spill their state at every potential call.
        write!(
            out,
            "#[inline(always)] fn scalar_{}<const TRACE:bool>(ctx:&mut Machine<'_, '_, TRACE>",
            name(&f.name)
        )
        .unwrap();
        for (n, t) in params {
            write!(out, ",{}:{}", name(n), ty(t)).unwrap()
        }
        writeln!(out, ")-> Result<{results},Fault>{{").unwrap();
    }
    bytes::emit(out, byte_plan, f);
    if let Some((loans, columns)) = word_plans {
        loan::emit(out, loans, f, &results);
        columns::emit(out, columns, f, &results);
        bits::emit(out, m, f, false);
        scans::circular(out, f, false);
    }
    if let [b] = f.blocks.as_slice()
        && let Term::Ret(values) = &b.term
    {
        steps(out, f, b);
        writeln!(out, "Ok({})}}", arguments(values)).unwrap();
        return;
    }
    sift::emit(out, m, f);
    reads::emit(out, m, f, &results);
    // Keep the archival checked_module::<false> source byte-identical.
    let mode = Mode::Scalar {
        fold_bits: word_plans.is_some(),
    };
    if direct(out, m, f, mode) {
        out.push_str("}\n");
        return;
    }
    out.push_str("enum Block {");
    for (i, b) in f.blocks.iter().enumerate() {
        let ts = b
            .params
            .iter()
            .map(|(_, t)| ty(t))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(out, "B{i}({ts}),").unwrap();
    }
    let initial = params
        .iter()
        .map(|(n, _)| name(n))
        .collect::<Vec<_>>()
        .join(",");
    writeln!(
        out,
        "}} let mut block=Block::B0({initial}); loop {{ block=match block {{"
    )
    .unwrap();
    for (i, b) in f.blocks.iter().enumerate() {
        let ns = b
            .params
            .iter()
            .map(|(n, _)| name(n))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(out, "Block::B{i}({ns})=>{{").unwrap();
        steps(out, f, b);
        match &b.term {
            Term::Ret(v) => writeln!(out, "return Ok({});", arguments(v)).unwrap(),
            Term::Go(e) => writeln!(out, "{}", edge(f, e)).unwrap(),
            Term::If(test, yes, no) => writeln!(
                out,
                "if ctx.branch({}){{ {} }}else{{ {} }}",
                value(test),
                edge(f, yes),
                edge(f, no)
            )
            .unwrap(),
            _ => panic!("unavailable terminator"),
        }
        writeln!(out, "}}").unwrap();
    }
    out.push_str("};}}\n");
}

fn pure(s: &Step) -> bool {
    match &s.op {
        Op::Simple(op) => matches!(
            op.as_str(),
            "addw" | "subw" | "mulw" | "and" | "or" | "xor" | "lt" | "le" | "eq" | "inv" | "select"
        ),
        Op::Bits(_) => true,
        _ => false,
    }
}

fn steps(out: &mut String, f: &Function, b: &Block) {
    // Calls complete before entering the callee. All other fallible
    // instructions reserve one unit of fuel, then commit it on success.
    let pending = |i| {
        b.steps
            .get(i)
            .is_some_and(|s: &Step| !pure(s) && !matches!(s.op, Op::Call(_)))
    };
    let mut end = 0;
    for i in 0..=b.steps.len() {
        let site = b.steps.get(i).map_or(&b.site, |s| &s.site);
        if i == end {
            end = i + 1 + b.steps[i..].iter().take_while(|s| pure(s)).count();
            writeln!(
                out,
                "if !TRACE {{ctx.charge({},{})?;}}",
                end - i,
                pending(end - 1)
            )
            .unwrap();
        }
        writeln!(
            out,
            "if TRACE {{ctx.tick({:?},{site:?},{})?;}}",
            f.name,
            pending(i)
        )
        .unwrap();
        let Some(step) = b.steps.get(i) else {
            break;
        };
        let lhs = tuple(step.out.iter().map(|(n, _)| name(n)));
        let rhs = expression(step);
        writeln!(out, "let {lhs}={rhs};").unwrap();
        if pending(i) {
            out.push_str("ctx.remaining-=1;\n");
        }
    }
}

// Between backedges an execution visits each block at most once in each
// expanded call instance. Sum both arms and each call site separately. A
// saturated bound disqualifies the borrowing optimization, never the source.
#[derive(Clone, Copy)]
struct Bound {
    depth: usize,
    steps: usize,
}

fn bound(
    m: &Module,
    f: &Function,
    path: &mut BTreeSet<String>,
    known: &mut BTreeMap<String, Bound>,
) -> Bound {
    if let Some(&v) = known.get(&f.name) {
        return v;
    }
    assert!(
        path.len() < 64 && path.insert(f.name.clone()),
        "unproved recursion or call depth"
    );
    let mut result = Bound {
        depth: 1,
        steps: f.blocks.len(),
    };
    for s in f.blocks.iter().flat_map(|b| &b.steps) {
        result.steps = result.steps.saturating_add(1);
        if let Op::Call(name) = &s.op {
            let callee = bound(m, m.function(name).unwrap(), path, known);
            result.depth = result.depth.max(1 + callee.depth);
            result.steps = result.steps.saturating_add(callee.steps);
        }
    }
    path.remove(&f.name);
    assert!(result.depth <= 64);
    known.insert(f.name.clone(), result);
    result
}
pub fn module(out: &mut impl Write, id: &str, m: &Module, contracts: &Contracts) {
    checked_module::<true>(out, id, m, contracts);
}

// The two-generation compiler replay binds the exact historical Rust
// source. It can select that lowering explicitly, without changing the
// default backend or inferring the profile from a program's name.
pub fn checked_module<const BORROWED_WORDS: bool>(
    out: &mut impl Write,
    id: &str,
    m: &Module,
    contracts: &Contracts,
) {
    m.validate(contracts).expect("typed, closed module");
    assert!(id.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'));
    // Localized style allowances apply only to mechanical, checked output.
    writeln!(out,"#[allow(non_snake_case,unused_variables,unused_parens,clippy::all)] pub mod {id} {{ use super::*;").unwrap();
    let mut known = BTreeMap::new();
    for d in &m.decls {
        let Decl::Function(f) = d else {
            panic!("unlinked declaration")
        };
        bound(m, f, &mut BTreeSet::new(), &mut known);
    }
    let byte_plan = bytes::plan(out, m);
    let word_plans =
        BORROWED_WORDS.then(|| (loan::plan(out, m, &known), columns::plan(out, m, &known)));
    // Buffer one generated item at a time, including the slice graph.
    let mut item = String::new();
    for d in &m.decls {
        let Decl::Function(f) = d else { unreachable!() };
        item.clear();
        function(&mut item, m, f, &byte_plan, word_plans.as_ref());
        out.write_str(&item).unwrap();
    }
    out.write_str("}\n").unwrap();
}
