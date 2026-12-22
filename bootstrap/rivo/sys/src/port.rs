//! Producer-facing boundary. A result always uses one immutable snapshot,
//! byte-for-byte regeneration of BOTH files, and decoding of the actual
//! supplied image. No external process, native entry pointer or code cache.
use crate::{Error, Image, Result, Run, Status, hash, invariant, lower, reject, unknown};
use rivo_front::{Limits, Snapshot, output};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
use trame_wire::compact::{self, value};

impl From<rivo_front::Error> for Error {
    fn from(e: rivo_front::Error) -> Self {
        Self {
            status: match e.status {
                rivo_front::Status::Reject => Status::Reject,
                rivo_front::Status::Io => Status::Io,
                rivo_front::Status::Unresolved => Status::Unresolved,
            },
            code: e.code,
            detail: e.detail,
        }
    }
}

pub struct Compilation {
    image: Image,
    manifest: Vec<u8>,
    files: Vec<(String, Vec<u8>)>,
    source: PathBuf,
}

/// One validated, immutable closure. Changing files cannot change later generations.
pub struct Frozen {
    source: PathBuf,
    snapshot: Snapshot,
}
pub fn compile(source: &Path) -> Result<Compilation> {
    Frozen::read(source)?.compile(None)
}
impl Frozen {
    pub fn read(source: &Path) -> Result<Self> {
        Ok(Self {
            source: source.into(),
            snapshot: rivo_front::snapshot(source, Limits::default())?,
        })
    }
    /// A supplied generation must itself be a compilation of the installed emission module.
    /// Only the fragment evaluator changes. It never consults the typed evaluator on failure.
    pub fn compile(&self, previous: Option<&Compilation>) -> Result<Compilation> {
        let Snapshot {
            linked,
            manifest,
            files,
        } = &self.snapshot;
        if files.len() > 64 {
            return Err(unknown("sys.modules", "more than 64 modules"));
        }
        super::budget::bounded(manifest)?;
        for (_, raw) in files {
            super::budget::bounded(raw)?;
        }
        let mut names = lower::Origins::new();
        for (i, s) in linked.graph.symbols.iter().enumerate() {
            if i == s.definition
                && names
                    .insert(
                        s.linked.clone(),
                        (s.origin.module.to_string(), s.origin.name.clone()),
                    )
                    .is_some()
            {
                return Err(invariant());
            }
        }
        let encoder = match previous {
            None => super::pack::Encoder::new()?,
            Some(last) => super::pack::Encoder::generated(last)?,
        };
        let image = lower::using(&linked.module, &names, manifest, rivo_x64::branch, encoder)?;
        image.inspect()?;
        // Check source identity at every real site, even when never executed.
        if image.sites.len() != linked.graph.sites.len() + 2 {
            return Err(invariant());
        }
        for (s, r) in linked.graph.sites.iter().zip(&image.sites[1..]) {
            let f = &linked
                .graph
                .symbols
                .get(s.function)
                .ok_or_else(invariant)?
                .origin;
            if r.name[0] != f.module.as_ref() || r.name[1] != f.name || r.name[2] != s.name {
                return Err(invariant());
            }
        }
        Ok(Compilation {
            image,
            manifest: manifest.clone(),
            files: files.clone(),
            source: self.source.clone(),
        })
    }
}
impl Compilation {
    pub fn image(&self) -> &Image {
        &self.image
    }
    pub fn manifest(&self) -> &[u8] {
        &self.manifest
    }
    pub fn sources(&self) -> &[(String, Vec<u8>)] {
        &self.files
    }
    pub fn frame(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for b in std::iter::once(&self.manifest).chain(self.files.iter().map(|(_, b)| b)) {
            bytes.extend_from_slice(&(b.len() as u64).to_le_bytes());
            bytes.extend_from_slice(b)
        }
        bytes
    }
    pub fn install(&self, out: &Path) -> Result<()> {
        let record = self.image.manifest()?;
        install(
            out,
            &[&self.source],
            &[
                ("manifest.trc", record.as_slice()),
                ("code.bin", self.image.bytes()),
            ],
        )
    }
    pub fn verify(mut self, dir: &Path) -> Result<Self> {
        let (manifest, bytes) = image_files(dir)?;
        if manifest != self.image.manifest()? {
            return Err(reject(
                "sys.manifest",
                "source, ABI, site binding or object changed",
            ));
        }
        if bytes != self.image.code {
            return Err(reject("sys.code", "object differs from checked lowering"));
        }
        self.image.code = bytes;
        Ok(self)
    }
}
pub fn run(src: &Path, dir: &Path, job: &Path, result: &Path) -> Result<Run> {
    let input = output::read(job)?;
    let c = compile(src)?.verify(dir)?;
    let observed = c.image.run(&input)?;
    install(result, &[src, dir], &[("", &observed.result)])?;
    Ok(observed)
}

pub(crate) fn exact(dir: &Path, names: &[&str]) -> Result<()> {
    output::directory(dir)?;
    let mut seen = 0;
    for entry in fs::read_dir(dir)? {
        let f = entry?.file_name();
        if f.to_str().is_none_or(|n| !names.contains(&n)) {
            return Err(reject("sys.extra", "unexpected directory member"));
        }
        seen += 1
    }
    if seen != names.len() {
        return Err(reject("sys.missing", "missing directory member"));
    }
    Ok(())
}
pub(crate) fn image_files(dir: &Path) -> Result<(Vec<u8>, Vec<u8>)> {
    exact(dir, &["manifest.trc", "code.bin"])?;
    Ok((
        output::read(&dir.join("manifest.trc"))?,
        output::read(&dir.join("code.bin"))?,
    ))
}
fn fresh(parent: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    parent.join(format!(
        ".rivo-sys-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ))
}
fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}

/// Only private names from the two fixed output schemas reach this function.
/// Preserve unknown or changed content, even during failure recovery.
pub(crate) fn install(out: &Path, inputs: &[&Path], payload: &[(&str, &[u8])]) -> Result<()> {
    let parent = output::destination(out, inputs)?;
    let stage = fresh(parent);
    if out.file_name() == stage.file_name() {
        return Err(reject("output.name", "reserved staging path"));
    }
    let many = match payload {
        [("", _)] => false,
        [("manifest.trc", _), ("code.bin", _)] => true,
        _ => return Err(invariant()),
    };
    if many {
        fs::create_dir(&stage)?
    }
    let mut created = Vec::new();
    let result = (|| -> Result<()> {
        for &(name, bytes) in payload {
            let path = if many {
                stage.join(name)
            } else {
                stage.clone()
            };
            save(&path, bytes)?;
            created.push((path, bytes));
        }
        if many {
            exact(&stage, &["manifest.trc", "code.bin"])?
        }
        for (path, bytes) in &created {
            if output::read(path)? != *bytes {
                return Err(unknown("sys.staging", "changed output"));
            }
        }
        output::publish(&stage, out)?;
        Ok(())
    })();
    if result.is_err() {
        let known = if many {
            let names = created
                .iter()
                .filter_map(|(p, _)| p.file_name()?.to_str())
                .collect::<Vec<_>>();
            exact(&stage, &names).is_ok()
        } else {
            true
        };
        if known
            && created
                .iter()
                .all(|(p, data)| output::read(p).is_ok_and(|v| v == *data))
        {
            for (p, _) in created {
                fs::remove_file(p)?;
            }
            if many {
                fs::remove_dir(&stage)?;
            }
        }
    }
    result
}
pub fn reply(response: Result<(&str, String)>) -> std::process::ExitCode {
    let (rc, status, code, detail) = match response {
        Ok((code, detail)) => (0, "ok", code, detail),
        Err(e) => match e.status {
            Status::Io => (6, "io", e.code, e.detail),
            Status::Reject => (4, "reject", e.code, e.detail),
            Status::Unresolved => (5, "unresolved", e.code, e.detail),
        },
    };
    let (rc, raw) = match compact::to_vec(&value!({"code":code,"detail":detail,"status":status})) {
        Ok(raw) => (rc, raw),
        Err(_) => (
            5,
            b"!1 (code report.limit detail '' status unresolved)".to_vec(),
        ),
    };
    let mut out = std::io::stdout().lock();
    if out.write_all(&raw).and_then(|_| out.flush()).is_err() {
        return std::process::ExitCode::from(6);
    }
    std::process::ExitCode::from(rc)
}
pub fn cli(args: &[std::ffi::OsString]) -> Result<(&'static str, String)> {
    match args {
        [cmd, src, out] if cmd == "compile" => {
            let built = compile(Path::new(src))?;
            built.install(Path::new(out))?;
            Ok(("sys.compiled", hash(&built.image.manifest()?)))
        }
        [cmd, src, dir, out] if cmd == "map" => {
            let compiled = compile(Path::new(src))?.verify(Path::new(dir))?;
            let map = compiled.image.layout()?;
            install(
                Path::new(out),
                &[Path::new(src), Path::new(dir)],
                &[("", &map)],
            )?;
            Ok(("sys.mapped", hash(&map)))
        }
        [cmd, src, dir, job, result] if cmd == "run" => {
            let report = run(
                Path::new(src),
                Path::new(dir),
                Path::new(job),
                Path::new(result),
            )?;
            Ok(("sys.observed", hash(&report.result)))
        }
        _ => Err(reject(
            "usage",
            "rivo-sys compile S IMAGE | map S IMAGE MAP | run S IMAGE JOB RESULT",
        )),
    }
}
