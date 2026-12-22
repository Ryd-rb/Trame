//! Independent audit role. The pinned auditor's protected private invocation is
//! the isolation precondition; readonly attributes and challenge bytes are not authority.
use super::*;
use std::fs;

fn digest_string(v: &V) -> Result<&str> {
    let s = v.string()?;
    ensure(
        s.len() == 64
            && s.bytes()
                .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f')),
        "audit-digest",
    )?;
    Ok(s)
}
fn challenge(bytes: &[u8]) -> Result<String> {
    limit(bytes.len() <= 65536)?;
    let v = compact::parse(bytes)?;
    let r = v.fields(&["binding", "format", "generation", "operation", "policy"])?;
    ensure(
        r["format"].string()? == "rivo.replay/1" && r["operation"].string()? == "check",
        "audit-request",
    )?;
    r["generation"].uint(2)?;
    digest_string(&r["policy"])?;
    Ok(digest_string(&r["binding"])?.into())
}
fn readonly(path: &Path) -> Result<()> {
    input::safe(path, false)?;
    ensure(
        fs::symlink_metadata(path)?.permissions().readonly(),
        "audit-readonly",
    )
}
fn sealed(root: &Path, paths: &[PathBuf]) -> Result<()> {
    ensure(paths.len() == 4, "usage")?;
    let mut pending = Set::from([
        "compiler",
        "dependencies.trc",
        "frozen",
        "host",
        "job.trc",
        "request.trc",
        "result.trc",
    ]);
    input::safe(root, true)?;
    for item in fs::read_dir(root)? {
        let item = item?;
        let name = item.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| invalid("audit-shape", "non-UTF8"))?;
        ensure(pending.remove(name), "audit-shape")?;
    }
    ensure(pending.is_empty(), "audit-shape")?;
    for (path, name) in paths
        .iter()
        .zip(["frozen", "compiler", "job.trc", "result.trc"])
    {
        ensure(
            path.is_absolute() && fs::canonicalize(path)? == fs::canonicalize(root.join(name))?,
            "audit-path",
        )?;
    }
    for name in ["frozen", "compiler"] {
        let dir = root.join(name);
        input::safe(&dir, true)?;
        let mut count = 0;
        for item in fs::read_dir(dir)? {
            count += 1;
            limit(count <= 65)?;
            readonly(&item?.path())?;
        }
    }
    for name in ["job.trc", "result.trc", "dependencies.trc", "request.trc"] {
        readonly(&root.join(name))?;
    }
    let host = root.join("host");
    input::safe(&host, true)?;
    ensure(fs::read_dir(host)?.next().is_none(), "audit-host")?;
    let bytes = input::read(&root.join("dependencies.trc"))?;
    let v = compact::parse(&bytes)?;
    let r = v.fields(&["files", "format"])?;
    ensure(
        r["format"].string()? == "rivo.deps/1" && r["files"].array()?.is_empty(),
        "audit-host",
    )
}
/// Check only under the trusted auditor's pinned, private, quiescent invocation.
/// This role does not establish that precondition from candidate data or a flag.
pub fn check(paths: &[PathBuf]) -> Diagnostic {
    let prepare = (|| {
        let root = std::env::current_dir()?;
        let bytes = input::read(&root.join("request.trc"))?;
        let binding = challenge(&bytes)?;
        Ok((root, bytes, binding))
    })();
    let (root, request, binding) = match prepare {
        Ok(x) => x,
        Err(e) => return e,
    };
    let result = (|| {
        sealed(&root, paths)?;
        let before = input::snapshot(paths)?;
        let run = verify(&before)?;
        ensure(
            input::snapshot(paths)? == before && input::read(&root.join("request.trc"))? == request,
            "audit-changed",
        )?;
        sealed(&root, paths)?;
        if run.status != "ok" {
            return Err(unresolved(run.status, "checked invocation stopped"));
        }
        Ok(())
    })();
    match result {
        Ok(()) => Diagnostic {
            status: "ok",
            code: "translation.checked",
            detail: binding,
        },
        Err(mut e) => {
            e.detail = format!("{binding} {}", e.detail);
            e
        }
    }
}
