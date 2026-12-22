use crate::{Error, Inputs, Result, Selection, Submission, plan};
use std::fs::{self, File, Metadata};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
const NAMES: [&str; 4] = ["source.trame", "source.um16", "post.trame", "plan.trc"];
fn bad() -> Error {
    Error::reject("path", "unsafe, non-regular or unexpected path")
}
fn link(m: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        m.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        m.is_symlink()
    }
}
fn validate(path: &Path) -> Result<()> {
    if path.as_os_str().is_empty() {
        return Err(bad());
    }
    for c in path.components() {
        match c {
            Component::ParentDir => return Err(bad()),
            #[cfg(windows)]
            Component::Prefix(p)
                if !matches!(p.kind(), std::path::Prefix::Disk(_)) || !path.is_absolute() =>
            {
                return Err(bad());
            }
            #[cfg(windows)]
            Component::Normal(s)
                if {
                    let t = s.to_string_lossy();
                    t.contains(':') || t.ends_with(['.', ' '])
                } =>
            {
                return Err(bad());
            }
            _ => {}
        }
    }
    Ok(())
}
fn directory(p: &Path) -> Result<PathBuf> {
    validate(p)?;
    let dir = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()?.join(p)
    };
    for a in dir.ancestors() {
        let m = fs::symlink_metadata(a)?;
        if link(&m) || !m.is_dir() {
            return Err(bad());
        }
    }
    Ok(dir.canonicalize()?)
}
fn read(path: &Path) -> Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path)?;
    if link(&meta) || !meta.is_file() {
        return Err(bad());
    }
    let file = File::open(path)?;
    #[cfg(windows)]
    let links = winapi_util::file::information(&file)?.number_of_links();
    #[cfg(unix)]
    let links = {
        use std::os::unix::fs::MetadataExt;
        file.metadata()?.nlink()
    };
    #[cfg(not(any(windows, unix)))]
    let links = 0;
    if links != 1 {
        return Err(bad());
    }
    let mut data = vec![];
    file.take(trame_compact::LIMIT as u64 + 1)
        .read_to_end(&mut data)?;
    if data.len() > trame_compact::LIMIT {
        return Err(Error::unsupported("4 MiB limit"));
    }
    Ok(data)
}
fn destination(u: &Path, out: &Path) -> Result<PathBuf> {
    validate(out)?;
    let parent = out.parent().ok_or_else(bad)?;
    let parent = directory(if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    })?;
    if parent.starts_with(u) {
        return Err(bad());
    }
    // Also compare canonical ancestors case-insensitively on Windows.
    #[cfg(windows)]
    for p in parent.ancestors() {
        if p.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(&u.as_os_str().to_string_lossy())
        {
            return Err(bad());
        }
    }
    let path = parent.join(out.file_name().ok_or_else(bad)?);
    match fs::symlink_metadata(&path) {
        Ok(_) => Err(Error::reject("collision", "destination exists")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(path),
        Err(e) => Err(e.into()),
    }
}
#[cfg(target_os = "linux")]
fn install(tmp: &Path, out: &Path) -> Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    renameat_with(CWD, tmp, CWD, out, RenameFlags::NOREPLACE).map_err(std::io::Error::from)?;
    Ok(())
}
#[cfg(windows)]
fn install(tmp: &Path, out: &Path) -> Result<()> {
    // Windows directory renames cannot replace an existing directory.
    fs::rename(tmp, out)?;
    Ok(())
}
#[cfg(not(any(windows, target_os = "linux")))]
fn install(_tmp: &Path, _out: &Path) -> Result<()> {
    Err(Error::unsupported("directory commit"))
}

static NEXT: AtomicU64 = AtomicU64::new(0);
fn commit(out: &Path, write: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let parent = out.parent().ok_or_else(bad)?;
    let tmp = parent.join(format!(
        ".rivo-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    if tmp == out {
        return Err(bad());
    }
    fs::create_dir(&tmp)?;
    let result = write(&tmp).and_then(|_| install(&tmp, out));
    if result.is_err() {
        // Only remove owned regular files. Never descend into a substituted tree.
        let _ = cleanup(&tmp);
    }
    result
}
fn cleanup(tmp: &Path) -> Result<()> {
    if link(&fs::symlink_metadata(tmp)?) {
        return Err(bad());
    }
    for entry in fs::read_dir(tmp)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_str().ok_or_else(bad)?;
        if !matches!(name, "code.bin" | "target.trc" | "map.trc" | "evidence.trc")
            && !(name.starts_with("cut-")
                && name.ends_with(".trc")
                && name.len() == 13
                && name.as_bytes()[4..9].iter().all(u8::is_ascii_digit))
        {
            return Err(bad());
        }
        let m = fs::symlink_metadata(entry.path())?;
        if link(&m) || !m.is_file() {
            return Err(bad());
        }
        fs::remove_file(entry.path())?;
    }
    fs::remove_dir(tmp)?;
    Ok(())
}
fn save(dir: &Path, name: &str, data: &[u8]) -> Result<()> {
    let mut f = File::create_new(dir.join(name))?;
    f.write_all(data)?;
    f.sync_all()?;
    Ok(())
}
/// Callers exclusively control both parents and freeze U for this invocation.
pub fn emit(u: &Path, out: &Path) -> Result<Submission> {
    let u = directory(u)?;
    let out = destination(&u, out)?;
    let mut seen = [false; 4];
    for e in fs::read_dir(&u)? {
        let name = e?.file_name();
        let i = NAMES
            .iter()
            .position(|&n| name.to_str() == Some(n))
            .ok_or_else(bad)?;
        if seen[i] {
            return Err(bad());
        }
        seen[i] = true;
    }
    if seen.contains(&false) {
        return Err(bad());
    }
    let data = NAMES.map(|n| read(&u.join(n)));
    let [a, b, c, d] = data;
    let (a, b, c, d) = (a?, b?, c?, d?);
    let inputs = Inputs {
        source: &a,
        um16: &b,
        post: &c,
        plan: &d,
    };
    let result = plan(inputs)?.select(Selection::Auto)?.seal()?.submit()?;
    commit(&out, |dir| {
        save(dir, "code.bin", &result.code)?;
        save(dir, "target.trc", &result.target)?;
        save(dir, "map.trc", &result.map)
    })?;
    Ok(result)
}
/// Separate development evidence. OUT remains a closed three-file directory.
pub fn write_evidence(s: &Submission, u: &Path, out: &Path, path: &Path) -> Result<()> {
    destination(&directory(out)?, path)?;
    let path = destination(&directory(u)?, path)?;
    let output = directory(out)?;
    for (name, key) in NAMES.into_iter().zip(["source", "um16", "post", "plan"]) {
        if s.seal.selected.plan.bindings[key] != crate::digest(&read(&u.join(name))?) {
            return Err(Error::reject("evidence", "changed input"));
        }
    }
    for (name, expected) in [
        ("code.bin", s.code()),
        ("target.trc", s.target()),
        ("map.trc", s.map()),
    ] {
        if read(&output.join(name))? != expected {
            return Err(Error::reject("evidence", "changed output"));
        }
    }
    commit(&path, |dir| {
        save(dir, "evidence.trc", &s.evidence()?)?;
        for i in 0..s.cut_count() {
            save(dir, &format!("cut-{i:05}.trc"), &s.cut(i)?)?
        }
        Ok(())
    })
}
