use crate::{Error, Result, arithmetic::Int, fail, transport};
use num_bigint::BigInt;
use num_traits::ToPrimitive;
use std::collections::{BTreeMap, BTreeSet};
use trame_wire::compact::Value as J;

pub const FORMAT: &str = "trame.systems/1";
pub const PROFILE: &str = "UM-S";
pub const LITTLE_ENDIAN: bool = true;
pub const BOOL_BYTES: u64 = 1;
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Type {
    Int(Int),
    Bool,
    Ptr,
    Cell(Int),
    Ticket(String),
    Task(Vec<Type>),
    Tx(Vec<Type>),
    Rx(Vec<Type>),
}
impl Type {
    pub fn integer(s: &str) -> Self {
        Self::Int(Int::parse(s).expect("internal integer type"))
    }
    pub fn linear(&self) -> bool {
        matches!(
            self,
            Self::Ticket(_) | Self::Task(_) | Self::Tx(_) | Self::Rx(_)
        )
    }
    pub fn group(&self) -> bool {
        matches!(
            self,
            Self::Cell(_) | Self::Task(_) | Self::Tx(_) | Self::Rx(_) | Self::Ticket(_)
        )
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Local(String),
    Int(Int, BigInt),
    Bool(bool),
}
#[derive(Clone, Debug)]
pub enum Layout {
    Scalar(Type),
    Pad(u64),
    Array(u64, Box<Layout>),
    Record(Vec<(String, Layout)>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Abi {
    pub size: u64,
    pub align: u64,
    pub fields: Vec<u64>,
}
fn align(n: u64, a: u64) -> Result<u64> {
    n.checked_add(a - 1)
        .map(|x| x / a * a)
        .ok_or_else(|| Error("layout.overflow".into()))
}
impl Layout {
    pub fn abi(&self) -> Result<Abi> {
        let (size, a, fields) = match self {
            Self::Scalar(Type::Int(t)) => (u64::from(t.width) / 8, u64::from(t.width) / 8, vec![]),
            Self::Scalar(Type::Bool) => (1, 1, vec![]),
            Self::Scalar(_) => return fail("layout.scalar"),
            Self::Pad(n) => (*n, 1, vec![]),
            Self::Array(n, x) => {
                let b = x.abi()?;
                (
                    b.size
                        .checked_mul(*n)
                        .ok_or_else(|| Error("layout.overflow".into()))?,
                    b.align,
                    vec![],
                )
            }
            Self::Record(fs) => {
                if fs.is_empty() {
                    return fail("layout.empty");
                }
                let (mut off, mut max) = (0, 1);
                let mut fields = vec![];
                let mut names = BTreeSet::new();
                for (n, l) in fs {
                    if !names.insert(n) {
                        return fail("layout.duplicate-field");
                    }
                    let b = l.abi()?;
                    max = max.max(b.align);
                    off = align(off, b.align)?;
                    fields.push(off);
                    off = off
                        .checked_add(b.size)
                        .ok_or_else(|| Error("layout.overflow".into()))?;
                }
                (align(off, max)?, max, fields)
            }
        };
        if size == 0 {
            return fail("layout.zero");
        }
        Ok(Abi {
            size,
            align: a,
            fields,
        })
    }
    pub fn check_image(&self, bytes: &[u8]) -> Result<()> {
        let abi = self.abi()?;
        if usize::try_from(abi.size).ok() != Some(bytes.len()) {
            return fail("layout.image-length");
        }
        match self {
            Self::Scalar(Type::Bool) if bytes[0] > 1 => return fail("layout.bool"),
            Self::Pad(_) => {
                if bytes.iter().any(|b| *b != 0) {
                    return fail("layout.padding");
                }
            }
            Self::Array(n, l) => {
                let stride = l.abi()?.size as usize;
                for i in 0..*n as usize {
                    l.check_image(&bytes[i * stride..(i + 1) * stride])?;
                }
            }
            Self::Record(fs) => {
                let mut end = 0;
                for ((_, l), offset) in fs.iter().zip(abi.fields) {
                    let start = offset as usize;
                    if bytes[end..start].iter().any(|b| *b != 0) {
                        return fail("layout.padding");
                    }
                    end = start + l.abi()?.size as usize;
                    l.check_image(&bytes[start..end])?;
                }
                if bytes[end..].iter().any(|b| *b != 0) {
                    return fail("layout.padding");
                }
            }
            _ => (),
        }
        Ok(())
    }
}
pub type Binding = (String, Type);
#[derive(Clone, Debug)]
pub struct Edge {
    pub target: String,
    pub args: Vec<Value>,
}
#[derive(Clone, Debug)]
pub enum Term {
    Go(Edge),
    If(Value, Edge, Edge),
    Ret(Vec<Value>),
    TryAlloc(String, Vec<Value>, Edge, Edge),
}
#[derive(Clone, Debug)]
pub struct Step {
    pub site: String,
    pub out: Vec<Binding>,
    pub op: Op,
    pub args: Vec<Value>,
}
#[derive(Clone, Debug)]
pub enum Op {
    Simple(String),
    Cast(Int),
    Bits(Int),
    Call(String),
    Global(String),
    Stack(u64),
    Alloc(String),
    Free(String),
    Map(String),
    Addr(String),
    Load(Type),
    Store(Type),
    Spawn(String),
    Channel(Vec<Type>),
    Cell(Int),
    IoRead(String, String),
    IoWrite(String, String),
    Submit(String, bool),
    Finish(String),
}
#[derive(Clone, Debug)]
pub struct Block {
    pub name: String,
    pub params: Vec<Binding>,
    pub steps: Vec<Step>,
    pub site: String,
    pub term: Term,
}
#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub inputs: Vec<Type>,
    pub outputs: Vec<Type>,
    pub contract: String,
    pub blocks: Vec<Block>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Pool,
    Window,
    Device,
    Procedure,
}
#[derive(Clone, Debug)]
pub enum Decl {
    Function(Function),
    Static(String, Layout, Vec<u8>),
    Import(String, Kind, String),
}
#[derive(Clone, Debug)]
pub struct Module {
    pub name: String,
    pub entry: String,
    pub decls: Vec<Decl>,
}
#[derive(Clone, Debug, Default)]
pub struct Contract {
    pub inputs: Vec<Type>,
    pub outputs: Vec<Type>,
    pub ports: BTreeMap<String, (bool, Int)>,
}
pub type Contracts = BTreeMap<String, Contract>;
fn err(s: &str) -> Error {
    Error(s.into())
}
fn arr(j: &J) -> Result<&Vec<J>> {
    j.as_array().ok_or_else(|| err("syntax.array"))
}
fn tuple(j: &J, n: usize) -> Result<&Vec<J>> {
    let a = arr(j)?;
    if a.len() != n {
        return fail("syntax.arity");
    }
    Ok(a)
}
fn text(j: &J) -> Result<&str> {
    j.as_str().ok_or_else(|| err("syntax.string"))
}
fn name(j: &J) -> Result<String> {
    let s = text(j)?;
    if !s
        .bytes()
        .enumerate()
        .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
        || s.is_empty()
    {
        return fail("syntax.identifier");
    }
    Ok(s.into())
}
fn count(j: &J) -> Result<u64> {
    let t = Int::parse("u64").unwrap();
    let n = t.decimal(text(j)?)?.to_u64().unwrap();
    if n == 0 {
        return fail("syntax.positive-count");
    }
    Ok(n)
}
fn types(j: &J) -> Result<Vec<Type>> {
    arr(j)?.iter().map(ty).collect()
}
fn ty(j: &J) -> Result<Type> {
    if let Some(s) = j.as_str() {
        return match s {
            "bool" => Ok(Type::Bool),
            "ptr" => Ok(Type::Ptr),
            _ => Int::parse(s)
                .map(Type::Int)
                .ok_or_else(|| err("type.unknown")),
        };
    }
    let a = tuple(j, 2)?;
    Ok(match text(&a[0])? {
        "cell" => Type::Cell(Int::parse(text(&a[1])?).ok_or_else(|| err("type.integer"))?),
        "ticket" => Type::Ticket(name(&a[1])?),
        "task" => Type::Task(types(&a[1])?),
        "tx" => Type::Tx(types(&a[1])?),
        "rx" => Type::Rx(types(&a[1])?),
        _ => return fail("type.unknown"),
    })
}
fn value(j: &J) -> Result<Value> {
    if j.is_string() {
        return Ok(Value::Local(name(j)?));
    }
    let a = tuple(j, 2)?;
    if text(&a[0])? == "bool" {
        return Ok(Value::Bool(
            a[1].as_bool().ok_or_else(|| err("literal.bool"))?,
        ));
    }
    let t = Int::parse(text(&a[0])?).ok_or_else(|| err("literal.type"))?;
    Ok(Value::Int(t, t.decimal(text(&a[1])?)?))
}
fn values(j: &J) -> Result<Vec<Value>> {
    arr(j)?.iter().map(value).collect()
}
fn bindings(j: &J) -> Result<Vec<Binding>> {
    arr(j)?
        .iter()
        .map(|j| {
            let a = tuple(j, 2)?;
            Ok((name(&a[0])?, ty(&a[1])?))
        })
        .collect()
}
fn edge(j: &J) -> Result<Edge> {
    let a = tuple(j, 2)?;
    Ok(Edge {
        target: name(&a[0])?,
        args: values(&a[1])?,
    })
}
fn layout(j: &J) -> Result<Layout> {
    if j.is_string() {
        let t = ty(j)?;
        if !matches!(t, Type::Int(_) | Type::Bool) {
            return fail("layout.scalar");
        }
        return Ok(Layout::Scalar(t));
    }
    let a = arr(j)?;
    match a.first().map(text).transpose()? {
        Some("pad") => {
            tuple(j, 2)?;
            Ok(Layout::Pad(count(&a[1])?))
        }
        Some("array") => {
            tuple(j, 3)?;
            Ok(Layout::Array(count(&a[1])?, Box::new(layout(&a[2])?)))
        }
        Some("record") => {
            tuple(j, 2)?;
            let fs = arr(&a[1])?
                .iter()
                .map(|j| {
                    let b = tuple(j, 2)?;
                    Ok((name(&b[0])?, layout(&b[1])?))
                })
                .collect::<Result<_>>()?;
            Ok(Layout::Record(fs))
        }
        _ => fail("layout.tag"),
    }
}
fn op(j: &J) -> Result<Op> {
    let a = arr(j)?;
    let tag = text(a.first().ok_or_else(|| err("opcode.empty"))?)?;
    let one = || -> Result<String> {
        tuple(j, 2)?;
        name(&a[1])
    };
    let integer = || -> Result<Int> {
        tuple(j, 2)?;
        Int::parse(text(&a[1])?).ok_or_else(|| err("opcode.integer"))
    };
    Ok(match tag {
        "cast" => Op::Cast(integer()?),
        "bits" => Op::Bits(integer()?),
        "call" => Op::Call(one()?),
        "global" => Op::Global(one()?),
        "alloc" => Op::Alloc(one()?),
        "free" => Op::Free(one()?),
        "map" => Op::Map(one()?),
        "addr" => Op::Addr(one()?),
        "spawn" => Op::Spawn(one()?),
        "finish" => Op::Finish(one()?),
        "stack" => {
            tuple(j, 2)?;
            let n = count(&a[1])?;
            if !n.is_power_of_two() {
                return fail("opcode.alignment");
            }
            Op::Stack(n)
        }
        "load" | "store" => {
            tuple(j, 2)?;
            let t = ty(&a[1])?;
            if !matches!(t, Type::Int(_) | Type::Bool) {
                return fail("opcode.scalar");
            }
            if tag == "load" {
                Op::Load(t)
            } else {
                Op::Store(t)
            }
        }
        "channel" => {
            tuple(j, 2)?;
            Op::Channel(types(&a[1])?)
        }
        "cell" => Op::Cell(integer()?),
        "io_read" | "io_write" => {
            tuple(j, 3)?;
            let (s, p) = (name(&a[1])?, name(&a[2])?);
            if tag == "io_read" {
                Op::IoRead(s, p)
            } else {
                Op::IoWrite(s, p)
            }
        }
        "submit" => {
            tuple(j, 3)?;
            Op::Submit(
                name(&a[1])?,
                match text(&a[2])? {
                    "out" => true,
                    "in" => false,
                    _ => return fail("opcode.direction"),
                },
            )
        }
        "add" | "sub" | "mul" | "addw" | "subw" | "mulw" | "div" | "rem" | "and" | "or" | "xor"
        | "inv" | "shl" | "lsr" | "asr" | "eq" | "lt" | "le" | "select" | "off" | "pos"
        | "join" | "post" | "take" | "read" | "write" | "cas" => {
            tuple(j, 1)?;
            Op::Simple(tag.into())
        }
        _ => return fail("opcode.unknown"),
    })
}
impl Module {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let j = transport::systems(bytes)?;
        let o = j.as_object().ok_or_else(|| err("module.object"))?;
        if o.len() != 5
            || !["format", "profile", "name", "entry", "decls"]
                .iter()
                .all(|k| o.contains_key(*k))
        {
            return fail("module.fields");
        }
        if text(&o["format"])? != FORMAT || text(&o["profile"])? != PROFILE {
            return fail("module.version");
        }
        let decls = arr(&o["decls"])?
            .iter()
            .map(|j| {
                let a = arr(j)?;
                match a.first().map(text).transpose()? {
                    Some("fn") => {
                        tuple(j, 6)?;
                        let blocks = arr(&a[5])?
                            .iter()
                            .map(|j| {
                                let b = tuple(j, 4)?;
                                let steps = arr(&b[2])?
                                    .iter()
                                    .map(|j| {
                                        let s = tuple(j, 4)?;
                                        Ok(Step {
                                            site: name(&s[0])?,
                                            out: bindings(&s[1])?,
                                            op: op(&s[2])?,
                                            args: values(&s[3])?,
                                        })
                                    })
                                    .collect::<Result<_>>()?;
                                let t = arr(&b[3])?;
                                if t.len() < 2 {
                                    return fail("term.arity");
                                }
                                let term = match text(&t[1])? {
                                    "go" => {
                                        tuple(&b[3], 3)?;
                                        Term::Go(edge(&t[2])?)
                                    }
                                    "if" => {
                                        tuple(&b[3], 5)?;
                                        Term::If(value(&t[2])?, edge(&t[3])?, edge(&t[4])?)
                                    }
                                    "ret" => {
                                        tuple(&b[3], 3)?;
                                        Term::Ret(values(&t[2])?)
                                    }
                                    "try_alloc" => {
                                        tuple(&b[3], 6)?;
                                        Term::TryAlloc(
                                            name(&t[2])?,
                                            values(&t[3])?,
                                            edge(&t[4])?,
                                            edge(&t[5])?,
                                        )
                                    }
                                    _ => return fail("term.tag"),
                                };
                                Ok(Block {
                                    name: name(&b[0])?,
                                    params: bindings(&b[1])?,
                                    steps,
                                    site: name(&t[0])?,
                                    term,
                                })
                            })
                            .collect::<Result<_>>()?;
                        Ok(Decl::Function(Function {
                            name: name(&a[1])?,
                            inputs: types(&a[2])?,
                            outputs: types(&a[3])?,
                            contract: name(&a[4])?,
                            blocks,
                        }))
                    }
                    Some("import") => {
                        tuple(j, 4)?;
                        Ok(Decl::Import(
                            name(&a[1])?,
                            match text(&a[2])? {
                                "pool" => Kind::Pool,
                                "window" => Kind::Window,
                                "device" => Kind::Device,
                                "procedure" => Kind::Procedure,
                                _ => return fail("import.kind"),
                            },
                            name(&a[3])?,
                        ))
                    }
                    Some("static") => {
                        tuple(j, 4)?;
                        let l = layout(&a[2])?;
                        let h = text(&a[3])?;
                        if h.len() % 2 != 0
                            || !h
                                .bytes()
                                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                        {
                            return fail("static.hex");
                        }
                        let bytes = (0..h.len())
                            .step_by(2)
                            .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
                            .collect::<Vec<_>>();
                        l.check_image(&bytes)?;
                        Ok(Decl::Static(name(&a[1])?, l, bytes))
                    }
                    _ => fail("declaration.tag"),
                }
            })
            .collect::<Result<Vec<_>>>()?;
        if decls.is_empty() {
            return fail("module.empty");
        }
        Ok(Self {
            name: name(&o["name"])?,
            entry: name(&o["entry"])?,
            decls,
        })
    }
    pub fn function(&self, n: &str) -> Result<&Function> {
        self.decls
            .iter()
            .find_map(|d| match d {
                Decl::Function(f) if f.name == n => Some(f),
                _ => None,
            })
            .ok_or_else(|| err("function.undefined"))
    }
    fn service<'a>(&'a self, n: &str, kind: Kind, c: &'a Contracts) -> Result<&'a Contract> {
        let cn = self
            .decls
            .iter()
            .find_map(|d| match d {
                Decl::Import(s, k, cn) if s == n && *k == kind => Some(cn),
                _ => None,
            })
            .ok_or_else(|| err("service.kind"))?;
        c.get(cn).ok_or_else(|| err("contract.unbound"))
    }
    fn signature(&self, n: &str, c: &Contracts) -> Result<(Vec<Type>, Vec<Type>)> {
        if let Ok(f) = self.function(n) {
            Ok((f.inputs.clone(), f.outputs.clone()))
        } else {
            let x = self.service(n, Kind::Procedure, c)?;
            Ok((x.inputs.clone(), x.outputs.clone()))
        }
    }
    pub fn validate(&self, c: &Contracts) -> Result<()> {
        let mut names = BTreeSet::new();
        for d in &self.decls {
            let n = match d {
                Decl::Function(f) => &f.name,
                Decl::Static(n, _, _) | Decl::Import(n, _, _) => n,
            };
            if !names.insert(n) {
                return fail("declaration.duplicate");
            }
            match d {
                Decl::Function(f) => {
                    for t in f.inputs.iter().chain(&f.outputs) {
                        self.check_type(t, c)?;
                    }
                    for b in &f.blocks {
                        for (_, t) in b.params.iter().chain(b.steps.iter().flat_map(|s| &s.out)) {
                            self.check_type(t, c)?;
                        }
                    }
                    let ct = c.get(&f.contract).ok_or_else(|| err("contract.unbound"))?;
                    if f.inputs != ct.inputs || f.outputs != ct.outputs {
                        return fail("contract.signature");
                    }
                }
                Decl::Import(_, _, cn) if !c.contains_key(cn) => return fail("contract.unbound"),
                Decl::Static(_, l, b) => l.check_image(b)?,
                _ => (),
            }
        }
        self.function(&self.entry)?;
        for d in &self.decls {
            if let Decl::Function(f) = d {
                self.check_function(f, c)?;
            }
        }
        Ok(())
    }
    fn check_type(&self, t: &Type, c: &Contracts) -> Result<()> {
        match t {
            Type::Int(i) | Type::Cell(i) if ![8, 16, 32, 64, 128].contains(&i.width) => {
                return fail("type.width");
            }
            Type::Task(ts) | Type::Tx(ts) | Type::Rx(ts) => {
                for t in ts {
                    self.check_type(t, c)?;
                }
            }
            Type::Ticket(n) => {
                self.service(n, Kind::Device, c)?;
            }
            _ => (),
        }
        Ok(())
    }
    fn check_function(&self, f: &Function, c: &Contracts) -> Result<()> {
        if f.blocks.is_empty() {
            return fail("function.empty");
        }
        if f.blocks[0]
            .params
            .iter()
            .map(|b| b.1.clone())
            .collect::<Vec<_>>()
            != f.inputs
        {
            return fail("function.entry-signature");
        }
        let mut blocks = BTreeMap::new();
        let mut sites = BTreeSet::new();
        for b in &f.blocks {
            if blocks.insert(&b.name, b).is_some() {
                return fail("block.duplicate");
            }
            for s in b
                .steps
                .iter()
                .map(|s| &s.site)
                .chain(std::iter::once(&b.site))
            {
                if !sites.insert(s) {
                    return fail("site.duplicate");
                }
            }
        }
        for b in &f.blocks {
            let mut env = BTreeMap::new();
            for (n, t) in &b.params {
                if env.insert(n.clone(), t.clone()).is_some() {
                    return fail("local.duplicate");
                }
            }
            let mut available = env
                .iter()
                .filter(|(_, t)| t.linear())
                .map(|(n, _)| n.clone())
                .collect::<BTreeSet<_>>();
            for s in &b.steps {
                let input = resolve_types(&s.args, &env, &available)?;
                let out = self.outputs(&s.op, &input, c)?;
                if out != s.out.iter().map(|b| b.1.clone()).collect::<Vec<_>>() {
                    return fail(format!("step.results:{}", s.site));
                }
                consume(&s.args, &env, &mut available)?;
                for (n, t) in &s.out {
                    if env.insert(n.clone(), t.clone()).is_some() {
                        return fail("local.duplicate");
                    }
                    if t.linear() {
                        available.insert(n.clone());
                    }
                }
            }
            let check_edge = |e: &Edge, implicit: Option<Type>| -> Result<()> {
                let dest = blocks.get(&e.target).ok_or_else(|| err("edge.undefined"))?;
                let mut actual = implicit.into_iter().collect::<Vec<_>>();
                actual.extend(resolve_types(&e.args, &env, &available)?);
                if actual != dest.params.iter().map(|b| b.1.clone()).collect::<Vec<_>>() {
                    return fail("edge.signature");
                }
                let mut a = available.clone();
                consume(&e.args, &env, &mut a)?;
                if !a.is_empty() {
                    return fail("linear.untransferred");
                }
                Ok(())
            };
            match &b.term {
                Term::Go(e) => check_edge(e, None)?,
                Term::If(v, a, z) => {
                    if resolve_types(std::slice::from_ref(v), &env, &available)? != [Type::Bool] {
                        return fail("term.condition");
                    }
                    check_edge(a, None)?;
                    check_edge(z, None)?;
                }
                Term::Ret(v) => {
                    if resolve_types(v, &env, &available)? != f.outputs {
                        return fail("return.signature");
                    }
                    if f.name == self.entry && f.outputs.iter().any(Type::group) {
                        return fail("root.group-escape");
                    }
                    consume(v, &env, &mut available)?;
                    if !available.is_empty() {
                        return fail("linear.untransferred");
                    }
                }
                Term::TryAlloc(p, v, a, z) => {
                    self.service(p, Kind::Pool, c)?;
                    expect(
                        &resolve_types(v, &env, &available)?,
                        &[Type::integer("u64"), Type::integer("u64")],
                    )?;
                    check_edge(a, Some(Type::Ptr))?;
                    check_edge(z, Some(Type::integer("u16")))?;
                }
            }
        }
        Ok(())
    }
    fn outputs(&self, op: &Op, i: &[Type], c: &Contracts) -> Result<Vec<Type>> {
        let int = |t: &Type| matches!(t, Type::Int(_));
        let scalar = |t: &Type| int(t) || *t == Type::Bool;
        let same2 = || i.len() == 2 && i[0] == i[1];
        Ok(match op {
            Op::Simple(s) => match s.as_str() {
                "add" | "sub" | "mul" | "addw" | "subw" | "mulw" | "div" | "rem"
                    if same2() && int(&i[0]) =>
                {
                    vec![i[0].clone()]
                }
                "and" | "or" | "xor" if same2() && scalar(&i[0]) => vec![i[0].clone()],
                "inv" if i.len() == 1 && scalar(&i[0]) => vec![i[0].clone()],
                "eq" if same2() && (scalar(&i[0]) || i[0] == Type::Ptr) => vec![Type::Bool],
                "lt" | "le" if same2() && int(&i[0]) => vec![Type::Bool],
                "shl" | "lsr" | "asr"
                    if i.len() == 2
                        && int(&i[0])
                        && i[1] == Type::integer("u8")
                        && (s != "asr" || matches!(i[0], Type::Int(Int { signed: true, .. }))) =>
                {
                    vec![i[0].clone()]
                }
                "select"
                    if i.len() == 3 && i[0] == Type::Bool && i[1] == i[2] && !i[1].linear() =>
                {
                    vec![i[1].clone()]
                }
                "off" => {
                    expect(i, &[Type::Ptr, Type::integer("i128")])?;
                    vec![Type::Ptr]
                }
                "pos" => {
                    expect(i, &[Type::Ptr])?;
                    vec![Type::integer("u64")]
                }
                "join" if i.len() == 1 => match &i[0] {
                    Type::Task(v) => v.clone(),
                    _ => return fail("type.task"),
                },
                "take" if i.len() == 1 => match &i[0] {
                    Type::Rx(v) => v.clone(),
                    _ => return fail("type.rx"),
                },
                "post" if !i.is_empty() => match &i[0] {
                    Type::Tx(v) if v == &i[1..] => vec![],
                    _ => return fail("type.tx"),
                },
                "read" | "write" | "cas" if !i.is_empty() => match &i[0] {
                    Type::Cell(t) => {
                        let n = match s.as_str() {
                            "read" => 0,
                            "write" => 1,
                            _ => 2,
                        };
                        expect(&i[1..], &vec![Type::Int(*t); n])?;
                        match s.as_str() {
                            "read" => vec![Type::Int(*t)],
                            "write" => vec![],
                            _ => vec![Type::Int(*t), Type::Bool],
                        }
                    }
                    _ => return fail("type.cell"),
                },
                _ => return fail("opcode.input-types"),
            },
            Op::Cast(t) | Op::Bits(t) => {
                if i.len() != 1 || !int(&i[0]) {
                    return fail("cast.input");
                }
                if matches!(op, Op::Bits(_)) && !matches!(i[0],Type::Int(x)if x.width==t.width) {
                    return fail("bits.width");
                }
                vec![Type::Int(*t)]
            }
            Op::Call(f) | Op::Spawn(f) => {
                let (a, b) = self.signature(f, c)?;
                expect(i, &a)?;
                if matches!(op, Op::Spawn(_)) {
                    self.function(f)?;
                    vec![Type::Task(b)]
                } else {
                    b
                }
            }
            Op::Global(g) => {
                expect(i, &[])?;
                if !self
                    .decls
                    .iter()
                    .any(|d| matches!(d,Decl::Static(n,_,_)if n==g))
                {
                    return fail("global.undefined");
                }
                vec![Type::Ptr]
            }
            Op::Stack(_) => {
                if !matches!(op,Op::Stack(n)if n.is_power_of_two()) {
                    return fail("opcode.alignment");
                }
                expect(i, &[Type::integer("u64")])?;
                vec![Type::Ptr]
            }
            Op::Alloc(p) => {
                self.service(p, Kind::Pool, c)?;
                expect(i, &[Type::integer("u64"), Type::integer("u64")])?;
                vec![Type::Ptr]
            }
            Op::Free(p) => {
                self.service(p, Kind::Pool, c)?;
                expect(i, &[Type::Ptr])?;
                vec![]
            }
            Op::Map(s) => {
                self.service(s, Kind::Window, c)?;
                expect(i, &[Type::integer("u64"), Type::integer("u64")])?;
                vec![Type::Ptr]
            }
            Op::Addr(s) => {
                self.service(s, Kind::Window, c)?;
                expect(i, &[Type::Ptr])?;
                vec![Type::integer("u64")]
            }
            Op::Load(t) => {
                expect(i, &[Type::Ptr])?;
                vec![t.clone()]
            }
            Op::Store(t) => {
                expect(i, &[Type::Ptr, t.clone()])?;
                vec![]
            }
            Op::Channel(v) => {
                expect(i, &[])?;
                vec![Type::Tx(v.clone()), Type::Rx(v.clone())]
            }
            Op::Cell(t) => {
                expect(i, &[Type::Int(*t)])?;
                vec![Type::Cell(*t)]
            }
            Op::IoRead(s, p) | Op::IoWrite(s, p) => {
                let ct = self.service(s, Kind::Device, c)?;
                let (out, t) = ct.ports.get(p).ok_or_else(|| err("device.port"))?;
                let writing = matches!(op, Op::IoWrite(..));
                if writing != *out {
                    return fail("device.direction");
                }
                expect(i, &if writing { vec![Type::Int(*t)] } else { vec![] })?;
                if writing { vec![] } else { vec![Type::Int(*t)] }
            }
            Op::Submit(s, _) => {
                self.service(s, Kind::Device, c)?;
                expect(i, &[Type::Ptr, Type::integer("u64")])?;
                vec![Type::Ticket(s.clone())]
            }
            Op::Finish(s) => {
                self.service(s, Kind::Device, c)?;
                expect(i, &[Type::Ticket(s.clone())])?;
                vec![Type::integer("u16"), Type::integer("u64")]
            }
        })
    }
}
fn expect(a: &[Type], b: &[Type]) -> Result<()> {
    if a != b {
        fail("type.signature")
    } else {
        Ok(())
    }
}
fn resolve_types(
    v: &[Value],
    e: &BTreeMap<String, Type>,
    available: &BTreeSet<String>,
) -> Result<Vec<Type>> {
    v.iter()
        .map(|v| match v {
            Value::Local(n) => {
                let t = e.get(n).ok_or_else(|| err("local.undefined"))?;
                if t.linear() && !available.contains(n) {
                    return fail("linear.use-after-move");
                }
                Ok(t.clone())
            }
            Value::Int(t, n) => {
                if ![8, 16, 32, 64, 128].contains(&t.width) {
                    return fail("type.width");
                }
                t.check(n.clone())?;
                Ok(Type::Int(*t))
            }
            Value::Bool(_) => Ok(Type::Bool),
        })
        .collect()
}
fn consume(v: &[Value], e: &BTreeMap<String, Type>, a: &mut BTreeSet<String>) -> Result<()> {
    for v in v {
        if let Value::Local(n) = v
            && e[n].linear()
            && !a.remove(n)
        {
            return fail("linear.duplicate-move");
        }
    }
    Ok(())
}
