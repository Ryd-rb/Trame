#![forbid(unsafe_code)]
use std::{error::Error, fs, path::PathBuf};
use trame_wire::Artifact;
use trame_wire::compact::{self, value};

fn main() -> std::process::ExitCode {
    use std::io::Write;
    let (result, code) = match run() {
        Ok(result) => (result, std::process::ExitCode::SUCCESS),
        Err(error) => (
            value!({"format":"trame.rv64i-producer-result/1","status":"rejected","diagnostic":error.to_string()}),
            std::process::ExitCode::FAILURE,
        ),
    };
    let mut stdout = std::io::stdout().lock();
    if compact::to_writer(&mut stdout, &result).is_err() || stdout.write_all(b"\n").is_err() {
        return std::process::ExitCode::FAILURE;
    }
    code
}
fn run() -> Result<compact::Value, Box<dyn Error>> {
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
    let output_name = output.to_str().ok_or("output path must be UTF-8")?;
    // A new directory makes accidental artifact replacement impossible.
    fs::create_dir(&output)?;
    fs::write(output.join("source.trame"), &raw)?;
    fs::write(output.join("code.bin"), sealed.image())?;
    fs::write(
        output.join("selection.trc"),
        compact::to_vec(sealed.manifest())?,
    )?;
    fs::write(output.join("cuts.trc"), compact::to_vec(&check.cuts)?)?;
    fs::write(output.join("producer-replay.trc"), compact::to_vec(&check)?)?;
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
        output.join("target-cuts.trc"),
        compact::to_vec(&target_cuts)?,
    )?;
    let binary_cuts: Vec<_> = target_cuts
        .iter()
        .zip(&check.cuts)
        .map(|(target, binary)| (binary.0, binary.1, &target.3, &binary.3, &binary.4))
        .collect();
    fs::write(
        output.join("binary-cuts.trc"),
        compact::to_vec(&binary_cuts)?,
    )?;
    let loader=b"!1 (continuation exclusive-end-runner-boundary effects [] format trame.rv64i-identity-loader/1 operation identity)";
    fs::write(output.join("loader.trc"), loader)?;
    let artifact = |name: &str, bytes: &[u8]| {
        Artifact::from_bytes(name, bytes).map_err(|e| format!("artifact: {e:?}"))
    };
    let package = value!({"format":"trame.target-package/1","profile":"rv64i/1","assets":[{"id":"code","kind":"code","content":artifact("code.bin",sealed.image())?,"base":format!("{base:016x}"),"alignment":4}],"entry":"code","loader":artifact("loader.trc",loader)?});
    fs::write(output.join("package.trc"), compact::to_vec(&package)?)?;
    let mut subjects = compact::Map::new();
    for name in [
        "source.trame",
        "code.bin",
        "selection.trc",
        "cuts.trc",
        "target-cuts.trc",
        "binary-cuts.trc",
        "producer-replay.trc",
        "loader.trc",
        "package.trc",
    ] {
        subjects.insert(
            name.into(),
            compact::to_value(artifact(name, &fs::read(output.join(name))?)?)?,
        );
    }
    let bundle = value!({"format":"trame.rv64i-producer-bundle/1","purpose":"candidate-only","subjects":subjects,"relations":[{"from":"source.trame","to":"selection.trc","cuts":"target-cuts.trc"},{"from":"selection.trc","to":"code.bin","cuts":"binary-cuts.trc"}],"unresolved":["independent-model replay","approved target protocol parsers","refinement proof","final-code coverage approval","isolated live trial","native and physical evidence"]});
    fs::write(output.join("bundle.trc"), compact::to_vec(&bundle)?)?;
    let result = value!({"format":"trame.rv64i-producer-result/1","purpose":"candidate-only","bytes":sealed.image().len(),"inputs":check.inputs,"cuts":check.cuts.len(),"missing_native_outcomes":check.missing_native_outcomes.len(),"output":output_name});
    Ok(result)
}
