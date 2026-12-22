//! Guarded whole-domain search. Original bytes and logical cost are
//! distinct from the chosen candidate's private modeled costs.
use crate::{
    Host, Result, digest,
    encode::translate,
    encoded, exact,
    files::{self, put, tree, unchanged, write},
    pending, policy, record, reject, rows, text, unsigned,
};
use rivo_front::output;
use std::{fs, path::Path};
use trame_vm::Program;
use trame_wire::compact::{Value, value};
pub const UNIT: [&str; 4] = ["source.trame", "source.um16", "plan.trc", "post.trame"];
pub const TARGET: [&str; 3] = ["target.trc", "map.trc", "code.bin"];

pub fn emitter(profile: &str) -> Result<&'static str> {
    match profile {
        "rv64i/1" => Ok("rv"),
        "x86-64/1" => Ok("x64"),
        "aarch64/1" => Ok("arm"),
        _ => Err(pending("driver.profile", "unsupported UM16 target profile")),
    }
}
pub fn plan(profile: &str) -> Result<Vec<u8>> {
    emitter(profile)?;
    encoded(value!({"base":"0000000000010000","format":"rivo.m2/1","profile":profile,"pins":[]}))
}

fn invalid_search() -> crate::Error {
    pending("driver.search", "inconsistent or incomplete checked search")
}
struct Candidate {
    name: String,
    cost: [u64; 2],
    post: String,
}
fn list(data: &[u8]) -> Result<Vec<Candidate>> {
    let mut list = vec![];
    if !data.ends_with(b"\n") {
        return Err(invalid_search());
    }
    for line in data.split_inclusive(|&b| b == b'\n') {
        let v = record(line)?;
        if v["format"] != "rivo.candidate/1" {
            continue;
        }
        let [size, steps, _] = rows(&v["cost"])? else {
            return Err(invalid_search());
        };
        let index = list.len();
        if index >= 9
            || unsigned(&v["index"])? != index as u64
            || v["peerChecked"].as_bool() != Some(true)
        {
            return Err(invalid_search());
        }
        let cost = [unsigned(size)?, unsigned(steps)?];
        if cost[0] == 0 || cost[0] > 4 << 20 || !(65_536..=64 * 65_536).contains(&cost[1]) {
            return Err(invalid_search());
        }
        list.push(Candidate {
            name: format!("{index:04}"),
            cost,
            post: text(&v["post"])?.to_owned(),
        });
    }
    if list.is_empty() {
        return Err(invalid_search());
    }
    Ok(list)
}

fn validated_program(
    unit: &Path,
    source: &[u8],
    image: &[u8],
    plan: &[u8],
    row: &Candidate,
) -> Result<Vec<u8>> {
    files::exact(unit, &UNIT)?;
    for (name, data) in [
        ("source.trame", source),
        ("source.um16", image),
        ("plan.trc", plan),
    ] {
        if output::read(&unit.join(name))? != data {
            return Err(invalid_search());
        }
    }
    let post = output::read(&unit.join("post.trame"))?;
    if digest(&post) != row.post || row.name == "0000" && post != source {
        return Err(invalid_search());
    }
    let program = Program::from_source(&post).map_err(|_| invalid_search())?;
    let cost = (0..=u16::MAX)
        .map(|k| u64::from(program.run(k).ticks))
        .sum::<u64>();
    if cost != row.cost[1] {
        return Err(invalid_search());
    }
    Ok(post)
}

pub fn build(host: &Host, dir: &Path, source: &[u8], profile: &str, plan: &[u8]) -> Result<Value> {
    let role = emitter(profile)?;
    let v = record(plan)?;
    exact(&v, &["format", "profile", "pins", "base"])?;
    if v["format"] != "rivo.m2/1" || text(&v["profile"])? != profile {
        return Err(reject("driver.plan", "profile or plan version differs"));
    }
    let (image, ticks) = translate(source)?;
    let unit = dir.join("unit");
    fs::create_dir(&unit)?;
    for (name, data) in [
        ("source.trame", source),
        ("source.um16", image.as_slice()),
        ("plan.trc", plan),
        ("post.trame", source),
    ] {
        write(&unit.join(name), data)?;
    }
    let identity = tree(&unit)?;
    let alternatives = dir.join("candidates");
    let search = host.call(
        "opt",
        "search",
        &[&unit, &alternatives],
        "searched",
        Some(role),
    )?;
    unchanged(&unit, &identity)?;
    if search.diagnostics.len() > 4 << 20 {
        return Err(pending(
            "driver.search",
            "retained search evidence exceeds 4 MiB",
        ));
    }
    let candidates = list(&search.diagnostics)?;
    let names = candidates
        .iter()
        .map(|r| r.name.as_str())
        .collect::<Vec<_>>();
    files::exact(&alternatives, &names)?;
    let mut best = 0;
    for (i, candidate) in candidates.iter().enumerate() {
        validated_program(
            &alternatives.join(&candidate.name),
            source,
            &image,
            plan,
            candidate,
        )?;
        if i > 0 && policy::prefer(candidates[best].cost, candidate.cost)? {
            best = i
        }
    }
    let checked = tree(&alternatives)?;
    let winner = &candidates[best];
    let u = alternatives.join(&winner.name);
    let output = dir.join("target");
    let emitted = host.call(
        role,
        "emit",
        &[&u, &output],
        if role == "rv" { "emit" } else { "emitted" },
        None,
    )?;
    if !emitted.diagnostics.is_empty() {
        return Err(invalid_search());
    }
    unchanged(&alternatives, &checked)?;
    files::exact(&output, &TARGET)?;
    let target = tree(&output)?;
    let code = output::read(&output.join("code.bin"))?;
    if code.len() as u64 != winner.cost[0] {
        return Err(invalid_search());
    }
    let verdict = host.call("verify", "check", &[&u, &output], "checked", None)?;
    unchanged(&alternatives, &checked)?;
    unchanged(&output, &target)?;
    let hash = digest(&code);
    let detail = text(&verdict.value["detail"])?;
    if !verdict.diagnostics.is_empty()
        || !detail.starts_with("65536 inputs, ")
        || !detail.contains(&format!("sha256 {hash},"))
    {
        return Err(pending("driver.check", "missing whole-domain code binding"));
    }
    let claim = value!({"format":"rivo.decision/1","encoderTicks":ticks,"source":digest(source),"um16":digest(&image),
        "code":hash,"plan":digest(plan),"post":winner.post,"policy":digest(policy::RAW),"inputs":65536,
        "baseline":candidates[0].cost,"selected":winner.cost,"index":best,"count":candidates.len()});
    put(&dir.join("decision.trc"), claim.clone())?;
    write(&dir.join("search.trc"), &search.raw)?;
    // Bind the entire diagnostic stream. Each original record starts
    // with its own compact header, so keep them as separate values.
    let log = search
        .diagnostics
        .split_inclusive(|&c| c == b'\n')
        .map(record)
        .collect::<Result<Vec<_>>>()?;
    put(
        &dir.join("evidence.trc"),
        value!({"format":"rivo.search-evidence/1","raw":digest(&search.diagnostics),"records":log}),
    )?;
    write(&dir.join("emit.trc"), &emitted.raw)?;
    write(&dir.join("verify.trc"), &verdict.raw)?;
    files::exact(
        dir,
        &[
            "unit",
            "candidates",
            "target",
            "decision.trc",
            "search.trc",
            "evidence.trc",
            "emit.trc",
            "verify.trc",
        ],
    )?;
    Ok(claim)
}

#[cfg(test)]
mod tests {
    #[test]
    fn search_must_include_checked_identity_first() {
        let row = "!1 (index 0 cost [1 65536 1] post abc peerChecked + format rivo.candidate/1)\n";
        assert!(super::list(row.as_bytes()).is_ok());
        for s in [
            row.replace("+", "-"),
            row.replace("index 0", "index 1"),
            row.replace("65536", "1"),
            row.repeat(2),
        ] {
            assert!(super::list(s.as_bytes()).is_err())
        }
    }
}
