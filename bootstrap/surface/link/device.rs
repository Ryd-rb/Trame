//! Device-only surface plan. No host kernel, GPU binding or command index
//! can be supplied dynamically by a packet.
use super::*;
use trame_gpu::compute::{self, Entry, Launch, Layout, Program, Storage};

pub struct Device {
    pub graphics: Module,
    pub source: Vec<u8>,
    pub plan: String,
    pub modules: Vec<(String, compute::Module)>,
}
#[derive(Clone, Debug)]
struct Dispatch {
    kernel: usize,
    groups: [u32; 3],
    indirect: Option<u32>,
}
fn dims(x: &Value, y: &Value, z: &Value, max: usize) -> Result<[u32; 3]> {
    Ok([
        number(x, 1, max)? as u32,
        number(y, 1, max)? as u32,
        number(z, 1, max)? as u32,
    ])
}
fn expand(
    rows: &[Value],
    entries: &[Entry],
    layout: &Layout,
    out: &mut Vec<Dispatch>,
    depth: u32,
) -> Result<()> {
    if depth > 4 {
        return Err("graph repeat depth".into());
    }
    for row in rows {
        if out.len() >= 4096 {
            return Err("dispatch limit".into());
        }
        let (op, args) = list(row)?.split_first().ok_or("empty command")?;
        if name(op)? == "repeat" {
            let [count, body] = args else {
                return Err("repeat count and commands".into());
            };
            let body = list(body)?;
            if body.is_empty() {
                return Err("empty repetition".into());
            }
            for _ in 0..number(count, 1, 1024)? {
                expand(body, entries, layout, out, depth + 1)?
            }
            continue;
        }
        let (n, dimspec) = args.split_first().ok_or("expected kernel")?;
        let n = name(n)?;
        let kernel = entries
            .iter()
            .position(|e| e.name == n)
            .ok_or_else(|| format!("unknown compute entry {n}"))?;
        let (groups, indirect) = match (name(op)?, dimspec) {
            ("run", [x, y, z]) => (dims(x, y, z, i32::MAX as usize)?, None),
            ("via", [slot]) => {
                let key = name(slot)?;
                let (i, l) = layout
                    .launches
                    .iter()
                    .enumerate()
                    .find(|(_, l)| l.name == key)
                    .ok_or("unknown indirect record")?;
                (l.max, Some(3 * i as u32))
            }
            _ => return Err("invalid device command".into()),
        };
        if (0..3).any(|axis| groups[axis] > i32::MAX as u32 / entries[kernel].local[axis]) {
            return Err(format!("global coordinate overflow in {n}"));
        }
        out.push(Dispatch {
            kernel,
            groups,
            indirect,
        })
    }
    Ok(())
}
fn emit(plan: &mut String, label: &str, commands: &[Dispatch]) {
    write!(plan, "{label}:&[").unwrap();
    for d in commands {
        writeln!(
            plan,
            "Dispatch{{kernel:{},groups:{:?},indirect:{:?}}},",
            d.kernel, d.groups, d.indirect
        )
        .unwrap()
    }
    plan.push_str("],\n");
}
pub fn link(root: &str, mut fetch: impl FnMut(&str) -> Result<Vec<u8>>) -> Result<Device> {
    let app = record(
        &fetch(root)?,
        b"!d2 ",
        &[
            "name", "title", "kernels", "graphics", "memory", "images", "labels", "report",
            "entries", "indirect", "startup", "frame", "loop",
        ],
    )?;
    name(&app["name"])?;
    let gpu_id = name(&app["graphics"])?;
    let mut names = BTreeSet::from([root.to_ascii_lowercase()]);
    if !names.insert(gpu_id.to_ascii_lowercase()) {
        return Err("duplicate graphics file".into());
    }
    let source = fetch(gpu_id)?;
    let graphics = trame_gpu::compile(&source)?;
    if graphics.name != gpu_id {
        return Err("graphics name mismatch".into());
    }
    let mut layout = Layout {
        storage: vec![],
        launches: vec![],
        passes: 0,
    };
    for row in list(&app["indirect"])? {
        let [n, x, y, z] = list(row)? else {
            return Err("indirect record needs name and maxima".into());
        };
        layout.launches.push(Launch {
            name: name(n)?.into(),
            max: dims(x, y, z, i32::MAX as usize)?,
        });
    }
    if layout.launches.len() > 256 {
        return Err("indirect record limit".into());
    }
    for row in list(&app["loop"])? {
        if let [op, _, _, _, _, args, ..] = list(row)?
            && op.as_str() == Some("draw")
            && args.is_array()
        {
            layout.passes += 1
        }
    }
    let mut c = Context {
        private_words: Some(layout.private_words() as usize),
        ..Default::default()
    };
    writeln!(
        c.plan,
        "pub const TITLE:&str={:?};",
        text(&app["title"], 128)?
    )
    .unwrap();
    let events = c.resources(&app, &graphics)?;
    let report = c
        .words
        .get(name(&app["report"])?)
        .filter(|w| w.writable && w.len <= 256)
        .ok_or("expected writable report of 1..256 words")?
        .slot;
    let mut sorted = c.words.iter().collect::<Vec<_>>();
    sorted.sort_by_key(|(_, w)| w.slot);
    for (n, w) in sorted {
        layout.storage.push(Storage {
            name: n.clone(),
            words: w.len as u32,
            writable: w.writable,
        })
    }
    let mut program = Program::default();
    for (n, v) in &c.consts {
        program.define(n, v.clone())?
    }
    for module in list(&app["kernels"])? {
        let id = name(module)?;
        if !names.insert(id.to_ascii_lowercase()) {
            return Err("duplicate compute import".into());
        }
        let bytes = fetch(id)?;
        program
            .import(id, &bytes)
            .map_err(|e| format!("{id}: {e}"))?;
    }
    c.consts.clone_from(program.constants());
    c.frame(&app, &graphics, events)?;
    let mut entries = vec![];
    let mut seen = BTreeSet::new();
    for row in list(&app["entries"])? {
        let [n, x, y, z, shared, count, ro, rw] = list(row)? else {
            return Err(
                "entry requires name, local XYZ, shared words, iteration limit, reads and writes"
                    .into(),
            );
        };
        let n = name(n)?;
        if !seen.insert(n) || seen.len() > 256 || n == "TrameDraw" {
            return Err("duplicate, reserved or excess entry".into());
        }
        let bindings = |v: &Value| {
            list(v)?
                .iter()
                .map(|n| name(n).map(String::from))
                .collect::<Result<Vec<_>>>()
        };
        entries.push(Entry {
            name: n.into(),
            local: dims(x, y, z, 1024)?,
            shared_words: number(shared, 0, 16384)? as u32,
            iterations: number(count, 1, 16777216)? as u32,
            reads: bindings(ro)?,
            writes: bindings(rw)?,
            single: false,
        });
    }
    let mut startup = vec![];
    let mut frame = vec![];
    expand(list(&app["startup"])?, &entries, &layout, &mut startup, 0)?;
    expand(list(&app["frame"])?, &entries, &layout, &mut frame, 0)?;
    if frame.is_empty() {
        return Err("missing compute frame".into());
    }
    let mut modules = vec![];
    let mut size = 0usize;
    for (i, e) in entries.iter_mut().enumerate() {
        let commands = startup.iter().chain(&frame).filter(|d| d.kernel == i);
        if commands.clone().next().is_none() {
            return Err(format!("unused entry {}", e.name));
        }
        e.single = e.local == [1; 3]
            && commands
                .into_iter()
                .all(|d| d.groups == [1; 3] && d.indirect.is_none());
        let binary = program
            .compile(&layout, e)
            .map_err(|error| format!("{}: {error}", e.name))?;
        size += binary.words.len();
        if size > 16_777_216 {
            return Err("compute graph binary limit".into());
        }
        modules.push((e.name.clone(), binary));
    }
    let mut used = BTreeSet::new();
    for phase in [&startup, &frame] {
        let mut ready = BTreeSet::new();
        for d in phase {
            if let Some(at) = d.indirect {
                let slot = &layout.launches[at as usize / 3].name;
                if !ready.contains(slot) {
                    return Err(format!("indirect record {slot} used before producer"));
                }
                if modules[d.kernel].1.producers.contains(slot) {
                    return Err("indirect argument alias".into());
                }
                used.insert(slot.clone());
            }
            ready.extend(modules[d.kernel].1.producers.iter().cloned());
        }
    }
    if used.len() != layout.launches.len() {
        return Err("unused indirect record".into());
    }
    if !c.dynamic.is_empty() {
        let binary = program.draws(&layout, &c.dynamic)?;
        frame.push(Dispatch {
            kernel: modules.len(),
            groups: [1; 3],
            indirect: None,
        });
        modules.push(("TrameDraw".into(), binary));
    }
    writeln!(c.plan,"pub static COMPUTE:Option<&ComputePlan>=Some(&ComputePlan{{report:{report},indirect:{},draw_base:{},kernels:&[",layout.storage.len(),layout.draw_base()).unwrap();
    for (i, (n, module)) in modules.iter().enumerate() {
        let (local, shared) = entries
            .get(i)
            .map_or(([1; 3], 0), |e| (e.local, e.shared_words));
        writeln!(c.plan,"Kernel{{name:{n:?},local:{local:?},shared_words:{shared},int64:{},code:include_bytes!(concat!(env!(\"OUT_DIR\"),\"/compute-{i}.spv\"))}},",module.int64).unwrap();
    }
    c.plan.push_str("],\n");
    emit(&mut c.plan, "startup", &startup);
    emit(&mut c.plan, "frame", &frame);
    c.plan.push_str("});\n");
    Ok(Device {
        graphics,
        source,
        plan: c.plan,
        modules,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const PLAN: &str = include_str!("../compute/main.trame");
    fn compile(src: &str) -> Result<Device> {
        link("main", |n| {
            Ok(match n {
                "main" => src.as_bytes(),
                "parallel" => include_bytes!("../compute/parallel.trame"),
                "helper" => include_bytes!("../compute/helper.trame"),
                "graph" => include_bytes!("../compute/graph.trame"),
                _ => return Err(format!("unknown import {n}")),
            }
            .to_vec())
        })
    }
    #[test]
    fn closed_graph_has_no_host_calls() {
        let d = compile(PLAN).unwrap();
        assert_eq!(d.graphics.name, "graph");
        assert!(d.source.starts_with(b"!g2 "));
        assert_eq!(d.modules.len(), 5);
        assert!(d.plan.contains("indirect:Some(0)"));
        assert_eq!(d.plan.matches("retain:true").count(), 1);
        assert!(!d.plan.contains("flat::"));
        assert!(!d.plan.contains("pub fn frame"));
        for (from, to) in [
            ("run control 1 1 1", "run control 2 1 1"),
            ("via prefix dispatch", "via prefix missing"),
            (
                "  run control 1 1 1\n  via prefix dispatch",
                "  via prefix dispatch\n  run control 1 1 1",
            ),
            ("dispatch 1 1 1", "dispatch 0 1 1"),
            ("report status", "report input"),
            ("Instances 1 opaque retain", "Instances 2 opaque retain"),
            (":3 status Instances 1 opaque retain", "1 opaque retain"),
            ("opaque retain", "opaque always"),
            ("blend always", "blend retain"),
            ("opaque always", "opaque retain"),
            ("opaque retain", "opaque :2 status Instances"),
            ("  poll input", "  poll input; call helper input"),
            (
                "  run inspect 1 1 1",
                "  repeat 1024 ::\n    repeat 5 ::\n      run inspect 1 1 1",
            ),
            (
                "run init 1 1 1\nframe ::\n  run control 1 1 1",
                "run init 1 1 1\n  run control 1 1 1\nframe ::",
            ),
        ] {
            assert!(PLAN.contains(from));
            assert!(compile(&PLAN.replace(from, to)).is_err(), "accepted {to}")
        }
    }
}
