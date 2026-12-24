//! Development only. Prepare and independently check the source binding
//! in a separate process before invoking the installed pure driver.
#![forbid(unsafe_code)]
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
};
use trame_portable::{
    difference,
    hosted::{self, CAPACITIES, Driver, FILES, LENGTHS, LIMIT, LINKED, SOURCES},
};

fn publish(path: &Path, names: &[&str], data: &[Vec<u8>]) -> io::Result<()> {
    assert_eq!(names.len(), data.len());
    fs::create_dir(path)?;
    for (name, bytes) in names.iter().zip(data) {
        let mut f = fs::File::create_new(path.join(name))?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if let [op, dir] = args.as_slice()
        && op == "prepare"
    {
        let [linked, words, sites] = hosted::prepare()?;
        return publish(
            Path::new(dir),
            &[
                "sources.bin",
                "lengths.bin",
                "linked.trame",
                "code.words",
                "sites.tsv",
                "input.trc",
            ],
            &[
                SOURCES.to_vec(),
                LENGTHS.to_vec(),
                linked,
                words,
                sites,
                hosted::INPUT.to_vec(),
            ],
        )
        .map_err(|e| e.to_string());
    }
    let [op, dir, out] = args.as_slice() else {
        return Err("prepare NEW | produce BINDING NEW | events BINDING NEW".into());
    };
    let trace = op == "events";
    if op != "produce" && !trace {
        return Err("unknown stage".into());
    }
    let read = |name| fs::read(Path::new(dir).join(name)).map_err(|e| format!("{name}: {e}"));
    for (name, expected) in [
        ("sources.bin", SOURCES),
        ("lengths.bin", LENGTHS),
        ("linked.trame", LINKED),
        ("input.trc", hosted::INPUT),
    ] {
        if let Some(d) = difference(expected, &read(name)?) {
            return Err(format!("{name}: {d:?}"));
        }
    }
    let words = read("code.words")?;
    let sites = read("sites.tsv")?;
    let driver = Driver::checked(&words, &sites).map_err(|e| format!("admission {e:?}"))?;
    let mut pipe = io::BufWriter::with_capacity(1 << 20, io::stdout().lock());
    let result = driver.build(SOURCES, LENGTHS, CAPACITIES, LIMIT, |e| {
        if trace {
            hosted::event(&mut pipe, e).expect("event stream")
        }
    });
    if trace {
        hosted::finish(&mut pipe, result.as_ref().map(|(r, _)| *r).map_err(|e| *e))
            .map_err(|e| e.to_string())?;
    }
    let (run, files) = result.map_err(|e| format!("driver {e:?}"))?;
    eprintln!("build_exe {run:?}");
    if run.status != 0 {
        return Err(format!("diagnostic {run:?}"));
    }
    for (i, expected) in [LINKED, &words, &sites].into_iter().enumerate() {
        if let Some(d) = difference(expected, &files[i]) {
            return Err(format!("C0 {}: {d:?}", FILES[i]));
        }
    }
    let (ticks, manifest) = driver
        .package(&files)
        .map_err(|e| format!("package {e:?}"))?;
    eprintln!("pack_installed ticks={ticks}");
    let mut members = vec!["sources.bin", "lengths.bin"];
    members.extend(FILES);
    members.extend(["input.trc", "manifest.trc"]);
    let mut bytes = vec![SOURCES.to_vec(), LENGTHS.to_vec()];
    bytes.extend(files);
    bytes.extend([hosted::INPUT.to_vec(), manifest]);
    publish(Path::new(out), &members, &bytes).map_err(|e| e.to_string())
}
