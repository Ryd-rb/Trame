//! Independent, closed scalar subset of chapter 13. Static checks do not prove
//! memory safety, contract semantics, liveness or target correspondence.
use super::*;
use std::collections::{BTreeMap as Index, BTreeSet as Set};
use store::{Tree, take};

#[derive(Default)]
pub struct Source {
    pub frame: Vec<u8>,
    pub files: Tree,
    pub sites: Set<(String, String, String)>,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
}
pub fn id(v: &V) -> Result<&str> {
    let x = v.string()?;
    require(
        !x.is_empty()
            && !x.as_bytes()[0].is_ascii_digit()
            && x.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'),
        "identifier",
    )?;
    if x.len() > 128 {
        return Err(open("name.limit"));
    }
    Ok(x)
}
fn width(t: &str) -> Option<u32> {
    match t {
        "u8" | "i8" => Some(8),
        "u16" | "i16" => Some(16),
        "u32" | "i32" => Some(32),
        "u64" | "i64" => Some(64),
        "u128" | "i128" => Some(128),
        _ => None,
    }
}
pub fn decimal(t: &str, x: &str) -> Result<()> {
    let bits = width(t).ok_or_else(|| bad("integer.type"))?;
    let fits = if t.starts_with('i') {
        x.parse::<i128>().is_ok_and(|n| {
            n.to_string() == x
                && (bits == 128 || (-(1i128 << (bits - 1))..(1i128 << (bits - 1))).contains(&n))
        })
    } else {
        x.parse::<u128>()
            .is_ok_and(|n| n.to_string() == x && (bits == 128 || n < (1u128 << bits)))
    };
    require(fits, "integer.range")
}
fn scalar(v: &V) -> Result<&str> {
    let t = v.string()?;
    require(width(t).is_some() || matches!(t, "ptr" | "bool"), "scalar")?;
    Ok(t)
}
type Types = Vec<String>;
type Sig = (Types, Types);
fn types(v: &V) -> Result<Types> {
    let a = v.array()?;
    if a.len() > 128 {
        return Err(open("signature.limit"));
    }
    a.iter().map(|x| Ok(scalar(x)?.to_owned())).collect()
}
type Locals = Index<String, String>;
fn bindings(v: &V, locals: &mut Locals) -> Result<Types> {
    let mut out = vec![];
    for b in v.array()? {
        let [name, t] = tuple(b)?;
        let typ = scalar(t)?.to_string();
        require(
            locals.insert(id(name)?.into(), typ.clone()).is_none(),
            "local.duplicate",
        )?;
        out.push(typ)
    }
    Ok(out)
}
fn value(v: &V, locals: &Locals) -> Result<String> {
    if let V::String(_) = v {
        return locals
            .get(id(v)?)
            .cloned()
            .ok_or_else(|| bad("local.missing"));
    }
    let [t, literal] = tuple(v)?;
    let typ = scalar(t)?;
    if typ == "bool" {
        require(matches!(literal, V::Bool(_)), "literal.bool")?
    } else {
        decimal(typ, literal.string()?)?
    }
    Ok(typ.into())
}
fn operands(v: &V, locals: &Locals) -> Result<Types> {
    v.array()?.iter().map(|x| value(x, locals)).collect()
}
fn op(op: &V, ins: &Types, outs: &Types, fns: &Index<String, &Sig>) -> Result<()> {
    let op = op.array()?;
    let args: Vec<_> = ins.iter().map(String::as_str).collect();
    let rv: Vec<_> = outs.iter().map(String::as_str).collect();
    let int = |t: &str| width(t).is_some();
    let scalar_word = |t: &str| int(t) || t == "bool";
    let valid = match op {
        [o, x] => match id(o)? {
            "call" => fns.get(id(x)?).is_some_and(|(a, b)| a == ins && b == outs),
            "cast" | "bits" => {
                matches!(&args[..],[a] if int(a)&&int(scalar(x)?)&&rv==[scalar(x)?]&&(o.string()?=="cast"||width(a)==width(scalar(x)?)))
            }
            "load" => scalar_word(scalar(x)?) && args == ["ptr"] && rv == [scalar(x)?],
            "store" => scalar_word(scalar(x)?) && args == ["ptr", scalar(x)?] && rv.is_empty(),
            _ => return Err(open("operation.unsupported").at(id(o)?)),
        },
        [o] => match (id(o)?, &args[..]) {
            ("add" | "sub" | "mul" | "addw" | "subw" | "mulw" | "div" | "rem", [a, b]) => {
                int(a) && a == b && rv == [*a]
            }
            ("and" | "or" | "xor", [a, b]) => scalar_word(a) && a == b && rv == [*a],
            ("inv", [a]) => scalar_word(a) && rv == [*a],
            (tag @ ("shl" | "lsr" | "asr"), [a, "u8"]) => {
                int(a) && (tag != "asr" || a.starts_with('i')) && rv == [*a]
            }
            ("eq", [a, b]) => a == b && rv == ["bool"],
            ("lt" | "le", [a, b]) => int(a) && a == b && rv == ["bool"],
            ("select", ["bool", a, b]) => a == b && rv == [*a],
            ("pos", ["ptr"]) => rv == ["u64"],
            ("off", ["ptr", "i128"]) => rv == ["ptr"],
            ("join" | "read" | "write" | "cas" | "take" | "post", _) => {
                return Err(open("operation.unsupported"));
            }
            _ => false,
        },
        _ => false,
    };
    require(valid, "operation.signature")
}

impl Source {
    fn function(&mut self, module: &str, d: &V, fns: &Index<String, &Sig>) -> Result<()> {
        let [_, name, _, _, _, blocks] = tuple(d)?;
        let name = id(name)?;
        let (args, returns) = fns[name];
        let mut labels = Index::new();
        for (i, b) in blocks.array()?.iter().enumerate() {
            let [label, params, _, _] = tuple(b)?;
            let ts = bindings(params, &mut Locals::new())?;
            require(i != 0 || &ts == args, "function.entry")?;
            require(labels.insert(id(label)?, ts).is_none(), "block.duplicate")?;
        }
        require(!labels.is_empty(), "block.empty")?;
        let mut add_site = |site: &V| {
            let site = id(site)?;
            if module == "host" && name == "host" && matches!(site, "entry" | "fuel") {
                return Err(open("wrapper.site"));
            }
            require(
                self.sites.insert((module.into(), name.into(), site.into())),
                "site.duplicate",
            )
        };
        for b in blocks.array()? {
            let [_, params, steps, term] = tuple(b)?;
            let mut locals = Locals::new();
            bindings(params, &mut locals)?;
            for step in steps.array()? {
                let [site, bound, operation, values] = tuple(step)?;
                add_site(site)?;
                let ins = operands(values, &locals)?;
                let outs = bindings(bound, &mut locals)?;
                op(operation, &ins, &outs, fns).map_err(|e| {
                    e.at(format!("{module}/{name}/{}", site.string().unwrap_or("?")))
                })?;
            }
            let edge = |dest: &V| -> Result<()> {
                let [label, values] = tuple(dest)?;
                require(
                    labels.get(id(label)?) == Some(&operands(values, &locals)?),
                    "edge.signature",
                )
            };
            let term = term.array()?;
            add_site(term.first().ok_or_else(|| bad("term.empty"))?)?;
            match term {
                [_, o, values] if id(o)? == "ret" => {
                    require(&operands(values, &locals)? == returns, "return.signature")?
                }
                [_, o, dest] if id(o)? == "go" => edge(dest)?,
                [_, o, cond, a, b] if id(o)? == "if" => {
                    require(value(cond, &locals)? == "bool", "branch.type")?;
                    edge(a)?;
                    edge(b)?
                }
                [_, o, ..] if id(o)? == "try_alloc" => return Err(open("allocation.unsupported")),
                _ => return Err(bad("term.shape")),
            }
        }
        Ok(())
    }
    fn push(&mut self, name: &str, bytes: Vec<u8>) -> Result<()> {
        if self.frame.len() + bytes.len() + 8 > store::LIMIT / 2 {
            return Err(open("frame.limit"));
        }
        self.frame.extend((bytes.len() as u64).to_le_bytes());
        self.frame.extend(&bytes);
        require(
            self.files.insert(format!("frozen/{name}"), bytes).is_none(),
            "module.duplicate",
        )
    }
}
pub fn decode(tree: &mut Tree) -> Result<Source> {
    let mut src = Source::default();
    let manifest = take(tree, "frozen/manifest.trc")?;
    let mv = parse(&manifest)?;
    let m = record(
        &mv,
        &["format", "main", "modules", "signatures"],
        "rivo.systems/1",
    )?;
    src.push("manifest.trc", manifest)?;
    let root = id(&m["main"])?;
    let mut contracts = Index::new();
    for row in m["signatures"].array()? {
        let [key, a, b] = tuple(row)?;
        let name = id(key)?;
        require(
            contracts.keys().next_back().is_none_or(|k| *k < name),
            "signature.order",
        )?;
        contracts.insert(name, (types(a)?, types(b)?));
    }
    let mut used = Set::new();
    let mut exports = Index::new();
    let mut requirements = vec![];
    let mut graph: Index<String, Set<String>> = Index::new();
    let modules = m["modules"].array()?;
    if modules.len() > 256 {
        return Err(open("modules.limit"));
    }
    for row in modules {
        let [name, file, h] = tuple(row)?;
        let name = id(name)?;
        require(!graph.contains_key(name), "module.name")?;
        let file = file.string()?;
        store::component(file)?;
        require(file.ends_with(".trame"), "module.extension")?;
        let data = take(tree, &format!("frozen/{file}"))?;
        pin(h, &data, "module.digest")?;
        let body = data
            .strip_prefix(b"!s1 ")
            .ok_or_else(|| bad("source.header"))?;
        // Only the value grammar is shared. Identity, framing and peer inputs use data.
        let doc = parse(&[b"!1 ".as_slice(), body].concat())?;
        let fields = doc.fields(&["name", "entry", "decls"])?;
        require(id(&fields["name"])? == name, "module.identity")?;
        let entry = id(&fields["entry"])?;
        let mut local = Index::new();
        let mut defined = Set::new();
        let mut imports = Set::new();
        for d in fields["decls"].array()? {
            let (f, c, is_fn) = match d.array()? {
                [tag, f, a, b, c, _] if id(tag)? == "fn" => {
                    let key = id(c)?;
                    require(
                        contracts.get(key) == Some(&(types(a)?, types(b)?)),
                        "contract.type",
                    )?;
                    (id(f)?, key, true)
                }
                [tag, f, kind, c] if id(tag)? == "import" && id(kind)? == "procedure" => {
                    (id(f)?, id(c)?, false)
                }
                [tag, ..] if matches!(id(tag)?, "static" | "import") => {
                    return Err(open("service.unsupported"));
                }
                _ => return Err(bad("declaration")),
            };
            let (key, sig) = contracts
                .get_key_value(c)
                .ok_or_else(|| bad("contract.missing"))?;
            used.insert(*key);
            require(
                local.insert(f.into(), sig).is_none(),
                "declaration.duplicate",
            )?;
            let symbol = (f.to_string(), c.to_string());
            if is_fn {
                defined.insert(f);
                exports
                    .entry(symbol)
                    .or_insert_with(Vec::new)
                    .push(name.to_string());
            } else {
                let provider = exports
                    .get(&symbol)
                    .and_then(|v| v.first())
                    .ok_or_else(|| bad("import.order"))?;
                imports.insert(provider.clone());
                requirements.push(symbol);
            }
        }
        require(defined.contains(entry), "entry.missing")?;
        if name == root {
            (src.inputs, src.outputs) = local[entry].clone()
        }
        for d in fields["decls"].array()? {
            if id(&d.array()?[0])? == "fn" {
                src.function(name, d, &local)?
            }
        }
        graph.insert(name.into(), imports);
        src.push(file, data)?;
    }
    require(used.len() == contracts.len(), "contract.unused")?;
    require(
        requirements.iter().all(|symbol| exports[symbol].len() == 1),
        "import.ambiguous",
    )?;
    let mut visited = Set::new();
    let mut stack = vec![root];
    while let Some(k) = stack.pop() {
        if visited.insert(k) {
            stack.extend(
                graph
                    .get(k)
                    .ok_or_else(|| bad("main.missing"))?
                    .iter()
                    .map(String::as_str),
            );
        }
    }
    require(visited.len() == graph.len(), "module.surplus")?;
    Ok(src)
}
