#![forbid(unsafe_code)]
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::Path,
};
use trame_checker_core::{CheckedCode, Contract, parse_contract, parse_program};
use trame_wasm_check::{
    BindingMap, BoundInput, Target, check_bound, generate_bound_witnesses, parse_binding_map,
    parse_target,
};
use trame_wasm_check::{
    Error, Map, Result, Witnesses, check, decode, execute, generate_witnesses, parse_map,
};
struct BoundInputs {
    contract: Contract,
    stages: [CheckedCode; 3],
    target: Target,
    binary: trame_wasm_check::Module,
    map: BindingMap,
}
impl BoundInputs {
    fn input(&self) -> BoundInput<'_> {
        BoundInput {
            stages: self.stages.each_ref(),
            contract: &self.contract,
            target: &self.target,
            binary: &self.binary,
            map: &self.map,
        }
    }
}
fn bound_inputs(a: &[String]) -> Result<BoundInputs> {
    let contract = parse_contract(&read(&a[0], 4 * 1024 * 1024)?).map_err(common)?;
    let mut stages = Vec::new();
    for path in &a[1..4] {
        stages.push(parse_program(&read(path, 4 * 1024 * 1024)?).map_err(common)?);
    }
    Ok(BoundInputs {
        contract,
        stages: stages.try_into().expect("three source stages"),
        target: parse_target(&read(&a[4], 4 * 1024 * 1024)?)?,
        binary: decode(&read(&a[5], 4 * 1024 * 1024)?)?,
        map: parse_binding_map(&read(&a[6], 4 * 1024 * 1024)?)?,
    })
}
fn error(code: &str, detail: impl Into<String>) -> Error {
    Error {
        code: code.into(),
        detail: detail.into(),
        input: None,
        offset: None,
    }
}
fn read(path: &str, limit: u64) -> Result<Vec<u8>> {
    let m = fs::symlink_metadata(path).map_err(|e| error("io.input", e.to_string()))?;
    if m.len() > limit {
        return Err(error("io.limit", "input exceeds the supported bound"));
    }
    if !m.is_file() || m.file_type().is_symlink() {
        return Err(error("io.input", "regular nonlink bounded input required"));
    }
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|e| error("io.input", e.to_string()))?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| error("io.input", e.to_string()))?;
    if bytes.len() as u64 > limit {
        return Err(error("io.limit", "input grew beyond bound"));
    }
    Ok(bytes)
}
fn common(e: trame_checker_core::Diagnostic) -> Error {
    error(e.code, e.detail)
}
struct Inputs {
    contract: Contract,
    stages: [CheckedCode; 4],
    module: trame_wasm_check::Module,
    map: Map,
}
fn inputs(a: &[String]) -> Result<Inputs> {
    let contract = parse_contract(&read(&a[0], 4 * 1024 * 1024)?).map_err(common)?;
    let mut stages = Vec::new();
    for path in &a[1..5] {
        stages.push(parse_program(&read(path, 4 * 1024 * 1024)?).map_err(common)?);
    }
    Ok(Inputs {
        contract,
        stages: stages.try_into().expect("four stages"),
        module: decode(&read(&a[5], 4 * 1024 * 1024)?)?,
        map: parse_map(&read(&a[6], 4 * 1024 * 1024)?)?,
    })
}
fn run(a: &[String]) -> Result<serde_json::Value> {
    match a.first().map(String::as_str) {
        Some("bound-replay") if a.len() == 13 => {
            let i = bound_inputs(&a[1..8])?;
            let mut w = Vec::new();
            for p in &a[8..13] {
                w.push(read(p, 128 * 1024 * 1024)?);
            }
            serde_json::to_value(check_bound(
                i.input(),
                Witnesses {
                    streams: std::array::from_fn(|n| Some(w[n].as_slice())),
                },
            )?)
            .map_err(|e| error("json.output", e.to_string()))
        }
        Some("bound-witnesses") if a.len() == 9 => {
            let i = bound_inputs(&a[1..8])?;
            generate_bound_witnesses(i.input(), |_, _| Ok(()))?;
            fs::create_dir(&a[8]).map_err(|e| error("io.output", e.to_string()))?;
            let mut out = Vec::new();
            for name in [
                "source-stream",
                "preopt-stream",
                "postopt-stream",
                "target-stream",
                "binary-stream",
            ] {
                out.push(
                    OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(Path::new(&a[8]).join(name))
                        .map_err(|e| error("io.output", e.to_string()))?,
                );
            }
            let evidence = generate_bound_witnesses(i.input(), |index, record| {
                out[index]
                    .write_all(record)
                    .map_err(|e| error("io.output", e.to_string()))
            })?;
            for f in &out {
                f.sync_all()
                    .map_err(|e| error("io.output", e.to_string()))?;
            }
            serde_json::to_value(evidence).map_err(|e| error("json.output", e.to_string()))
        }
        Some("decode") if a.len() == 2 => {
            let m = decode(&read(&a[1], 4 * 1024 * 1024)?)?;
            Ok(serde_json::json!({"instructions":m.instructions().len(),"bytes":m.bytes().len()}))
        }
        Some("run") if a.len() == 3 => {
            let k = &a[2];
            if k.is_empty()
                || !k.bytes().all(|c| c.is_ascii_digit())
                || (k.len() > 1 && k.starts_with('0'))
            {
                return Err(error(
                    "input.u16",
                    "require complete canonical unsigned decimal",
                ));
            }
            let k = k
                .parse::<u16>()
                .map_err(|_| error("input.u16", "input outside u16"))?;
            serde_json::to_value(execute(&decode(&read(&a[1], 4 * 1024 * 1024)?)?, k)?)
                .map_err(|e| error("json.output", e.to_string()))
        }
        Some("replay") if a.len() == 13 => {
            let i = inputs(&a[1..8])?;
            let mut w = Vec::new();
            for p in &a[8..13] {
                w.push(read(p, 128 * 1024 * 1024)?);
            }
            let evidence = check(
                i.stages.each_ref(),
                &i.contract,
                &i.module,
                &i.map,
                Witnesses {
                    streams: std::array::from_fn(|n| Some(w[n].as_slice())),
                },
            )?;
            serde_json::to_value(evidence).map_err(|e| error("json.output", e.to_string()))
        }
        Some("witnesses") if a.len() == 9 => {
            let i = inputs(&a[1..8])?;
            // Validate semantics and coverage before creating caller-owned output.
            generate_witnesses(
                i.stages.each_ref(),
                &i.contract,
                &i.module,
                &i.map,
                |_, _| Ok(()),
            )?;
            fs::create_dir(&a[8]).map_err(|e| error("io.output", e.to_string()))?;
            let mut out = Vec::new();
            for name in [
                "source-stream",
                "preopt-stream",
                "postopt-stream",
                "target-stream",
                "binary-stream",
            ] {
                out.push(
                    OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(Path::new(&a[8]).join(name))
                        .map_err(|e| error("io.output", e.to_string()))?,
                );
            }
            let evidence = generate_witnesses(
                i.stages.each_ref(),
                &i.contract,
                &i.module,
                &i.map,
                |index, record| {
                    out[index]
                        .write_all(record)
                        .map_err(|e| error("io.output", e.to_string()))
                },
            )?;
            for f in &out {
                f.sync_all()
                    .map_err(|e| error("io.output", e.to_string()))?;
            }
            let value =
                serde_json::to_value(evidence).map_err(|e| error("json.output", e.to_string()))?;
            let mut f = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(Path::new(&a[8]).join("replay.json"))
                .map_err(|e| error("io.output", e.to_string()))?;
            f.write_all(&serde_json::to_vec(&value).expect("JSON evidence"))
                .and_then(|()| f.sync_all())
                .map_err(|e| error("io.output", e.to_string()))?;
            Ok(value)
        }
        _ => Err(error(
            "cli.arguments",
            "decode MODULE | run MODULE K | bound-replay CONTRACT SOURCE PREOPT POSTOPT TARGET MODULE MAP SOURCE-WIT PREOPT-WIT POSTOPT-WIT TARGET-WIT BINARY-WIT | bound-witnesses CONTRACT SOURCE PREOPT POSTOPT TARGET MODULE MAP NEW-PRIVATE-OUTDIR (legacy development cuts port: replay / witnesses)",
        )),
    }
}
fn main() {
    let result = run(&std::env::args().skip(1).collect::<Vec<_>>());
    let (exit, value) = match result {
        Ok(v) => (
            0,
            serde_json::json!({"format":"trame.w1-check-result/1","status":"replayed","value":v,"diagnostics":[]}),
        ),
        Err(e) => {
            let code = if e.code.ends_with(".limit") {
                5
            } else if e.code.starts_with("io.") {
                6
            } else {
                4
            };
            let status = if code == 5 { "unresolved" } else { "reject" };
            (
                code,
                serde_json::json!({"format":"trame.w1-check-result/1","status":status,"value":null,"diagnostics":[e]}),
            )
        }
    };
    println!("{value}");
    std::process::exit(exit);
}
