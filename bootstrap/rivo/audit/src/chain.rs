use super::*;
use process::{Tool, invoke};
use source::{Source, id};
use store::{Tree, difference, take};
const ABI: &str = "rivo.sys-x64/1";
const CLASS: &str = "frozen-recompile/1";
struct Generation {
    files: Tree,
    result: Vec<u8>,
    successor: Vec<u8>,
    capacity: u64,
    fuel: u64,
}
fn site(row: &[V], src: &Source, synthetic: bool) -> Result<()> {
    let m = id(&row[0])?;
    let f = id(&row[1])?;
    let s = id(&row[2])?;
    require(
        (synthetic && m == "host" && f == "host" && matches!(s, "entry" | "fuel"))
            || src.sites.contains(&(m.into(), f.into(), s.into())),
        "site.unknown",
    )
}
fn image(bytes: &[u8], code: &[u8], src: &Source) -> Result<()> {
    let raw = parse(bytes)?;
    let m = record(
        &raw,
        &["abi", "base", "code", "entry", "format", "sites", "source"],
        "rivo.sys-image/1",
    )?;
    require(
        m["abi"].string()? == ABI && m["base"].string()? == "0000000000010000",
        "target",
    )?;
    pin(
        &m["source"],
        &src.files["frozen/manifest.trc"],
        "image.source",
    )?;
    pin(&m["code"], code, "image.code")?;
    let mut end = 0;
    let mut entry = false;
    let size = code.len() as u64;
    for r in m["sites"].array()? {
        let row = tuple::<5>(r)?;
        site(row, src, true)?;
        let start = num(&row[3])?;
        entry |= start == num(&m["entry"])?;
        let next = num(&row[4])?;
        require(start == end && start < next && next <= size, "sites.range")?;
        end = next;
    }
    require(entry && end == size, "image.layout")
}

#[derive(PartialEq)]
struct Buffer {
    cap: u64,
    bytes: Vec<u8>,
    read: u64,
    write: u64,
}
fn buffer(v: &V) -> Result<Buffer> {
    let [c, x, r, w] = tuple(v)?;
    let b = Buffer {
        cap: num(c)?,
        bytes: hex(x.string()?)?,
        read: num(r)?,
        write: num(w)?,
    };
    require(
        b.bytes.len() as u64 <= b.cap && b.read <= b.cap && b.write <= b.cap,
        "buffer.bounds",
    )?;
    Ok(b)
}
fn scalars(v: &V, types: &[String], buffers: &[Buffer]) -> Result<()> {
    let args = v.array()?;
    require(args.len() == types.len(), "job.arity")?;
    for (a, t) in args.iter().zip(types) {
        match (a.array()?, t.as_str()) {
            ([tag, i, x], "ptr") if tag.string()? == "ptr" => {
                let i = usize::try_from(num(i)?).map_err(|_| bad("pointer.index"))?;
                let offset = num(x)?;
                require(
                    buffers.get(i).is_some_and(|b| offset <= b.cap),
                    "pointer.range",
                )?
            }
            ([tag, V::Bool(_)], "bool") if tag.string()? == "bool" => {}
            ([tag, n], ty) if tag.string()? == "int" => source::decimal(ty, n.string()?)?,
            _ => return Err(bad("job.scalar")),
        }
    }
    Ok(())
}

fn observations(job: &[u8], result: &[u8], src: &Source) -> Result<(Vec<u8>, u64, u64)> {
    let j = parse(job)?;
    let m = record(&j, &["args", "buffers", "format", "fuel"], "rivo.job/1")?;
    let fuel = num(&m["fuel"])?;
    let start = tuple::<2>(&m["buffers"])?;
    let before = [buffer(&start[0])?, buffer(&start[1])?];
    let [input, output] = &before;
    difference(&src.frame, &input.bytes, "frame.input")?;
    require(
        input.cap == input.bytes.len() as u64
            && input.read == input.cap
            && input.write == 0
            && output.bytes.is_empty()
            && output.write == output.cap,
        "job.grants",
    )?;
    let capacity = input
        .cap
        .checked_add(output.cap)
        .ok_or_else(|| bad("capacity.overflow"))?;
    if capacity > 64 * 1024 * 1024 || fuel > 1_000_000_000 {
        return Err(open("job.limit"));
    }
    scalars(&m["args"], &src.inputs, &before)?;
    let r = parse(result)?;
    let m = record(
        &r,
        &["buffers", "format", "returns", "status", "ticks", "trace"],
        "rivo.result/1",
    )?;
    let end = tuple::<2>(&m["buffers"])?;
    let after = [buffer(&end[0])?, buffer(&end[1])?];
    let ticks = num(&m["ticks"])?;
    let trace = m["trace"].array()?;
    require(ticks == trace.len() as u64 && ticks <= fuel, "ticks")?;
    for event in trace {
        site(tuple::<3>(event)?, src, false)?
    }
    let status = m["status"].string()?;
    if status != "ok" {
        require(
            before == after && m["returns"].array()?.is_empty(),
            "fault.commit",
        )?;
        require(
            matches!(
                status,
                "overflow"
                    | "bounds"
                    | "alignment"
                    | "uninitialized"
                    | "grant"
                    | "division-by-zero"
                    | "shift"
                    | "cast"
                    | "identity"
                    | "boolean"
                    | "memory.bounds"
                    | "memory.alignment"
                    | "memory.uninitialized"
                    | "memory.permission"
                    | "fuel"
                    | "unresolved"
                    | "ask_human"
                    | "stop"
            ),
            "fault.name",
        )?;
        return Err(open("run.stopped").at(format!("recorded only: {status}")));
    }
    require(
        ticks > 0
            && input == &after[0]
            && output.cap == after[1].cap
            && output.read == after[1].read
            && output.write == after[1].write,
        "result.grants",
    )?;
    scalars(&m["returns"], &src.outputs, &after)?;
    require(!after[1].bytes.is_empty(), "result.empty")?;
    let [_, out] = after;
    Ok((out.bytes, capacity, fuel))
}

fn generation(tree: &mut Tree, src: &Source, i: usize, row: &V) -> Result<Generation> {
    let names = [
        "compiler/manifest.trc",
        "job.trc",
        "result.trc",
        "dependencies.trc",
    ];
    let mut files = Tree::new();
    for (name, h) in names.into_iter().zip(tuple::<4>(row)?) {
        let data = take(tree, &format!("gen{i}/{name}"))?;
        pin(h, &data, "generation.digest").map_err(|e| e.at(name))?;
        files.insert(name.into(), data);
    }
    let code = take(tree, &format!("gen{i}/compiler/code.bin"))?;
    image(&files["compiler/manifest.trc"], &code, src)?;
    files.insert("compiler/code.bin".into(), code);
    let deps = parse(&files["dependencies.trc"])?;
    let list = record(&deps, &["files", "format"], "rivo.deps/1")?["files"].array()?;
    let mut prev = "";
    for row in list {
        let [name, h] = tuple(row)?;
        let name = name.string()?;
        for part in name.split('/') {
            store::component(part)?
        }
        require(name > prev, "host.order")?;
        prev = name;
        let path = format!("host/{name}");
        let data = take(tree, &format!("gen{i}/{path}"))?;
        pin(h, &data, "host.digest")?;
        files.insert(path, data);
    }
    if list.is_empty() {
        take(tree, &format!("gen{i}/host/"))?;
        files.insert("host/".into(), Vec::new());
    }
    let result = take(&mut files, "result.trc")?;
    let (successor, capacity, fuel) = observations(&files["job.trc"], &result, src)?;
    Ok(Generation {
        files,
        result,
        successor,
        capacity,
        fuel,
    })
}

fn policy(src: &Source, gens: &[Generation], root: &Path) -> Result<(Tool, Tool, u64, String)> {
    let path = process::configured("RIVO_AUDIT_POLICY")?;
    require(Path::new(&path).is_absolute(), "policy.absolute")?;
    let policy = store::root(Path::new(&path))?;
    require(!policy.starts_with(root), "policy.inside")?;
    let bytes = store::read(&policy, 65536)?;
    let hash = sha(&bytes);
    require(
        process::configured("RIVO_AUDIT_POLICY_SHA256")? == hash,
        "policy.pin",
    )?;
    let raw = parse(&bytes)?;
    let m = record(
        &raw,
        &[
            "abi",
            "checker",
            "class",
            "format",
            "generations",
            "grammar",
            "limits",
            "runner",
            "source",
        ],
        "rivo.audit/1",
    )?;
    require(
        m["abi"].string()? == ABI && m["class"].string()? == CLASS,
        "policy.profile",
    )?;
    pin(&m["source"], &src.frame, "policy.source")?;
    let grammar: [&[u8]; 3] = [
        include_bytes!("../../../../progress/0001-compact.md"),
        include_bytes!("../../../../design/spec/13-systems-format.md"),
        include_bytes!("../../../../design/spec/15-lowering.md"),
    ];
    for (h, doc) in tuple::<3>(&m["grammar"])?.iter().zip(grammar) {
        pin(h, doc, "policy.grammar")?
    }
    let [cap, fuel, ms] = tuple(&m["limits"])?;
    let ms = num(ms)?;
    require((1..=120_000).contains(&ms), "policy.timeout")?;
    for (i, (g, pins)) in gens.iter().zip(tuple::<3>(&m["generations"])?).enumerate() {
        let [im, j, d] = tuple(pins)?;
        pin(im, &g.files["compiler/manifest.trc"], "policy.generation").map_err(|e| e.at(i))?;
        pin(j, &g.files["job.trc"], "policy.job")?;
        pin(d, &g.files["dependencies.trc"], "policy.host")?;
        require(
            g.capacity <= num(cap)? && g.fuel <= num(fuel)?,
            "policy.budget",
        )?;
        if i > 0 {
            for (name, bytes) in &g.files {
                if name.starts_with("host/") && !bytes.is_empty() {
                    require(bytes != &gens[0].files["compiler/code.bin"], "host.stage0")?;
                }
            }
        }
    }
    let runner = Tool::load(&m["runner"], root)?;
    let checker = Tool::load(&m["checker"], root)?;
    require(runner.hash != checker.hash, "tool.roles")?;
    Ok((runner, checker, ms, hash))
}

pub fn check(path: &Path) -> Result<(&'static str, String)> {
    let root = store::root(path)?;
    let mut tree = store::snapshot(&root)?;
    let manifest = take(&mut tree, "manifest.trc")?;
    let doc = parse(&manifest)?;
    let m = record(&doc, &["format", "generations", "source"], "rivo.chain/1")?;
    let src = source::decode(&mut tree)?;
    pin(
        &m["source"],
        &src.files["frozen/manifest.trc"],
        "chain.source",
    )?;
    let mut gens = vec![];
    for (i, row) in tuple::<3>(&m["generations"])?.iter().enumerate() {
        gens.push(generation(&mut tree, &src, i, row).map_err(|e| e.at(format!("gen{i}")))?)
    }
    if let Some(extra) = tree.keys().next() {
        return Err(bad("tree.surplus").at(extra));
    }
    for (i, g) in gens.iter().enumerate() {
        difference(
            &gens[(i + 1).min(2)].files["compiler/code.bin"],
            &g.successor,
            "lineage",
        )
        .map_err(|e| e.at(format!("gen{i} output")))?;
        if i > 0 {
            for name in ["job.trc", "dependencies.trc"] {
                difference(&gens[0].files[name], &g.files[name], "rebuild.inputs")
                    .map_err(|e| e.at(format!("gen{i}/{name}")))?;
            }
        }
    }
    for name in ["compiler/code.bin", "compiler/manifest.trc"] {
        difference(&gens[1].files[name], &gens[2].files[name], "fixed.point")
            .map_err(|e| e.at(name))?;
    }
    difference(&gens[1].result, &gens[2].result, "confirmation.result")?;
    let (runner, checker, ms, policy) = policy(&src, &gens, &root)
        .map_err(|e| e.at("partial bootstrap, recorded fixed point only"))?;
    let mut evidence = format!(
        "class={CLASS} chain={} frozen={} policy={policy} runner={} checker={} recordedFixedPoint=equal theorem=unresolved hostClosure=unresolved services=OS,loader,runner,checker",
        sha(&manifest),
        sha(&src.frame),
        runner.hash,
        checker.hash
    );
    #[cfg(windows)]
    process::restrict_children()?;
    let mut last = None;
    for (i, g) in gens.iter().enumerate() {
        let mut inputs = g.files.clone();
        if let Some(bytes) = last.take() {
            inputs.insert("compiler/code.bin".into(), bytes);
        }
        let context = format!(
            "gen{i} image={} job={} host={}",
            sha(&inputs["compiler/manifest.trc"]),
            sha(&inputs["job.trc"]),
            sha(&inputs["dependencies.trc"])
        );
        let mut stage = || -> Result<(Vec<u8>, String)> {
            let actual = invoke(&runner, &inputs, "run", i, ms, &policy)?;
            difference(&g.result, &actual, "replay.difference")?;
            let (next, _, _) = observations(&inputs["job.trc"], &actual, &src)?;
            difference(&g.successor, &next, "replay.output")?;
            inputs.extend(src.files.clone());
            inputs.insert("result.trc".into(), actual.clone());
            invoke(&checker, &inputs, "check", i, ms, &policy)?;
            Ok((next, sha(&actual)))
        };
        let (next, h) = stage().map_err(|e| e.at(format!("{evidence} {context}")))?;
        evidence.push_str(&format!(
            " {context} result={h} replay=equal translation=checked"
        ));
        last = Some(next);
    }
    Ok((
        "replay.match",
        format!("{evidence} replayFixedPoint=equal partialBootstrap=yes"),
    ))
}
