//! Run the surface development input sequence directly in the source evaluator.
//! This diagnostic is independent of the installed executable and the GPU.
#![forbid(unsafe_code)]

use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::Read,
    path::Path,
};
use trame_compact::Value;
use trame_finite::source::{Action, Source};

type Result<T> = std::result::Result<T, String>;
type Memory = Vec<Vec<[u8; 4]>>;
const START: u64 = 8_000_000_000;
const CHECK: u64 = 64_000_000_000;
const FRAME: u64 = 4_000_000_000;

fn unit(dir: &Path, name: &str) -> Result<Vec<u8>> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .enumerate()
            .all(|(i, b)| b.is_ascii_alphabetic() || b == b'_' || (i != 0 && b.is_ascii_digit()))
    {
        return Err(format!("invalid unit {name:?}"));
    }
    let path = dir.join(format!("{name}.trame"));
    let meta = fs::symlink_metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let limit = trame_compact::LIMIT as u64;
    if !meta.is_file() || meta.len() > limit {
        return Err(format!("{name}: expected bounded regular file"));
    }
    let mut bytes = Vec::new();
    fs::File::open(&path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() as u64 > limit {
        return Err(format!("{name}: source size"));
    }
    Ok(bytes)
}

fn list<'a>(app: &'a Value, key: &str) -> Result<&'a [Value]> {
    app.as_object()
        .and_then(|m| m.get(key))
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing list {key}"))
}

fn layout(app: &Value) -> Result<(Vec<usize>, usize)> {
    let labels = list(app, "labels")?.len();
    let mut events = None;
    let mut metrics = false;
    let mut sizes = vec![];
    let mut total = 0;
    for (slot, row) in list(app, "memory")?.iter().enumerate() {
        let row = row.as_array().ok_or("memory item")?;
        let n = match row.as_slice() {
            [k, _] if k.as_str() == Some("events") && events.is_none() => {
                events = Some(slot);
                6160
            }
            [k, _] if k.as_str() == Some("metrics") && !metrics => {
                metrics = true;
                labels * 4
            }
            [k, _, n] if k.as_str() == Some("words") => n
                .as_u64()
                .and_then(|v| usize::try_from(v).ok())
                .ok_or("word extent")?,
            _ => return Err("unsupported or repeated memory declaration".into()),
        };
        if slot >= 32 || !(1..=33_554_432).contains(&n) || total + n > 33_554_432 {
            return Err("surface memory limit".into());
        }
        total += n;
        sizes.push(n);
    }
    Ok((sizes, events.ok_or("missing events")?))
}

fn put(dst: &mut [[u8; 4]], start: usize, words: &[i32]) {
    for (cell, v) in dst[start..].iter_mut().zip(words) {
        *cell = v.to_le_bytes();
    }
}

fn replay(dir: &Path) -> Result<(u64, usize, Vec<String>)> {
    let main = unit(dir, "main")?;
    let app = trame_source::parse(&main, b'a')?;
    let (sizes, events) = layout(&app)?;
    let mut files = BTreeMap::from([("main".to_owned(), main)]);
    let mut seen = BTreeSet::from(["main".to_owned()]);
    for kernel in list(&app, "kernels")? {
        let n = kernel.as_str().ok_or("kernel name")?;
        if !seen.insert(n.to_ascii_lowercase()) || files.len() > 64 {
            return Err("duplicate or excess kernel".into());
        }
        files.insert(n.to_owned(), unit(dir, n)?);
    }
    let src = Source::read(&files)?;
    let mut m: Memory = sizes.into_iter().map(|n| vec![[0; 4]; n]).collect();
    put(&mut m[events], 0, &[1920, 1080, 8333, 6221105]);
    put(&mut m[events], 11, &[1, 0, 0, 0, 0]);
    let mut log = src.predicate_observations()?;
    // The full differential replay also accounts for predicate work separately.
    log.steps = 0;
    if src.execute("init", &mut m, START, &mut log)? != Action::Done(0) {
        return Err("unexpected init result".into());
    }
    // Application checks may reset memory. Frames start from the original init.
    match src.execute("check", &mut m.clone(), CHECK, &mut log)? {
        Action::Done(0) => {}
        other => return Err(format!("application check failed: {other:?}")),
    }
    for i in 0..6 {
        if i < 4 {
            put(&mut m[events], 14, &[i, i % 3]);
            put(&mut m[events], 2, &[8334]);
            src.execute("bench", &mut m, FRAME, &mut log)?;
        } else if i == 4 {
            put(&mut m[events], 0, &[0, 0]);
        } else {
            put(&mut m[events], 0, &[1920, 1080, 8334, 6221105, 16]);
            put(&mut m[events], 12, &[1, 0, 3, 0, 9, 0, 0, 0, 0, 0]);
        }
        src.execute("loop", &mut m, FRAME, &mut log)?;
    }
    let live = src.live_sites();
    let mut missing = vec![];
    for &site in &live {
        for (bit, state) in [(1, "false"), (2, "true")] {
            if log.outcomes[site] & bit == 0 {
                missing.push(format!("{} missing {state}", src.sites()[site]));
            }
        }
    }
    Ok((log.steps, 2 * live.len(), missing))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [path] = args.as_slice() else {
        return Err("usage: surface-replay APP_DIRECTORY".into());
    };
    let (steps, count, missing) = replay(Path::new(path))?;
    println!(
        "CPU source replay {steps} work units, {}/{count} live outcomes",
        count - missing.len()
    );
    for line in &missing {
        eprintln!("{line}");
    }
    if !missing.is_empty() {
        return Err("unobserved CPU outcomes in this source-only run".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_observes_quit_and_continue() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../surface/sample");
        let (steps, count, gaps) = replay(&path).unwrap();
        assert!(steps > 0);
        assert_eq!(count, 2);
        assert!(gaps.is_empty());
    }
    #[test]
    fn bounded_memory_before_allocation() {
        let parse = |rows: &str| {
            let code = format!("!a2 (labels :0 memory ::\n  {rows}\n)\n");
            let app = trame_source::parse(code.as_bytes(), b'a').unwrap();
            layout(&app)
        };
        assert_eq!(parse("words x 5; events e").unwrap(), (vec![5, 6160], 1));
        assert_eq!(
            parse("events e; words x 33548272").unwrap(),
            (vec![6160, 33_548_272], 0)
        );
        for rows in [
            "words x 5",
            "events e; events f",
            "events e; words x 0",
            "events e; words x 33548273",
            "words x 33554433; events e",
            "events e; words x 16777216; words y 16777216",
            "events e; metrics t",
        ] {
            assert!(parse(rows).is_err(), "{rows}");
        }
    }
    #[test]
    fn unit_names_are_local_identifiers() {
        for name in ["", "../surface", "C:/sample", "a.b", "7", "a\\b"] {
            assert!(
                unit(Path::new("."), name)
                    .unwrap_err()
                    .starts_with("invalid unit")
            );
        }
    }
}
