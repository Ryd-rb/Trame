//! Compact structured kernels -> ordinary, typed, closed UM-S.
//! Keep the expansion inspectable. The systems reader and validator consume
//! the same bytes as the command line emits, before native code generation.
#![forbid(unsafe_code)]
mod direct;
mod lower;
use std::collections::{BTreeMap, BTreeSet};
use trame_compact::{LIMIT, Value};
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts},
};

type Result<T> = std::result::Result<T, String>;

pub struct Expansion {
    pub source: String,
    pub module: Module,
    pub contracts: Contracts,
}

/// Compile the whole-word, untraced specialization of this exact source.
/// For tracing, partial grants and other invocations retain the returned
/// UM-S graph and lower it with the ordinary native bootstrap.
pub fn compile(bytes: &[u8]) -> Result<(Expansion, String)> {
    let kernel = expand(bytes)?;
    let native = direct::emit(&kernel)?;
    Ok((kernel, native))
}

fn list(v: &Value) -> Result<&[Value]> {
    v.as_array()
        .map(Vec::as_slice)
        .ok_or("expected list".into())
}

fn name(s: &str) -> Result<&str> {
    if s.is_empty()
        || s.len() > 64
        || !s
            .bytes()
            .enumerate()
            .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
    {
        return Err(format!(
            "invalid identifier {:?}",
            s.chars().take(65).collect::<String>()
        ));
    }
    Ok(s)
}
fn id(v: &Value) -> Result<&str> {
    name(v.as_str().ok_or("expected identifier")?)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Ty {
    Word,
    Bool,
    View,
    Buf,
    Unit,
}

impl Ty {
    fn parse(s: &str) -> Result<Self> {
        Ok(match s {
            "i32" => Self::Word,
            "bool" => Self::Bool,
            "view" => Self::View,
            "buf" => Self::Buf,
            "void" => Self::Unit,
            _ => return Err(format!("unknown type {s}")),
        })
    }
    fn text(self) -> &'static str {
        match self {
            Self::Word => "i32",
            Self::Bool => "bool",
            Self::View | Self::Buf => "ptr",
            Self::Unit => "",
        }
    }
    fn system(self) -> Option<Type> {
        match self {
            Self::Word => Some(Type::integer("i32")),
            Self::Bool => Some(Type::Bool),
            Self::View | Self::Buf => Some(Type::Ptr),
            Self::Unit => None,
        }
    }
    fn check(self, expected: Self) -> Result<()> {
        if self == expected || (self == Self::Buf && expected == Self::View) {
            Ok(())
        } else {
            Err(format!("expected {expected:?}, found {self:?}"))
        }
    }
}
#[derive(Clone)]
struct Atom {
    text: String,
    ty: Ty,
}
fn literal(v: &Value) -> Result<Atom> {
    match v {
        Value::Number(n) if *n <= i32::MAX as u64 => Ok(Atom {
            text: format!("[i32 '{n}']"),
            ty: Ty::Word,
        }),
        Value::Bool(v) => Ok(Atom {
            text: format!("[bool {}]", if *v { "+" } else { "-" }),
            ty: Ty::Bool,
        }),
        _ => Err("expected bool or nonnegative i32 literal".into()),
    }
}
fn hex(args: &[Value]) -> Result<Atom> {
    let [v] = args else {
        return Err("hex expects one string".into());
    };
    let s = v.as_str().ok_or("hex expects text")?;
    if !(1..=8).contains(&s.len()) || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("expected one to eight hexadecimal digits".into());
    }
    let n = u32::from_str_radix(s, 16).map_err(|e| e.to_string())? as i32;
    Ok(Atom {
        text: format!("[i32 '{n}']"),
        ty: Ty::Word,
    })
}
struct Signature<'a> {
    params: Vec<(&'a str, Ty)>,
    result: Ty,
}
type Symbols<'a> = BTreeMap<&'a str, Signature<'a>>;
type Locals = BTreeMap<String, Atom>;

/// A single, exact !k2 source. Only earlier definitions are callable.
/// No recursion, imports, raw addresses, allocation or ambient resources.
pub fn expand(bytes: &[u8]) -> Result<Expansion> {
    if bytes.len() > LIMIT {
        return Err("kernel input size".into());
    }
    let root = trame_source::parse(bytes, b'k')?;
    let fields = root.as_object().ok_or("expected kernel record")?;
    if fields.len() != 4
        || !["name", "entry", "const", "decls"]
            .iter()
            .all(|k| fields.contains_key(*k))
    {
        return Err("expected exactly name, entry, const, decls".into());
    }
    let module = id(&fields["name"])?;
    let entry = id(&fields["entry"])?;
    let mut constants = Locals::new();
    let values = fields["const"].as_object().ok_or("expected const map")?;
    for (n, v) in values {
        let value = if v.is_array() {
            let (op, positions) = list(v)?.split_first().ok_or("empty constant")?;
            if id(op)? == "hex" {
                constants.insert(name(n)?.to_owned(), hex(positions)?);
                continue;
            }
            if id(op)? != "bits" || !(1..=32).contains(&positions.len()) {
                return Err(format!("{n}: expected 1 to 32 constant bit positions"));
            }
            let mut mask = 0i32;
            for position in positions {
                let bit = if let Some(key) = position.as_str() {
                    values.get(name(key)?).and_then(Value::as_u64)
                } else {
                    position.as_u64()
                };
                mask |= 1i32 << bit.filter(|&x| x < 32).ok_or("invalid constant bit")?;
            }
            Atom {
                text: format!("[i32 '{mask}']"),
                ty: Ty::Word,
            }
        } else {
            literal(v)?
        };
        constants.insert(name(n)?.to_owned(), value);
    }
    let decls = list(&fields["decls"])?;
    // Surface modules share this table after linking. A larger table does
    // not expand the per-path call stack or the byte and instruction budgets.
    if decls.len() > 1024 {
        return Err("kernel declaration limit".into());
    }
    // Keep every previously accepted expansion byte-for-byte. Only the byte
    // ceiling permits a second spelling, never a parse or validation error.
    let header = format!("!s1 (name {module} entry {entry} decls [");
    let emit = |short| declarations(&header, decls, &constants, short);
    let (source, contracts) = match emit(false)? {
        Some(code) => code,
        None => emit(true)?.ok_or("expanded module size")?,
    };
    let module = Module::decode(source.as_bytes()).map_err(|e| e.to_string())?;
    module.validate(&contracts).map_err(|e| e.to_string())?;
    trame_finite::source::Source::kernel(bytes)?
        .check_expansion(source.as_bytes())
        .map_err(|e| format!("kernel correspondence: {e}"))?;
    Ok(Expansion {
        source,
        module,
        contracts,
    })
}

fn declarations(
    header: &str,
    decls: &[Value],
    constants: &Locals,
    short: bool,
) -> Result<Option<(String, Contracts)>> {
    let mut symbols = Symbols::new();
    let mut contracts = Contracts::new();
    let mut source = header.to_string();
    let mut depths = BTreeMap::new();
    for decl in decls {
        let [tag, func, params, result, body] = list(decl)? else {
            return Err("expected fn, name, parameters, result, body".into());
        };
        let f = id(func)?;
        if id(tag)? != "fn" || symbols.contains_key(f) || lower::builtin(f) {
            return Err(format!("invalid or duplicate function {f}"));
        }
        let params = list(params)?;
        let (pairs, rest) = params.as_chunks::<2>();
        if !rest.is_empty() || pairs.len() > 64 {
            return Err(format!("{f}: parameter pairs"));
        }
        let mut names = BTreeSet::new();
        let mut sig = Signature {
            params: vec![],
            result: Ty::parse(id(result)?)?,
        };
        if matches!(sig.result, Ty::View | Ty::Buf) {
            return Err(format!("{f}: pointer escape"));
        }
        for pair in pairs {
            let n = id(&pair[0])?;
            let ty = Ty::parse(id(&pair[1])?)?;
            if !names.insert(n) || constants.contains_key(n) || ty == Ty::Unit {
                return Err(format!("{f}: invalid or duplicate parameter {n}"));
            }
            sig.params.push((n, ty));
        }
        let (code, depth) =
            lower::function(f, &sig, list(body)?, &symbols, constants, &depths, short)
                .map_err(|e| format!("{f}: {e}"))?;
        if depth > 64 {
            return Err(format!("{f}: call depth exceeds native scope"));
        }
        depths.insert(f, depth);
        if source.len() + code.len() + 2 > LIMIT {
            return Ok(None);
        }
        source.push_str(&code);
        contracts.insert(
            format!("{f}_contract"),
            Contract {
                inputs: sig.params.iter().filter_map(|(_, t)| t.system()).collect(),
                outputs: sig.result.system().into_iter().collect(),
                ..Contract::default()
            },
        );
        symbols.insert(f, sig);
    }
    source.push_str("])");
    Ok(Some((source, contracts)))
}
