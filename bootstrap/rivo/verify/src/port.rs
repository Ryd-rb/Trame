//! Closed, bounded snapshot reader for the private check port.
use super::*;
use std::{
    fs,
    io::Read,
    path::{Component, Path},
};
const INPUT: [&str; 4] = ["source.trame", "source.um16", "post.trame", "plan.trc"];
const OUTPUT: [&str; 3] = ["code.bin", "target.trc", "map.trc"];
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    base: String,
    format: String,
    pins: Vec<(usize, String)>,
    profile: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Target {
    format: String,
    profile: String,
    rows: Vec<(usize, String, String)>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Map {
    base: String,
    format: String,
    plan: String,
    post: String,
    profile: String,
    source: String,
    spans: Vec<(usize, usize, usize)>,
    um16: String,
}
fn plain(m: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !m.is_symlink()
}
#[cfg(windows)]
#[allow(unsafe_code)]
fn single(f: &fs::File) -> Result<bool> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: borrowed, live handle; the OS fills one owned, correctly sized struct.
    if unsafe { GetFileInformationByHandle(f.as_raw_handle(), &mut info) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(info.nNumberOfLinks == 1)
}
#[cfg(unix)]
fn single(f: &fs::File) -> Result<bool> {
    use std::os::unix::fs::MetadataExt;
    Ok(f.metadata()?.nlink() == 1)
}
#[cfg(not(any(windows, unix)))]
fn single(_: &fs::File) -> Result<bool> {
    Err(Issue::pending("file identity unavailable"))
}
fn read(root: &Path, keys: &[&str]) -> Result<Closure> {
    need(
        !root.as_os_str().is_empty()
            && !root.components().any(|c| matches!(c, Component::ParentDir)),
        "path",
        "empty or parent path",
    )?;
    #[cfg(windows)]
    for c in root.components() {
        use std::path::Prefix;
        match c {
            Component::Prefix(prefix) => need(
                matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
                    && root.is_absolute(),
                "path",
                "local absolute drive required with prefix",
            )?,
            Component::Normal(n) => need(
                !n.to_string_lossy().contains(':') && !n.to_string_lossy().ends_with(['.', ' ']),
                "path",
                "ambiguous Win32 path",
            )?,
            _ => (),
        }
    }
    let root = std::env::current_dir()?.join(root);
    for dir in root.ancestors() {
        let m = fs::symlink_metadata(dir)?;
        need(
            plain(&m) && m.is_dir(),
            "path",
            "linked or non-directory component",
        )?
    }
    let mut map = Closure::new();
    for entry in fs::read_dir(&root)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| Issue::reject("files", "non-UTF8 name"))?;
        need(
            keys.contains(&name.as_str()) && !map.contains_key(&name),
            "files",
            "unexpected or duplicate file",
        )?;
        let m = fs::symlink_metadata(entry.path())?;
        need(plain(&m) && m.is_file(), "path", "regular files required")?;
        let mut options = fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.share_mode(1).custom_flags(0x00200000);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        let file = options.open(entry.path())?;
        let m = file.metadata()?;
        need(
            plain(&m) && m.is_file() && single(&file)?,
            "path",
            "linked file",
        )?;
        let mut data = vec![];
        file.take((LIMIT + 1) as u64).read_to_end(&mut data)?;
        if data.len() > LIMIT {
            return Err(Issue::pending("file exceeds 4 MiB"));
        }
        need(
            m.len() == data.len() as u64,
            "changed",
            "size changed during snapshot",
        )?;
        map.insert(name, data);
    }
    need(map.len() == keys.len(), "files", "incomplete directory")?;
    Ok(map)
}
pub fn check(u: &Path, out: &Path) -> Result<Report> {
    let a = read(u, &INPUT)?;
    let b = read(out, &OUTPUT)?;
    let report = check_bytes(&a, &b)?;
    need(
        a == read(u, &INPUT)? && b == read(out, &OUTPUT)?,
        "changed",
        "input changed during replay",
    )?;
    Ok(report)
}
pub fn check_bytes(u: &Closure, out: &Closure) -> Result<Report> {
    check_evidence(u, out, None)
}
pub fn check_evidence(u: &Closure, out: &Closure, claims: Option<&Claims>) -> Result<Report> {
    for (c, keys) in [(u, &INPUT[..]), (out, &OUTPUT[..])] {
        need(
            c.len() == keys.len() && keys.iter().all(|n| c.contains_key(*n)),
            "files",
            "closed input set required",
        )?;
        if c.values().any(|x| x.len() > LIMIT) {
            return Err(Issue::pending("input exceeds 4 MiB"));
        }
    }
    let bindings: BTreeMap<_, _> = u
        .iter()
        .chain(out)
        .map(|(n, b)| (n.clone(), Artifact::bind(n, b)))
        .collect();
    let p: Plan = parse(&u["plan.trc"])?;
    let m: Map = parse(&out["map.trc"])?;
    let t: Target = parse(&out["target.trc"])?;
    need(
        p.format == "rivo.m2/1" && m.format == "rivo.map/1" && t.format == "rivo.target/1",
        "format",
        "wrong version",
    )?;
    need(
        p.profile == m.profile && p.profile == t.profile && p.base == m.base,
        "layout",
        "profile or base differs",
    )?;
    for (n, h) in [
        ("plan.trc", m.plan),
        ("source.trame", m.source),
        ("source.um16", m.um16),
        ("post.trame", m.post),
    ] {
        if bindings[n].sha256 != h {
            return Err(Issue::reject("binding", format!("stale {n}")));
        }
    }
    let profile = Profile::parse(&p.profile)?;
    let code = &out["code.bin"];
    let end = code.len();
    let loaded = disassemble(profile, code)?;
    let mut target = vec![];
    let mut next = 0;
    for (pc, name, data) in t.rows {
        let raw = hex(&data)?;
        need(
            pc == next && code.get(pc..pc + raw.len()) == Some(&raw),
            "selection",
            "row offset or bytes differ",
        )
        .map_err(|e| e.at(pc))?;
        let inst = decode::one(profile, pc, &raw).map_err(|e| e.at(pc))?;
        need(
            inst.size == raw.len() && inst.mnemonic == name,
            "opcode",
            "one exact base instruction per row",
        )
        .map_err(|e| e.at(pc))?;
        next += raw.len();
        target.push(inst);
    }
    need(next == end, "selection", "omitted instruction")?;
    let count = core16::parse_program(&u["post.trame"])?
        .instructions()
        .len();
    let mut prior = 0;
    let mut represented = vec![false; count];
    for &(source, start, stop) in &m.spans {
        need(
            (source == 64 || source < count)
                && start == prior
                && stop > start
                && (stop == end || loaded.binary_search_by_key(&stop, |i| i.pc).is_ok()),
            "spans",
            "expected aligned contiguous spans bound to post PCs",
        )?;
        if source != 64 {
            represented[source] = true;
        }
        prior = stop;
    }
    need(prior == end, "spans", "image not fully partitioned")?;
    let pins = p
        .pins
        .iter()
        .map(|(o, s)| Ok((*o, hex(s)?)))
        .collect::<Result<Vec<_>>>()?;
    let assets = [
        "source.trame",
        "source.um16",
        "post.trame",
        "target.trc",
        "code.bin",
    ]
    .map(|n| bindings[n].clone());
    let mut report = replay::verify(
        Subject {
            portable: [&u["source.trame"], &u["source.um16"], &u["post.trame"]],
            profile,
            base: address(&p.base)?,
            code,
            target,
            pins,
            max_ticks: 64,
            bindings,
        },
        assets,
        claims,
    )?;
    // A named origin must have a concrete joint path. Do not equate step
    // counts or require a one-to-one mapping for speculative / fused code.
    let mut witnessed = vec![false; m.spans.len()];
    for cut in &report.cuts {
        let mut present = [false; 65];
        present[64] = true;
        for &(pc, _) in &cut.postopt {
            present[pc] = true
        }
        for &(pc, _) in &cut.binary {
            let j = m.spans.partition_point(|x| x.2 <= pc);
            witnessed[j] |= present[m.spans[j].0];
        }
    }
    need(
        witnessed.iter().all(|x| *x),
        "spans",
        "claimed origin never co-executes with its range",
    )?;
    report.spans = m.spans;
    report.eliminated = (0..count).filter(|&i| !represented[i]).collect();
    Ok(report)
}
