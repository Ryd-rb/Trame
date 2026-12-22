//! A build program adds bounded benchmark obligations to a surface. It
//! cannot load a plugin or execute the text in the human-readable guide.
use super::{BTreeMap, BTreeSet, Result, Value, list, name, number, record, text};

type Probe = (i32, i32, u32, i64);

fn signed(v: &Value) -> Result<i64> {
    let (value, sign) = match v.as_array().map(Vec::as_slice) {
        Some([tag, n]) if tag.as_str() == Some("neg") => (n, -1),
        _ => (v, 1),
    };
    let n = value
        .as_u64()
        .and_then(|u| i64::try_from(u).ok())
        .ok_or("integer required")?;
    if sign == -1 && n == 0 {
        return Err("negative zero".into());
    }
    Ok(n * sign)
}

pub fn read(program: Option<&[u8]>, files: &BTreeMap<String, Vec<u8>>) -> Result<Vec<Probe>> {
    let Some(bytes) = program else {
        return Ok(Vec::new());
    };
    let project = record(
        bytes,
        b"!b1 ",
        &[
            "name", "target", "entry", "sources", "requires", "build", "play", "notes", "verify",
        ],
    )?;
    let header = files
        .get("main")
        .and_then(|b| b.strip_prefix(b"!a1 "))
        .ok_or("no linked surface")?;
    let app = trame_compact::parse(&[b"!1 ", header].concat()).map_err(|e| e.to_string())?;
    if name(&project["name"])? != name(&app["name"])?
        || project["target"].as_str() != Some("windows-x64-vulkan13")
        || name(&project["entry"])? != "main"
    {
        return Err("wrong project, target or entry".into());
    }
    let inputs = list(&project["sources"])?
        .iter()
        .map(name)
        .collect::<Result<Vec<_>>>()?;
    let linked = files.keys().map(String::as_str).collect::<BTreeSet<_>>();
    if inputs.len() != linked.len() || inputs.iter().copied().collect::<BTreeSet<_>>() != linked {
        return Err("project source list must match all linked modules".into());
    }
    for key in ["requires", "build", "play", "notes"] {
        let lines = list(&project[key])?;
        if !(1..=64).contains(&lines.len()) {
            return Err(format!("invalid {key} length"));
        }
        for line in lines {
            text(line, 1024)?;
        }
    }
    let checks = list(&project["verify"])?;
    if !(1..=16).contains(&checks.len()) {
        return Err("expected 1..16 workload checks".into());
    }
    let mut seen = BTreeSet::new();
    let mut total = 0;
    let mut runs = Vec::new();
    for row in checks {
        let [seed, case, count, sum] = list(row)? else {
            return Err("expected seed, case, steps and sum".into());
        };
        let seed = i32::try_from(signed(seed)?).map_err(|_| "seed must fit i32")?;
        let case = i32::try_from(signed(case)?).map_err(|_| "case must fit i32")?;
        let count = number(count, 1, 4096)? as u32;
        let sum = signed(sum)?;
        total += count;
        if total > 8192 || !seen.insert((seed, case, count)) {
            return Err("duplicate or excessive workload".into());
        }
        if !(i64::from(i32::MIN) * i64::from(count)..=i64::from(i32::MAX) * i64::from(count))
            .contains(&sum)
        {
            return Err("impossible workload sum".into());
        }
        runs.push((seed, case, count, sum));
    }
    Ok(runs)
}
