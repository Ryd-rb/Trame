//! Bound an edit to one block of a source that passes scoped flow checks.
//! This is an excerpt. Only the exact original can be a checking subject.
use super::{header, scratch, source_ref};
use std::collections::BTreeSet;
use trame_native_bootstrap::{ScanStage, scan_module};
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Block, Decl, Op, Term},
};
use trame_wire::compact::{self, Map, Value};

fn targets(term: &Term) -> impl Iterator<Item = &str> {
    let (a, b) = match term {
        Term::Go(e) => (Some(e), None),
        Term::If(_, a, b) | Term::TryAlloc(_, _, a, b) => (Some(a), Some(b)),
        Term::Ret(_) => (None, None),
    };
    a.into_iter().chain(b).map(|e| e.target.as_str())
}

fn tickets<'a>(ty: &'a Type, needed: &mut BTreeSet<&'a str>) {
    match ty {
        Type::Ticket(device) => {
            needed.insert(device);
        }
        Type::Task(ts) | Type::Tx(ts) | Type::Rx(ts) => {
            for t in ts {
                tickets(t, needed)
            }
        }
        _ => {}
    }
}

fn references<'a>(block: &'a Block, needed: &mut BTreeSet<&'a str>) {
    for (_, ty) in block
        .params
        .iter()
        .chain(block.steps.iter().flat_map(|s| &s.out))
    {
        tickets(ty, needed);
    }
    for step in &block.steps {
        match &step.op {
            Op::Call(to)
            | Op::Spawn(to)
            | Op::Global(to)
            | Op::Alloc(to)
            | Op::Free(to)
            | Op::Map(to)
            | Op::Addr(to)
            | Op::IoRead(to, _)
            | Op::IoWrite(to, _)
            | Op::Submit(to, _)
            | Op::Finish(to) => {
                needed.insert(to);
            }
            Op::Channel(ts) => {
                for ty in ts {
                    tickets(ty, needed)
                }
            }
            _ => {}
        }
    }
}

fn prefix(row: &Value, n: usize) -> Result<Value, String> {
    row.as_array()
        .and_then(|a| a.get(..n))
        .map(|fields| Value::Array(fields.to_vec()))
        .ok_or_else(|| "inconsistent interface".into())
}

pub fn block(
    source: &[u8],
    function: &str,
    label: &str,
    mut budget: u64,
) -> Result<Vec<u8>, String> {
    if !source.starts_with(b"!s1 ") || source.len() > compact::LIMIT {
        return Err("expected bounded !s1 source".into());
    }
    let mut buffer = scratch(source, &mut budget)?;
    let scan = scan_module::<false>(ScanStage::Flow, source, &mut buffer, budget)
        .map_err(|e| format!("flow {e:?}"))?;
    if scan.status != 0 {
        return Err(format!("flow {} at {}", scan.status, scan.value));
    }
    drop(buffer);
    let module = Module::decode(source).map_err(|e| e.to_string())?;
    let parsed = compact::parse(source).map_err(|e| e.to_string())?;
    let f = module.function(function).map_err(|e| e.to_string())?;
    let ordinal = module
        .decls
        .iter()
        .position(|d| header(d).1 == function)
        .ok_or("missing function")?;
    let at = f
        .blocks
        .iter()
        .position(|b| b.name == label)
        .ok_or("missing block")?;
    let body = &parsed["decls"][ordinal];
    let entries = body[5].as_array().ok_or("missing body")?;
    if body[1] != function || entries.len() != f.blocks.len() || entries[at][0] != label {
        return Err("mismatched block".into());
    }
    let chosen = &f.blocks[at];
    let mut needed = BTreeSet::new();
    references(chosen, &mut needed);
    for ty in f.inputs.iter().chain(&f.outputs) {
        tickets(ty, &mut needed);
    }
    let outgoing: BTreeSet<_> = targets(&chosen.term).collect();
    let mut incoming = Vec::new();
    let mut successors = Vec::new();
    for (i, b) in f.blocks.iter().enumerate() {
        let row = &entries[i];
        if row[0] != b.name.as_str() {
            return Err("inconsistent block order".into());
        }
        let predecessor = targets(&b.term).any(|x| x == label);
        if predecessor {
            // Retain both alternatives even if the labels are the same.
            incoming.push(Value::Array(vec![row[0].clone(), row[3].clone()]));
        }
        if outgoing.contains(b.name.as_str()) {
            successors.push(prefix(row, 2)?);
            for (_, t) in &b.params {
                tickets(t, &mut needed)
            }
        }
        if (predecessor || at == i)
            && let Term::TryAlloc(pool, ..) = &b.term
        {
            needed.insert(pool);
        }
    }
    if successors.len() != outgoing.len() {
        return Err("missing target".into());
    }
    for d in &module.decls {
        if let Decl::Function(target) = d
            && needed.contains(target.name.as_str())
        {
            for ty in target.inputs.iter().chain(&target.outputs) {
                tickets(ty, &mut needed)
            }
        }
    }
    needed.remove(function);
    let mut interfaces = Vec::new();
    for (i, d) in module.decls.iter().enumerate() {
        let name = header(d).1;
        if !needed.remove(name) {
            continue;
        }
        let mut row = parsed["decls"][i].clone();
        if row[1] != name {
            return Err("mismatched interface".into());
        }
        match d {
            Decl::Function(_) => row[5] = Value::Null,
            Decl::Static(..) => row[3] = Value::Null,
            Decl::Import(..) => {}
        }
        interfaces.push(row);
    }
    if !needed.is_empty() {
        return Err("missing direct interface".into());
    }
    let record = Map::from([
        (
            "format".into(),
            Value::String("trame.block-context/1".into()),
        ),
        ("source".into(), source_ref(source)?),
        ("name".into(), Value::String(module.name)),
        ("entry".into(), Value::String(module.entry)),
        ("function".into(), prefix(body, 5)?),
        ("first".into(), entries[0][0].clone()),
        ("block".into(), entries[at].clone()),
        ("incoming".into(), Value::Array(incoming)),
        ("targets".into(), Value::Array(successors)),
        (
            "omittedBlocks".into(),
            Value::Number((entries.len() - 1) as u64),
        ),
        (
            "omittedDecls".into(),
            Value::Number((module.decls.len() - 1 - interfaces.len()) as u64),
        ),
        ("decls".into(), Value::Array(interfaces)),
    ]);
    compact::encode(&Value::Object(record)).map_err(|e| e.to_string())
}
