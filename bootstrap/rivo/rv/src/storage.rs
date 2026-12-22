//! Exact closed trees in a supervisor-owned workspace with no concurrent writers.
use crate::{Result, bad, limit};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, Metadata};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};
use trame_wire::compact::LIMIT;
pub(super) type Files = BTreeMap<String, Vec<u8>>;
fn link(m: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return true;
        }
    }
    m.file_type().is_symlink()
}
fn components(path: &Path) -> Result<()> {
    if path.as_os_str().is_empty() {
        return Err(bad("path", "empty"));
    }
    for part in path.components() {
        match part {
            Component::ParentDir => return Err(bad("path", "parent traversal")),
            #[cfg(windows)]
            Component::Prefix(prefix)
                if !matches!(prefix.kind(), std::path::Prefix::Disk(_)) || !path.is_absolute() =>
            {
                return Err(bad("path", "nonlocal or drive-relative prefix"));
            }
            #[cfg(windows)]
            Component::Normal(name) => {
                let s = name.to_string_lossy();
                let stem = s
                    .split('.')
                    .next()
                    .unwrap_or("")
                    .trim_end()
                    .to_ascii_uppercase();
                if s.contains(':')
                    || s.ends_with(['.', ' '])
                    || matches!(
                        stem.as_str(),
                        "CON" | "NUL" | "PRN" | "AUX" | "CONIN$" | "CONOUT$"
                    )
                    || ((stem.starts_with("COM") || stem.starts_with("LPT"))
                        && stem.len() == 4
                        && stem.as_bytes()[3].is_ascii_digit())
                {
                    return Err(bad("path", "reserved name or stream"));
                }
            }
            _ => {}
        }
    }
    Ok(())
}
fn clean(path: &Path) -> Result<Metadata> {
    components(path)?;
    let mut last = None;
    for part in path
        .ancestors()
        .filter(|p| !p.as_os_str().is_empty())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        #[cfg(windows)]
        if part.components().count() == 1
            && matches!(part.components().next(), Some(Component::Prefix(_)))
        {
            continue;
        }
        let m = fs::symlink_metadata(part)?;
        if link(&m) {
            return Err(bad("link", part.display()));
        }
        last = Some(m);
    }
    last.ok_or_else(|| bad("path", "empty"))
}
fn regular(path: &Path) -> Result<File> {
    if !clean(path)?.is_file() {
        return Err(bad("type", path.display()));
    }
    let f = File::open(path)?;
    #[cfg(windows)]
    let count = winapi_util::file::information(&f)?.number_of_links();
    #[cfg(unix)]
    let count = {
        use std::os::unix::fs::MetadataExt;
        f.metadata()?.nlink()
    };
    #[cfg(not(any(windows, unix)))]
    let count = 0u64;
    if count != 1 {
        return Err(bad("link", path.display()));
    }
    Ok(f)
}
pub(super) fn peer(path: &Path) -> Result<()> {
    if !path.is_absolute() {
        return Err(bad("peer.path", "trusted absolute executable required"));
    }
    #[cfg(windows)]
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
    {
        return Err(bad("peer.path", "expected .exe"));
    }
    regular(path)?;
    Ok(())
}
pub(super) fn read(dir: &Path, names: &[&str]) -> Result<Files> {
    if !clean(dir)?.is_dir() {
        return Err(bad("type", "directory required"));
    }
    let mut left = names.iter().copied().collect::<BTreeSet<_>>();
    let mut files = Files::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| bad("shape", "non-UTF8 file"))?;
        if !left.remove(name.as_str()) {
            return Err(bad("shape", "surplus or duplicate entry"));
        }
        let f = regular(&entry.path())?;
        let mut bytes = Vec::new();
        f.take(LIMIT as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() > LIMIT {
            return Err(limit(format!("{name} exceeds 4 MiB")));
        }
        files.insert(name, bytes);
    }
    if let Some(name) = left.first() {
        return Err(bad("shape", format!("missing {name}")));
    }
    Ok(files)
}
pub(super) fn matches(dir: &Path, files: &Files) -> Result<()> {
    let names = files.keys().map(String::as_str).collect::<Vec<_>>();
    let found = read(dir, &names)?;
    if let Some(n) = names.into_iter().find(|&n| found[n] != files[n]) {
        return Err(bad("changed", n));
    }
    Ok(())
}
fn parent(dir: &Path) -> Result<&Path> {
    components(dir)?;
    if dir.file_name().is_none() {
        return Err(bad("path", "output name required"));
    }
    let p = dir
        .parent()
        .filter(|s| !s.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !clean(p)?.is_dir() {
        return Err(bad("path", "parent directory required"));
    }
    match fs::symlink_metadata(dir) {
        Ok(_) => Err(bad("collision", "destination already exists")),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(p),
        Err(e) => Err(e.into()),
    }
}
#[cfg(target_os = "linux")]
fn commit(temp: &Path, dir: &Path) -> std::io::Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    Ok(renameat_with(CWD, temp, CWD, dir, RenameFlags::NOREPLACE)?)
}
#[cfg(not(target_os = "linux"))]
fn commit(temp: &Path, dir: &Path) -> std::io::Result<()> {
    fs::rename(temp, dir)
}

struct Staging {
    dir: PathBuf,
    owned: Vec<PathBuf>,
    committed: bool,
}
impl Drop for Staging {
    fn drop(&mut self) {
        if !self.committed && fs::symlink_metadata(&self.dir).is_ok_and(|m| m.is_dir() && !link(&m))
        {
            for p in &self.owned {
                let _ = fs::remove_file(p);
            }
            let _ = fs::remove_dir(&self.dir);
        }
    }
}
pub(super) fn fresh(dir: &Path, files: &Files, protected: &[&Path]) -> Result<()> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let parent_dir = parent(dir)?;
    // Closed inputs have no child directories. Compare directory identities
    // before staging, including case aliases and alternate Windows spellings.
    for existing in protected {
        if same_file::is_same_file(parent_dir, existing)? {
            return Err(bad("collision", "destination inside a closed input"));
        }
    }
    let temp = parent_dir.join(format!(
        ".rivo-rv-{}-{}",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ));
    if temp == dir {
        return Err(bad("collision", "reserved staging path"));
    }
    fs::create_dir(&temp)?;
    let mut stage = Staging {
        dir: temp,
        owned: vec![],
        committed: false,
    };
    for (name, data) in files {
        // Only fixed internal basenames reach this boundary.
        if !matches!(
            Path::new(name).components().collect::<Vec<_>>().as_slice(),
            [Component::Normal(_)]
        ) {
            return Err(bad("path", "internal basename"));
        }
        if data.len() > LIMIT {
            return Err(limit(name));
        }
        let path = stage.dir.join(name);
        let mut output = File::create_new(&path)?;
        stage.owned.push(path);
        output.write_all(data)?;
        output.sync_all()?;
    }
    matches(&stage.dir, files)?;
    parent(dir)?;
    commit(&stage.dir, dir)?;
    stage.committed = true;
    Ok(())
}
