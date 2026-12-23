//! An evaluator for original !k2 source. It uses no expansion, UM-S
//! instructions, native templates or generated function table. The compact
//! reader is shared. Scope and control flow are interpreted lexically.
use super::{Report, Result, Spec};
use std::collections::{BTreeMap, BTreeSet};

mod correspondence;
mod inventory;
mod read;
mod run;
pub use correspondence::Translation;

type Memory = [Vec<[u8; 4]>];
type Scope = BTreeMap<String, (usize, Ty, bool)>;
type Expression = Vec<Token>;
type Body = Vec<Statement>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ty {
    Word,
    Bool,
    Read,
    Write,
    Void,
}
impl Ty {
    fn parse(v: &Spec) -> Result<Self> {
        Ok(match text(v)? {
            "i32" => Self::Word,
            "bool" => Self::Bool,
            "void" => Self::Void,
            "view" => Self::Read,
            "buf" => Self::Write,
            _ => return Err("unrecognized value type".into()),
        })
    }
    fn scalar(self) -> bool {
        matches!(self, Self::Word | Self::Bool)
    }
    fn accepts(self, arg: Self) -> bool {
        self == arg || (self == Self::Read && arg == Self::Write)
    }
}
#[derive(Clone, Copy)]
enum Token {
    Read(usize),
    Push(i32, Ty),
    Invoke(usize),
    Apply(Op, usize),
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Neg,
    Abs,
    Min,
    Max,
    ProductDiv,
    AddMod,
    SubMod,
    MulMod,
    Mask,
    And,
    Or,
    Xor,
    Not,
    Complement,
    Left,
    Right,
    SignedRight,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    Pick,
    Get,
    Put,
}
enum Statement {
    Let(String, Expression),
    Set(usize, Expression),
    Eval(Expression),
    Return(Expression),
    If(usize, Expression, Body, Body, bool),
    While(usize, Expression, Body),
    For(usize, String, Expression, Expression, Body),
}
struct Function {
    name: String,
    params: Vec<String>,
    args: Vec<Ty>,
    ret: Ty,
    body: Body,
    depth: usize,
}
#[derive(Default)]
pub struct Source {
    module: String,
    entry: String,
    names: BTreeMap<String, usize>,
    functions: Vec<Function>,
    constants: BTreeMap<String, (i32, Ty)>,
    sites: Vec<String>,
    blocks: Vec<(Ty, usize)>,
    slots: BTreeMap<String, usize>,
    state: Vec<usize>,
    actions: BTreeMap<String, Vec<Command>>,
    predicates: Vec<(String, Vec<u32>)>,
}
enum Command {
    Call(usize, Vec<i32>),
    Test(usize, usize, usize, Action),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Done(i32),
    Idle,
    Quit,
    Present,
}
#[derive(Clone, Debug)]
pub struct Observations {
    pub steps: u64,
    pub outcomes: Vec<u8>,
}
fn text(v: &Spec) -> Result<&str> {
    v.as_str().ok_or("expected symbol".into())
}
fn list(v: &Spec) -> Result<&[Spec]> {
    v.as_array()
        .map(Vec::as_slice)
        .ok_or("expected list".into())
}
fn record(bytes: &[u8], header: &[u8]) -> Result<trame_compact::Map> {
    let v = trame_source::parse(bytes, header[1])?;
    match v {
        Spec::Object(m) => Ok(m),
        _ => Err("expected record".into()),
    }
}
fn natural(v: &Spec) -> Result<i32> {
    v.as_u64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or("expected nonnegative i32".into())
}
fn field<'a>(m: &'a trame_compact::Map, n: &str) -> Result<&'a Spec> {
    m.get(n).ok_or_else(|| format!("missing {n}"))
}
impl Source {
    /// Consume the exact files used by the build, before their modules
    /// are combined by the surface linker. This is a second CPU evaluation,
    /// not a second GPU compiler or an additional release authority.
    pub fn read(files: &BTreeMap<String, Vec<u8>>) -> Result<Self> {
        let app = record(files.get("main").ok_or("no application")?, b"!a2 ")?;
        let mut code = Self {
            module: text(field(&app, "name")?)?.to_owned(),
            ..Self::default()
        };
        let mut definitions = BTreeMap::new();
        let labels = list(field(&app, "labels")?)?;
        for (i, label) in labels.iter().enumerate() {
            let key = text(list(label)?.first().ok_or("empty label")?)?;
            if definitions
                .insert(key.to_owned(), Spec::Number(i as u64))
                .is_some()
            {
                return Err("duplicate label".into());
            }
        }
        let mut ordered = vec![];
        let mut seen = BTreeSet::new();
        for n in list(field(&app, "kernels")?)? {
            let key = text(n)?;
            if !seen.insert(key.to_ascii_lowercase()) || seen.len() > 64 {
                return Err("duplicate or excess kernel".into());
            }
            let module = record(files.get(key).ok_or("no kernel")?, b"!k2 ")?;
            if text(field(&module, "name")?)? != key {
                return Err("kernel name".into());
            }
            for (name, value) in field(&module, "const")?
                .as_object()
                .ok_or("constant table")?
            {
                if definitions.insert(name.clone(), value.clone()).is_some() {
                    return Err(format!("duplicate constant {name}"));
                }
            }
            ordered.push(module);
        }
        code.read_constants(&definitions)?;
        for module in &ordered {
            code.entry = text(field(module, "entry")?)?.to_owned();
            let first = code.functions.len();
            for f in list(field(module, "decls")?)? {
                code.declare(f)?;
            }
            if !code.functions[first..].iter().any(|f| f.name == code.entry) {
                return Err("unbound source entry".into());
            }
        }
        for item in list(field(&app, "memory")?)? {
            let (n, ty, len) = match list(item)? {
                [k, n] if text(k)? == "events" => (text(n)?, Ty::Read, 6160),
                [k, n] if text(k)? == "metrics" => (text(n)?, Ty::Read, 4 * labels.len()),
                [k, n, len] if text(k)? == "words" => (text(n)?, Ty::Write, natural(len)? as usize),
                _ => return Err("invalid source memory".into()),
            };
            if len == 0
                || code
                    .slots
                    .insert(n.to_string(), code.blocks.len())
                    .is_some()
            {
                return Err("duplicate or empty memory".into());
            }
            code.blocks.push((ty, len));
        }
        for n in list(field(&app, "state")?)? {
            let slot = *code.slots.get(text(n)?).ok_or("missing state")?;
            if code.blocks[slot].0 != Ty::Write || code.state.contains(&slot) {
                return Err("invalid state".into());
            }
            code.state.push(slot);
        }
        if code.state.is_empty() {
            return Err("no source state".into());
        }
        code.state.sort_unstable();
        for key in ["init", "bench", "check"] {
            let ty = if key == "init" { Ty::Void } else { Ty::Word };
            code.actions
                .insert(key.to_string(), vec![code.call(field(&app, key)?, ty)?]);
        }
        let mut frame = vec![];
        let mut draws = 0;
        for item in list(field(&app, "loop")?)? {
            let row = list(item)?;
            let tag = text(row.first().ok_or("empty command")?)?;
            match tag {
                "poll" | "present" => (),
                "draw" => {
                    draws += 1;
                    if draws > 32 {
                        return Err("too many draw commands".into());
                    }
                }
                "call" => frame.push(code.call(item, Ty::Void)?),
                "quit" | "idle" if row.len() == 2 => {
                    let [b, i] = list(&row[1])? else {
                        return Err("invalid branch word".into());
                    };
                    let slot = *code.slots.get(text(b)?).ok_or("missing branch array")?;
                    let offset = code.number(i)? as usize;
                    if offset >= code.blocks[slot].1 {
                        return Err("invalid branch index".into());
                    }
                    let site = code.sites.len();
                    code.sites.push(format!("main {} {tag}", frame.len()));
                    frame.push(Command::Test(
                        site,
                        slot,
                        offset,
                        if tag == "quit" {
                            Action::Quit
                        } else {
                            Action::Idle
                        },
                    ));
                }
                _ => return Err("unknown loop command".into()),
            }
        }
        code.actions.insert("loop".into(), frame);
        for row in list(field(&app, "proofs")?)? {
            let (key, dims) = list(row)?.split_first().ok_or("empty source claim")?;
            let axes = dims
                .iter()
                .map(|d| natural(d).map(|n| n as u32))
                .collect::<Result<Vec<_>>>()?;
            code.predicates.push((text(key)?.to_string(), axes));
        }
        Ok(code)
    }
    fn number(&self, v: &Spec) -> Result<i32> {
        if let Some(n) = v.as_str() {
            let &(x, Ty::Word) = self.constants.get(n).ok_or("unknown numeric constant")? else {
                return Err("expected word".into());
            };
            Ok(x)
        } else {
            natural(v)
        }
    }
    fn call(&self, row: &Spec, result: Ty) -> Result<Command> {
        let [tag, func, params @ ..] = list(row)? else {
            return Err("application call".into());
        };
        let index = *self.names.get(text(func)?).ok_or("unresolved call")?;
        let f = &self.functions[index];
        if text(tag)? != "call" || params.len() != f.args.len() || result != f.ret {
            return Err("bad source application signature".into());
        }
        let mut slots = BTreeSet::new();
        let mut args = vec![];
        for (arg, &ty) in params.iter().zip(&f.args) {
            args.push(match ty {
                Ty::Word => self.number(arg)?,
                Ty::Bool => i32::from(arg.as_bool().ok_or("expected literal bool")?),
                Ty::Read | Ty::Write => {
                    let slot = *self.slots.get(text(arg)?).ok_or("missing argument loan")?;
                    if !ty.accepts(self.blocks[slot].0) || !slots.insert(slot) {
                        return Err("invalid source loan".into());
                    }
                    slot as i32
                }
                _ => return Err("void input".into()),
            });
        }
        Ok(Command::Call(index, args))
    }
    pub fn state(&self) -> &[usize] {
        &self.state
    }
    pub fn observations(&self) -> Observations {
        Observations {
            steps: 0,
            outcomes: vec![0; self.sites.len()],
        }
    }
    pub fn sites(&self) -> &[String] {
        &self.sites
    }
}
