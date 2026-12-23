//! Trame integer compute profile. Each specialized entry has its own closed
//! SPIR-V module. Buffer arguments become descriptor identities, never pointers
//! supplied by the program or dynamic descriptor indices.
use super::{Result, list, number};
use crate::binary::{Instructions, string};
use spirv::{BuiltIn, Decoration as Dec, Op, StorageClass as Class};
use std::collections::{BTreeMap as Map, BTreeSet as Set};
use trame_compact::Value;
pub mod audit;
mod binary;
mod expr;
mod flow;
use binary::*;

#[derive(Clone, Debug)]
pub struct Storage {
    pub name: String,
    pub words: u32,
    pub writable: bool,
}
#[derive(Clone, Debug)]
pub struct Launch {
    pub name: String,
    pub max: [u32; 3],
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub local: [u32; 3],
    pub shared_words: u32,
    pub iterations: u32,
    pub reads: Vec<String>,
    pub writes: Vec<String>,
    /// A direct dispatch of exactly one invocation. Only this scope can
    /// produce private indirect arguments.
    pub single: bool,
}
#[derive(Debug)]
pub struct Module {
    pub words: Vec<u32>,
    pub int64: bool,
    pub producers: Set<String>,
}
impl Module {
    pub fn bytes(&self) -> Vec<u8> {
        self.words.iter().flat_map(|x| x.to_le_bytes()).collect()
    }
}
/// Surface compiler supplies dynamic draw descriptions after checking the
/// graphics interface. Private argument rows cannot be addressed as arrays.
#[derive(Clone, Debug)]
pub struct Draw {
    pub pass: u32,
    pub slot: usize,
    pub index: u32,
    pub vertices: u32,
    pub limit: u32,
}
#[derive(Clone, Debug)]
pub struct Layout {
    pub storage: Vec<Storage>,
    pub launches: Vec<Launch>,
    pub passes: u32,
}
impl Layout {
    pub fn draw_base(&self) -> u32 {
        self.launches.len() as u32 * 3
    }
    /// Reserve the whole command ABI so the fault word and SPIR-V block
    /// size stay fixed when an unrelated dispatch or draw is added. Only
    /// declared commands are accessible. The final word is the fault mask.
    pub fn private_words(&self) -> u32 {
        3 * Self::MAX_LAUNCHES as u32 + 4 * Self::MAX_PASSES + 1
    }
    const MAX_LAUNCHES: usize = 256;
    const MAX_PASSES: u32 = 32;
    fn check(&self) -> Result<()> {
        if self.storage.is_empty()
            || self.storage.len() > 31
            || self.launches.len() > Self::MAX_LAUNCHES
            || self.passes > Self::MAX_PASSES
        {
            return Err("compute graph resource limit".into());
        }
        let mut names = Set::new();
        let mut total = 0u64;
        for s in &self.storage {
            ident(&s.name)?;
            if s.name == "shared" || !names.insert(&s.name) || !(1..=268435456).contains(&s.words) {
                return Err(format!("invalid or duplicate storage {}", s.name));
            }
            total += u64::from(s.words);
        }
        if total > 536870912 {
            return Err("compute allocation limit".into());
        }
        for l in &self.launches {
            ident(&l.name)?;
            if !names.insert(&l.name)
                || l.max.contains(&0)
                || l.max.iter().any(|&n| n > i32::MAX as u32)
            {
                return Err(format!("invalid indirect bound {}", l.name));
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Ty {
    Word,
    Flag,
    Unit,
    View,
    Buf,
}
impl Ty {
    fn parse(t: &str) -> Result<Self> {
        Ok(match t {
            "i32" => Self::Word,
            "bool" => Self::Flag,
            "void" => Self::Unit,
            "view" => Self::View,
            "buf" => Self::Buf,
            _ => return Err(format!("invalid compute type {t}")),
        })
    }
    fn scalar(self) -> bool {
        matches!(self, Self::Word | Self::Flag)
    }
    fn id(self) -> u32 {
        match self {
            Self::Word => I32,
            Self::Flag => BOOL,
            Self::Unit => VOID,
            _ => unreachable!(),
        }
    }
}
#[derive(Clone, Copy, Debug)]
struct Term {
    ty: Ty,
    id: u32,
}
fn word(id: u32) -> Term {
    Term { ty: Ty::Word, id }
}
fn flag(id: u32) -> Term {
    Term { ty: Ty::Flag, id }
}
const VOID_TERM: Term = Term {
    ty: Ty::Unit,
    id: 0,
};
impl Term {
    fn expect(self, t: Ty) -> Result<u32> {
        if self.ty == t || (t == Ty::View && self.ty == Ty::Buf) {
            Ok(self.id)
        } else {
            Err(format!("expected {t:?}, found {:?}", self.ty))
        }
    }
}

fn ident(n: &str) -> Result<&str> {
    if n.is_empty()
        || n.len() > 64
        || !n
            .bytes()
            .enumerate()
            .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || i > 0 && c.is_ascii_digit())
    {
        return Err(format!(
            "invalid compute name {:?}",
            n.chars().take(64).collect::<String>()
        ));
    }
    Ok(n)
}
fn name(v: &Value) -> Result<&str> {
    ident(v.as_str().ok_or("expected compute name")?)
}
fn hex(v: &Value) -> Result<u32> {
    let v = v.as_str().ok_or("hex literal")?;
    if v.is_empty() || v.len() > 8 || !v.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("bad hex literal".into());
    }
    u32::from_str_radix(v, 16).map_err(|e| e.to_string())
}
fn positive(v: &Value) -> Result<u32> {
    let n = number(v)?;
    if n > i32::MAX as u32 {
        return Err("i32 literal overflow".into());
    }
    Ok(n)
}
struct Function {
    name: String,
    params: Vec<(String, Ty)>,
    result: Ty,
    body: Vec<Value>,
    compute: bool,
}
#[derive(Default)]
pub struct Program {
    constants: Map<String, Value>,
    functions: Vec<Function>,
    indices: Map<String, usize>,
    imports: Set<String>,
    bytes: usize,
}
impl Program {
    /// Resolve symbolic graph operands in the same immutable namespace as
    /// compute code. This also includes constants supplied by the linker.
    pub fn constants(&self) -> &Map<String, Value> {
        &self.constants
    }
    pub fn define(&mut self, n: &str, v: Value) -> Result<()> {
        ident(n)?;
        if self.constants.insert(n.into(), v).is_some() {
            return Err(format!("duplicate constant {n}"));
        }
        Ok(())
    }
    /// Kernel helpers retain their original explicit buffer parameters. Only
    /// c2 modules can declare a compute entry or use device operations.
    pub fn import(&mut self, id: &str, bytes: &[u8]) -> Result<()> {
        let c = bytes.starts_with(b"!c2 ");
        self.bytes = self.bytes.checked_add(bytes.len()).ok_or("module size")?;
        if self.bytes > trame_compact::LIMIT
            || self.imports.len() >= 64
            || !self.imports.insert(ident(id)?.to_ascii_lowercase())
        {
            return Err("duplicate or oversized compute program".into());
        }
        let v = trame_source::parse(bytes, if c { b'c' } else { b'k' })?;
        let fields = v.as_object().ok_or("module record")?;
        if fields.len() != if c { 3 } else { 4 }
            || !["const", "name", "decls"]
                .iter()
                .all(|k| fields.contains_key(*k))
            || name(&v["name"])? != id
            || !c && !fields.contains_key("entry")
        {
            return Err(format!("invalid module {id}"));
        }
        for (n, x) in v["const"].as_object().ok_or("constants")? {
            self.define(n, x.clone())?
        }
        let start = self.functions.len();
        for row in list(&v["decls"])? {
            let [tag, n, params, ret, body] = list(row)? else {
                return Err("function declaration".into());
            };
            let n = name(n)?;
            let (pairs, rest) = list(params)?.as_chunks::<2>();
            let result = Ty::parse(name(ret)?)?;
            if name(tag)? != "fn"
                || !rest.is_empty()
                || pairs.len() > 64
                || matches!(result, Ty::View | Ty::Buf)
                || self.functions.len() >= 1024
                || self
                    .indices
                    .insert(n.into(), self.functions.len())
                    .is_some()
            {
                return Err(format!("invalid or duplicate function {n}"));
            }
            let mut seen = Set::new();
            let mut params = vec![];
            for [key, t] in pairs {
                let key = name(key)?;
                let ty = Ty::parse(name(t)?)?;
                if !seen.insert(key) || ty == Ty::Unit {
                    return Err(format!("invalid parameter {n}.{key}"));
                }
                params.push((key.into(), ty));
            }
            self.functions.push(Function {
                name: n.into(),
                params,
                result,
                body: list(body)?.to_vec(),
                compute: c,
            });
        }
        if !c
            && self
                .indices
                .get(name(&v["entry"])?)
                .is_none_or(|&i| i < start)
        {
            return Err("missing kernel entry".into());
        }
        Ok(())
    }
    pub fn compile(&self, layout: &Layout, e: &Entry) -> Result<Module> {
        layout.check()?;
        let index = *self
            .indices
            .get(ident(&e.name)?)
            .ok_or_else(|| format!("unknown entry {}", e.name))?;
        let f = &self.functions[index];
        if !f.compute
            || f.result != Ty::Unit
            || !f.params.is_empty()
            || e.shared_words > 16384
            || !(1..=16777216).contains(&e.iterations)
            || e.local.iter().any(|n| !(1..=1024).contains(n))
            || e.local.iter().product::<u32>() > 1024
            || e.single && e.local != [1; 3]
        {
            return Err(format!("invalid entry or local size {}", e.name));
        }
        let mut b = Builder::new(self, layout, e)?;
        let main = b.request(index, vec![])?;
        while let Some((i, slots, id)) = b.pending.pop() {
            let func = &self.functions[i];
            b.function(i, func, &slots, id, id == main)
                .map_err(|err| format!("{}: {err}", func.name))?;
        }
        b.finish(main)
    }
    pub fn draws(&self, layout: &Layout, draws: &[Draw]) -> Result<Module> {
        layout.check()?;
        let mut names = Set::new();
        let mut passes = Set::new();
        for d in draws {
            let s = layout.storage.get(d.slot).ok_or("dynamic draw slot")?;
            if d.index >= s.words
                || d.pass >= layout.passes
                || !(1..=65536).contains(&d.limit)
                || !(3..=65535).contains(&d.vertices)
                || !d.vertices.is_multiple_of(3)
                || !passes.insert(d.pass)
            {
                return Err("dynamic draw outside interface".into());
            }
            names.insert(s.name.clone());
        }
        let e = Entry {
            name: "TrameDraw".into(),
            local: [1; 3],
            shared_words: 0,
            iterations: 1,
            reads: names.into_iter().collect(),
            writes: vec![],
            single: true,
        };
        let mut b = Builder::new(self, layout, &e)?;
        let main = b.bin.id();
        b.start(main, Ty::Unit, &[])?;
        for d in draws {
            let idx = b.bin.int(d.index);
            let value = b.access(
                "get",
                Term {
                    ty: Ty::View,
                    id: d.slot as u32,
                },
                idx,
                None,
            )?;
            let n = b.bound(value.id, d.limit, 16);
            let offset = layout.draw_base() + 4 * d.pass;
            let v = b.bin.int(d.vertices);
            let zero = b.bin.int(0);
            b.args(offset, &[v, n, zero, zero]);
        }
        b.code.put(Op::Return, &[]);
        b.end();
        b.finish(main)
    }
}
