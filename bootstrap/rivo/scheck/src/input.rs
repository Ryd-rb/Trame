use super::*;
use std::{
    fs::{self, File},
    io::Read,
    path::Component,
};
#[derive(PartialEq, Eq)]
pub struct Snapshot {
    pub modules: Map<String, Vec<u8>>,
    pub manifest: Vec<u8>,
    pub image: Vec<u8>,
    pub code: Vec<u8>,
    pub job: Vec<u8>,
    pub result: Vec<u8>,
}
#[cfg(windows)]
#[allow(unsafe_code)]
fn single(file: &File) -> Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
    };
    let mut info = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
    // SAFETY: the File owns a live handle during this call. On success Win32 initializes the record.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) } == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    ensure(
        unsafe { info.assume_init() }.nNumberOfLinks == 1,
        "hardlink",
    )
}
#[cfg(unix)]
fn single(file: &File) -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    ensure(file.metadata()?.nlink() == 1, "hardlink")
}
pub(crate) fn safe(path: &Path, dir: bool) -> Result<()> {
    let path = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut probe = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => return Err(invalid("path", "traversal")),
            Component::Normal(s) => {
                let name = s.to_str().ok_or_else(|| invalid("path", "non-UTF8"))?;
                ensure(!name.contains(':') && !name.ends_with(['.', ' ']), "path")?;
                probe.push(c);
                let meta = fs::symlink_metadata(&probe)?;
                ensure(!meta.is_symlink(), "link")?;
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    ensure(meta.file_attributes() & 0x400 == 0, "reparse")?;
                }
            }
            #[cfg(windows)]
            Component::Prefix(prefix) => {
                use std::path::Prefix;
                ensure(
                    matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)),
                    "path",
                )?;
                probe.push(c)
            }
            _ => probe.push(c),
        }
    }
    let m = fs::symlink_metadata(&path)?;
    ensure(if dir { m.is_dir() } else { m.is_file() }, "file-kind")
}
pub(crate) fn read(path: &Path) -> Result<Vec<u8>> {
    safe(path, false)?;
    let f = File::open(path)?;
    single(&f)?;
    limit(f.metadata()?.len() <= compact::MAX_BYTES as u64)?;
    let mut bytes = vec![];
    f.take(compact::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    limit(bytes.len() <= compact::MAX_BYTES)?;
    Ok(bytes)
}
fn dir(path: &Path, source: bool) -> Result<Map<String, Vec<u8>>> {
    safe(path, true)?;
    let mut files = Map::new();
    let mut seen = Set::new();
    let mut size = 0;
    for entry in fs::read_dir(path)? {
        let file = entry?;
        let name = file
            .file_name()
            .into_string()
            .map_err(|_| invalid("path", "filename"))?;
        let module = source
            && name.strip_suffix(".trame").is_some_and(|s| {
                !s.is_empty()
                    && s.bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
            });
        ensure(
            (name == "manifest.trc" || (!source && name == "code.bin") || module)
                && seen.insert(name.to_ascii_lowercase()),
            "directory",
        )?;
        limit(files.len() < 65)?;
        let data = read(&file.path())?;
        size += data.len();
        limit(size <= 8 * 1024 * 1024)?;
        files.insert(name, data);
    }
    Ok(files)
}
pub fn snapshot(paths: &[PathBuf]) -> Result<Snapshot> {
    for (i, p) in paths.iter().enumerate() {
        safe(p, i < 2)?;
    }
    let mut files = dir(&paths[0], true)?;
    let mut out = dir(&paths[1], false)?;
    let mut roots = Set::new();
    for p in paths {
        ensure(roots.insert(fs::canonicalize(p)?), "collision")?
    }
    let missing = || invalid("missing", "incomplete input");
    Ok(Snapshot {
        manifest: files.remove("manifest.trc").ok_or_else(missing)?,
        modules: files,
        image: out.remove("manifest.trc").ok_or_else(missing)?,
        code: out.remove("code.bin").ok_or_else(missing)?,
        job: read(&paths[2])?,
        result: read(&paths[3])?,
    })
}
fn buffers(v: &V) -> Result<Vec<Buffer>> {
    let mut total = 0;
    let mut result = vec![];
    limit(v.array()?.len() <= 1024)?;
    for r in v.array()? {
        let [cap, hex, read, write] = row(r)?;
        let n = number(cap)?;
        limit(n <= 4_194_304)?;
        total += n;
        limit(total <= 4_194_304)?;
        let read = number(read)?;
        let write = number(write)?;
        let s = hex.string()?;
        ensure(
            s.len().is_multiple_of(2)
                && s.len() / 2 <= n
                && read <= n
                && write <= n
                && s.bytes()
                    .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f')),
            "buffer",
        )?;
        let mut bytes = vec![0; n];
        let mut init = vec![false; n];
        for i in 0..s.len() / 2 {
            bytes[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
            init[i] = true
        }
        result.push(Buffer {
            bytes,
            init,
            read,
            write,
        });
    }
    Ok(result)
}
fn vector(v: &V, types: &[Ty], buf: &[Buffer]) -> Result<Vec<u128>> {
    let elems = v.array()?;
    ensure(elems.len() == types.len(), "arguments")?;
    elems
        .iter()
        .zip(types)
        .map(|(r, t)| match (r.array()?, *t) {
            ([V::String(k), n], ty) if k == "int" && ty.int() => ty.decimal(n),
            ([V::String(k), V::Bool(b)], Ty::Bool) if k == "bool" => Ok(u128::from(*b)),
            ([V::String(k), i, o], Ty::Ptr) if k == "ptr" => {
                let i = number(i)?;
                let off = number(o)?;
                ensure(i < buf.len() && off <= buf[i].bytes.len(), "pointer")?;
                Ok((off as u128) << 64 | i as u128)
            }
            _ => Err(invalid("argument", "type or shape mismatch")),
        })
        .collect()
}
pub fn job(bytes: &[u8], p: &Program) -> Result<Job> {
    let v = compact::parse(bytes)?;
    let m = v.fields(&["args", "buffers", "format", "fuel"])?;
    ensure(m["format"].string()? == "rivo.job/1", "format")?;
    let buffers = buffers(&m["buffers"])?;
    let args = vector(&m["args"], &p.inputs, &buffers)?;
    let fuel = m["fuel"].uint(u64::MAX)?;
    limit(fuel <= 65536)?;
    Ok(Job {
        args,
        buffers,
        fuel,
    })
}
pub fn compare(bytes: &[u8], r: &Run, p: &Program, j: &Job) -> Result<()> {
    let v = compact::parse(bytes)?;
    let m = v.fields(&["buffers", "format", "returns", "status", "ticks", "trace"])?;
    ensure(m["format"].string()? == "rivo.result/1", "format")?;
    ensure(m["status"].string()? == r.status, "status")?;
    let trace = m["trace"].array()?;
    ensure(
        number(&m["ticks"])? == r.steps.len()
            && trace.len() == r.steps.len()
            && r.remaining + r.steps.len() as u64 == j.fuel,
        "ticks",
    )?;
    for (i, (site, s)) in trace.iter().zip(&r.steps).enumerate() {
        let [a, b, c] = row(site)?;
        let correct = &p.code[s.pc].site;
        if [id(a)?, id(b)?, id(c)?]
            != [
                correct[0].as_str(),
                correct[1].as_str(),
                correct[2].as_str(),
            ]
        {
            return Err(invalid("trace", format!("wrong site at tick {}", i + 1)));
        }
    }
    if r.buffers
        .iter()
        .any(|b| b.init.windows(2).any(|w| w == [false, true]))
    {
        return Err(unresolved("sparse", "initialization is not a prefix"));
    }
    let (expected, tys) = if r.status == "ok" {
        (&r.buffers, p.outputs.as_slice())
    } else {
        (&j.buffers, &[][..])
    };
    ensure(&buffers(&m["buffers"])? == expected, "effects")?;
    ensure(
        vector(&m["returns"], tys, expected)? == r.returns,
        "returns",
    )
}
