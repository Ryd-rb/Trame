//! Host file services for quiescent private directories. No executable paths.
use crate::{Result, reject, unresolved};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Component, Path, PathBuf},
};
use trame_systems_ir_provisional::{
    Type,
    arithmetic::Int,
    ir::{Contract, Contracts},
    transport,
};
use trame_wire::compact::{LIMIT, Value as V};

pub(crate) struct Unit {
    pub name: String,
    pub file: String,
    pub hash: String,
    pub raw: Vec<u8>,
}
pub(crate) struct Bundle {
    dir: PathBuf,
    pub(crate) manifest: Vec<u8>,
    pub units: Vec<Unit>,
    pub contracts: Contracts,
}
fn shape() -> crate::Error {
    reject("manifest.shape", "expected rivo.systems/1")
}
fn list(v: &V) -> Result<&[V]> {
    v.as_array().map(Vec::as_slice).ok_or_else(shape)
}
fn text(v: &V) -> Result<&str> {
    v.as_str().ok_or_else(shape)
}
fn ident(v: &V) -> Result<&str> {
    let n = text(v)?;
    if n.is_empty()
        || !n
            .bytes()
            .enumerate()
            .all(|(i, b)| b == b'_' || b.is_ascii_alphabetic() || i > 0 && b.is_ascii_digit())
    {
        return Err(reject("manifest.identifier", "invalid identifier"));
    }
    Ok(n)
}
fn scalar(v: &V) -> Result<Type> {
    match text(v)? {
        "ptr" => Ok(Type::Ptr),
        "bool" => Ok(Type::Bool),
        t => Int::parse(t)
            .map(Type::Int)
            .ok_or_else(|| reject("contract.type", "non-scalar or invalid type")),
    }
}
fn types(v: &V) -> Result<Vec<Type>> {
    list(v)?.iter().map(scalar).collect()
}
fn registry(rows: &V) -> Result<Contracts> {
    let mut out = Contracts::new();
    for row in list(rows)? {
        let [key, a, b] = list(row)? else {
            return Err(shape());
        };
        let name = ident(key)?;
        if out
            .last_key_value()
            .is_some_and(|(k, _)| k.as_str() >= name)
        {
            return Err(reject("contract.order", "unsorted or duplicate contract"));
        }
        out.insert(
            name.into(),
            Contract {
                inputs: types(a)?,
                outputs: types(b)?,
                ..Contract::default()
            },
        );
    }
    Ok(out)
}

fn reserved(n: &str) -> bool {
    let stem = n
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["LPT", "COM"].iter().any(|prefix| {
        stem.strip_prefix(prefix).is_some_and(|s| {
            s.len() == 1 && s.as_bytes()[0].is_ascii_digit() || matches!(s, "¹" | "²" | "³")
        })
    })
}
fn filename(n: &str) -> bool {
    n.strip_suffix(".trame").is_some_and(|base| {
        !base.is_empty()
            && !base.starts_with('.')
            && !base.ends_with('.')
            && !base.contains("..")
            && base
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            && !reserved(base)
    })
}
fn unsafe_path() -> crate::Error {
    reject("path.unsafe", "traversal, link or non-regular entry")
}
fn plain(m: &fs::Metadata) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return Err(unsafe_path());
        }
    }
    if m.is_symlink() {
        return Err(unsafe_path());
    }
    Ok(())
}
pub(crate) fn check_dir(dir: &Path) -> Result<PathBuf> {
    if dir.as_os_str().is_empty() {
        return Err(unsafe_path());
    }
    let mut current = PathBuf::new();
    for part in dir.components() {
        match part {
            Component::ParentDir => return Err(unsafe_path()),
            #[cfg(windows)]
            Component::Prefix(prefix)
                if !matches!(prefix.kind(), std::path::Prefix::Disk(_)) || !dir.is_absolute() =>
            {
                return Err(unsafe_path());
            }
            Component::Normal(name) => {
                check_component(name)?;
                current.push(name);
                plain(&fs::symlink_metadata(&current)?)?;
                continue;
            }
            _ => (),
        }
        current.push(part);
    }
    let m = fs::symlink_metadata(dir)?;
    plain(&m)?;
    if !m.is_dir() {
        return Err(unsafe_path());
    }
    Ok(fs::canonicalize(dir)?)
}
pub(crate) fn check_component(name: &std::ffi::OsStr) -> Result<()> {
    let s = name.to_str().ok_or_else(unsafe_path)?;
    if s.is_empty() || s.ends_with(['.', ' ']) || s.contains([':', '/', '\\']) || reserved(s) {
        return Err(unsafe_path());
    }
    Ok(())
}
#[cfg(windows)]
fn one_link(file: &File) -> Result<bool> {
    use std::{mem::MaybeUninit, os::windows::io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::GetFileInformationByHandle;
    let mut info = MaybeUninit::uninit();
    // SAFETY: the live file owns this handle. The OS initializes info on success.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) } == 0 {
        return Err(io::Error::last_os_error().into());
    }
    // SAFETY: successful GetFileInformationByHandle above.
    Ok(unsafe { info.assume_init() }.nNumberOfLinks == 1)
}
#[cfg(unix)]
fn one_link(file: &File) -> Result<bool> {
    use std::os::unix::fs::MetadataExt;
    Ok(file.metadata()?.nlink() == 1)
}

pub(crate) fn bytes(path: &Path) -> Result<Vec<u8>> {
    let m = fs::symlink_metadata(path)?;
    plain(&m)?;
    if !m.is_file() {
        return Err(unsafe_path());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x00200000);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32);
    }
    let file = options.open(path)?;
    let meta = file.metadata()?;
    plain(&meta)?;
    if !meta.is_file() || !one_link(&file)? {
        return Err(unsafe_path());
    }
    let mut raw = Vec::new();
    file.take(LIMIT as u64 + 1).read_to_end(&mut raw)?;
    if raw.len() > LIMIT {
        return Err(unresolved("record.limit", "4 MiB"));
    }
    Ok(raw)
}

pub(crate) fn read(dir: &Path) -> Result<Bundle> {
    let dir = check_dir(dir)?;
    let manifest = bytes(&dir.join("manifest.trc"))?;
    let v = transport::record(&manifest).map_err(|e| {
        if e.0.starts_with("unsupported.") {
            unresolved("manifest.limit", e.0)
        } else {
            reject("manifest.transport", e.0)
        }
    })?;
    if v.as_object().map(|m| m.len()) != Some(4) || v["format"] != "rivo.systems/1" {
        return Err(shape());
    }
    let main = ident(&v["main"])?;
    let rows = list(&v["modules"])?;
    if rows.len() > 256 {
        return Err(unresolved("modules.limit", "256"));
    }
    let contracts = registry(&v["signatures"])?;
    let mut modules = BTreeSet::new();
    let mut folded = BTreeSet::new();
    let mut names = BTreeSet::from(["manifest.trc"]);
    let mut units = Vec::new();
    let mut total = 0;
    for row in rows {
        let [n, f, h] = list(row)? else {
            return Err(shape());
        };
        let (name, file, hash) = (ident(n)?, text(f)?, text(h)?);
        if !filename(file) {
            return Err(unsafe_path());
        }
        if !modules.insert(name) || !folded.insert(file.to_ascii_lowercase()) || !names.insert(file)
        {
            return Err(reject("module.duplicate", "duplicate name or filename"));
        }
        if hash.len() != 64
            || !hash
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(reject("module.digest", "expected lowercase SHA-256"));
        }
        let raw = bytes(&dir.join(file))?;
        total += raw.len();
        if total > LIMIT {
            return Err(unresolved("bundle.limit", "4 MiB total source"));
        }
        if format!("{:x}", Sha256::digest(&raw)) != hash {
            return Err(reject("module.digest", name));
        }
        units.push(Unit {
            name: name.into(),
            file: file.into(),
            hash: hash.into(),
            raw,
        });
    }
    if units.last().is_none_or(|u| u.name != main) {
        return Err(reject("module.root", "root must be last"));
    }
    for entry in fs::read_dir(&dir)? {
        let name = entry?.file_name();
        if !names.remove(name.to_str().ok_or_else(unsafe_path)?) {
            return Err(reject("bundle.extra", "undeclared entry"));
        }
    }
    if !names.is_empty() {
        return Err(reject("bundle.missing", "directory changed"));
    }
    Ok(Bundle {
        dir,
        manifest,
        units,
        contracts,
    })
}

#[cfg(target_os = "linux")]
pub(crate) fn commit(staged: &Path, out: &Path) -> io::Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    renameat_with(CWD, staged, CWD, out, RenameFlags::NOREPLACE).map_err(Into::into)
}
#[cfg(windows)]
pub(crate) fn commit(staged: &Path, out: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::MoveFileExW;
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let (a, b) = (wide(staged), wide(out));
    // SAFETY: terminated buffers remain live for the call. No overwrite/copy flags.
    if unsafe { MoveFileExW(a.as_ptr(), b.as_ptr(), 0) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
#[cfg(not(any(windows, target_os = "linux")))]
pub(crate) fn commit(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "no atomic no-replace adapter",
    ))
}
fn persist(handle: &mut File, raw: &[u8]) -> io::Result<()> {
    handle.write_all(raw)?;
    handle.sync_all()
}
impl Bundle {
    pub fn publish(&self, out: &Path) -> Result<()> {
        self.publish_with(out, persist, commit)
    }
    fn publish_with(
        &self,
        out: &Path,
        write_file: impl Fn(&mut File, &[u8]) -> io::Result<()>,
        finish: impl FnOnce(&Path, &Path) -> io::Result<()>,
    ) -> Result<()> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let name = out.file_name().ok_or_else(unsafe_path)?;
        check_component(name)?;
        let parent = check_dir(
            out.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new(".")),
        )?;
        if parent.starts_with(&self.dir) {
            return Err(unsafe_path());
        }
        let out = parent.join(name);
        match fs::symlink_metadata(&out) {
            Ok(_) => return Err(reject("output.exists", "new directory required")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        let stage = parent.join(format!(
            ".rivo-front-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        if stage == out {
            return Err(unsafe_path());
        }
        fs::create_dir(&stage)?;
        let mut owned = Vec::new();
        let write = (|| -> io::Result<()> {
            for (file, raw) in self
                .units
                .iter()
                .map(|u| (u.file.as_str(), &u.raw))
                .chain([("manifest.trc", &self.manifest)])
            {
                let path = stage.join(file);
                let mut handle = File::create_new(&path)?;
                owned.push(path);
                write_file(&mut handle, raw)?;
            }
            finish(&stage, &out)
        })();
        if let Err(e) = write {
            plain(&fs::symlink_metadata(&stage)?)?;
            for path in owned {
                plain(&fs::symlink_metadata(&path)?)?;
                fs::remove_file(path)?;
            }
            fs::remove_dir(stage)?;
            if e.kind() == io::ErrorKind::AlreadyExists {
                return Err(reject("output.exists", "publication collision"));
            }
            return Err(e.into());
        }
        Ok(())
    }
}

#[test]
fn discard_after_write_error_and_commit_collision() {
    let root = std::env::temp_dir().join(format!("rivo-publication-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let input = root.join("in");
    let out = root.join("out");
    fs::create_dir(&input).unwrap();
    let b = Bundle {
        dir: check_dir(&input).unwrap(),
        manifest: b"!1 ()".to_vec(),
        units: vec![Unit {
            name: "A".into(),
            file: "a.trame".into(),
            hash: String::new(),
            raw: vec![42],
        }],
        contracts: Contracts::new(),
    };
    for partial in [true, false] {
        let failed = b.publish_with(
            &out,
            |handle, raw| {
                if partial {
                    handle.write_all(&raw[..1])?;
                    return Err(io::Error::other("injected write failure"));
                }
                handle.write_all(raw)?;
                Err(io::Error::other("injected sync failure"))
            },
            commit,
        );
        assert_eq!(failed.unwrap_err().status, crate::Status::Io);
        assert!(!out.exists());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    }
    let collision = b.publish_with(&out, persist, |stage, target| {
        assert_eq!(fs::read(stage.join("a.trame"))?, [42]);
        fs::create_dir(target)?;
        fs::write(target.join("owner"), b"keep")?;
        commit(stage, target)
    });
    assert!(collision.is_err());
    assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
    assert_eq!(fs::read(out.join("owner")).unwrap(), b"keep");
    fs::remove_file(out.join("owner")).unwrap();
    for dir in [out, input, root] {
        fs::remove_dir(dir).unwrap()
    }
}
