//! Deterministic products. A saved manifest never substitutes for
//! rebuilding and rechecking the enclosing exact directory.
use crate::{
    Host, Result, digest, encoded, exact,
    files::{Stage, assets, tree, unchanged, write},
    m2, record, reject, systems, text,
};
use rivo_front::output;
use std::path::Path;
use trame_wire::compact::value;
pub struct Request<'a> {
    pub source: &'a Path,
    pub profile: &'a str,
    pub plan: Option<&'a Path>,
    pub job: Option<&'a Path>,
}
fn mismatch() -> crate::Error {
    reject(
        "driver.product",
        "fresh verification differs from the submitted product",
    )
}
fn read(p: Option<&Path>) -> Result<Option<Vec<u8>>> {
    p.map(output::read).transpose().map_err(Into::into)
}
fn prepare(host: &Host, req: &Request<'_>, dir: &Path) -> Result<String> {
    host.excludes(dir)?;
    host.unchanged()?;
    let profile = req.profile;
    let claim = if profile == systems::PROFILE {
        if req.plan.is_some() {
            return Err(reject(
                "driver.plan",
                "M2 plan cannot authorize a systems target",
            ));
        }
        systems::build(host, dir, req.source, read(req.job)?.as_deref())?
    } else {
        m2::emitter(profile)?;
        if req.job.is_some() {
            return Err(reject(
                "driver.job",
                "UM16 checking covers the complete u16 domain",
            ));
        }
        let source = output::read(req.source)?;
        let plan = match read(req.plan)? {
            Some(b) => b,
            None => m2::plan(profile)?,
        };
        m2::build(host, dir, &source, profile, &plan)?
    };
    let files = tree(dir)?;
    let raw = encoded(
        value!({"format":"rivo.product/1","profile":profile,"tools":host.identity(),"assets":assets(&files),"claim":claim}),
    )?;
    host.unchanged()?;
    unchanged(dir, &files)?;
    write(&dir.join("manifest.trc"), &raw)?;
    Ok(digest(&raw))
}
pub fn build(host: &Host, req: &Request<'_>, out: &Path) -> Result<String> {
    let roots = if req.source.symlink_metadata()?.is_dir() {
        vec![req.source]
    } else {
        vec![]
    };
    host.check_parent(out)?;
    let stage = Stage::new(out, &roots)?;
    let identity = prepare(host, req, stage.dir()).map_err(|mut e| {
        e.detail = format!("{} [stage {}]", e.detail, stage.dir().display());
        e
    })?;
    let actual = tree(stage.dir())?;
    stage.commit(&actual)?;
    Ok(identity)
}

pub fn replay(
    host: &Host,
    product: &Path,
    out: Option<&Path>,
    expected: Option<&str>,
) -> Result<String> {
    let supplied = tree(product)?;
    let raw = output::read(&product.join("manifest.trc"))?;
    if expected.is_some_and(|pin| pin != digest(&raw)) {
        return Err(mismatch());
    }
    let manifest = record(&raw)?;
    exact(
        &manifest,
        &["format", "profile", "tools", "assets", "claim"],
    )?;
    if manifest["format"] != "rivo.product/1" || text(&manifest["tools"])? != host.identity() {
        return Err(mismatch());
    }
    let profile = text(&manifest["profile"])?;
    let mut contents = supplied.clone();
    contents.remove("manifest.trc");
    if assets(&contents) != manifest["assets"] {
        return Err(mismatch());
    }
    let (source, plan, job) = if profile == systems::PROFILE {
        let job = contents
            .contains_key("job.trc")
            .then(|| product.join("job.trc"));
        (product.join("input"), None, job)
    } else {
        m2::emitter(profile)?;
        (
            product.join("unit/source.trame"),
            Some(product.join("unit/plan.trc")),
            None,
        )
    };
    host.check_parent(out.unwrap_or(product))?;
    let stage = match out {
        Some(p) => Stage::new(p, &[product])?,
        None => Stage::replay(product)?,
    };
    let req = Request {
        source: &source,
        profile,
        plan: plan.as_deref(),
        job: job.as_deref(),
    };
    let generated = prepare(host, &req, stage.dir())?;
    unchanged(product, &supplied)?;
    if generated != digest(&raw) || tree(stage.dir())? != supplied {
        return Err(mismatch());
    }
    stage.commit(&supplied)?;
    Ok(generated)
}
