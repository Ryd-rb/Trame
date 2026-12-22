//! Private, quiescent harness directories. Each path component must already
//! be a plain directory except for the fresh output leaf.
use super::*;
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Component, PathBuf},
};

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
fn directory(p: &Path) -> Result<PathBuf> {
    let mut at = PathBuf::new();
    #[cfg(windows)]
    {
        use std::path::Prefix;
        if let Some(Component::Prefix(prefix)) = p.components().next() {
            ensure(
                matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
                    && p.is_absolute(),
                "path.prefix",
            )?;
        }
    }
    for c in p.components() {
        ensure(!matches!(c, Component::ParentDir), "path.traversal")?;
        at.push(c);
        if matches!(c, Component::Normal(_) | Component::CurDir) {
            let m = fs::symlink_metadata(&at)?;
            ensure(plain(&m) && m.is_dir(), "path.directory")?;
        }
    }
    Ok(fs::canonicalize(if p.as_os_str().is_empty() {
        Path::new(".")
    } else {
        p
    })?)
}
fn read_one(path: &Path) -> Result<Vec<u8>> {
    let meta = fs::symlink_metadata(path)?;
    ensure(plain(&meta) && meta.is_file(), "input.link")?;
    let file = File::open(path)?;
    #[cfg(windows)]
    ensure(
        winapi_util::file::information(&file)?.number_of_links() == 1,
        "input.link",
    )?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure(file.metadata()?.nlink() == 1, "input.link")?;
    }
    let mut data = Vec::new();
    file.take(compact::LIMIT as u64 + 1)
        .read_to_end(&mut data)?;
    if data.len() > compact::LIMIT {
        return Err(unresolved("input exceeds 4 MiB"));
    }
    Ok(data)
}
pub(super) fn read(input: &Path) -> Result<[Vec<u8>; 4]> {
    const NAMES: [&str; 4] = ["source.trame", "source.um16", "post.trame", "plan.trc"];
    ensure(!input.as_os_str().is_empty(), "path.input")?;
    let dir = directory(input)?;
    let mut seen = [false; 4];
    for item in fs::read_dir(&dir)? {
        let name = item?.file_name();
        let i = NAMES
            .iter()
            .position(|s| name == *s)
            .ok_or_else(|| reject("input.shape", "extra file"))?;
        ensure(!seen[i], "input.duplicate")?;
        seen[i] = true;
    }
    ensure(seen == [true; 4], "input.shape")?;
    let [a, b, c, d] = NAMES.map(|s| read_one(&dir.join(s)));
    Ok([a?, b?, c?, d?])
}
fn fresh(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(_) => Err(reject("collision", "destination exists")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}
pub(super) fn destination(input: &Path, out: &Path) -> Result<PathBuf> {
    let parent = directory(
        out.parent()
            .ok_or_else(|| reject("path.output", "missing parent"))?,
    )?;
    let name = out
        .file_name()
        .ok_or_else(|| reject("path.output", "missing leaf"))?;
    #[cfg(windows)]
    {
        let leaf = name.to_string_lossy();
        let stem = leaf
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_end()
            .to_ascii_uppercase();
        let device = matches!(
            stem.as_str(),
            "CON" | "PRN" | "NUL" | "AUX" | "CONIN$" | "CONOUT$"
        ) || stem
            .strip_prefix("COM")
            .or_else(|| stem.strip_prefix("LPT"))
            .is_some_and(|s| {
                matches!(
                    s,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            });
        ensure(
            !device && !leaf.contains(':') && !leaf.ends_with(['.', ' ']),
            "path.output",
        )?;
    }
    ensure(parent != directory(input)?, "path.input")?;
    let dst = parent.join(name);
    fresh(&dst)?;
    Ok(dst)
}
pub(super) fn put(dir: &Path, name: &str, data: &[u8]) -> Result<()> {
    let mut f = File::create_new(dir.join(name))?;
    f.write_all(data)?;
    f.sync_all()?;
    Ok(())
}
pub(super) fn record(dir: &Path, name: &str, v: &Value) -> Result<()> {
    let bytes = compact::encode(v).map_err(unresolved)?;
    if bytes.len() > compact::LIMIT {
        return Err(unresolved("evidence record size"));
    }
    put(dir, name, &bytes)
}
fn commit(src: &Path, dst: &Path) -> Result<()> {
    fresh(dst)?;
    #[cfg(target_os = "linux")]
    {
        use rustix::fs::{CWD, RenameFlags, renameat_with};
        renameat_with(CWD, src, CWD, dst, RenameFlags::NOREPLACE).map_err(std::io::Error::from)?;
        Ok(())
    }
    #[cfg(windows)]
    {
        fs::rename(src, dst)?;
        Ok(())
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = src;
        Err(unresolved("no directory installation primitive"))
    }
}
pub(super) fn install(dst: &Path, f: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let parent = dst
        .parent()
        .ok_or_else(|| reject("path.output", "parent"))?;
    let tmp = parent.join(format!(
        ".rivo-arm-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(unresolved)?
            .as_nanos()
    ));
    ensure(tmp != dst, "collision")?;
    fs::create_dir(&tmp)?;
    let result = f(&tmp).and_then(|_| commit(&tmp, dst));
    if result.is_err() {
        // Never follow a substituted subtree or remove a preexisting path.
        for item in fs::read_dir(&tmp)? {
            let item = item?;
            if !item.file_type()?.is_file() {
                return Err(unresolved("unexpected staging entry"));
            }
            fs::remove_file(item.path())?;
        }
        fs::remove_dir(&tmp)?;
    }
    result
}
