//! Audit runner for a pinned, immutable private invocation. It does not
//! regenerate candidate code. Translation checks belong to the separate
//! checker. The outer trusted process must control isolation and tool pins.
use crate::{
    Error, Image, Result, Site, Type, hash, invariant,
    job::{decode, record},
    port::{exact, install},
    reject, type_code, unknown,
};
use rivo_front::output;
use std::{collections::BTreeSet, ffi::OsString, path::Path};
use trame_systems_ir_provisional::ir::{Decl, Module};
use trame_wire::compact::{Value, value};

fn bad() -> Error {
    reject(
        "run.schema",
        "wrong audit request, frame, image, job or path",
    )
}
fn hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
}
fn readonly(p: &Path) -> Result<Vec<u8>> {
    let b = output::read(p)?;
    if !p.symlink_metadata()?.permissions().readonly() {
        return Err(unknown("run.files", "expected frozen private inputs"));
    }
    Ok(b)
}
fn take<'a>(frame: &mut &'a [u8]) -> Result<&'a [u8]> {
    let (n, tail) = frame.split_at_checked(8).ok_or_else(bad)?;
    let len =
        usize::try_from(u64::from_le_bytes(n.try_into().map_err(|_| bad())?)).map_err(|_| bad())?;
    let (raw, next) = tail.split_at_checked(len).ok_or_else(bad)?;
    *frame = next;
    Ok(raw)
}
fn row(v: &Value) -> Result<&[Value]> {
    v.as_array().map(Vec::as_slice).ok_or_else(bad)
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or_else(bad)
}
fn count(v: &Value) -> Result<usize> {
    v.as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(bad)
}
fn frame(job: &[u8]) -> Result<Vec<u8>> {
    let j = record(job)?;
    let [a, b] = row(&j["buffers"])? else {
        return Err(bad());
    };
    let [n, initial, r, w] = row(a)? else {
        return Err(bad());
    };
    let [cap, empty, _, write] = row(b)? else {
        return Err(bad());
    };
    let size = count(n)?;
    if size > 2 << 20 {
        return Err(unknown("run.frame", "source frame exceeds 2 MiB"));
    }
    if size == 0
        || r != n
        || w.as_u64() != Some(0)
        || empty.as_str() != Some("")
        || cap != write
        || count(cap)? == 0
        || text(initial)?.len() != 2 * size
    {
        return Err(bad());
    }
    decode(text(initial)?)
}
struct Signature {
    inputs: Vec<Type>,
    outputs: Vec<Type>,
    source: String,
}
// Resolve only the declared entry signature and site table. No execution
// decision below consults a source opcode, edge, selector or prior result.
fn signature(mut frame: &[u8], sites: &[Site]) -> Result<Signature> {
    let s = take(&mut frame)?;
    let manifest = record(s)?;
    if manifest["format"] != "rivo.systems/1" || manifest.as_object().is_none_or(|m| m.len() != 4) {
        return Err(bad());
    }
    let main = text(&manifest["main"])?;
    let modules = row(&manifest["modules"])?;
    if modules.len() > 64 {
        return Err(unknown("run.modules", "more than 64 frozen modules"));
    }
    let mut names = BTreeSet::new();
    let mut files = BTreeSet::new();
    let mut pos = 1;
    let mut signature = None;
    for (i, module) in modules.iter().enumerate() {
        let [name, file, pin] = row(module)? else {
            return Err(bad());
        };
        let name = text(name)?;
        let raw = take(&mut frame)?;
        if !names.insert(name)
            || !files.insert(text(file)?.to_ascii_lowercase())
            || text(pin)? != hash(raw)
        {
            return Err(bad());
        }
        super::budget::bounded(raw)?;
        let m = Module::decode(raw).map_err(|e| {
            if e.0.starts_with("unsupported.") {
                unknown("run.module", e.0)
            } else {
                bad()
            }
        })?;
        if m.name != name {
            return Err(bad());
        }
        for d in &m.decls {
            match d {
                Decl::Import(..) => continue,
                Decl::Function(f) => {
                    for block in &f.blocks {
                        for label in block.steps.iter().map(|s| &s.site).chain([&block.site]) {
                            let target = &sites.get(pos).ok_or_else(bad)?.name;
                            if target[0] != name || target[1] != f.name || target[2] != *label {
                                return Err(bad());
                            }
                            pos += 1;
                        }
                    }
                }
                _ => return Err(unknown("run.domain", "non-scalar definition")),
            }
        }
        if name == main {
            if i + 1 != modules.len() {
                return Err(bad());
            }
            let f = m.function(&m.entry).map_err(|_| bad())?;
            if f.inputs.len() > 16 || f.outputs.len() > 16 {
                return Err(unknown("run.arity", "too many arguments or returns"));
            }
            for t in f.inputs.iter().chain(&f.outputs) {
                type_code(t)?;
            }
            signature = Some(Signature {
                inputs: f.inputs.clone(),
                outputs: f.outputs.clone(),
                source: hash(s),
            });
        }
    }
    if !frame.is_empty() || pos + 1 != sites.len() {
        return Err(bad());
    }
    signature.ok_or_else(bad)
}
fn observed(meta: &[u8], code: Vec<u8>, job: &[u8]) -> Result<Vec<u8>> {
    let m = record(meta)?;
    let table = row(&m["sites"])?;
    if table.len() > 16_386 {
        return Err(unknown("run.sites", "too many image sites"));
    }
    let mut sites = Vec::with_capacity(table.len());
    let mut unique = BTreeSet::new();
    for r in table {
        let [a, b, c, begin, end] = row(r)? else {
            return Err(bad());
        };
        let labels = [text(a)?, text(b)?, text(c)?];
        if labels
            .iter()
            .any(|s| s.is_empty() || s.len() > 128 || !s.is_ascii())
            || !unique.insert(labels)
        {
            return Err(bad());
        }
        sites.push(Site {
            name: labels.map(str::to_owned),
            start: count(begin)?,
            end: count(end)?,
        });
    }
    let raw = frame(job)?;
    let Signature {
        inputs,
        outputs,
        source,
    } = signature(&raw, &sites)?;
    let image = Image {
        code,
        sites,
        inputs,
        outputs,
        source,
    };
    // Reconstruct metadata from observed bytes and entry types, never
    // reconstruct the code. Decoded::read also checks every unvisited span.
    if record(&image.manifest()?)? != m {
        return Err(reject("run.subject", "image binding differs"));
    }
    Ok(image.run(job)?.result)
}
fn once(root: &Path, args: &[OsString], request: &Value) -> Result<()> {
    let [op, code, job, out] = args else {
        return Err(bad());
    };
    let dir = root.join("compiler");
    let input = root.join("job.trc");
    let output = root.join("actual.trc");
    if op != "run" || Path::new(code) != dir || Path::new(job) != input || Path::new(out) != output
    {
        return Err(bad());
    }
    if request.as_object().is_none_or(|o| o.len() != 5)
        || request["format"] != "rivo.replay/1"
        || request["operation"] != "run"
        || count(&request["generation"])? > 2
        || !hex(text(&request["policy"])?)
    {
        return Err(bad());
    }
    exact(
        root,
        &[
            "compiler",
            "host",
            "job.trc",
            "dependencies.trc",
            "request.trc",
        ],
    )?;
    exact(&dir, &["manifest.trc", "code.bin"])?;
    exact(&root.join("host"), &[])?;
    if record(&readonly(&root.join("dependencies.trc"))?)?
        != value!({"files":[],"format":"rivo.deps/1"})
    {
        return Err(unknown("run.services", "no external services"));
    }
    let observed = observed(
        &readonly(&dir.join("manifest.trc"))?,
        readonly(&dir.join("code.bin"))?,
        &readonly(&input)?,
    )?;
    install(&output, &[&dir, &root.join("host")], &[("", &observed)])
}

pub fn audit_run(args: &[OsString]) -> Result<(&'static str, String)> {
    let root = std::env::current_dir()?;
    let path = root.join("request.trc");
    let request = record(&output::read(&path)?)?;
    let challenge = text(&request["binding"])?;
    if !hex(challenge) {
        return Err(bad());
    }
    let execute = || {
        if record(&readonly(&path)?)? != request {
            return Err(invariant());
        }
        once(&root, args, &request)
    };
    execute().map_err(|mut e| {
        e.detail = format!("{challenge} {}", e.detail);
        e
    })?;
    Ok(("run.observed", challenge.to_owned()))
}
