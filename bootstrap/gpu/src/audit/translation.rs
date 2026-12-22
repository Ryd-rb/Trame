//! A validating decoder, independent of the emitter. Read the actual binary
//! and original compact source together. A local denotes the exact SSA ID
//! established by the previous steps. Consume every body, wrapper and edge.
//! Premises: well-typed original source, SDK-validated SPIR-V, defined
//! target operations. This is a structural translation check, not execution.
use super::{Class, D, Facts, GLOp, Instruction, Map, Op, Resource, Result, Set, decode};
use trame_compact::Value;
mod control;
mod entry;
mod expressions;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Correspondence {
    pub functions: usize,
    pub entries: usize,
    pub expressions: usize,
    pub decisions: usize,
    pub merges: usize,
    pub body_instructions: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Unit,
    Word,
    Predicate,
    Real(u32),
    Combined,
}
use Kind::{Combined, Predicate, Real, Unit, Word};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ref {
    kind: Kind,
    id: u32,
}
type Locals = Map<String, Ref>;
struct Procedure {
    id: u32,
    result: Kind,
    params: Vec<Kind>,
}

fn require(ok: bool, message: &str) -> Result<()> {
    if ok { Ok(()) } else { Err(message.to_owned()) }
}
fn array(v: &Value) -> Result<&[Value]> {
    v.as_array().map(Vec::as_slice).ok_or("source array".into())
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or("source name".into())
}
fn integer(v: &Value) -> Result<u32> {
    v.as_u64()
        .filter(|x| *x <= i32::MAX as u64)
        .map(|x| x as u32)
        .ok_or("source integer".into())
}
fn annotation(v: &Value) -> Result<Kind> {
    match text(v)? {
        "i32" => Ok(Word),
        "bool" => Ok(Predicate),
        "f32" => Ok(Real(1)),
        "f2" => Ok(Real(2)),
        "f3" => Ok(Real(3)),
        "f4" => Ok(Real(4)),
        _ => Err("source value type".into()),
    }
}

#[derive(Default)]
struct Dictionary {
    kinds: Map<u32, Kind>,
    literals: Map<(Kind, u32), u32>,
    globals: Map<String, (u32, Resource)>,
    functions: Map<String, Procedure>,
    entries: Map<String, (u32, u32, Vec<u32>)>,
    modes: Set<u32>,
}
impl Dictionary {
    fn kind(&self, ty: u32) -> Result<Kind> {
        self.kinds
            .get(&ty)
            .copied()
            .ok_or_else(|| format!("unexpected value type %{ty}"))
    }
    fn literal(&self, kind: Kind, bits: u32) -> Result<Ref> {
        let id = *self
            .literals
            .get(&(kind, bits))
            .ok_or_else(|| format!("unmatched {kind:?} literal {bits:#x}"))?;
        Ok(Ref { kind, id })
    }
    fn scan(&mut self, head: &[Instruction<'_>]) -> Result<()> {
        for &Instruction { op, a } in head {
            let item = match (op, a) {
                (Op::TypeVoid, [id]) => Some((*id, Unit)),
                (Op::TypeInt, [id, 32, 1]) => Some((*id, Word)),
                (Op::TypeBool, [id]) => Some((*id, Predicate)),
                (Op::TypeFloat, [id, 32]) => Some((*id, Real(1))),
                (Op::TypeVector, [id, t, n @ 2..=4]) if self.kind(*t)? == Real(1) => {
                    Some((*id, Real(*n)))
                }
                (Op::TypeSampledImage, [id, _]) => Some((*id, Combined)),
                (Op::Constant, [t, id, bits]) => {
                    let k = self.kind(*t)?;
                    require(
                        self.literals.insert((k, *bits), *id).is_none(),
                        "repeated literal",
                    )?;
                    None
                }
                (Op::ConstantTrue | Op::ConstantFalse, [t, id]) => {
                    require(self.kind(*t)? == Predicate, "mistyped boolean literal")?;
                    let key = (Predicate, u32::from(op == Op::ConstantTrue));
                    require(self.literals.insert(key, *id).is_none(), "repeated boolean")?;
                    None
                }
                (Op::EntryPoint, [model, wrapper, s @ ..]) => {
                    let (name, ports) = super::stages::entry_name(s)?;
                    require(
                        self.entries
                            .insert(name, (*model, *wrapper, ports.to_vec()))
                            .is_none(),
                        "duplicate entry",
                    )?;
                    None
                }
                (Op::ExecutionMode, [wrapper, mode])
                    if *mode == spirv::ExecutionMode::OriginUpperLeft as u32 =>
                {
                    require(self.modes.insert(*wrapper), "duplicate fragment mode")?;
                    None
                }
                (
                    Op::Capability
                    | Op::MemoryModel
                    | Op::ExtInstImport
                    | Op::Decorate
                    | Op::MemberDecorate
                    | Op::TypeImage
                    | Op::TypeArray
                    | Op::TypeStruct
                    | Op::TypePointer
                    | Op::TypeFunction
                    | Op::Variable,
                    _,
                ) => None,
                _ => return Err(format!("unaccounted global {op:?}")),
            };
            if let Some((id, kind)) = item {
                require(self.kinds.insert(id, kind).is_none(), "duplicate type")?;
            }
        }
        Ok(())
    }
}
struct Reader<'a> {
    stream: &'a [Instruction<'a>],
    label: u32,
    dict: Dictionary,
    facts: Facts,
    summary: Correspondence,
    remaining: u32,
    used_ports: Set<u32>,
}
impl<'a> Reader<'a> {
    fn spend(&mut self) -> Result<()> {
        self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or("source verification work limit")?;
        Ok(())
    }
    fn next(&mut self) -> Result<Instruction<'a>> {
        let (&item, tail) = self
            .stream
            .split_first()
            .ok_or("unexpected end of SPIR-V")?;
        self.stream = tail;
        self.summary.body_instructions += 1;
        Ok(item)
    }
    fn need(&mut self, op: Op) -> Result<&'a [u32]> {
        let ins = self.next()?;
        if ins.op != op {
            return Err(format!("expected {op:?}, found {:?}", ins.op));
        }
        Ok(ins.a)
    }
    fn effect(&mut self, op: Op, operands: &[u32]) -> Result<()> {
        let got = self.need(op)?;
        if got != operands {
            return Err(format!(
                "wrong {op:?} operands: {got:?}, expected {operands:?}"
            ));
        }
        Ok(())
    }
    fn value(&mut self, op: Op, k: Kind, operands: &[u32]) -> Result<Ref> {
        let [ty, id, args @ ..] = self.need(op)? else {
            return Err("missing result".into());
        };
        if self.dict.kind(*ty)? != k || args != operands {
            return Err(format!(
                "mistyped or misdirected {op:?} at %{id}: {args:?}, expected {operands:?} -> {k:?}"
            ));
        }
        Ok(Ref { kind: k, id: *id })
    }
    fn call(&mut self, name: &str, values: &[Ref]) -> Result<Ref> {
        let callee = self
            .dict
            .functions
            .get(name)
            .ok_or("unresolved source call")?;
        require(
            callee
                .params
                .iter()
                .copied()
                .eq(values.iter().map(|r| r.kind)),
            "call signature",
        )?;
        let ids = std::iter::once(callee.id)
            .chain(values.iter().map(|r| r.id))
            .collect::<Vec<_>>();
        self.value(Op::FunctionCall, callee.result, &ids)
    }
}

/// Check the emitted operations against the original source without trusting
/// optional emitter metadata or regenerating the binary. In addition, always
/// run spirv-val for type, ID, control-flow and dominance obligations.
pub fn translation(source: &[u8], words: &[u32]) -> Result<Correspondence> {
    require(
        source.len() <= trame_compact::LIMIT,
        "graphics source bound",
    )?;
    let body = source.strip_prefix(b"!g1 ").ok_or("graphics header")?;
    let root = trame_compact::parse(&[b"!1 ", body].concat()).map_err(|e| e.to_string())?;
    let fields = root.as_object().ok_or("graphics source record")?;
    require(
        fields.len() == 4 && fields.get("name").and_then(Value::as_str).is_some(),
        "graphics fields",
    )?;
    let bindings = array(fields.get("bindings").ok_or("no resources")?)?;
    let decls = array(fields.get("decls").ok_or("no functions")?)?;
    let entries = array(fields.get("entries").ok_or("no stages")?)?;
    require(
        bindings.len() <= 16 && decls.len() <= 256 && (1..=16).contains(&entries.len()),
        "graphics inventory bound",
    )?;
    let mut names = Vec::new();
    let mut expected = Vec::new();
    for row in bindings {
        let (key, resource) = match array(row)? {
            [tag, name, len] if text(tag)? == "words" => {
                (text(name)?, Resource::Words(integer(len)?))
            }
            [tag, name] if text(tag)? == "image" => (text(name)?, Resource::Image),
            _ => return Err("source binding".into()),
        };
        names.push(key);
        expected.push(resource);
    }
    // Establish the storage, shift and conversion lemmas for these source
    // extents. Recover the ID for each slot from the serialized declarations.
    super::check_storage(words, &expected)?;
    let instructions = decode(words)?;
    let count = instructions
        .iter()
        .take_while(|i| i.op != Op::Function)
        .count();
    let (head, stream) = instructions.split_at(count);
    let mut facts = Facts::default();
    for &ins in head {
        facts.gather(ins)?;
    }
    facts.descriptors(&expected)?;
    let mut dict = Dictionary::default();
    dict.scan(head)?;
    for (&id, &slot) in &facts.slots {
        let key = names.get(slot).ok_or("missing source descriptor")?;
        require(
            dict.globals
                .insert(key.to_string(), (id, expected[slot]))
                .is_none(),
            "duplicate source descriptor",
        )?;
    }
    let mut reader = Reader {
        stream,
        label: 0,
        dict,
        facts,
        summary: Correspondence::default(),
        remaining: 65536,
        used_ports: Set::new(),
    };
    for (i, d) in decls.iter().enumerate() {
        reader.procedure(array(d)?).map_err(|e| {
            format!(
                "function {} at body step {}: {e}",
                i + 1,
                reader.summary.body_instructions
            )
        })?;
    }
    for e in entries {
        reader.wrapper(array(e)?)?;
    }
    require(
        reader.stream.is_empty() && reader.dict.entries.is_empty() && reader.dict.modes.is_empty(),
        "unaccounted shader code or entry",
    )?;
    for (id, (_, c)) in &reader.facts.vars {
        if *c == Class::Input as u32 || *c == Class::Output as u32 {
            require(
                reader.used_ports.contains(id),
                "unaccounted interface variable",
            )?;
        }
    }
    Ok(reader.summary)
}
