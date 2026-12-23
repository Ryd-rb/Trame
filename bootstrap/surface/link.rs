//! The link step has no platform calls and cannot import native source.
//! Every generated symbol is checked, every host string escaped using
//! Rust's string literal formatter. Source order fixes the memory layout.
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};
use trame_compact::Value;
use trame_gpu::{Module, Resource, Stage};
#[path = "link/device.rs"]
pub mod device;
#[path = "link/graph.rs"]
mod graph;
#[path = "link/project.rs"]
pub mod project;

type Result<T> = std::result::Result<T, String>;
pub struct Application {
    pub source: Vec<u8>,
    pub gpu: Module,
    pub plan: String,
    pub proofs: Value,
}

fn record(bytes: &[u8], prefix: &[u8], fields: &[&str]) -> Result<Value> {
    let value = trame_source::parse(bytes, prefix[1])?;
    let map = value.as_object().ok_or("expected record")?;
    if map.len() != fields.len() || fields.iter().any(|k| !map.contains_key(*k)) {
        return Err(format!("expected exactly {}", fields.join(", ")));
    }
    Ok(value)
}
fn list(v: &Value) -> Result<&[Value]> {
    v.as_array()
        .map(Vec::as_slice)
        .ok_or("expected list".into())
}
fn text(v: &Value, max: usize) -> Result<&str> {
    let s = v.as_str().ok_or("expected text")?;
    if s.is_empty() || s.len() > max || s.chars().any(char::is_control) {
        return Err("invalid device text".into());
    }
    Ok(s)
}
fn name(v: &Value) -> Result<&str> {
    let n = text(v, 64)?;
    if !n
        .bytes()
        .enumerate()
        .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
    {
        return Err(format!("invalid name {n:?}"));
    }
    Ok(n)
}
fn number(v: &Value, lo: usize, hi: usize) -> Result<usize> {
    v.as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| (lo..=hi).contains(n))
        .ok_or_else(|| format!("expected integer in {lo}..={hi}"))
}
struct Words {
    slot: usize,
    len: usize,
    writable: bool,
}
struct Function {
    params: Vec<String>,
    result: String,
}
#[derive(Default)]
struct Context {
    words: BTreeMap<String, Words>,
    images: BTreeMap<String, usize>,
    consts: BTreeMap<String, Value>,
    functions: BTreeMap<String, Function>,
    plan: String,
    private_words: Option<usize>,
    dynamic: Vec<trame_gpu::compute::Draw>,
}
impl Context {
    fn number(&self, v: &Value, max: usize) -> Result<usize> {
        let v = if let Some(n) = v.as_str() {
            self.consts
                .get(n)
                .ok_or_else(|| format!("unknown constant {n}"))?
        } else {
            v
        };
        number(v, 0, max)
    }
    fn word(&self, pair: &[Value]) -> Result<(usize, usize)> {
        let [n, at] = pair else {
            return Err("expected [buffer index]".into());
        };
        let b = self.words.get(name(n)?).ok_or("undeclared buffer")?;
        Ok((b.slot, self.number(at, b.len - 1)?))
    }
    fn constant(&mut self, n: &str, v: Value) -> Result<()> {
        if self.consts.insert(n.to_owned(), v).is_some() {
            return Err(format!("duplicate constant {n}"));
        }
        Ok(())
    }
    fn module(&mut self, id: &str, bytes: &[u8], out: &mut Vec<Value>) -> Result<String> {
        let m = record(bytes, b"!k2 ", &["name", "entry", "decls", "const"])?;
        if name(&m["name"])? != id {
            return Err("CPU module name mismatch".into());
        }
        let entry = name(&m["entry"])?;
        for (n, v) in m["const"].as_object().ok_or("expected constants")? {
            self.constant(n, v.clone())?;
        }
        let mut found = false;
        for decl in list(&m["decls"])? {
            let [tag, func, params, result, _] = list(decl)? else {
                return Err("expected function".into());
            };
            let func = name(func)?;
            let (params, trail) = list(params)?.as_chunks::<2>();
            if name(tag)? != "fn" || !trail.is_empty() || self.functions.contains_key(func) {
                return Err(format!("invalid definition {func}"));
            }
            found |= func == entry;
            let params = params
                .iter()
                .map(|p| name(&p[1]).map(String::from))
                .collect::<Result<Vec<_>>>()?;
            self.functions.insert(
                func.into(),
                Function {
                    params,
                    result: name(result)?.into(),
                },
            );
            out.push(decl.clone());
        }
        if !found {
            return Err(format!("unknown module entry {entry}"));
        }
        Ok(entry.into())
    }
    fn call(&self, row: &Value, result: &str) -> Result<String> {
        let [tag, n, args @ ..] = list(row)? else {
            return Err("expected call".into());
        };
        let n = name(n)?;
        let f = self
            .functions
            .get(n)
            .ok_or_else(|| format!("unknown function {n}"))?;
        if name(tag)? != "call" || args.len() != f.params.len() || f.result != result {
            return Err(format!("bad call signature {n}"));
        }
        let mut loans = BTreeSet::new();
        let mut code = format!("flat::v_{n}(fuel");
        for (arg, t) in args.iter().zip(&f.params) {
            match t.as_str() {
                "view" | "buf" => {
                    let key = name(arg)?;
                    let b = self
                        .words
                        .get(key)
                        .ok_or_else(|| format!("missing loan {key}"))?;
                    if !loans.insert(b.slot) || (t == "buf" && !b.writable) {
                        return Err(format!("invalid loan of {key} to {n}"));
                    }
                    write!(code, ",b{}", b.slot).unwrap();
                }
                "i32" => write!(code, ",{}", self.number(arg, i32::MAX as usize)?).unwrap(),
                "bool" => write!(code, ",{}", arg.as_bool().ok_or("expected flag")?).unwrap(),
                _ => return Err("unknown function parameter".into()),
            }
        }
        code.push_str(")?");
        Ok(code)
    }
    fn entry(&mut self, n: &str, body: &str, result: &str) {
        let bindings = (0..self.words.len())
            .map(|i| format!("b{i}"))
            .collect::<Vec<_>>()
            .join(",");
        writeln!(self.plan,"#[allow(unused_variables,clippy::all)] pub fn {n}(mem:&mut Memory,fuel:&mut u64)->Result<{result},Fault>{{
            let [{bindings}]=mem.as_mut_slice() else {{return Err(Fault::Storage)}};
            {body}
        }}").unwrap();
        let reference = body.replace("flat::", "shadow::");
        writeln!(
            self.plan,
            "#[cfg(all(test,feature=\"reference\"))] #[allow(unused_variables,clippy::all)]
        pub fn reference_{n}(mem:&mut Memory,fuel:&mut u64)->Result<{result},Fault>{{
            let [{bindings}]=mem.as_mut_slice() else {{return Err(Fault::Storage)}};
            {reference}
        }}"
        )
        .unwrap();
    }
    fn resources(&mut self, app: &Value, gpu: &Module) -> Result<usize> {
        let labels = list(&app["labels"])?;
        if labels.len() > 256 {
            return Err("too many labels".into());
        }
        self.plan
            .push_str("pub const LABELS:&[(&str,usize,bool)]=&[\n");
        for (i, row) in labels.iter().enumerate() {
            let [id, s, size, weight] = list(row)? else {
                return Err("expected label name, text, size, weight".into());
            };
            self.constant(name(id)?, Value::Number(i as u64))?;
            let bold = match name(weight)? {
                "regular" => false,
                "bold" => true,
                _ => return Err("unknown font weight".into()),
            };
            writeln!(
                self.plan,
                "({:?},{},{bold}),",
                text(s, 192)?,
                number(size, 6, 96)?
            )
            .unwrap();
        }
        self.plan.push_str("];\npub const LENGTHS:&[usize]=&[");
        let mut events = None;
        let mut metrics = None;
        let mut sum = 0;
        for (slot, row) in list(&app["memory"])?.iter().enumerate() {
            let (n, len, writable) = match list(row)? {
                [kind, n, size] if name(kind)? == "words" => (
                    name(n)?,
                    number(
                        size,
                        1,
                        if self.private_words.is_some() {
                            268_435_456
                        } else {
                            33_554_432
                        },
                    )?,
                    true,
                ),
                [kind, n] if name(kind)? == "events" && events.is_none() => {
                    events = Some(slot);
                    (name(n)?, 16 + 1024 * 6, false)
                }
                [kind, n]
                    if name(kind)? == "metrics" && metrics.is_none() && !labels.is_empty() =>
                {
                    metrics = Some(slot);
                    (name(n)?, labels.len() * 4, false)
                }
                _ => return Err("invalid device memory".into()),
            };
            sum += len;
            let full = if self.private_words.is_some() {
                slot >= 31 || sum > 536_870_912
            } else {
                slot >= 32 || sum > 33_554_432
            };
            if full || self.words.contains_key(n) || n == "display" {
                return Err(format!("invalid array or memory limit {n}"));
            }
            self.words.insert(
                n.to_owned(),
                Words {
                    slot,
                    len,
                    writable,
                },
            );
            write!(self.plan, "{len},").unwrap();
        }
        if let Some(size) = self.private_words {
            write!(self.plan, "{size},").unwrap();
        }
        let events = events.ok_or("missing events buffer")?;
        writeln!(
            self.plan,
            "];\npub const EVENTS:usize={events};\npub const METRICS:Option<usize>={metrics:?};"
        )
        .unwrap();
        self.plan.push_str("pub const IMAGES:&[ImageSpec]=&[\n");
        let mut font = false;
        for (i, row) in list(&app["images"])?.iter().enumerate() {
            let (n, kind) = match list(row)? {
                [tag, n] if name(tag)? == "screen" => (name(n)?, "Screen".to_owned()),
                [tag, n, w, h, levels] if name(tag)? == "texture" => {
                    let (w, h) = (number(w, 1, 4096)?, number(h, 1, 4096)?);
                    let levels = number(levels, 1, w.max(h).ilog2() as usize + 1)?;
                    (name(n)?, format!("Texture({w},{h},{levels})"))
                }
                [tag, n] if name(tag)? == "atlas" && !font && metrics.is_some() => {
                    font = true;
                    (name(n)?, "Atlas".to_owned())
                }
                _ => return Err("invalid image declaration".into()),
            };
            if n == "display"
                || i >= 12
                || self.words.contains_key(n)
                || self.images.insert(n.to_owned(), i).is_some()
            {
                return Err(format!("invalid image {n}"));
            }
            writeln!(self.plan, "ImageSpec::{kind},").unwrap();
        }
        if font == labels.is_empty() {
            return Err("atlas and labels must be supplied together".into());
        }
        self.plan.push_str("];\npub const BINDINGS:&[Binding]=&[\n");
        for b in &gpu.bindings {
            let n = &b.name;
            match b.resource {
                Resource::Words(len) => {
                    let w = self
                        .words
                        .get(n)
                        .ok_or_else(|| format!("missing GPU word array {n}"))?;
                    if w.len != len as usize {
                        return Err(format!("shader word count mismatch {n}"));
                    }
                    writeln!(self.plan, "Binding::Words({}),", w.slot).unwrap();
                }
                Resource::Image => {
                    let i = self
                        .images
                        .get(n)
                        .ok_or_else(|| format!("missing GPU image {n}"))?;
                    writeln!(self.plan, "Binding::Image({i}),").unwrap();
                }
            }
        }
        self.plan.push_str("];\n");
        Ok(events)
    }
}
pub fn link(mut fetch: impl FnMut(&str) -> Result<Vec<u8>>) -> Result<Application> {
    let app = record(
        &fetch("main")?,
        b"!a2 ",
        &[
            "name", "title", "kernels", "graphics", "memory", "images", "labels", "init", "loop",
            "check", "bench", "proofs", "state",
        ],
    )?;
    let mut c = Context::default();
    let title = text(&app["title"], 128)?;
    writeln!(c.plan, "pub const TITLE:&str={title:?};").unwrap();
    let gpu_id = name(&app["graphics"])?;
    let gpu = trame_gpu::compile(&fetch(gpu_id)?)?;
    if gpu.name != gpu_id {
        return Err("GPU module name mismatch".into());
    }
    let events = c.resources(&app, &gpu)?;
    let mut names = BTreeSet::from(["main".to_owned(), gpu_id.to_ascii_lowercase()]);
    let mut decls = vec![];
    let mut entry = None;
    let mut total = 0;
    for file in list(&app["kernels"])? {
        let id = name(file)?;
        // main and the graphics module occupy two names before any CPU imports.
        if names.len() >= 66 || !names.insert(id.to_ascii_lowercase()) {
            return Err("duplicate or excess import".into());
        }
        let source = fetch(id)?;
        total += source.len();
        if total > trame_compact::LIMIT {
            return Err("aggregate kernel size".into());
        }
        entry = Some(
            c.module(id, &source, &mut decls)
                .map_err(|e| format!("{id}: {e}"))?,
        );
    }
    let entry = entry.ok_or("no CPU program")?;
    let init = c.call(&app["init"], "void")?;
    c.entry("start", &format!("{init};Ok(())"), "()");
    for slot in ["check", "bench"] {
        let call = c.call(&app[slot], "i32")?;
        c.entry(slot, &format!("Ok({call}.0)"), "i32");
    }
    c.frame(&app, &gpu, events)?;
    let mut state = BTreeSet::new();
    for array in list(&app["state"])? {
        let b = c.words.get(name(array)?).ok_or("missing state array")?;
        if !b.writable || !state.insert(b.slot) {
            return Err("duplicate or read-only program state".into());
        }
    }
    if state.is_empty() {
        return Err("missing program state".into());
    }
    writeln!(
        c.plan,
        "pub const STATE:&[usize]=&{:?};",
        state.into_iter().collect::<Vec<_>>()
    )
    .unwrap();
    let mut fields = trame_compact::Map::new();
    fields.insert("name".into(), Value::String(name(&app["name"])?.into()));
    fields.insert("entry".into(), Value::String(entry));
    fields.insert("decls".into(), Value::Array(decls));
    fields.insert(
        "const".into(),
        Value::Object(c.consts.into_iter().collect()),
    );
    let source = trame_source::encode(&Value::Object(fields), b'k')?.into_bytes();
    Ok(Application {
        source,
        gpu,
        plan: c.plan,
        proofs: app["proofs"].clone(),
    })
}
