use super::*;
use num_bigint::BigInt;
use num_traits::ToPrimitive;
pub type Site = [String; 3];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ty {
    Bool,
    Ptr,
    U(u32),
    I(u32),
}
use Ty::*;
impl Ty {
    pub fn parse(v: &V) -> Result<Self> {
        let s = v.string()?;
        Ok(match s {
            "ptr" => Ptr,
            "bool" => Bool,
            "u8" | "u16" | "u32" | "u64" | "u128" | "i8" | "i16" | "i32" | "i64" | "i128" => {
                let w = s[1..].parse().unwrap();
                if s.starts_with('i') { I(w) } else { U(w) }
            }
            _ => return Err(unresolved("type", "outside scalar profile")),
        })
    }
    pub fn width(self) -> u32 {
        match self {
            I(w) | U(w) => w,
            Ptr => 128,
            Bool => 1,
        }
    }
    pub fn mask(self) -> u128 {
        u128::MAX >> (128 - self.width())
    }
    pub fn signed(self) -> bool {
        matches!(self, I(_))
    }
    pub fn int(self) -> bool {
        matches!(self, I(_) | U(_))
    }
    pub fn math(self, b: u128) -> BigInt {
        let x = BigInt::from(b);
        if self.signed() && b >> (self.width() - 1) != 0 {
            x - (BigInt::from(1u8) << self.width())
        } else {
            x
        }
    }
    pub fn fit(self, x: &BigInt) -> Option<u128> {
        let b = (x & BigInt::from(self.mask())).to_u128()?;
        (self.math(b) == *x).then_some(b)
    }
    pub fn decimal(self, v: &V) -> Result<u128> {
        let s = v.string()?;
        limit(s.len() <= 41)?;
        let n = s
            .parse::<BigInt>()
            .map_err(|_| invalid("integer", "bad decimal"))?;
        ensure(self.int() && n.to_string() == s, "literal")?;
        self.fit(&n)
            .ok_or_else(|| invalid("range", "outside declared type"))
    }
}
fn types(v: &V) -> Result<Vec<Ty>> {
    limit(v.array()?.len() <= 16)?;
    v.array()?.iter().map(Ty::parse).collect()
}
type Sig = (Vec<Ty>, Vec<Ty>);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg {
    Slot(usize, Ty),
    Const(u128, Ty),
}
impl Arg {
    pub fn ty(&self) -> Ty {
        match self {
            Self::Slot(_, t) | Self::Const(_, t) => *t,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub pc: usize,
    pub args: Vec<Arg>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Core(String),
    Call(usize),
    Go(Edge),
    If(Edge, Edge),
    Ret,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub site: Site,
    pub op: Op,
    pub args: Vec<Arg>,
    pub out: Vec<Ty>,
    pub dest: usize,
}
#[derive(Debug)]
pub struct Program {
    pub code: Vec<Node>,
    pub entry: usize,
    pub inputs: Vec<Ty>,
    pub outputs: Vec<Ty>,
}
type Vars = Map<String, (usize, Ty)>;
type Blocks = Map<String, (usize, Vec<Ty>)>;
struct Func<'a> {
    module: String,
    name: String,
    contract: String,
    sig: Sig,
    blocks: Blocks,
    body: &'a [V],
    pc: usize,
}
fn bindings(v: &V, env: &mut Vars) -> Result<Vec<Ty>> {
    let mut types = vec![];
    for item in v.array()? {
        let [name, ty] = row(item)?;
        let t = Ty::parse(ty)?;
        ensure(
            env.insert(id(name)?.into(), (env.len(), t)).is_none(),
            "duplicate-local",
        )?;
        types.push(t);
    }
    limit(env.len() <= 240 && types.len() <= 16)?;
    Ok(types)
}
fn arg(v: &V, env: &Vars) -> Result<Arg> {
    if let V::String(_) = v {
        let &(n, t) = env
            .get(id(v)?)
            .ok_or_else(|| invalid("scope", "undefined local"))?;
        return Ok(Arg::Slot(n, t));
    }
    let [ty, value] = row(v)?;
    let t = Ty::parse(ty)?;
    let x = match (t, value) {
        (Bool, V::Bool(b)) => u128::from(*b),
        _ => t.decimal(value)?,
    };
    Ok(Arg::Const(x, t))
}
fn args(v: &V, env: &Vars) -> Result<Vec<Arg>> {
    limit(v.array()?.len() <= 16)?;
    v.array()?.iter().map(|x| arg(x, env)).collect()
}
fn shape(a: &[Arg]) -> Vec<Ty> {
    a.iter().map(Arg::ty).collect()
}
fn edge(v: &V, env: &Vars, blocks: &Blocks) -> Result<Edge> {
    let [name, values] = row(v)?;
    let (pc, ts) = blocks
        .get(id(name)?)
        .ok_or_else(|| invalid("edge", "unknown block"))?;
    let a = args(values, env)?;
    ensure(shape(&a) == *ts, "edge-types")?;
    Ok(Edge { pc: *pc, args: a })
}
fn operation(q: &V, a: &[Arg], out: &[Ty], calls: &Map<String, &Func>) -> Result<Op> {
    let parts = q.array()?;
    let tag = parts
        .first()
        .ok_or_else(|| invalid("op", "empty"))?
        .string()?;
    let ts = shape(a);
    let t = ts.first().copied().unwrap_or(Bool);
    let binary = ts == [t, t];
    let same = out == [t];
    let mut qual = 1;
    let valid = match tag {
        "call" => {
            let [_, name] = row(q)?;
            let f = calls
                .get(id(name)?)
                .ok_or_else(|| invalid("call", "unbound procedure"))?;
            ensure(ts == f.sig.0 && out == f.sig.1, "call-types")?;
            return Ok(Op::Call(f.pc));
        }
        "add" | "sub" | "mul" | "addw" | "subw" | "mulw" | "div" | "rem" => {
            t.int() && binary && same
        }
        "and" | "or" | "xor" => t != Ptr && binary && same,
        "inv" => t != Ptr && ts == [t] && same,
        "eq" => binary && out == [Bool],
        "lt" | "le" => t.int() && binary && out == [Bool],
        "shl" | "lsr" | "asr" => t.int() && ts == [t, U(8)] && same && (tag != "asr" || t.signed()),
        "select" => ts.len() == 3 && t == Bool && ts[1] == ts[2] && out == [ts[1]],
        "off" => ts == [Ptr, I(128)] && out == [Ptr],
        "pos" => ts == [Ptr] && out == [U(64)],
        "cast" | "bits" | "load" | "store" => {
            qual = 2;
            let [_, ty] = row(q)?;
            let u = Ty::parse(ty)?;
            match tag {
                "load" => u != Ptr && ts == [Ptr] && out == [u],
                "store" => u != Ptr && ts == [Ptr, u] && out.is_empty(),
                _ => {
                    t.int()
                        && u.int()
                        && ts == [t]
                        && out == [u]
                        && (tag != "bits" || t.width() == u.width())
                }
            }
        }
        _ => return Err(unresolved("service", "unsupported operation or service")),
    };
    ensure(valid && parts.len() == qual, "op-types")?;
    Ok(Op::Core(tag.into()))
}
pub fn link(modules: &Map<String, Vec<u8>>, manifest: &[u8]) -> Result<Program> {
    let root = compact::parse(manifest)?;
    let m = root.fields(&["format", "main", "modules", "signatures"])?;
    ensure(m["format"].string()? == "rivo.systems/1", "format")?;
    let main = id(&m["main"])?;
    let mut sigs = Map::new();
    let mut previous = "";
    for r in m["signatures"].array()? {
        let [name, i, o] = row(r)?;
        let n = id(name)?;
        ensure(previous < n, "signature-order")?;
        previous = n;
        sigs.insert(n.to_string(), (types(i)?, types(o)?));
    }
    let mut names = Set::new();
    limit(m["modules"].array()?.len() <= 64)?;
    let mut files = Set::new();
    let mut values = vec![];
    for r in m["modules"].array()? {
        let [name, file, h] = row(r)?;
        let n = id(name)?;
        let filename = file.string()?;
        ensure(
            names.insert(n) && files.insert(filename.to_ascii_lowercase()),
            "collision",
        )?;
        let bytes = modules
            .get(filename)
            .ok_or_else(|| invalid("file", "missing module"))?;
        ensure(hash(bytes) == h.string()?, "module-digest")?;
        let value = compact::read(bytes, b"!s1 ")?;
        let obj = value.fields(&["name", "entry", "decls"])?;
        ensure(id(&obj["name"])? == n, "module")?;
        values.push(value);
    }
    ensure(
        names.contains(main) && modules.len() == names.len(),
        "closure",
    )?;
    let mut functions = Vec::new();
    let mut imports = Map::new();
    let mut entries = Map::new();
    let mut count = 0;
    let mut derived = Map::new();
    for v in &values {
        let m = v.fields(&["name", "entry", "decls"])?;
        let module = id(&m["name"])?;
        let mut local = Set::new();
        let mut defined = Set::new();
        let mut refs = vec![];
        for decl in m["decls"].array()? {
            let d = decl.array()?;
            ensure(d.len() >= 2, "decl")?;
            let name = id(&d[1])?;
            ensure(local.insert(name), "duplicate-name")?;
            match d[0].string()? {
                "fn" => {
                    let [_, _, i, o, c, b] = row(decl)?;
                    let sig = (types(i)?, types(o)?);
                    let contract = id(c)?;
                    if let Some(old) = derived.insert(contract.to_string(), sig.clone()) {
                        ensure(old == sig, "contract")?
                    }
                    let body = b.array()?;
                    ensure(!body.is_empty(), "body")?;
                    let mut blocks = Blocks::new();
                    let pc = count;
                    for block in body {
                        let [label, params, steps, _] = row(block)?;
                        let ts = bindings(params, &mut Vars::new())?;
                        if count == pc {
                            ensure(ts == sig.0, "entry-types")?
                        }
                        ensure(
                            blocks.insert(id(label)?.into(), (count, ts)).is_none(),
                            "duplicate-block",
                        )?;
                        count += steps.array()?.len() + 1;
                        limit(count <= 16384)?;
                    }
                    defined.insert(name);
                    functions.push(Func {
                        module: module.into(),
                        name: name.into(),
                        contract: contract.into(),
                        sig,
                        blocks,
                        body,
                        pc,
                    });
                }
                "import" => {
                    let [_, _, kind, c] = row(decl)?;
                    if kind.string()? != "procedure" {
                        return Err(unresolved("service", "nonprocedure import"));
                    }
                    limit(refs.len() < 256)?;
                    refs.push((name, id(c)?));
                }
                _ => return Err(unresolved("declaration", "outside scalar service model")),
            }
        }
        let entry = id(&m["entry"])?;
        ensure(defined.contains(entry), "entry")?;
        entries.insert(module, entry);
        imports.insert(module, refs);
    }
    ensure(derived == sigs, "signatures")?;
    let order: Map<_, _> = m["modules"]
        .array()?
        .iter()
        .enumerate()
        .map(|(i, r)| Ok((id(&row::<3>(r)?[0])?, i)))
        .collect::<Result<_>>()?;
    let mut links = Map::new();
    for (module, refs) in imports {
        let mut calls: Map<_, _> = functions
            .iter()
            .filter(|f| f.module == module)
            .map(|f| (f.name.clone(), f))
            .collect();
        for (n, c) in refs {
            let mut found = functions.iter().filter(|f| f.name == n && f.contract == c);
            let target = found
                .next()
                .ok_or_else(|| invalid("missing", "unbound import"))?;
            ensure(
                found.next().is_none() && order[target.module.as_str()] < order[module],
                "link",
            )?;
            calls.insert(n.to_string(), target);
        }
        links.insert(module, calls);
    }
    let mut reached = Set::new();
    let mut pending = vec![main];
    while let Some(module) = pending.pop() {
        if reached.insert(module) {
            for target in links[module].values() {
                if target.module != module {
                    pending.push(target.module.as_str());
                }
            }
        }
    }
    ensure(reached.len() == values.len(), "module-surplus")?;
    let start = links[main][entries[main]];
    let mut code = Vec::with_capacity(count);
    for f in &functions {
        let mut sites = Set::new();
        for b in f.body {
            let [_, params, steps, term] = row(b)?;
            let mut env = Vars::new();
            bindings(params, &mut env)?;
            let mut make_site = |v: &V| -> Result<Site> {
                let name = id(v)?.to_string();
                ensure(sites.insert(name.clone()), "duplicate-site")?;
                if f.module == "host"
                    && f.name == "host"
                    && matches!(name.as_str(), "entry" | "fuel")
                {
                    return Err(unresolved(
                        "wrapper-site",
                        "source collides with reserved monitor site",
                    ));
                }
                Ok([f.module.clone(), f.name.clone(), name])
            };
            for s in steps.array()? {
                let [label, defs, q, values] = row(s)?;
                let a = args(values, &env)?;
                let dest = env.len();
                let out = bindings(defs, &mut env)?;
                let op = operation(q, &a, &out, &links[f.module.as_str()])?;
                code.push(Node {
                    site: make_site(label)?,
                    op,
                    args: a,
                    out,
                    dest,
                });
            }
            let t = term.array()?;
            ensure(t.len() >= 2, "term")?;
            let (op, args) = match t[1].string()? {
                "go" => {
                    let [_, _, e] = row(term)?;
                    (Op::Go(edge(e, &env, &f.blocks)?), vec![])
                }
                "if" => {
                    let [_, _, c, a, b] = row(term)?;
                    let test = arg(c, &env)?;
                    ensure(test.ty() == Bool, "condition")?;
                    (
                        Op::If(edge(a, &env, &f.blocks)?, edge(b, &env, &f.blocks)?),
                        vec![test],
                    )
                }
                "ret" => {
                    let [_, _, r] = row(term)?;
                    let a = args(r, &env)?;
                    ensure(shape(&a) == f.sig.1, "return")?;
                    (Op::Ret, a)
                }
                _ => return Err(unresolved("term", "unsupported transfer")),
            };
            code.push(Node {
                site: make_site(&t[0])?,
                op,
                args,
                out: vec![],
                dest: 0,
            });
        }
    }
    Ok(Program {
        code,
        entry: start.pc,
        inputs: start.sig.0.clone(),
        outputs: start.sig.1.clone(),
    })
}
