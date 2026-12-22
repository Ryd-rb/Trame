//! Trame graphics development profile. Parse typed compact expressions and
//! write SPIR-V 1.3 instructions directly. No embedded shader source or FFI.
#![forbid(unsafe_code)]
use spirv::{BuiltIn as Built, Decoration as Dec, Op, StorageClass as Class};
use std::collections::{BTreeMap as Map, BTreeSet};
use trame_compact::Value;
pub mod audit;
mod binary;
mod expr;
mod flow;
use binary::*;

pub type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Stage {
    Vertex,
    Fragment,
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub kind: Stage,
    /// Binding names reachable through any call path of this entry.
    pub reads: BTreeSet<String>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resource {
    Words(u32),
    Image,
}
#[derive(Clone, Debug)]
pub struct Binding {
    pub name: String,
    pub resource: Resource,
}
pub struct Module {
    pub name: String,
    pub words: Vec<u32>,
    pub bindings: Vec<Binding>,
    pub entries: Vec<Entry>,
}
impl Module {
    pub fn bytes(&self) -> Vec<u8> {
        self.words.iter().flat_map(|x| x.to_le_bytes()).collect()
    }
}

fn list(v: &Value) -> Result<&[Value]> {
    v.as_array()
        .map(Vec::as_slice)
        .ok_or("expected list".into())
}
fn number(v: &Value) -> Result<u32> {
    v.as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("expected nonnegative integer".into())
}
fn identifier(s: &str) -> Result<&str> {
    if s.is_empty()
        || s.len() > 64
        || !s
            .bytes()
            .enumerate()
            .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
        || (s.starts_with('f') && s[1..].parse::<f32>().is_ok())
    {
        Err("invalid or reserved name".into())
    } else {
        Ok(s)
    }
}
fn name(v: &Value) -> Result<&str> {
    identifier(v.as_str().ok_or("expected identifier")?)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ty {
    Void,
    Bool,
    Int,
    Float,
    V2,
    V3,
    V4,
    Sampled,
}
impl Ty {
    fn parse(v: &Value) -> Result<Ty> {
        Ok(match v.as_str() {
            Some("bool") => Self::Bool,
            Some("i32") => Self::Int,
            Some("f32") => Self::Float,
            Some("f2") => Self::V2,
            Some("f3") => Self::V3,
            Some("f4") => Self::V4,
            _ => return Err("unknown graphics type".into()),
        })
    }
    fn lanes(self) -> usize {
        match self {
            Self::Float => 1,
            Self::V2 => 2,
            Self::V3 => 3,
            Self::V4 => 4,
            _ => 0,
        }
    }
    fn vector(len: usize) -> Result<Self> {
        match len {
            1 => Ok(Self::Float),
            2 => Ok(Self::V2),
            3 => Ok(Self::V3),
            4 => Ok(Self::V4),
            _ => Err("invalid vector".into()),
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Term {
    id: u32,
    ty: Ty,
}
impl Term {
    fn expect(self, ty: Ty) -> Result<Self> {
        if self.ty == ty {
            Ok(self)
        } else {
            Err(format!("expected {ty:?}, got {:?}", self.ty))
        }
    }
}
type Scope = Map<String, Term>;
struct Function {
    id: u32,
    params: Vec<Ty>,
    result: Ty,
    depth: u32,
    reads: BTreeSet<String>,
}
struct Program {
    bin: Binary,
    reads: BTreeSet<String>,
    bindings: Map<String, (Resource, u32)>,
    functions: Map<String, Function>,
    depth: u32,
    result: Ty,
    steps: u32,
    label: u32,
}
impl Program {
    fn instruction(&mut self, ty: Ty, op: Op, args: &[u32]) -> Term {
        let id = self.bin.id();
        let t = self.bin.ty(ty);
        self.bin.code.put(op, &[&[t, id][..], args].concat());
        Term { id, ty }
    }
    fn mark(&mut self, id: u32) {
        self.bin.code.put(Op::Label, &[id]);
        self.label = id;
    }
    fn spend(&mut self) -> Result<()> {
        if self.steps >= 65536 || self.bin.next >= 500000 {
            return Err("graphics expansion limit".into());
        }
        self.steps += 1;
        Ok(())
    }
}

pub fn compile(source: &[u8]) -> Result<Module> {
    if source.len() > trame_compact::LIMIT {
        return Err("graphics source size".into());
    }
    let body = source.strip_prefix(b"!g1 ").ok_or("expected !g1 header")?;
    let root = trame_compact::parse(&[b"!1 ", body].concat()).map_err(|e| e.to_string())?;
    let record = root.as_object().ok_or("expected graphics record")?;
    if record.len() != 4
        || !["name", "bindings", "decls", "entries"]
            .iter()
            .all(|n| record.contains_key(*n))
    {
        return Err("expected exactly name, bindings, decls and entries".into());
    }
    let mut p = Program {
        bin: Binary::new(),
        reads: BTreeSet::new(),
        bindings: Map::new(),
        functions: Map::new(),
        depth: 1,
        result: Ty::Void,
        steps: 0,
        label: 0,
    };
    let mut bindings = Vec::new();
    for row in list(&record["bindings"])? {
        let (n, resource) = match list(row)? {
            [kind, n, count] if kind.as_str() == Some("words") => {
                let size = number(count)?;
                if !(1..=16_777_216).contains(&size) {
                    return Err("word buffer extent".into());
                }
                (name(n)?, Resource::Words(size))
            }
            [kind, n] if kind.as_str() == Some("image") => (name(n)?, Resource::Image),
            _ => return Err("expected words or image binding".into()),
        };
        if bindings.len() >= 16 || p.bindings.contains_key(n) {
            return Err(format!("invalid binding {n}"));
        }
        let global = p.bin.binding(bindings.len() as u32, resource);
        p.bindings.insert(n.to_owned(), (resource, global));
        bindings.push(Binding {
            name: n.into(),
            resource,
        });
    }
    let decls = list(&record["decls"])?;
    if decls.len() > 256 {
        return Err("too many GPU functions".into());
    }
    for d in decls {
        p.function(list(d)?)?;
    }
    let mut entries = Vec::new();
    let mut exported = BTreeSet::new();
    for row in list(&record["entries"])? {
        let [kind, n] = list(row)? else {
            return Err("bad shader entry".into());
        };
        let n = name(n)?;
        if !exported.insert(n) || entries.len() >= 16 {
            return Err(format!("invalid entry {n}"));
        }
        let kind = match kind.as_str() {
            Some("vertex") => Stage::Vertex,
            Some("fragment") => Stage::Fragment,
            _ => return Err("unknown shader stage".into()),
        };
        p.stage(n, kind)?;
        entries.push(Entry {
            name: n.into(),
            kind,
            reads: p.functions[n].reads.clone(),
        });
    }
    if entries.is_empty() {
        return Err("missing graphics entry".into());
    }
    let words = p.bin.finish();
    audit::check_module(&words, &bindings, &entries)?;
    audit::translation(source, &words).map_err(|e| format!("shader translation: {e}"))?;
    Ok(Module {
        name: name(&record["name"])?.into(),
        words,
        bindings,
        entries,
    })
}
