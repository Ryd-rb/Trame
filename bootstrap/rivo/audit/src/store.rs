//! Snapshot first. No on-disk manifest path is used for discovery or execution.
use super::*;
use std::{
    fs::{self, File},
    io::Read,
    path::{Component, PathBuf},
};
pub const LIMIT: usize = 4 * 1024 * 1024;
pub type Tree = BTreeMap<String, Vec<u8>>;
pub fn component(x: &str) -> Result<()> {
    let base = x.split('.').next().unwrap_or("").to_ascii_uppercase();
    require(
        !base.is_empty()
            && x.len() <= 128
            && !x.ends_with('.')
            && x.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
            && !matches!(&*base, "CON" | "NUL" | "PRN" | "AUX")
            && !(base.len() == 4
                && (base.starts_with("COM") || base.starts_with("LPT"))
                && base.as_bytes()[3].is_ascii_digit()),
        "path.component",
    )
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn streams(path: &Path, dir: bool) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::{
        Foundation::{ERROR_HANDLE_EOF, INVALID_HANDLE_VALUE},
        Storage::FileSystem::*,
    };
    let wide: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut data = WIN32_FIND_STREAM_DATA::default();
    let ptr = std::ptr::from_mut(&mut data).cast();
    // SAFETY: NUL terminated path and aligned, live output buffer of the required
    // type. No handle escapes, including when the stream list is unexpected.
    unsafe {
        let handle = FindFirstStreamW(wide.as_ptr(), FindStreamInfoStandard, ptr, 0);
        if handle == INVALID_HANDLE_VALUE {
            let e = std::io::Error::last_os_error();
            if dir && e.raw_os_error() == Some(ERROR_HANDLE_EOF as i32) {
                return Ok(());
            }
            return Err(open("streams.unavailable").at(e));
        }
        let normal = data
            .cStreamName
            .starts_with(&[58, 58, 36, 68, 65, 84, 65, 0]); // ::$DATA
        let more = FindNextStreamW(handle, ptr);
        let err = std::io::Error::last_os_error();
        FindClose(handle);
        require(
            normal && more == 0 && err.raw_os_error() == Some(ERROR_HANDLE_EOF as i32),
            "path.stream",
        )?;
    }
    Ok(())
}

pub fn inspect(path: &Path) -> Result<fs::Metadata> {
    let m = fs::symlink_metadata(path)?;
    require(!m.is_symlink() && (m.is_dir() || m.is_file()), "path.link")?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        require(m.file_attributes() & 0x400 == 0, "path.reparse")?;
        streams(path, m.is_dir())?;
    }
    Ok(m)
}
pub fn root(path: &Path) -> Result<PathBuf> {
    let mut p = PathBuf::new();
    for part in path.components() {
        require(part != Component::ParentDir, "path.traversal")?;
        p.push(part);
        if let Component::Normal(name) = part {
            #[cfg(windows)]
            require(!name.to_string_lossy().contains(':'), "path.stream")?;
            #[cfg(not(windows))]
            let _ = name;
            let m = fs::symlink_metadata(&p)?;
            require(!m.is_symlink(), "path.link")?;
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                require(m.file_attributes() & 0x400 == 0, "path.reparse")?;
            }
        }
    }
    inspect(path)?;
    Ok(path.canonicalize()?)
}
pub fn read(p: &Path, max: usize) -> Result<Vec<u8>> {
    require(inspect(p)?.is_file(), "path.file")?;
    let f = File::open(p)?;
    let m = f.metadata()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        require(m.nlink() == 1, "path.hardlink")?;
    }
    #[cfg(windows)]
    require(
        winapi_util::file::information(&f)?.number_of_links() == 1,
        "path.hardlink",
    )?;
    if m.len() > max as u64 {
        return Err(open("file.limit"));
    }
    let mut bytes = Vec::new();
    f.take(max as u64 + 1).read_to_end(&mut bytes)?;
    require(m.len() == bytes.len() as u64, "file.changed")?;
    Ok(bytes)
}
pub fn snapshot(path: &Path) -> Result<Tree> {
    fn walk(
        dir: &Path,
        prefix: &str,
        t: &mut Tree,
        left: &mut usize,
        count: &mut usize,
    ) -> Result<()> {
        if prefix.matches('/').count() > 12 || prefix.len() > 800 {
            return Err(open("path.depth"));
        }
        require(inspect(dir)?.is_dir(), "path.dir")?;
        let mut names = std::collections::BTreeSet::new();
        for e in fs::read_dir(dir)? {
            let e = e?;
            *count += 1;
            if *count > 2048 {
                return Err(open("tree.count"));
            }
            let name = e
                .file_name()
                .into_string()
                .map_err(|_| bad("path.encoding"))?;
            component(&name)?;
            require(names.insert(name.to_ascii_lowercase()), "path.collision")?;
            let key = format!("{prefix}{name}");
            let p = e.path();
            if inspect(&p)?.is_dir() {
                walk(&p, &format!("{key}/"), t, left, count)?;
            } else {
                let data = read(&p, LIMIT.min(*left))?;
                *left -= data.len();
                require(t.insert(key, data).is_none(), "path.duplicate")?;
            }
        }
        if names.is_empty() {
            require(
                matches!(prefix, "gen0/host/" | "gen1/host/" | "gen2/host/" | "host/"),
                "tree.empty",
            )?;
            t.insert(prefix.into(), vec![]);
        }
        Ok(())
    }
    let mut t = Tree::new();
    walk(path, "", &mut t, &mut (64 * 1024 * 1024), &mut 0)?;
    Ok(t)
}
pub fn take(tree: &mut Tree, key: &str) -> Result<Vec<u8>> {
    tree.remove(key).ok_or_else(|| bad("tree.missing").at(key))
}
pub fn difference(a: &[u8], b: &[u8], code: &'static str) -> Result<()> {
    if a == b {
        return Ok(());
    }
    let n = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let show = |v: &[u8]| v.get(n).map_or("end".to_owned(), |c| format!("{c:02x}"));
    Err(bad(code).at(format!(
        "first byte {n} expected {} got {} lengths {} {} hashes {} {}",
        show(a),
        show(b),
        a.len(),
        b.len(),
        sha(a),
        sha(b)
    )))
}
