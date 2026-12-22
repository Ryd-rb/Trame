//! Independent of the Trame emitter. Consume every word of the exact
//! proposed code against the full, separately decoded UM-S module. Both
//! branches and never-called functions have the same checks as the entry.
use num_bigint::{BigInt, Sign};
use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use std::fmt::Write;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contracts, Decl, Edge, Op, Term, Value},
};

type Result<T> = std::result::Result<T, String>;
type Ids<'a> = BTreeMap<&'a str, u64>;
fn lookup(ids: &Ids<'_>, name: &str) -> Result<u64> {
    ids.get(name)
        .copied()
        .ok_or_else(|| format!("missing binding {name}"))
}

fn ty(t: &Type) -> Result<u64> {
    match t {
        Type::Bool => Ok(1),
        Type::Ptr => Ok(2),
        Type::Int(i) => {
            let offset = match i.width {
                8 => 0,
                16 => 1,
                32 => 2,
                64 => 3,
                128 => 4,
                _ => return Err("integer width".into()),
            };
            Ok((if i.signed { 8 } else { 3 }) + offset)
        }
        _ => Err("unsupported type".into()),
    }
}
fn opcode(op: &Op, functions: &Ids<'_>) -> Result<u64> {
    match op {
        Op::Simple(op) => Ok(match op.as_str() {
            "add" => 8,
            "sub" => 9,
            "mul" => 10,
            "div" => 11,
            "rem" => 12,
            "addw" => 13,
            "subw" => 14,
            "mulw" => 15,
            "shl" => 16,
            "lsr" => 17,
            "asr" => 18,
            "and" => 19,
            "inv" => 20,
            "xor" => 21,
            "or" => 22,
            "lt" => 23,
            "eq" => 24,
            "le" => 25,
            "select" => 26,
            "off" => 27,
            "pos" => 28,
            _ => return Err(format!("unsupported operation {op}")),
        }),
        Op::Cast(i) => Ok(29 | (ty(&Type::Int(*i))? << 8)),
        Op::Bits(i) => Ok(30 | (ty(&Type::Int(*i))? << 8)),
        Op::Load(t) => Ok(31 | (ty(t)? << 8)),
        Op::Store(t) => Ok(32 | (ty(t)? << 8)),
        Op::Call(name) => Ok(33 | (lookup(functions, name)? << 8)),
        _ => Err("unsupported operation".into()),
    }
}

struct Cursor<'a> {
    offset: usize,
    bytes: &'a [u8],
}
impl Cursor<'_> {
    fn take(&mut self, expected: u64) -> Result<()> {
        let at = self.offset;
        let raw = self
            .bytes
            .get(at..at + 8)
            .ok_or_else(|| format!("truncated word {}", at / 8))?;
        let actual = u64::from_le_bytes(raw.try_into().unwrap());
        if actual != expected {
            return Err(format!(
                "word {} expected {expected} received {actual}",
                at / 8
            ));
        }
        self.offset += 8;
        Ok(())
    }
    fn types<'a>(&mut self, types: impl Iterator<Item = &'a Type>) -> Result<()> {
        for t in types {
            self.take(ty(t)?)?
        }
        self.take(0)
    }
    fn value(&mut self, v: &Value, locals: &Ids<'_>) -> Result<()> {
        match v {
            Value::Local(name) => self.take(16 + lookup(locals, name)?),
            Value::Bool(v) => {
                self.take(1)?;
                self.take(u64::from(*v))
            }
            Value::Int(i, n) => {
                self.take(ty(&Type::Int(*i))?)?;
                let bits = if n.sign() == Sign::Minus {
                    ((BigInt::from(1u8) << 128usize) + n).to_u128()
                } else {
                    n.to_u128()
                }
                .ok_or("integer outside 128 bits")?;
                self.take(bits as u64)?;
                if i.width == 128 {
                    self.take((bits >> 64) as u64)?
                }
                Ok(())
            }
        }
    }
    fn values(&mut self, vs: &[Value], locals: &Ids<'_>) -> Result<()> {
        for v in vs {
            self.value(v, locals)?
        }
        self.take(0)
    }
    fn edge(&mut self, e: &Edge, blocks: &Ids<'_>, locals: &Ids<'_>) -> Result<()> {
        self.take(lookup(blocks, &e.target)?)?;
        self.values(&e.args, locals)
    }
}
pub fn verify(m: &Module, signatures: &Contracts, raw: &[u8]) -> Result<String> {
    m.validate(signatures).map_err(|e| e.to_string())?;
    let mut names = Ids::new();
    for (i, d) in m.decls.iter().enumerate() {
        let Decl::Function(f) = d else {
            return Err("open declaration".into());
        };
        names.insert(&f.name, i as u64);
    }
    let mut c = Cursor {
        offset: 0,
        bytes: raw,
    };
    c.take(u64::from_le_bytes(*b"TCODE01\0"))?;
    c.take(lookup(&names, &m.entry)?)?;
    let mut next = 0u64;
    let mut symbols = String::new();
    for (index, d) in m.decls.iter().enumerate() {
        let Decl::Function(f) = d else { unreachable!() };
        c.take(1 | (index as u64) << 8)?;
        c.types(f.inputs.iter())?;
        c.types(f.outputs.iter())?;
        writeln!(symbols, "F\t{}", f.name).unwrap();
        let mut blocks = Ids::new();
        for b in &f.blocks {
            blocks.insert(&b.name, next);
            next += 1;
        }
        for b in &f.blocks {
            writeln!(symbols, "B\t{}", b.name).unwrap();
            c.take(2 | (lookup(&blocks, &b.name)? << 8))?;
            c.types(b.params.iter().map(|(_, t)| t))?;
            let mut env = Ids::new();
            for (name, _) in &b.params {
                env.insert(name, env.len() as u64);
            }
            for s in &b.steps {
                writeln!(symbols, "S\t{}\t{}", c.offset / 8, s.site).unwrap();
                c.take(opcode(&s.op, &names)?)?;
                c.types(s.out.iter().map(|(_, t)| t))?;
                c.values(&s.args, &env)?;
                for (name, _) in &s.out {
                    env.insert(name, env.len() as u64);
                }
            }
            writeln!(symbols, "S\t{}\t{}", c.offset / 8, b.site).unwrap();
            match &b.term {
                Term::Ret(values) => {
                    c.take(3)?;
                    c.values(values, &env)?
                }
                Term::Go(edge) => {
                    c.take(4)?;
                    c.edge(edge, &blocks, &env)?
                }
                Term::If(test, yes, no) => {
                    c.take(5)?;
                    c.value(test, &env)?;
                    c.edge(yes, &blocks, &env)?;
                    c.edge(no, &blocks, &env)?;
                }
                Term::TryAlloc(..) => return Err("allocator".into()),
            }
        }
    }
    c.take(0)?;
    if c.offset != raw.len() {
        return Err(format!("trailing byte {}", c.offset));
    }
    Ok(symbols)
}
