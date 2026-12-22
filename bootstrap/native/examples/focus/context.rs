//! Derived development view only. Keep the original module for every check.
//! An omitted function body or static initializer is the compact null value.
use std::collections::BTreeSet;
use trame_native_bootstrap::{DeclarationKind, HeaderError, index_headers};
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Op},
};
use trame_wire::{
    Artifact,
    compact::{self, Map, Value},
};

#[path = "block.rs"]
mod scoped;
pub use scoped::block;

fn source_ref(source: &[u8]) -> Result<Value, String> {
    let id = Artifact::from_bytes("source", source).map_err(|e| e.code)?;
    let source = Value::Object(Map::from([
        ("name".into(), id.name.into()),
        ("bytes".into(), u64::from(id.bytes).into()),
        ("sha256".into(), id.sha256.into()),
    ]));
    Ok(source)
}

const TAG: &str = "trame.context/1";
pub const BUDGET: u64 = 1_000_000_000;

fn header(d: &Decl) -> (DeclarationKind, &str) {
    match d {
        Decl::Function(f) => (DeclarationKind::Function, &f.name),
        Decl::Import(n, ..) => (DeclarationKind::Import, n),
        Decl::Static(n, ..) => (DeclarationKind::Static, n),
    }
}

// Both scans start at the beginning. Count both against the limit.
fn scratch(source: &[u8], budget: &mut u64) -> Result<Vec<u8>, String> {
    let query = trame_native_bootstrap::scan_headers::<false>(source, &mut [], *budget)
        .map_err(|e| format!("query {e:?}"))?;
    *budget = budget.checked_sub(query.ticks).ok_or("query budget")?;
    if query.status != 15 {
        return Err(format!("query {} at {}", query.status, query.value));
    }
    // Each serialized value consumes at least one source byte.
    let words = usize::try_from(query.value)
        .ok()
        .filter(|n| *n <= 129 + 2 * source.len())
        .ok_or("invalid capacity")?;
    let size = words.checked_mul(8).ok_or("scratch size")?;
    let mut buffer = Vec::new();
    buffer
        .try_reserve_exact(size)
        .map_err(|_| "scratch allocation")?;
    buffer.resize(size, 0);
    Ok(buffer)
}

pub fn focus(
    source: &[u8],
    names: &[String],
    local: bool,
    mut budget: u64,
) -> Result<Vec<u8>, String> {
    if !source.starts_with(b"!s1 ") || source.len() > compact::LIMIT {
        return Err("expected bounded !s1 source".into());
    }
    if names.is_empty() && local {
        return Err("local view needs a selection".into());
    }
    let selected: BTreeSet<_> = names.iter().map(String::as_str).collect();
    if selected.len() != names.len() {
        return Err("duplicate selection".into());
    }
    let mut buffer = scratch(source, &mut budget)?;
    let index = index_headers(source, &mut buffer, budget).map_err(|e| match e {
        HeaderError::Scan { status, value } => format!("headers {status} at {value}"),
        other => format!("headers {other:?}"),
    })?;
    // Decode the entire source, including bodies which may later be omitted.
    // This verifies the structural grammar, not type, contract or proof validity.
    let module = Module::decode(source).map_err(|e| e.to_string())?;
    if index.len() != module.decls.len()
        || header(&module.decls[index.entry_ordinal()]).1 != module.entry
    {
        return Err("entry or count mismatch".into());
    }
    let mut visible = BTreeSet::from([module.entry.as_str()]);
    let mut known = BTreeSet::new();
    for d in &module.decls {
        let (_, name) = header(d);
        if !known.insert(name) {
            return Err("duplicate declaration".into());
        }
        // The narrowest view retains the entry and the interfaces needed
        // by local calls and spawns. Keep every import and static descriptor.
        if local
            && selected.contains(name)
            && let Decl::Function(f) = d
        {
            for step in f.blocks.iter().flat_map(|b| &b.steps) {
                if let Op::Call(to) | Op::Spawn(to) = &step.op {
                    visible.insert(to.as_str());
                }
            }
        }
    }
    if !selected.is_subset(&known) {
        return Err("unknown selection".into());
    }
    if !visible.is_subset(&known) {
        return Err("missing direct interface".into());
    }
    let mut rows = Vec::new();
    let mut bytes = Vec::new();
    for (i, d) in module.decls.iter().enumerate() {
        let item = index.get(i).ok_or("inconsistent declaration")?;
        let (kind, name) = header(d);
        bytes.clear();
        bytes.extend_from_slice(b"!1 ");
        bytes.extend_from_slice(item.source);
        let mut row = compact::parse(&bytes).map_err(|e| e.to_string())?;
        let (tag, body) = match kind {
            DeclarationKind::Function => ("fn", Some(5)),
            DeclarationKind::Static => ("static", Some(3)),
            DeclarationKind::Import => ("import", None),
        };
        if item.kind != kind || row[0] != tag || row[1] != name {
            return Err(format!("declaration {i} mismatch"));
        }
        if !selected.contains(name) {
            if local && kind == DeclarationKind::Function && !visible.contains(name) {
                continue;
            }
            if let Some(slot) = body {
                row[slot] = Value::Null;
            }
        }
        rows.push(row);
    }
    let source = source_ref(source)?;
    let record = Map::from([
        ("format".into(), Value::String(TAG.into())),
        ("source".into(), source),
        ("name".into(), Value::String(module.name)),
        ("entry".into(), Value::String(module.entry)),
        (
            "omitted".into(),
            Value::Number((index.len() - rows.len()) as u64),
        ),
        ("decls".into(), Value::Array(rows)),
    ]);
    compact::encode(&Value::Object(record)).map_err(|e| e.to_string())
}

pub fn verify(actual: &[u8], expected: &[u8]) -> Result<(), String> {
    if actual != expected {
        return Err("stale or modified context".into());
    }
    Ok(())
}
