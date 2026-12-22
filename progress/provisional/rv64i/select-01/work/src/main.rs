#![forbid(unsafe_code)]
use serde_json::json;
use std::{error::Error, fs, path::PathBuf};
use trame_wire::Artifact;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !(2..=3).contains(&args.len()) {
        return Err(
            "usage: trame-rv64i SOURCE.trame NEW-OUTPUT-DIRECTORY [16-lowercase-hex-base]".into(),
        );
    }
    let raw = fs::read(&args[0])?;
    let base = if let Some(value) = args.get(2) {
        let value = value.to_str().ok_or("base must be UTF-8")?;
        if value.len() != 16
            || !value
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err("base must be exactly 16 lowercase hex digits".into());
        }
        u64::from_str_radix(value, 16)?
    } else {
        0x10000
    };
    let source =
        trame_vm::Program::from_source(&raw).map_err(|e| format!("invalid UM16 source: {e:?}"))?;
    let sealed = trame_rv64i::emit(&source, base, &[])?;
    let check = sealed.check(&source)?;
    let output = PathBuf::from(&args[1]);
    // A new directory makes accidental artifact replacement impossible.
    fs::create_dir(&output)?;
    fs::write(output.join("source.trame"), &raw)?;
    fs::write(output.join("code.bin"), sealed.image())?;
    fs::write(
        output.join("selection.json"),
        serde_json::to_vec_pretty(sealed.manifest())?,
    )?;
    fs::write(output.join("cuts.json"), serde_json::to_vec(&check.cuts)?)?;
    fs::write(
        output.join("producer-replay.json"),
        serde_json::to_vec(&check)?,
    )?;
    let target_cuts: Vec<_> = check
        .cuts
        .iter()
        .map(|row| {
            let mut row = row.clone();
            for step in &mut row.3 {
                step.1 /= 4;
            }
            row
        })
        .collect();
    fs::write(
        output.join("target-cuts.json"),
        serde_json::to_vec(&target_cuts)?,
    )?;
    let binary_cuts: Vec<_> = target_cuts
        .iter()
        .zip(&check.cuts)
        .map(|(target, binary)| (binary.0, binary.1, &target.3, &binary.3, &binary.4))
        .collect();
    fs::write(
        output.join("binary-cuts.json"),
        serde_json::to_vec(&binary_cuts)?,
    )?;
    let loader=br#"{"format":"trame.rv64i-identity-loader/1","operation":"identity","effects":[],"continuation":"exclusive-end-runner-boundary"}"#;
    fs::write(output.join("loader.json"), loader)?;
    let artifact = |name: &str, bytes: &[u8]| {
        Artifact::from_bytes(name, bytes).map_err(|e| format!("artifact: {e:?}"))
    };
    let package = json!({"format":"trame.target-package/1","profile":"rv64i/1","assets":[{"id":"code","kind":"code","content":artifact("code.bin",sealed.image())?,"base":format!("{base:016x}"),"alignment":4}],"entry":"code","loader":artifact("loader.json",loader)?});
    fs::write(
        output.join("package.json"),
        serde_json::to_vec_pretty(&package)?,
    )?;
    let mut subjects = serde_json::Map::new();
    for name in [
        "source.trame",
        "code.bin",
        "selection.json",
        "cuts.json",
        "target-cuts.json",
        "binary-cuts.json",
        "producer-replay.json",
        "loader.json",
        "package.json",
    ] {
        subjects.insert(
            name.into(),
            serde_json::to_value(artifact(name, &fs::read(output.join(name))?)?)?,
        );
    }
    let bundle = json!({"format":"trame.rv64i-producer-bundle/1","purpose":"candidate-only","subjects":subjects,"relations":[{"from":"source.trame","to":"selection.json","cuts":"target-cuts.json"},{"from":"selection.json","to":"code.bin","cuts":"binary-cuts.json"}],"unresolved":["independent-model replay","approved target protocol parsers","refinement proof","final-code coverage approval","isolated live trial","native and physical evidence"]});
    fs::write(
        output.join("bundle.json"),
        serde_json::to_vec_pretty(&bundle)?,
    )?;
    println!(
        "candidate only: {} bytes, {} input rows, {} cuts, {} uncovered native outcomes; {}",
        sealed.image().len(),
        check.inputs,
        check.cuts.len(),
        check.missing_native_outcomes.len(),
        output.display()
    );
    Ok(())
}
