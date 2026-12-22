//! Validate an expansion by walking its actual control graph with the
//! lexical source interpreter's instructions. No generator state, generated
//! contract, block numbers or static hit list are trusted.
use super::*;
use trame_systems_ir_provisional::{
    Module, Type,
    arithmetic::Int,
    ir::{Block, Contract, Contracts, Decl, Edge, Op as Inst, Term, Value},
};

mod expressions;
mod flow;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Translation {
    pub functions: usize,
    pub blocks: usize,
    pub steps: usize,
    pub decisions: usize,
    pub transfers: usize,
    pub returns: usize,
    pub loads: usize,
    pub stores: usize,
}

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.to_string())
    }
}
fn machine_type(t: Ty) -> Option<Type> {
    match t {
        Ty::Word => Some(Type::integer("i32")),
        Ty::Bool => Some(Type::Bool),
        Ty::Read | Ty::Write => Some(Type::Ptr),
        Ty::Void => None,
    }
}

impl Source {
    /// Independent reader for a standalone structured kernel. Surface
    /// programs also check the uncombined source files through Source::read.
    pub fn kernel(bytes: &[u8]) -> Result<Self> {
        require(bytes.len() <= trame_compact::LIMIT, "kernel source bound")?;
        let root = record(bytes, b"!k2 ")?;
        let mut code = Self {
            module: text(field(&root, "name")?)?.to_owned(),
            entry: text(field(&root, "entry")?)?.to_owned(),
            ..Self::default()
        };
        let constants = field(&root, "const")?
            .as_object()
            .ok_or("kernel constants")?;
        code.read_constants(constants)?;
        for form in list(field(&root, "decls")?)? {
            code.declare(form)?;
        }
        require(code.names.contains_key(&code.entry), "kernel entry")?;
        Ok(code)
    }

    /// Check every formal parameter, local use, operator, outgoing argument,
    /// call and terminal. Decode the actual bytes and rebuild the type table
    /// from the source signatures before following any edge.
    pub fn check_expansion(&self, encoded: &[u8]) -> Result<Translation> {
        let module = Module::decode(encoded).map_err(|e| e.to_string())?;
        require(
            module.name == self.module && module.entry == self.entry,
            "module identity or entry",
        )?;
        require(
            module.decls.len() == self.functions.len(),
            "declaration count",
        )?;
        let mut contracts = Contracts::new();
        for (f, item) in self.functions.iter().zip(&module.decls) {
            let Decl::Function(actual) = item else {
                return Err("non-kernel declaration".into());
            };
            let key = format!("{}_contract", f.name);
            require(
                f.name == actual.name && key == actual.contract,
                "procedure or contract identity",
            )?;
            let signature = Contract {
                inputs: f.args.iter().copied().filter_map(machine_type).collect(),
                outputs: machine_type(f.ret).into_iter().collect(),
                ..Contract::default()
            };
            require(
                actual.inputs == signature.inputs && actual.outputs == signature.outputs,
                "procedure signature",
            )?;
            contracts.insert(key, signature);
        }
        module.validate(&contracts).map_err(|e| e.to_string())?;
        let mut total = Translation::default();
        for (f, item) in self.functions.iter().zip(&module.decls) {
            let Decl::Function(actual) = item else {
                return Err("procedure required".into());
            };
            let mut graph = Graph {
                source: self,
                blocks: BTreeMap::new(),
                seen: BTreeSet::new(),
            };
            for b in &actual.blocks {
                require(
                    graph.blocks.insert(b.name.as_str(), b).is_none(),
                    "repeated block",
                )?;
                total.steps += b.steps.len();
                for s in &b.steps {
                    match s.op {
                        Inst::Load(_) => total.loads += 1,
                        Inst::Store(_) => total.stores += 1,
                        _ => (),
                    }
                }
                match &b.term {
                    Term::Go(_) => total.transfers += 1,
                    Term::If(..) => {
                        total.decisions += 1;
                        total.transfers += 2;
                    }
                    Term::Ret(_) => total.returns += 1,
                    _ => return Err("non-kernel terminator".into()),
                }
            }
            let entry = actual.blocks.first().ok_or("missing entry")?;
            graph
                .check(f, entry)
                .map_err(|e| format!("{}: {e}", f.name))?;
            require(
                graph.seen.len() == actual.blocks.len(),
                "unmatched executable block",
            )?;
            total.functions += 1;
            total.blocks += actual.blocks.len();
        }
        Ok(total)
    }
}

/// Lexical slots use declaration order. Edge tuples use source-name order
/// and carry the captured high bound of each enclosing counted loop.
#[derive(Clone, Default)]
struct Env {
    keys: Vec<String>,
    values: BTreeMap<String, Value>,
}
impl Env {
    fn declare(&mut self, name: &str, v: Value) -> Result<()> {
        require(
            self.values.insert(name.to_string(), v).is_none(),
            "local collision",
        )?;
        self.keys.push(name.to_string());
        Ok(())
    }
    fn get(&self, slot: usize) -> Result<Value> {
        let key = self.keys.get(slot).ok_or("unknown lexical slot")?;
        self.values
            .get(key)
            .cloned()
            .ok_or("missing lexical value".into())
    }
    fn assign(&mut self, slot: usize, v: Value) -> Result<()> {
        let key = self.keys.get(slot).ok_or("unknown destination slot")?;
        *self
            .values
            .get_mut(key)
            .ok_or("missing lexical destination")? = v;
        Ok(())
    }
    fn truncate(&mut self, size: usize) {
        for name in self.keys.drain(size..) {
            self.values.remove(&name);
        }
    }
    fn supplies(&self, edge: &Edge) -> Result<()> {
        if !self.values.values().eq(edge.args.iter()) {
            return Err(format!("wrong arguments to {}", edge.target));
        }
        Ok(())
    }
}

struct Cursor<'a> {
    block: &'a Block,
    pos: usize,
    vars: Env,
}
struct Graph<'a> {
    source: &'a Source,
    blocks: BTreeMap<&'a str, &'a Block>,
    seen: BTreeSet<&'a str>,
}
