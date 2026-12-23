//! Lower short, bounded walks over mutable rows. Follow the typed code
//! along every continuing path. A path can inspect the current row and
//! its successor, then update fields in the current row. The original
//! graph handles all exits, short grants, arithmetic faults and cutoffs.
use super::*;
use shift::{params, result, simple, uint};

// Fill one field per record. The terminating test still runs, and the
// last record only needs to contain the word actually written.
pub(super) fn fill(m: &Module, f: &Function, h: &Block) -> Option<String> {
    let [cmp] = &h.steps[..] else { return None };
    let Term::If(test, visit, _) = &h.term else {
        return None;
    };
    let args = params(h);
    let [lo, hi] = &cmp.args[..] else { return None };
    let position = |v: &Value| args.iter().position(|x| x == v);
    let i = position(lo)?;
    let n = position(hi)?;
    if i == n
        || !simple(cmp, "lt", &cmp.args)
        || test != &result(cmp, &Type::Bool)?
        || visit.args != args
    {
        return None;
    }
    let b = f.blocks.iter().find(|b| b.name == visit.target)?;
    let [at, store, next] = &b.steps[..] else {
        return None;
    };
    let Op::Call(helper) = &at.op else {
        return None;
    };
    let bytes = shift::stride(m, helper)?;
    let Term::Go(back) = &b.term else { return None };
    let u = Type::integer("u64");
    let mut carried = params(b);
    let p = carried.iter().position(|v| v == &at.args[0])?;
    let element = match &store.args[..] {
        [v, x] if *v == result(at, &Type::Ptr)? => x,
        _ => return None,
    };
    let x = if let Value::Int(_, _) = element {
        value(element)
    } else {
        let k = carried.iter().position(|v| v == element)?;
        if k == i {
            return None;
        }
        value(&args[k])
    };
    if !(8..=512).contains(&bytes)
        || !bytes.is_multiple_of(8)
        || at.args[1] != carried[i]
        || !matches!(&store.op,Op::Store(t) if t==&u)
        || !simple(next, "add", &[carried[i].clone(), uint(1)])
    {
        return None;
    }
    carried[i] = result(next, &u)?;
    if back.target != h.name || back.args != carried {
        return None;
    }
    let [base, start, end] = [&args[p], lo, hi].map(value);
    Some(format!(
        "let {start}=fuel.fill_records::<{}>(&mut words[{base}..],{start},{end},{x})?;\n",
        bytes / 8
    ))
}

#[derive(Clone, PartialEq, Eq)]
enum Symbol {
    Base,
    Capacity,
    Index,
    Next,
    Left,
    Decremented,
    // Whether the row is the successor, and the field in words.
    Field(bool, u64),
    Scalar(String),
}
use Symbol::*;

type Scope = BTreeMap<String, Symbol>;

fn bind(block: &Block, args: Vec<Symbol>) -> Option<Scope> {
    if block.params.len() != args.len() {
        return None;
    }
    Some(
        block
            .params
            .iter()
            .map(|(n, _)| n.clone())
            .zip(args)
            .collect(),
    )
}

fn resolve(scope: &Scope, v: &Value) -> Option<Symbol> {
    match v {
        Value::Local(n) => scope.get(n).cloned(),
        Value::Int(t, _) if Type::Int(*t) == Type::integer("u64") => Some(Scalar(value(v))),
        _ => None,
    }
}

fn actuals(scope: &Scope, values: &[Value]) -> Option<Vec<Symbol>> {
    values.iter().map(|v| resolve(scope, v)).collect()
}

#[derive(Default, Clone)]
struct Path {
    cost: u64,
    writes: Vec<(u64, String)>,
}

struct Walk<'a> {
    module: &'a Module,
    blocks: BTreeMap<&'a str, &'a Block>,
    header: &'a Block,
    initial: Vec<Symbol>,
    width: Option<u64>,
    max_cost: u64,
    branches: usize,
    writes: bool,
    code: String,
}

impl Walk<'_> {
    fn slot(&mut self, id: &str, ahead: bool) -> Option<Symbol> {
        let bytes = shift::stride(self.module, id)?;
        if !(8..=64).contains(&bytes) || !bytes.is_multiple_of(8) {
            return None;
        }
        let width = bytes / 8;
        if *self.width.get_or_insert(width) != width {
            return None;
        }
        Some(Field(ahead, 0))
    }

    fn stores(&self, id: &str, args: Vec<Symbol>, path: &mut Path) -> Option<()> {
        let [b] = &self.module.function(id).ok()?.blocks[..] else {
            return None;
        };
        if !matches!(&b.term, Term::Ret(v) if v.is_empty()) {
            return None;
        }
        let bindings = bind(b, args)?;
        let fields = stores::describe(&b.steps)?;
        if resolve(&bindings, fields.base)? != Field(false, 0) {
            return None;
        }
        for (i, operand) in fields.writes {
            let Scalar(x) = resolve(&bindings, operand)? else {
                return None;
            };
            if i >= self.width? {
                return None;
            }
            path.writes.push((i, x));
        }
        path.cost += b.steps.len() as u64 + 1;
        Some(())
    }

    fn instruction(&mut self, scope: &mut Scope, path: &mut Path, s: &Step) -> Option<()> {
        path.cost += 1;
        let args = actuals(scope, &s.args);
        if let Op::Call(id) = &s.op
            && s.out.is_empty()
        {
            return self.stores(id, args?, path);
        }
        let [(n, _)] = &s.out[..] else { return None };
        let local = format!("temp_{}", path.cost);
        let symbol = match &s.op {
            Op::Call(id) => {
                // Both helpers have three body steps and one return.
                path.cost += 4;
                match &args?[..] {
                    [Base, Index] => self.slot(id, false)?,
                    [Base, Next] => self.slot(id, true)?,
                    [Index, Capacity] => {
                        scans::successor(self.module, s, &s.args[0], &s.args[1])?;
                        Next
                    }
                    _ => return None,
                }
            }
            Op::Simple(op) if op == "off" => {
                let Field(ahead, i) = resolve(scope, &s.args[0])? else {
                    return None;
                };
                let Value::Int(_, x) = &s.args[1] else {
                    return None;
                };
                let bytes = u64::try_from(x).ok()?;
                let j = i + bytes / 8;
                if !bytes.is_multiple_of(8) || j >= self.width? {
                    return None;
                }
                Field(ahead, j)
            }
            Op::Load(t) if *t == Type::integer("u64") && path.writes.is_empty() => {
                let Field(ahead, i) = resolve(scope, &s.args[0])? else {
                    return None;
                };
                let row = if ahead { "ahead" } else { "row" };
                writeln!(self.code, "let {local}=u64::from_le_bytes({row}[{i}]);").unwrap();
                Scalar(local)
            }
            Op::Simple(op) => match &args?[..] {
                [Left, _] if op == "eq" && s.args[1] == uint(0) => Scalar("false".into()),
                [Left, _] if op == "sub" && s.args[1] == uint(1) => Decremented,
                [Scalar(x), Scalar(y)] => {
                    let rhs = match op.as_str() {
                        "eq" => format!("{x}=={y}"),
                        "lt" => format!("{x}<{y}"),
                        "le" => format!("{x}<={y}"),
                        "add" | "sub" => format!("{x}.checked_{op}({y})?"),
                        _ => return None,
                    };
                    writeln!(self.code, "let {local}={rhs};").unwrap();
                    Scalar(local)
                }
                _ => return None,
            },
            _ => return None,
        };
        scope.insert(n.clone(), symbol);
        Some(())
    }

    // Only the backedge commits. Never evaluate a failing expression
    // after a store, or move a load across a possibly aliasing store.
    fn commit(&mut self, args: Vec<Symbol>, path: &Path) -> Option<()> {
        let mut carried = Vec::new();
        for (old, next) in self.initial.iter().zip(args) {
            match (old, next) {
                (Base, Base)
                | (Capacity, Capacity)
                | (Index, Next)
                | (Left, Decremented)
                | (Field(false, 0), Field(true, 0)) => {}
                (Scalar(_), Scalar(x)) => carried.push(x),
                _ => return None,
            }
        }
        self.max_cost = self.max_cost.max(path.cost);
        self.writes |= !path.writes.is_empty();
        for (i, x) in &path.writes {
            writeln!(self.code, "row[{i}]={x}.to_le_bytes();").unwrap();
        }
        writeln!(
            self.code,
            "Some(({},{}u64))",
            tuple(carried.into_iter()),
            path.cost
        )
        .unwrap();
        Some(())
    }

    fn edge(&mut self, scope: &Scope, e: &Edge, path: &Path) -> Option<()> {
        let Some(&next) = self.blocks.get(e.target.as_str()) else {
            self.code.push_str("None\n");
            return Some(());
        };
        let args = actuals(scope, &e.args)?;
        if next.name == self.header.name {
            if args.len() != self.initial.len() {
                return None;
            }
            self.commit(args, path)
        } else {
            self.block(next, args, path.clone())
        }
    }

    fn block(&mut self, b: &Block, args: Vec<Symbol>, mut path: Path) -> Option<()> {
        // Bound path expansion even for a graph full of diamond joins.
        self.branches += 1;
        if self.branches > 12 || b.steps.len() > 16 {
            return None;
        }
        let mut scope = bind(b, args)?;
        for step in &b.steps {
            self.instruction(&mut scope, &mut path, step)?;
        }
        path.cost += 1;
        match &b.term {
            Term::Go(e) => self.edge(&scope, e, &path),
            Term::If(test, yes, no) => {
                let Scalar(x) = resolve(&scope, test)? else {
                    return None;
                };
                writeln!(self.code, "if {x} {{").unwrap();
                self.edge(&scope, yes, &path)?;
                self.code.push_str("}else{\n");
                self.edge(&scope, no, &path)?;
                self.code.push_str("}\n");
                Some(())
            }
            _ => None,
        }
    }
}

pub(super) fn updates(m: &Module, f: &Function, g: &structure::Group) -> Option<String> {
    if !(2..=8).contains(&g.body.len()) || g.body.iter().any(|b| !b.body.is_empty()) {
        return None;
    }
    let h = &f.blocks[g.head];
    let test = h.steps.last()?;
    let Term::If(done, _, _) = &h.term else {
        return None;
    };
    let counter = test.args.first()?;
    if !simple(test, "eq", &[counter.clone(), uint(0)]) || done != &result(test, &Type::Bool)? {
        return None;
    }
    let args = params(h);
    let [base, cap, index, tail @ ..] = &args[..] else {
        return None;
    };
    let u = Type::integer("u64");
    if h.params[0].1 != Type::Ptr || h.params[1].1 != u || h.params[2].1 != u {
        return None;
    }
    let mut initial = vec![Base, Capacity, Index];
    let mut carry = Vec::new();
    let mut current = None;
    for (v, (_, t)) in tail.iter().zip(&h.params[3..]) {
        if v == counter {
            initial.push(Left);
        } else if t == &Type::Ptr && current.is_none() {
            current = Some(value(v));
            initial.push(Field(false, 0));
        } else if t == &u {
            initial.push(Scalar(format!("carried.{}", carry.len())));
            carry.push(value(v));
        } else {
            return None;
        }
    }
    if !initial.contains(&Left) {
        return None;
    }
    let blocks = g
        .body
        .iter()
        .map(|b| {
            let block = &f.blocks[b.head];
            (block.name.as_str(), block)
        })
        .collect();
    let mut walk = Walk {
        module: m,
        blocks,
        header: h,
        initial,
        width: None,
        max_cost: 0,
        branches: 0,
        writes: false,
        code: String::new(),
    };
    walk.block(h, walk.initial.clone(), Path::default())?;
    if !walk.writes {
        return None;
    }
    let width = walk.width?;
    let [base, cap, index, left] = [base, cap, index, counter].map(value);
    let carry = tuple(carry.into_iter());
    let pointer = current.as_deref().unwrap_or("_");
    let start = current
        .as_ref()
        .map_or_else(|| "None".into(), |p| format!("Some({p})"));
    Some(format!(
        "let ({index},{left},{pointer},{carry})=fuel.update_rows::<{width},{},_>(
            words,loan::Window{{base:{base},capacity:{cap},index:{index},count:{left},current:{start}}},
            {carry},|carried,row,ahead|{{ {} }})?;\n",
        walk.max_cost, walk.code
    ))
}
