//! Independently reconstruct the transitive descriptor set of each
//! exported entry. All edges must go to earlier complete functions. Count
//! both branch arms, including paths not taken by the development probes.
use super::*;

pub(super) fn entry_name(words: &[u32]) -> Result<(String, &[u32])> {
    let mut name = Vec::new();
    for (i, w) in words.iter().enumerate() {
        let bytes = w.to_le_bytes();
        for (j, &b) in bytes.iter().enumerate() {
            if b == 0 {
                if bytes[j..].iter().any(|&v| v != 0) || name.is_empty() {
                    return Err("invalid stage string".into());
                }
                return Ok((
                    String::from_utf8(name).map_err(|_| "invalid stage name")?,
                    &words[i + 1..],
                ));
            }
            if name.len() == 64 || !(b == b'_' || b.is_ascii_alphanumeric()) {
                return Err("invalid stage name".into());
            }
            name.push(b);
        }
    }
    Err("unterminated entry point".into())
}

pub(super) fn interfaces(
    list: &[Instruction<'_>],
    facts: &Facts,
    bindings: &[Binding],
    entries: &[Entry],
) -> Result<()> {
    if !(1..=32).contains(&entries.len()) {
        return Err("stage count".into());
    }
    let mut done = Map::<u32, Set<usize>>::new();
    let mut current = None;
    let mut refs = Set::new();
    let mut points = Map::new();
    let mut modes = Set::new();
    for ins in list {
        match (ins.op, ins.a) {
            (Op::Function, [_, id, _, _]) if current.is_none() => {
                current = Some(*id);
            }
            (Op::FunctionEnd, []) => {
                let id = current.take().ok_or("end outside function")?;
                if done.insert(id, std::mem::take(&mut refs)).is_some() {
                    return Err("duplicate binary function".into());
                }
            }
            (Op::FunctionCall, [_, _, target, ..]) if current.is_some() => {
                let nested = done.get(target).ok_or("unresolved or cyclic shader call")?;
                refs.extend(nested);
            }
            (Op::Load, [_, _, id]) | (Op::AccessChain, [_, _, id, ..]) => {
                if current.is_none() {
                    return Err("access outside shader function".into());
                }
                if let Some(&v) = facts.slots.get(id) {
                    refs.insert(v);
                }
            }
            (Op::EntryPoint, [model, id, text @ ..]) => {
                let (name, ports) = entry_name(text)?;
                let stage = match spirv::ExecutionModel::from_u32(*model) {
                    Some(spirv::ExecutionModel::Vertex) if ports.len() == 4 => Stage::Vertex,
                    Some(spirv::ExecutionModel::Fragment) if ports.len() == 3 => Stage::Fragment,
                    _ => return Err(format!("invalid export {name}")),
                };
                if points.insert(name, (stage, *id)).is_some() {
                    return Err("duplicate entry name".into());
                }
            }
            (Op::ExecutionMode, [id, mode])
                if *mode == spirv::ExecutionMode::OriginUpperLeft as u32 && modes.insert(*id) => {}
            (
                Op::Function
                | Op::FunctionEnd
                | Op::FunctionCall
                | Op::EntryPoint
                | Op::ExecutionMode,
                _,
            ) => return Err("unexpected shader linkage".into()),
            _ => (),
        }
    }
    if current.is_some() || points.len() != entries.len() {
        return Err("incomplete shader inventory".into());
    }
    for entry in entries {
        let (kind, id) = points
            .remove(&entry.name)
            .ok_or_else(|| format!("missing shader entry {}", entry.name))?;
        if entry.kind != kind || modes.remove(&id) != (kind == Stage::Fragment) {
            return Err("entry model or origin".into());
        }
        let slots = done.get(&id).ok_or("missing shader body")?;
        let actual = slots
            .iter()
            .map(|&s| bindings[s].name.clone())
            .collect::<Set<_>>();
        if actual.len() != slots.len() || actual != entry.reads {
            return Err(format!(
                "{}: binary accesses differ from linked resources",
                entry.name
            ));
        }
    }
    if !modes.is_empty() {
        return Err("unbound execution mode".into());
    }
    Ok(())
}
