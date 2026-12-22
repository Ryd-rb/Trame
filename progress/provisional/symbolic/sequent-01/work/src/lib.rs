//! Independent development kernel. Only a trusted caller constructs problems and models.
use num_bigint::BigInt;
use num_traits::{One, Zero};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
pub mod systems;
pub type Result<T> = std::result::Result<T, String>;
fn ensure(ok: bool, why: &str) -> Result<()> {
    if ok { Ok(()) } else { Err(why.into()) }
}
fn arr(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| "array".into())
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or_else(|| "string".into())
}
fn index(v: &Value) -> Result<usize> {
    let n = v.as_u64().ok_or("index")?;
    ensure(n <= u32::MAX as u64, "index")?;
    Ok(n as usize)
}
fn natural(v: &Value) -> Result<BigInt> {
    decimal(v, false)
}
fn decimal(v: &Value, signed: bool) -> Result<BigInt> {
    let s = text(v)?;
    let digits = if signed {
        s.strip_prefix('-').unwrap_or(s)
    } else {
        s
    };
    ensure(
        !digits.is_empty()
            && digits.bytes().all(|c| c.is_ascii_digit())
            && (digits == "0" || !digits.starts_with('0'))
            && s != "-0",
        if signed { "integer" } else { "natural" },
    )?;
    s.parse().map_err(|_| "integer".into())
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sort {
    Bool,
    Nat,
    Int,
    Word(u32),
    Tuple(Vec<Sort>),
    Map(Box<Sort>, Box<Sort>),
}
impl Sort {
    fn validate(&self, depth: usize) -> Result<()> {
        ensure(depth < 256, "unsupported sort depth")?;
        match self {
            Self::Word(w) => ensure([8, 16, 32, 64, 128].contains(w), "width"),
            Self::Tuple(sorts) => {
                ensure(!sorts.is_empty(), "empty tuple sort")?;
                for s in sorts {
                    s.validate(depth + 1)?;
                }
                Ok(())
            }
            Self::Map(k, v) => {
                k.validate(depth + 1)?;
                v.validate(depth + 1)
            }
            _ => Ok(()),
        }
    }
    pub fn decode(v: &Value) -> Result<Self> {
        match v.as_str() {
            Some("Bool") => return Ok(Self::Bool),
            Some("Nat") => return Ok(Self::Nat),
            Some("Int") => return Ok(Self::Int),
            _ => {}
        }
        let a = arr(v)?;
        let tag = text(a.first().ok_or("sort")?)?;
        match tag {
            "Word" if a.len() == 2 => {
                let w = index(&a[1])? as u32;
                ensure([8, 16, 32, 64, 128].contains(&w), "width")?;
                Ok(Self::Word(w))
            }
            "Tuple" if a.len() > 1 => Ok(Self::Tuple(
                a[1..].iter().map(Self::decode).collect::<Result<_>>()?,
            )),
            "Map" if a.len() == 3 => Ok(Self::Map(
                Box::new(Self::decode(&a[1])?),
                Box::new(Self::decode(&a[2])?),
            )),
            _ => Err("sort".into()),
        }
    }
}
fn form(v: &Value, tag: &str, n: usize) -> Result<Vec<Value>> {
    let a = arr(v)?;
    ensure(a.len() == n + 1 && a[0] == tag, "shape")?;
    Ok(a[1..].to_vec())
}
fn sort(t: &Value, d: &[Sort], depth: usize) -> Result<Sort> {
    ensure(depth < 256, "unsupported expression depth")?;
    if t.is_boolean() {
        return Ok(Sort::Bool);
    }
    let a = arr(t)?;
    let op = text(a.first().ok_or("term")?)?;
    let args = &a[1..];
    let child = |x: &Value| sort(x, d, depth + 1);
    let arity = |n| ensure(args.len() == n, "arity");
    match op {
        "v" => {
            arity(1)?;
            let i = index(&args[0])?;
            d.iter().rev().nth(i).cloned().ok_or("index".into())
        }
        "z" | "n" => {
            arity(1)?;
            decimal(&args[0], op == "z")?;
            Ok(if op == "z" { Sort::Int } else { Sort::Nat })
        }
        "word" => {
            arity(2)?;
            let w = index(&args[0])? as u32;
            ensure([8, 16, 32, 64, 128].contains(&w), "width")?;
            ensure(natural(&args[1])? < (BigInt::one() << w), "word range")?;
            Ok(Sort::Word(w))
        }
        "succ" | "toZ" => {
            arity(1)?;
            ensure(child(&args[0])? == Sort::Nat, "type")?;
            Ok(if op == "succ" { Sort::Nat } else { Sort::Int })
        }
        "add" | "sub" | "mul" | "lt" | "le" => {
            arity(2)?;
            ensure(
                child(&args[0])? == Sort::Int && child(&args[1])? == Sort::Int,
                "type",
            )?;
            Ok(if op == "lt" || op == "le" {
                Sort::Bool
            } else {
                Sort::Int
            })
        }
        "and" | "or" | "imp" => {
            arity(2)?;
            ensure(
                child(&args[0])? == Sort::Bool && child(&args[1])? == Sort::Bool,
                "type",
            )?;
            Ok(Sort::Bool)
        }
        "eq" => {
            arity(2)?;
            ensure(child(&args[0])? == child(&args[1])?, "type")?;
            Ok(Sort::Bool)
        }
        "ite" => {
            arity(3)?;
            ensure(child(&args[0])? == Sort::Bool, "type")?;
            let s = child(&args[1])?;
            ensure(s == child(&args[2])?, "type")?;
            Ok(s)
        }
        "all" | "some" => {
            arity(2)?;
            let mut dd = d.to_vec();
            dd.push(Sort::decode(&args[0])?);
            ensure(sort(&args[1], &dd, depth + 1)? == Sort::Bool, "type")?;
            Ok(Sort::Bool)
        }
        "tuple" => {
            ensure(!args.is_empty(), "empty tuple")?;
            Ok(Sort::Tuple(args.iter().map(child).collect::<Result<_>>()?))
        }
        "get" => {
            arity(2)?;
            if let Sort::Tuple(s) = child(&args[0])? {
                s.get(index(&args[1])?)
                    .cloned()
                    .ok_or("projection index".into())
            } else {
                Err("type".into())
            }
        }
        "uint" | "sint" => {
            arity(1)?;
            ensure(matches!(child(&args[0])?, Sort::Word(_)), "type")?;
            Ok(Sort::Int)
        }
        "wrap" => {
            arity(2)?;
            let w = index(&args[0])? as u32;
            ensure(
                [8, 16, 32, 64, 128].contains(&w) && child(&args[1])? == Sort::Int,
                "type",
            )?;
            Ok(Sort::Word(w))
        }
        "read" | "put" => {
            arity(if op == "read" { 2 } else { 3 })?;
            if let Sort::Map(k, v) = child(&args[0])? {
                ensure(child(&args[1])? == *k, "type")?;
                if op == "put" {
                    ensure(child(&args[2])? == *v, "type")?;
                    Ok(Sort::Map(k, v))
                } else {
                    Ok(*v)
                }
            } else {
                Err("type".into())
            }
        }
        _ => Err(format!("unsupported term {op}")),
    }
}
// Binder-aware traversal never interprets static sort, width, or projection arguments as terms.
fn rewrite(t: &Value, depth: usize, f: &impl Fn(usize, usize) -> Value) -> Value {
    let Some(a) = t.as_array() else {
        return t.clone();
    };
    let op = a[0].as_str().unwrap_or("");
    if op == "v" {
        return f(a[1].as_u64().unwrap() as usize, depth);
    }
    let mut b = a.clone();
    for i in 1..a.len() {
        let static_arg = matches!(op, "z" | "n" | "word")
            || ((op == "all" || op == "some" || op == "wrap") && i == 1)
            || (op == "get" && i == 2);
        if !static_arg {
            b[i] = rewrite(
                &a[i],
                depth + usize::from((op == "all" || op == "some") && i == 2),
                f,
            );
        }
    }
    Value::Array(b)
}
pub fn lift(t: &Value) -> Value {
    rewrite(t, 0, &|i, d| json!(["v", if i >= d { i + 1 } else { i }]))
}
pub fn open(t: &Value, replacement: &Value) -> Value {
    rewrite(t, 0, &|i, d| {
        if i == d {
            let mut r = replacement.clone();
            for _ in 0..d {
                r = lift(&r)
            }
            r
        } else {
            json!(["v", if i > d { i - 1 } else { i }])
        }
    })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sequent {
    pub variables: Vec<Sort>,
    pub hypotheses: Vec<Value>,
    pub conclusion: Value,
}
impl Sequent {
    pub fn decode(v: &Value) -> Result<Self> {
        let a = arr(v)?;
        ensure(a.len() == 3, "sequent")?;
        let s = Self {
            variables: arr(&a[0])?
                .iter()
                .map(Sort::decode)
                .collect::<Result<_>>()?,
            hypotheses: arr(&a[1])?.clone(),
            conclusion: a[2].clone(),
        };
        s.validate()?;
        Ok(s)
    }
    pub fn validate(&self) -> Result<()> {
        for s in &self.variables {
            s.validate(0)?;
        }
        for p in self
            .hypotheses
            .iter()
            .chain(std::iter::once(&self.conclusion))
        {
            ensure(sort(p, &self.variables, 0)? == Sort::Bool, "type")?;
        }
        Ok(())
    }
    fn at(&self, b: Value) -> Self {
        Self {
            conclusion: b,
            ..self.clone()
        }
    }
    fn assume(&self, p: Value, b: Value) -> Self {
        let mut s = self.at(b);
        s.hypotheses.push(p);
        s
    }
    fn fresh(&self, s: Sort, b: Value) -> Self {
        let mut d = self.variables.clone();
        d.push(s);
        Self {
            variables: d,
            hypotheses: self.hypotheses.iter().map(lift).collect(),
            conclusion: b,
        }
    }
}
/// Construct only in the independently trusted obligation generator, never from an attachment.
#[derive(Clone, Debug)]
pub struct TrustedProblem {
    binding: Vec<Vec<u8>>,
    goals: Vec<(String, Sequent)>,
}
impl TrustedProblem {
    pub fn new(binding: Vec<Vec<u8>>, goals: Vec<(String, Sequent)>) -> Result<Self> {
        ensure(!binding.is_empty() && !goals.is_empty(), "empty problem")?;
        let mut ids = BTreeSet::new();
        for (id, s) in &goals {
            ensure(valid_id(id) && ids.insert(id.clone()), "goal id")?;
            s.validate()?;
        }
        Ok(Self { binding, goals })
    }
    pub fn goals(&self) -> &[(String, Sequent)] {
        &self.goals
    }
}
fn valid_id(id: &str) -> bool {
    let mut b = id.bytes();
    b.next().is_some_and(|c| c.is_ascii_lowercase())
        && b.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"._-".contains(&c))
}
pub fn check(problem: &TrustedProblem, binding: &[Vec<u8>], body: &Value) -> Result<()> {
    ensure(problem.binding == binding, "stale problem binding")?;
    let obj = body.as_object().ok_or("body")?;
    ensure(
        obj.len() == 2 && obj.contains_key("nodes") && obj.contains_key("roots"),
        "body fields",
    )?;
    let nodes = arr(&body["nodes"])?;
    ensure(nodes.len() <= 100_000, "unsupported proof size")?;
    let mut done = Vec::<Sequent>::new();
    let mut edges = Vec::new();
    for (i, node) in nodes.iter().enumerate() {
        let n = arr(node)?;
        ensure(n.len() == 4, "node")?;
        let rule = text(&n[0])?;
        let refs = arr(&n[1])?.iter().map(index).collect::<Result<Vec<_>>>()?;
        ensure(refs.iter().all(|p| *p < i), "reference")?;
        let premises = refs.iter().map(|j| done[*j].clone()).collect::<Vec<_>>();
        let s = Sequent::decode(&n[3])?;
        infer(rule, &premises, arr(&n[2])?, &s).map_err(|e| format!("node {i}: {e}"))?;
        done.push(s);
        edges.push(refs);
    }
    let roots = arr(&body["roots"])?;
    ensure(roots.len() == problem.goals.len(), "goal count")?;
    let mut reachable = BTreeSet::new();
    let mut stack = Vec::new();
    for (r, (id, s)) in roots.iter().zip(&problem.goals) {
        let a = arr(r)?;
        ensure(a.len() == 2 && a[0] == id.as_str(), "goal order")?;
        let i = index(&a[1])?;
        ensure(done.get(i) == Some(s), "goal mismatch")?;
        stack.push(i);
    }
    while let Some(i) = stack.pop() {
        if reachable.insert(i) {
            stack.extend(&edges[i]);
        }
    }
    ensure(reachable.len() == nodes.len(), "unreferenced node")
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Literal {
    Bool(bool),
    Number(BigInt),
    Word(u32, BigInt),
    Tuple(Vec<Literal>),
}
fn number(v: Literal) -> Result<BigInt> {
    if let Literal::Number(n) = v {
        Ok(n)
    } else {
        Err("evaluation number".into())
    }
}
fn boolean(v: Literal) -> Result<bool> {
    if let Literal::Bool(b) = v {
        Ok(b)
    } else {
        Err("evaluation bool".into())
    }
}
fn eval(t: &Value) -> Result<Literal> {
    if let Some(b) = t.as_bool() {
        return Ok(Literal::Bool(b));
    }
    let a = arr(t)?;
    let op = text(&a[0])?;
    let e = |i: usize| eval(&a[i]);
    let n = |i: usize| number(e(i)?);
    let b = |i: usize| boolean(e(i)?);
    Ok(match op {
        "n" | "z" => Literal::Number(decimal(&a[1], op == "z")?),
        "word" => Literal::Word(index(&a[1])? as u32, natural(&a[2])?),
        "succ" => Literal::Number(n(1)? + 1),
        "toZ" => e(1)?,
        "add" => Literal::Number(n(1)? + n(2)?),
        "sub" => Literal::Number(n(1)? - n(2)?),
        "mul" => Literal::Number(n(1)? * n(2)?),
        "lt" => Literal::Bool(n(1)? < n(2)?),
        "le" => Literal::Bool(n(1)? <= n(2)?),
        "eq" => Literal::Bool(e(1)? == e(2)?),
        "and" => Literal::Bool(b(1)? & b(2)?),
        "or" => Literal::Bool(b(1)? | b(2)?),
        "imp" => Literal::Bool(!b(1)? | b(2)?),
        "ite" => {
            let p = b(1)?;
            let x = e(2)?;
            let y = e(3)?;
            if p { x } else { y }
        }
        "tuple" => Literal::Tuple(a[1..].iter().map(eval).collect::<Result<_>>()?),
        "get" => {
            if let Literal::Tuple(v) = e(1)? {
                v.get(index(&a[2])?)
                    .cloned()
                    .ok_or("evaluation projection")?
            } else {
                return Err("evaluation tuple".into());
            }
        }
        "wrap" => {
            let w = index(&a[1])? as u32;
            let m = BigInt::one() << w;
            Literal::Word(w, ((n(2)? % &m) + &m) % &m)
        }
        "uint" | "sint" => {
            if let Literal::Word(w, v) = e(1)? {
                let z = if op == "sint" && v >= (BigInt::one() << (w - 1)) {
                    v - (BigInt::one() << w)
                } else {
                    v
                };
                Literal::Number(z)
            } else {
                return Err("evaluation word".into());
            }
        }
        _ => return Err(format!("unsupported evaluation {op}")),
    })
}
#[derive(Default, Debug, PartialEq, Eq)]
struct Affine {
    constant: BigInt,
    atoms: BTreeMap<String, BigInt>,
}
impl Affine {
    fn add(&mut self, other: Self, k: &BigInt) {
        self.constant += other.constant * k;
        for (a, b) in other.atoms {
            *self.atoms.entry(a).or_default() += b * k;
        }
        self.atoms.retain(|_, n| !n.is_zero());
    }
    fn of(t: &Value) -> Result<Self> {
        let mut r = Self::default();
        let a = arr(t)?;
        let op = text(&a[0])?;
        match op {
            "z" => r.constant = decimal(&a[1], true)?,
            "toZ"
                if a[1]
                    .as_array()
                    .is_some_and(|x| x.first() == Some(&json!("n"))) =>
            {
                r.constant = natural(&a[1][1])?;
            }
            "add" | "sub" => {
                r.add(Self::of(&a[1])?, &BigInt::one());
                r.add(
                    Self::of(&a[2])?,
                    &if op == "add" {
                        BigInt::one()
                    } else {
                        -BigInt::one()
                    },
                );
            }
            "mul" => {
                if let Ok(lit) = form(&a[1], "z", 1) {
                    let n = decimal(&lit[0], true)?;
                    r.add(Self::of(&a[2])?, &n)
                } else if let Ok(lit) = form(&a[2], "z", 1) {
                    let n = decimal(&lit[0], true)?;
                    r.add(Self::of(&a[1])?, &n)
                } else {
                    r.atoms.insert(t.to_string(), BigInt::one());
                }
            }
            "toZ"
                if a[1]
                    .as_array()
                    .is_some_and(|x| x.first() == Some(&json!("succ"))) =>
            {
                r = Self::of(&json!(["toZ", a[1][1]]))?;
                r.constant += 1;
            }
            _ => {
                r.atoms.insert(t.to_string(), BigInt::one());
            }
        }
        Ok(r)
    }
    fn order(t: &Value) -> Result<Self> {
        let a = arr(t)?;
        ensure(
            a.len() == 3 && (a[0] == "le" || a[0] == "lt"),
            "linear order",
        )?;
        let mut r = Self::of(&a[2])?;
        r.add(Self::of(&a[1])?, &(-BigInt::one()));
        if a[0] == "lt" {
            r.constant -= 1;
        }
        Ok(r)
    }
}
fn infer(rule: &str, p: &[Sequent], args: &[Value], s: &Sequent) -> Result<()> {
    let count = |np, na| ensure(p.len() == np && args.len() == na, "rule arity");
    let same =
        |i: usize, b: Value| ensure(p.get(i) == Some(&s.at(b)), "premise context or conclusion");
    match rule {
        "hyp" => {
            count(0, 1)?;
            ensure(
                s.hypotheses.get(index(&args[0])?) == Some(&s.conclusion),
                "hypothesis index or conclusion",
            )
        }
        "weak" => {
            count(1, 0)?;
            let mut q = s.clone();
            ensure(q.hypotheses.pop().is_some(), "weak context")?;
            ensure(p[0] == q, "weak context")
        }
        "lift" => {
            count(1, 0)?;
            let new = s.variables.last().ok_or("lift context")?.clone();
            ensure(
                s == &p[0].fresh(new, lift(&p[0].conclusion)),
                "lift context",
            )
        }
        "impI" => {
            count(1, 0)?;
            let a = form(&s.conclusion, "imp", 2)?;
            ensure(
                p[0] == s.assume(a[0].clone(), a[1].clone()),
                "implication introduction",
            )
        }
        "impE" => {
            count(2, 0)?;
            let a = form(&p[0].conclusion, "imp", 2)?;
            same(0, json!(["imp", a[0], s.conclusion]))?;
            same(1, a[0].clone())
        }
        "andI" => {
            count(2, 0)?;
            let a = form(&s.conclusion, "and", 2)?;
            same(0, a[0].clone())?;
            same(1, a[1].clone())
        }
        "andL" | "andR" => {
            count(1, 0)?;
            let a = form(&p[0].conclusion, "and", 2)?;
            ensure(
                s.conclusion == a[usize::from(rule == "andR")],
                "conjunction projection",
            )?;
            same(0, p[0].conclusion.clone())
        }
        "orL" | "orR" => {
            count(1, 0)?;
            let a = form(&s.conclusion, "or", 2)?;
            same(0, a[usize::from(rule == "orR")].clone())
        }
        "orE" => {
            count(3, 0)?;
            let a = form(&p[0].conclusion, "or", 2)?;
            same(0, p[0].conclusion.clone())?;
            ensure(
                p[1] == s.assume(a[0].clone(), s.conclusion.clone())
                    && p[2] == s.assume(a[1].clone(), s.conclusion.clone()),
                "disjunction elimination",
            )
        }
        "absurd" => {
            count(1, 0)?;
            same(0, json!(false))
        }
        "allI" => {
            count(1, 0)?;
            let a = form(&s.conclusion, "all", 2)?;
            ensure(
                p[0] == s.fresh(Sort::decode(&a[0])?, a[1].clone()),
                "universal introduction",
            )
        }
        "allE" => {
            count(1, 1)?;
            let a = form(&p[0].conclusion, "all", 2)?;
            ensure(
                sort(&args[0], &s.variables, 0)? == Sort::decode(&a[0])?,
                "type",
            )?;
            same(0, p[0].conclusion.clone())?;
            ensure(
                s.conclusion == open(&a[1], &args[0]),
                "universal instantiation",
            )
        }
        "someI" => {
            count(1, 1)?;
            let a = form(&s.conclusion, "some", 2)?;
            ensure(
                sort(&args[0], &s.variables, 0)? == Sort::decode(&a[0])?,
                "type",
            )?;
            same(0, open(&a[1], &args[0]))
        }
        "someE" => {
            count(2, 0)?;
            let a = form(&p[0].conclusion, "some", 2)?;
            same(0, p[0].conclusion.clone())?;
            let q = s.fresh(Sort::decode(&a[0])?, lift(&s.conclusion));
            ensure(
                p[1] == q.assume(a[1].clone(), q.conclusion.clone()),
                "existential witness escape",
            )
        }
        "refl" => {
            count(0, 0)?;
            let a = form(&s.conclusion, "eq", 2)?;
            ensure(a[0] == a[1], "reflexivity")
        }
        "subst" => {
            count(2, 1)?;
            let a = form(&p[0].conclusion, "eq", 2)?;
            let mut d = s.variables.clone();
            d.push(sort(&a[0], &d, 0)?);
            ensure(sort(&args[0], &d, 0)? == Sort::Bool, "substitution type")?;
            same(0, p[0].conclusion.clone())?;
            same(1, open(&args[0], &a[0]))?;
            ensure(s.conclusion == open(&args[0], &a[1]), "substitution")
        }
        "proj" => {
            count(0, 0)?;
            let a = form(&s.conclusion, "eq", 2)?;
            let g = form(&a[0], "get", 2)?;
            let t = arr(&g[0])?;
            ensure(
                t.first() == Some(&json!("tuple")) && t.get(index(&g[1])? + 1) == Some(&a[1]),
                "projection",
            )
        }
        "branch" => {
            count(1, 0)?;
            let a = form(&s.conclusion, "eq", 2)?;
            let t = form(&a[0], "ite", 3)?;
            if a[1] == t[1] && p[0].conclusion == t[0] {
                same(0, t[0].clone())
            } else {
                ensure(a[1] == t[2], "branch value")?;
                same(0, json!(["imp", t[0], false]))
            }
        }
        "lookup" => {
            count(1, 0)?;
            let a = form(&s.conclusion, "eq", 2)?;
            let r = form(&a[0], "read", 2)?;
            let u = form(&r[0], "put", 3)?;
            let eq = json!(["eq", u[1], r[1]]);
            if p[0].conclusion == eq {
                same(0, eq)?;
                ensure(a[1] == u[2], "lookup value")
            } else {
                same(0, json!(["imp", eq, false]))?;
                ensure(a[1] == json!(["read", u[0], r[1]]), "lookup value")
            }
        }
        "eval" => {
            count(0, 0)?;
            ensure(eval(&s.conclusion)? == Literal::Bool(true), "evaluation")
        }
        "lin" => {
            ensure(args.len() == p.len() + 1, "linear arity")?;
            let mut sum = Affine {
                constant: natural(args.last().ok_or("slack")?)?,
                ..Affine::default()
            };
            for (i, q) in p.iter().enumerate() {
                same(i, q.conclusion.clone())?;
                sum.add(Affine::order(&q.conclusion)?, &natural(&args[i])?);
            }
            if s.conclusion == false {
                ensure(
                    sum.atoms.is_empty() && sum.constant < BigInt::zero(),
                    "combination contradiction",
                )
            } else {
                ensure(sum == Affine::order(&s.conclusion)?, "combination")
            }
        }
        "ind" => {
            count(2, 0)?;
            let a = form(&s.conclusion, "all", 2)?;
            ensure(a[0] == "Nat", "induction sort")?;
            same(0, open(&a[1], &json!(["n", "0"])))?;
            let lifted = lift(&s.conclusion);
            let body = &lifted[2];
            let step = s.fresh(Sort::Nat, open(body, &json!(["succ", ["v", 0]])));
            ensure(
                p[1] == step.assume(a[1].clone(), step.conclusion.clone()),
                "induction successor",
            )
        }
        "enum" => {
            ensure(args.is_empty(), "enum args")?;
            let a = form(&s.conclusion, "all", 2)?;
            let Sort::Word(w) = Sort::decode(&a[0])? else {
                return Err("enum sort".into());
            };
            let needed = 1usize
                .checked_shl(w)
                .ok_or("unsupported enumeration size")?;
            ensure(p.len() == needed, "exhaustive enumeration count")?;
            for i in 0..needed {
                same(i, open(&a[1], &json!(["word", w, i.to_string()])))?;
            }
            Ok(())
        }
        _ => Err(format!("unsupported inference {rule}")),
    }
}
pub mod coverage;
/// Strict JSON transport for the development derivation body: duplicates and floats reject.
pub fn decode_json(bytes: &[u8]) -> Result<Value> {
    use serde::de::{DeserializeSeed, Error, MapAccess, SeqAccess, Visitor};
    struct Seed;
    struct V;
    impl<'de> DeserializeSeed<'de> for Seed {
        type Value = Value;
        fn deserialize<D: serde::Deserializer<'de>>(
            self,
            d: D,
        ) -> std::result::Result<Value, D::Error> {
            d.deserialize_any(V)
        }
    }
    impl<'de> Visitor<'de> for V {
        type Value = Value;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("strict JSON value")
        }
        fn visit_bool<E: Error>(self, b: bool) -> std::result::Result<Value, E> {
            Ok(json!(b))
        }
        fn visit_unit<E: Error>(self) -> std::result::Result<Value, E> {
            Ok(Value::Null)
        }
        fn visit_i64<E: Error>(self, n: i64) -> std::result::Result<Value, E> {
            Ok(json!(n))
        }
        fn visit_u64<E: Error>(self, n: u64) -> std::result::Result<Value, E> {
            Ok(json!(n))
        }
        fn visit_str<E: Error>(self, s: &str) -> std::result::Result<Value, E> {
            Ok(json!(s))
        }
        fn visit_string<E: Error>(self, s: String) -> std::result::Result<Value, E> {
            Ok(json!(s))
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> std::result::Result<Value, A::Error> {
            let mut out = Vec::new();
            while let Some(v) = a.next_element_seed(Seed)? {
                out.push(v);
            }
            Ok(Value::Array(out))
        }
        fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> std::result::Result<Value, A::Error> {
            let mut out = serde_json::Map::new();
            while let Some(k) = a.next_key::<String>()? {
                if out.contains_key(&k) {
                    return Err(A::Error::custom("duplicate decoded key"));
                }
                out.insert(k, a.next_value_seed(Seed)?);
            }
            Ok(Value::Object(out))
        }
    }
    let mut d = serde_json::Deserializer::from_slice(bytes);
    let v = Seed.deserialize(&mut d).map_err(|e| e.to_string())?;
    d.end().map_err(|e| e.to_string())?;
    Ok(v)
}
/// Entry point for untrusted body bytes; transport validation precedes inference.
pub fn check_bytes(problem: &TrustedProblem, binding: &[Vec<u8>], bytes: &[u8]) -> Result<()> {
    check(problem, binding, &decode_json(bytes)?)
}
