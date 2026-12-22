//! Private directories under a trusted, quiescent parent. No shell dispatch.
use crate::{Fault, Result};
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};
use trame_wire::compact::LIMIT;

pub fn checked(p: &Path, new: bool) -> Result<PathBuf> {
    if p.as_os_str().is_empty() || p.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(Fault::bad("path", "empty path or traversal"));
    }
    #[cfg(windows)]
    for c in p.components() {
        use std::path::Prefix;
        match c {
            Component::Prefix(pre)
                if !matches!(pre.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
                    || !p.is_absolute() =>
            {
                return Err(Fault::bad(
                    "path",
                    "local absolute drive required for prefixed paths",
                ));
            }
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if s.contains(':') || s.ends_with(['.', ' ']) {
                    return Err(Fault::bad("path", "stream or alias"));
                }
            }
            _ => {}
        }
    }
    let abs = std::path::absolute(p)?;
    let mut path = PathBuf::new();
    for c in abs.components() {
        path.push(c);
        if matches!(c, Component::Prefix(_)) {
            continue;
        }
        match fs::symlink_metadata(&path) {
            Ok(m) => {
                #[cfg(windows)]
                let link = {
                    use std::os::windows::fs::MetadataExt;
                    m.file_attributes() & 0x400 != 0
                };
                #[cfg(not(windows))]
                let link = m.is_symlink();
                if link {
                    return Err(Fault::bad("link", "symbolic link or reparse point"));
                }
                if new && path == abs {
                    return Err(Fault::bad("collision", "destination already exists"));
                }
            }
            Err(e) if new && path == abs && e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(abs)
}

fn regular(p: &Path) -> Result<File> {
    let p = checked(p, false)?;
    if !fs::symlink_metadata(&p)?.is_file() {
        return Err(Fault::bad("file", "not regular"));
    }
    let file = File::open(p)?;
    #[cfg(windows)]
    let links = winapi_util::file::information(&file)?.number_of_links();
    #[cfg(unix)]
    let links = {
        use std::os::unix::fs::MetadataExt;
        file.metadata()?.nlink()
    };
    if links != 1 {
        return Err(Fault::bad("link", "multiple file links"));
    }
    Ok(file)
}

pub fn binary(path: &Path) -> Result<PathBuf> {
    if !path.is_absolute() {
        return Err(Fault::bad("peer.path", "pin an absolute executable"));
    }
    #[cfg(windows)]
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
    {
        return Err(Fault::bad("peer.path", "expected .exe"));
    }
    regular(path)?;
    Ok(path.to_owned())
}

pub fn closed(path: &Path, names: &[&str]) -> Result<()> {
    let dir = checked(path, false)?;
    if !dir.is_dir() {
        return Err(Fault::bad("directory", "required"));
    }
    let mut pending = names.to_vec();
    for item in fs::read_dir(dir)? {
        let item = item?;
        let name = item.file_name();
        let pos = pending
            .iter()
            .position(|n| Some(*n) == name.to_str())
            .ok_or_else(|| Fault::bad("shape", "unexpected directory entry"))?;
        pending.remove(pos);
    }
    if !pending.is_empty() {
        return Err(Fault::bad("shape", format!("missing {pending:?}")));
    }
    Ok(())
}
pub fn read(p: &Path, name: &str) -> Result<Vec<u8>> {
    let f = regular(&p.join(name))?;
    let mut buf = Vec::new();
    f.take(LIMIT as u64 + 1).read_to_end(&mut buf)?;
    if buf.len() > LIMIT {
        return Err(Fault::unknown("size", name));
    }
    Ok(buf)
}
pub fn put(p: &Path, name: &str, data: &[u8]) -> Result<()> {
    let mut f = File::create_new(p.join(name))?;
    f.write_all(data)?;
    f.sync_all()?;
    Ok(())
}

pub struct Stage(Option<PathBuf>);
impl Stage {
    pub fn new(dest: &Path) -> Result<Self> {
        let parent = dest.parent().ok_or_else(|| Fault::bad("path", "parent"))?;
        for i in 0..32 {
            let path = parent.join(format!(".rivo-opt-{}-{i}", std::process::id()));
            if path == dest {
                continue;
            }
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(Some(path))),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        Err(Fault::unknown("stage", "reservation limit"))
    }
    pub fn path(&self) -> &Path {
        self.0.as_deref().expect("private stage")
    }
    pub fn install(mut self, dest: &Path) -> Result<()> {
        checked(dest, true)?;
        #[cfg(target_os = "linux")]
        {
            use rustix::fs::{CWD, RenameFlags, renameat_with};
            renameat_with(CWD, self.path(), CWD, dest, RenameFlags::NOREPLACE)
                .map_err(std::io::Error::from)?;
        }
        #[cfg(windows)]
        fs::rename(self.path(), dest)?;
        #[cfg(not(any(windows, target_os = "linux")))]
        return Err(Fault::unknown("install", "unsupported host"));
        self.0 = None;
        Ok(())
    }
}
impl Drop for Stage {
    fn drop(&mut self) {
        if let Some(dir) = self.0.take()
            && let Err(e) = discard(&dir)
        {
            eprintln!("stage cleanup failed {e}");
        }
    }
}

// Review the complete bounded tree before deleting any owned staging files.
// Unknown peer output or links are retained for diagnosis.
fn discard(dir: &Path) -> std::io::Result<()> {
    let bad = || std::io::Error::other("unknown staging entry retained");
    let plain = |path: &Path, directory: bool| -> std::io::Result<()> {
        let m = fs::symlink_metadata(path)?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if m.file_attributes() & 0x400 != 0 {
                return Err(bad());
            }
        }
        if m.is_symlink() || (if directory { !m.is_dir() } else { !m.is_file() }) {
            return Err(bad());
        }
        if !directory {
            regular(path).map_err(|_| bad())?;
        }
        Ok(())
    };
    plain(dir, true)?;
    let mut files = Vec::new();
    let mut children = Vec::new();
    for item in fs::read_dir(dir)? {
        let item = item?;
        let name = item.file_name();
        let name = name.to_str().ok_or_else(bad)?;
        let numbered = name.len() == 4
            && name.bytes().all(|b| b.is_ascii_digit())
            && name.parse::<usize>().is_ok_and(|n| n <= 16);
        let trial = ["unit-", "emit-"].iter().any(|prefix| {
            name.strip_prefix(prefix).is_some_and(|s| {
                s.parse::<usize>()
                    .is_ok_and(|n| n <= 16 && s == n.to_string())
            })
        });
        let vector = matches!(
            name,
            "rv-split"
                | "rv-mask"
                | "x86-split"
                | "arm-split"
                | "rv-split-control"
                | "rv-mask-control"
                | "x86-split-control"
                | "arm-split-control"
                | "rv-split-rv-clobber"
                | "rv-split-rv-order"
                | "rv-split-rv-jump"
                | "rv-mask-rv-no-multiply"
                | "x86-split-x86-bad-edge"
                | "x86-split-x86-equal-move"
                | "x86-split-x86-trailing"
                | "x86-split-x86-unknown"
                | "arm-split-arm-unknown"
                | "arm-split-arm-bad-bound"
                | "arm-split-arm-pin"
        );
        if !(numbered || trial || vector) {
            return Err(bad());
        }
        let child = item.path();
        plain(&child, true)?;
        for file in fs::read_dir(&child)? {
            let file = file?;
            if ![
                "source.trame",
                "source.um16",
                "post.trame",
                "plan.trc",
                "code.bin",
                "target.trc",
                "map.trc",
            ]
            .iter()
            .any(|n| file.file_name() == *n)
            {
                return Err(bad());
            }
            plain(&file.path(), false)?;
            files.push(file.path());
        }
        children.push(child);
        if children.len() > 64 || files.len() > 448 {
            return Err(bad());
        }
    }
    for file in files {
        fs::remove_file(file)?;
    }
    for child in children {
        fs::remove_dir(child)?;
    }
    fs::remove_dir(dir)
}

#[test]
fn cleanup_retains_entire_tree_on_unknown_peer_file() {
    let dest = std::env::temp_dir().join("cleanup-unused-output");
    let stage = Stage::new(&dest).unwrap();
    let child = stage.path().join("emit-0");
    fs::create_dir(&child).unwrap();
    fs::write(child.join("code.bin"), b"known").unwrap();
    fs::write(child.join("unknown"), b"retain").unwrap();
    assert!(discard(stage.path()).is_err());
    assert_eq!(fs::read(child.join("code.bin")).unwrap(), b"known");
    assert_eq!(fs::read(child.join("unknown")).unwrap(), b"retain");
    fs::remove_file(child.join("unknown")).unwrap();
    drop(stage);
    assert!(!child.exists());
}

#[test]
fn cleanup_retains_linked_file() {
    let dest = std::env::temp_dir().join("cleanup-linked-output");
    let stage = Stage::new(&dest).unwrap();
    let child = stage.path().join("emit-0");
    fs::create_dir(&child).unwrap();
    let file = child.join("code.bin");
    fs::write(&file, b"retained").unwrap();
    let alias = stage.path().with_extension("alias");
    fs::hard_link(&file, &alias).unwrap();
    assert!(discard(stage.path()).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"retained");
    assert_eq!(fs::read(&alias).unwrap(), b"retained");
    fs::remove_file(alias).unwrap();
    drop(stage);
    assert!(!child.exists());
}
