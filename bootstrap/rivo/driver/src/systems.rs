//! Build and replay a closed UM-S bundle without mapping code executable.
//! The checker is a separately pinned process. It never uses this producer.
use crate::{
    Host, Result, digest,
    files::{self, put, tree, unchanged, write},
    invalid, pending, record, reject, rows, text,
};
use rivo_front::output;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use trame_wire::compact::{self, Value, value};

pub const PROFILE: &str = "rivo.sys-x64/1";

fn changed() -> crate::Error {
    reject("driver.systems", "source, code, map or observation changed")
}
fn standalone(source: &[u8], dir: &Path) -> Result<()> {
    if !source.starts_with(b"!s1 ") {
        return Err(reject(
            "driver.source",
            "expected closed !s1 source or a source directory",
        ));
    }
    let m = compact::parse(source).map_err(|e| {
        if matches!(e.code, "transport.depth" | "transport.size") {
            pending("driver.transport", e.detail)
        } else {
            invalid()
        }
    })?;
    let name = text(&m["name"])?;
    let mut signatures = BTreeMap::new();
    for d in rows(&m["decls"])? {
        let [tag, _, ins, outs, key, _] = rows(d)? else {
            return Err(pending(
                "driver.link",
                "use a closed manifest with all dependencies",
            ));
        };
        if tag != "fn" {
            return Err(pending("driver.kind", "only procedures are supported"));
        }
        let entry = value!([key, ins, outs]);
        if signatures
            .insert(text(key)?, entry.clone())
            .is_some_and(|r| r != entry)
        {
            return Err(reject("driver.contract", "inconsistent signature"));
        }
    }
    fs::create_dir(dir)?;
    write(&dir.join("unit.trame"), source)?;
    put(
        &dir.join("manifest.trc"),
        value!({"format":"rivo.systems/1","main":name,
        "modules":[[name,"unit.trame",digest(source)]],"signatures":signatures.values().collect::<Vec<_>>()}),
    )
}

pub fn freeze(input: &Path, dir: &Path) -> Result<()> {
    if input.symlink_metadata()?.is_dir() {
        // Freeze one exact validated read. All later stages, including
        // standalone front validation, consume only these private files.
        let s = rivo_front::snapshot(input, Default::default())?;
        fs::create_dir(dir)?;
        write(&dir.join("manifest.trc"), &s.manifest)?;
        for (file, b) in s.files {
            write(&dir.join(file), &b)?
        }
        Ok(())
    } else {
        standalone(&output::read(input)?, dir)
    }
}

/// All paths here belong to the newly built private stage.
pub fn readonly(paths: &[&Path]) -> Result<Vec<(PathBuf, fs::Permissions)>> {
    let mut files = vec![];
    for path in paths {
        if path.is_dir() {
            for name in files::names(path)? {
                files.push(path.join(name))
            }
        } else {
            files.push(path.to_path_buf())
        }
    }
    let mut old = vec![];
    for file in files {
        let _bytes = output::read(&file)?;
        let p = file.symlink_metadata()?.permissions();
        let mut mode = p.clone();
        mode.set_readonly(true);
        fs::set_permissions(&file, mode)?;
        old.push((file, p))
    }
    Ok(old)
}
pub fn restore(paths: Vec<(PathBuf, fs::Permissions)>) -> Result<()> {
    for (p, mode) in paths {
        output::read(&p)?;
        fs::set_permissions(p, mode)?;
    }
    Ok(())
}

pub fn invocation(
    host: &Host,
    root: &Path,
    frozen: &Path,
    image: &Path,
    job: &Path,
    result: &Path,
) -> Result<Vec<u8>> {
    let run = host.call(
        "sys",
        "run",
        &[frozen, image, job, result],
        "sys.observed",
        None,
    )?;
    if text(&run.value["detail"])? != digest(&output::read(result)?) {
        return Err(changed());
    }
    let inputs = [frozen, image, job, result];
    let before = tree(root)?;
    let modes = readonly(&inputs)?;
    let check = host.call("scheck", "check", &inputs, "correspondence", None);
    unchanged(root, &before)?;
    restore(modes)?;
    let receipt = check?;
    if !receipt.diagnostics.is_empty() || !run.diagnostics.is_empty() {
        return Err(pending("driver.peer", "unexpected systems diagnostic"));
    }
    Ok(receipt.raw)
}

pub fn build(host: &Host, dir: &Path, input: &Path, job: Option<&[u8]>) -> Result<Value> {
    let original = dir.join("input");
    freeze(input, &original)?;
    let before = tree(&original)?;
    let frozen = dir.join("frozen");
    host.call(
        "front",
        "validate",
        &[&original, &frozen],
        "front.validated",
        None,
    )?;
    unchanged(&original, &before)?;
    unchanged(&frozen, &before)?;
    let image = dir.join("image");
    let meta = host.call("sys", "compile", &[&frozen, &image], "sys.compiled", None)?;
    let manifest = output::read(&image.join("manifest.trc"))?;
    if text(&meta.value["detail"])? != digest(&manifest) {
        return Err(changed());
    }
    let map = dir.join("layout.trc");
    let layout = host.call("sys", "map", &[&frozen, &image, &map], "sys.mapped", None)?;
    let map_bytes = output::read(&map)?;
    if text(&layout.value["detail"])? != digest(&map_bytes) {
        return Err(changed());
    }
    let compiled = rivo_sys::compile(&frozen)?.verify(&image)?;
    if compiled.image().layout()? != map_bytes {
        return Err(changed());
    }
    let mut names = vec!["input", "frozen", "image", "layout.trc"];
    let invocation = if let Some(raw) = job {
        let j = dir.join("job.trc");
        let out = dir.join("result.trc");
        write(&j, raw)?;
        let receipt = invocation(host, dir, &frozen, &image, &j, &out)?;
        write(&dir.join("check.trc"), &receipt)?;
        let observed = output::read(&out)?;
        if compiled.image().run(raw)?.result != observed || output::read(&j)? != raw {
            return Err(changed());
        }
        names.extend(["job.trc", "result.trc", "check.trc"]);
        value!({"job":digest(raw),"result":digest(&observed),"check":digest(&receipt),
          "status":record(&observed)?["status"],"ticks":record(&observed)?["ticks"]})
    } else {
        Value::Null
    };
    files::exact(dir, &names)?;
    unchanged(&original, &before)?;
    unchanged(&frozen, &before)?;
    let compiled = compiled.verify(&image)?;
    Ok(
        value!({"format":"rivo.systems-build/1","source":digest(compiled.manifest()),"frame":digest(&compiled.frame()),
        "code":digest(compiled.image().bytes()),"map":digest(&map_bytes),"image":digest(&manifest),"invocation":invocation}),
    )
}
