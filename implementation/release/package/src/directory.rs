use super::{Closure, Dependencies, Error, Manifest, Result, require};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, Metadata, OpenOptions, create_dir, read_dir, symlink_metadata};
use std::io::{Read, Write};
use std::path::Path;

const MANIFEST_LIMIT: u64 = trame_wire::compact::LIMIT as u64;
const DATA_LIMIT: u64 = 512 * 1024 * 1024;

fn shape(m: &Metadata, directory: bool) -> Result<()> {
    require(
        if directory { m.is_dir() } else { m.is_file() },
        "wrong entry type or link",
    )?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        require(m.file_attributes() & 0x400 == 0, "reparse point")?;
    }
    #[cfg(unix)]
    if !directory {
        use std::os::unix::fs::MetadataExt;
        require(m.nlink() == 1, "multiply linked file")?;
    }
    Ok(())
}

fn names(path: &Path) -> Result<BTreeSet<String>> {
    shape(&symlink_metadata(path)?, true)?;
    let mut set = BTreeSet::new();
    for entry in read_dir(path)? {
        let name = entry?
            .file_name()
            .into_string()
            .map_err(|_| Error::Invalid("invalid path name"))?;
        require(set.insert(name), "duplicate entry")?;
    }
    Ok(set)
}
fn copy(file: &Path, bound: u64, excess: Error) -> Result<Vec<u8>> {
    let before = symlink_metadata(file)?;
    shape(&before, false)?;
    if before.len() > bound {
        return Err(excess);
    }
    let handle = File::open(file)?;
    let opened = handle.metadata()?;
    shape(&opened, false)?;
    require(opened.len() == before.len(), "changed file")?;
    let mut bytes = Vec::new();
    handle.take(bound + 1).read_to_end(&mut bytes)?;
    require(
        bytes.len() as u64 == opened.len(),
        "changed or truncated file",
    )?;
    shape(&symlink_metadata(file)?, false)?;
    Ok(bytes)
}
fn put(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut handle = OpenOptions::new().write(true).create_new(true).open(path)?;
    handle.write_all(bytes)?;
    handle.sync_all()?;
    Ok(())
}
impl Closure {
    /// The caller owns an access-controlled parent and excludes concurrent
    /// writers. Input paths come exclusively from the host. A later write cannot
    /// affect the returned verified copy. No package code is loaded or invoked.
    pub fn from_directory(path: &Path, schema: &dyn Dependencies) -> Result<Self> {
        let outer = BTreeSet::from(["manifest.trc".into(), "objects".into()]);
        require(names(path)? == outer, "unexpected package files")?;
        let raw = copy(
            &path.join("manifest.trc"),
            MANIFEST_LIMIT,
            Error::Unresolved("manifest exceeds reader capacity"),
        )?;
        let m = Manifest::parse(&raw)?;
        let entries = m
            .objects
            .iter()
            .map(|(s, _)| s.clone())
            .collect::<BTreeSet<_>>();
        let folder = path.join("objects");
        require(
            names(&folder)? == entries,
            "unlisted or missing object file",
        )?;
        if m.objects.iter().map(|(_, n)| u64::from(*n)).sum::<u64>() > DATA_LIMIT {
            return Err(Error::Unresolved("package exceeds reader capacity"));
        }
        let mut objects = BTreeMap::new();
        for (sha, len) in m.objects {
            let bytes = copy(
                &folder.join(&sha),
                u64::from(len),
                Error::Invalid("object exceeds sealed length"),
            )?;
            objects.insert(sha, bytes);
        }
        require(
            names(&folder)? == entries && names(path)? == outer,
            "directory changed",
        )?;
        Self::check(raw, objects, schema)
    }

    /// Staging only. On failure retain the incomplete private attempt for
    /// diagnosis. Never install, replace, merge or trust an existing directory.
    pub fn stage_private(&self, path: &Path) -> Result<()> {
        create_dir(path)?;
        let folder = path.join("objects");
        create_dir(&folder)?;
        for (name, bytes) in self.values() {
            put(&folder.join(name), bytes)?;
        }
        put(&path.join("manifest.trc"), self.raw())
    }
}
