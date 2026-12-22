//! Generate candidates in fresh private directories for separate replay.
//! Nothing in the input can name a host executable. No generated code runs.
#![forbid(unsafe_code)]
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    io::{Read, Write},
    path::Path,
};
use trame_hardware_lab::Choice;
use trame_rv64i::{Pin, Sealed};
use trame_vm::Program;
use trame_wire::{
    Artifact, Instruction,
    compact::{self, Value, value},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const LOADER:&[u8]=b"!1 (continuation exclusive-end-runner-boundary effects [] format trame.rv64i-identity-loader/1 operation identity)";

fn bounded(path: &Path) -> Result<Vec<u8>> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() || meta.len() > compact::LIMIT as u64 {
        return Err("expected bounded regular file".into());
    }
    let mut b = vec![];
    fs::File::open(path)?
        .take(compact::LIMIT as u64 + 1)
        .read_to_end(&mut b)?;
    if b.len() as u64 != meta.len() {
        return Err("input length changed".into());
    }
    Ok(b)
}

fn make(source: &Program, raw: &[u8], sealed: Sealed) -> Result<BTreeMap<&'static str, Vec<u8>>> {
    let check = sealed.check(source)?;
    if check.inputs != 65_536
        || !check.missing_source_outcomes.is_empty()
        || !check.unexecuted_source.is_empty()
        || !check.missing_native_outcomes.is_empty()
        || !check.unexecuted_native.is_empty()
    {
        return Err("unwitnessed path, instruction or outcome".into());
    }
    let mut manifest = sealed.manifest().clone();
    // The selection format has no accepted private pin extension. The exact
    // constraints travel in the enclosing proposal and become target-plan
    // byte contracts. A standalone proposal has no admission authority.
    manifest.pins.clear();
    manifest.source_instructions = Some(
        source
            .instructions()
            .iter()
            .map(Instruction::tuple)
            .collect(),
    );
    let mut target = check.cuts.clone();
    for cut in &mut target {
        for pc in &mut cut.3 {
            if pc.1 % 4 != 0 {
                return Err("misaligned instruction map".into());
            }
            pc.1 /= 4;
        }
    }
    let binary = target
        .iter()
        .zip(&check.cuts)
        .map(|(t, b)| (b.0, b.1, &t.3, &b.3, &b.4))
        .collect::<Vec<_>>();
    let code = Artifact::from_bytes("code.bin", sealed.image())?;
    let package = value!({"format":"trame.target-package/1","profile":"rv64i/1","assets":[{"id":"code","kind":"code",
        "content":code,"base":manifest.base,"alignment":4}],"entry":"code","loader":Artifact::from_bytes("loader.trc",LOADER)?});
    let mut files = BTreeMap::from([
        ("source.trame", raw.to_owned()),
        ("code.bin", sealed.image().to_vec()),
        ("selection.trc", compact::to_vec(&manifest)?),
        ("producer-replay.trc", compact::to_vec(&check)?),
        ("cuts.trc", compact::to_vec(&check.cuts)?),
        ("target-cuts.trc", compact::to_vec(&target)?),
        ("binary-cuts.trc", compact::to_vec(&binary)?),
        ("loader.trc", LOADER.to_vec()),
        ("package.trc", compact::to_vec(&package)?),
    ]);
    let mut subjects = compact::Map::new();
    for (name, data) in &files {
        subjects.insert(
            name.to_string(),
            compact::to_value(Artifact::from_bytes(name, data)?)?,
        );
    }
    let bundle = value!({"format":"trame.rv64i-producer-bundle/1","purpose":"candidate-only","subjects":subjects,
        "relations":[{"from":"source.trame","to":"selection.trc","cuts":"target-cuts.trc"},
        {"from":"selection.trc","to":"code.bin","cuts":"binary-cuts.trc"}],
        "unresolved":["independent-model replay","approved target protocol parsers","refinement proof",
            "final-code coverage approval","isolated live trial","native and physical evidence"]});
    files.insert("bundle.trc", compact::to_vec(&bundle)?);
    Ok(files)
}
fn run() -> Result<Value> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !(2..=3).contains(&args.len()) {
        return Err("usage: trame-hardware-lab SOURCE NEW [PINS]".into());
    }
    let raw = bounded(args[0].as_ref())?;
    let p = Program::from_source(&raw)?;
    let pins: Vec<Pin> = if let Some(file) = args.get(2) {
        let data = bounded(file.as_ref())?;
        if !data.starts_with(b"!1 ") {
            return Err("expected !1 pins".into());
        }
        let pins = compact::from_value(compact::parse(&data)?)?;
        if compact::to_vec(&pins)? != data {
            return Err("expected exact canonical pin list".into());
        }
        pins
    } else {
        vec![]
    };
    let root = Path::new(&args[1]);
    fs::create_dir(root)?;
    let mut rows = vec![];
    for choice in Choice::ALL {
        let name = choice.name();
        let candidate = match choice.propose(&p, 65536, &pins) {
            Ok(None) => continue,
            Err(e) => Err(e.into()),
            Ok(Some(s)) => make(&p, &raw, s),
        };
        match candidate {
            Err(e) => rows.push(value!([name, "refused", e.to_string()])),
            Ok(files) => {
                let folder = root.join(name);
                fs::create_dir(&folder)?;
                for (file, data) in files {
                    let mut out = fs::OpenOptions::new()
                        .create_new(true)
                        .write(true)
                        .open(folder.join(file))?;
                    out.write_all(&data)?;
                    out.flush()?;
                }
                rows.push(value!([name, "proposed", ""]));
            }
        }
    }
    Ok(value!({"format":"trame.hardware-proposals/1","pins":pins,"rows":rows}))
}

fn main() -> std::process::ExitCode {
    match run().and_then(|v| Ok(compact::to_vec(&v)?)) {
        Ok(raw) if std::io::stdout().write_all(&raw).is_ok() => std::process::ExitCode::SUCCESS,
        Ok(_) => std::process::ExitCode::from(6),
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::from(4)
        }
    }
}
