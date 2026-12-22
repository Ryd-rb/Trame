//! Public fixture integration only. This crate has no publishing capability.
#![forbid(unsafe_code)]
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
use trame_encode::IdentityPipeline;
use trame_wire::compact::{self, Value, value};
use trame_wire::{Artifact, Kind, Record, Status, parse_record};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
fn require(ok: bool, message: impl Into<String>) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into().into())
    }
}
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

/// A role is selected from the closed fixture schema, never an input path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Role(&'static str);
const NAMES: [&str; 30] = [
    "objective",
    "history",
    "contract",
    "independent",
    "review",
    "challenge-log",
    "request",
    "verdict",
    "model",
    "tools",
    "compiler",
    "generator",
    "runner",
    "checker",
    "environment",
    "policy",
    "generation-log",
    "challenge-results",
    "test-plan",
    "mutations",
    "source",
    "preopt",
    "postopt",
    "target",
    "binary",
    "source-stream",
    "preopt-stream",
    "postopt-stream",
    "target-stream",
    "binary-stream",
];
impl Role {
    pub fn named(name: &str) -> Result<Self> {
        NAMES
            .iter()
            .find(|n| **n == name)
            .map(|n| Self(n))
            .ok_or_else(|| format!("unknown fixture role {name}").into())
    }
    pub fn name(self) -> &'static str {
        self.0
    }
}
#[derive(Clone)]
pub struct FixtureRegistry {
    objects: BTreeMap<Role, Vec<u8>>,
}
impl FixtureRegistry {
    pub fn reconstruct() -> Result<Self> {
        let mut objects = BTreeMap::new();
        macro_rules! add {
            ($role:literal,$file:literal) => {
                objects.insert(Role($role), include_bytes!($file).to_vec());
            };
        }
        add!("objective", "../../wire/vectors/objective.trc");
        add!("contract", "../../wire/vectors/contract.trc");
        add!("model", "../../../design/spec/02-um16.md");
        // These scripts are inert byte attachments; never parsed or executed.
        add!("compiler", "../../../design/tools/um16.mjs");
        add!("runner", "../../../design/tools/replay-example.mjs");
        add!("checker", "../../../design/tools/test-exchange.mjs");
        add!("mutations", "../../wire/vectors/mutations.trc");
        add!("history", "../../wire/vectors/history.trc");
        add!("independent", "../../wire/vectors/independent.trc");
        add!("review", "../../wire/vectors/review.trc");
        add!("challenge-log", "../../wire/vectors/challenge-log.trc");
        add!("request", "../../wire/vectors/request.trc");
        add!("verdict", "../../wire/vectors/verdict.trc");
        add!("tools", "../../wire/vectors/tools.trc");
        add!("generator", "../../wire/vectors/generator.trc");
        add!("environment", "../../wire/vectors/environment.trc");
        add!("policy", "../../wire/vectors/policy.trc");
        add!("generation-log", "../../wire/vectors/generation-log.trc");
        add!(
            "challenge-results",
            "../../wire/vectors/challenge-results.trc"
        );
        add!("test-plan", "../../wire/vectors/test-plan.trc");
        let pipeline = IdentityPipeline::new(include_bytes!("../../wire/vectors/split.trame"))?;
        for subject in pipeline.subjects() {
            let name = trame_encode::stage_name(subject.stage());
            objects.insert(Role::named(name)?, subject.bytes().to_vec());
            let vm = if name == "binary" {
                trame_vm::Program::from_image(subject.bytes())?
            } else {
                trame_vm::Program::from_source(subject.bytes())?
            };
            let mut stream = Vec::new();
            vm.write_replay(&mut stream)?;
            objects.insert(Role::named(&format!("{name}-stream"))?, stream);
        }
        Ok(Self { objects })
    }
    pub fn read(&self, role: Role) -> Result<&[u8]> {
        self.objects
            .get(&role)
            .map(Vec::as_slice)
            .ok_or_else(|| format!("missing role {}", role.name()).into())
    }
    fn bytes(&self, name: &str) -> Result<&[u8]> {
        self.read(Role::named(name)?)
    }
    fn value(&self, name: &str) -> Result<Value> {
        Ok(trame_wire::parse_attachment(self.bytes(name)?)?)
    }
    fn reference(&self, name: &str) -> Result<Artifact> {
        Ok(Artifact::from_bytes(name, self.bytes(name)?)?)
    }
    fn refs(value: &Value, refs: &mut Vec<Artifact>) -> Result<()> {
        match value {
            Value::Object(o) if o.contains_key("sha256") => {
                refs.push(compact::from_value(value.clone())?);
            }
            Value::Object(o) => {
                for v in o.values() {
                    Self::refs(v, refs)?;
                }
            }
            Value::Array(a) => {
                for v in a {
                    Self::refs(v, refs)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn visit(
        &self,
        role: Role,
        active: &mut BTreeSet<Role>,
        seen: &mut BTreeSet<Role>,
    ) -> Result<()> {
        require(!active.contains(&role), format!("cycle at {}", role.name()))?;
        if seen.contains(&role) {
            return Ok(());
        }
        active.insert(role);
        let opaque = matches!(
            role.name(),
            "compiler" | "runner" | "checker" | "model" | "binary"
        ) || role.name().ends_with("-stream");
        if !opaque {
            let mut refs = Vec::new();
            Self::refs(&self.value(role.name())?, &mut refs)?;
            for reference in refs {
                let target = Role::named(&reference.name)?;
                reference.verify(self.read(target)?)?;
                self.visit(target, active, seen)?;
            }
        }
        active.remove(&role);
        seen.insert(role);
        Ok(())
    }
    /// Validate closure starting at the pinned public verdict, not a filesystem scan.
    pub fn validate(&self) -> Result<()> {
        require(
            self.objects.len() == 30,
            "fixture registry must have exactly 30 roles",
        )?;
        let mut seen = BTreeSet::new();
        self.visit(Role("verdict"), &mut BTreeSet::new(), &mut seen)?;
        require(seen.len() == 30, "missing or surplus closed-graph roles")?;
        let objective = parse_record(Kind::Objective, self.bytes("objective")?)?;
        let contract = parse_record(Kind::Contract, self.bytes("contract")?)?;
        let independent = parse_record(Kind::Contract, self.bytes("independent")?)?;
        let review = parse_record(Kind::Review, self.bytes("review")?)?;
        let request = parse_record(Kind::Request, self.bytes("request")?)?;
        let verdict = parse_record(Kind::Verdict, self.bytes("verdict")?)?;
        let (
            Record::Objective(o),
            Record::Contract(c),
            Record::Review(r),
            Record::Request(q),
            Record::Verdict(v),
        ) = (
            objective.record(),
            contract.record(),
            review.record(),
            request.record(),
            verdict.record(),
        )
        else {
            unreachable!()
        };
        // Immutable registry provenance is a fixture premise. Compact data cannot grant intake.
        require(
            self.bytes("objective")? == include_bytes!("../../wire/vectors/objective.trc"),
            "fixture provenance mismatch; origin edits cannot authenticate intake",
        )?;
        require(
            o.origin == trame_wire::Origin::Example && o.id == "split-v1" && o.parent.is_none(),
            "expected public example root",
        )?;
        r.bind_subjects(&objective, &contract, &independent)?;
        q.bind_subjects(
            &objective,
            &contract,
            &review,
            self.bytes("history")?,
            std::slice::from_ref(&objective),
        )?;
        let pipeline = IdentityPipeline::new(self.bytes("source")?)?;
        pipeline.bind_request(q)?;
        for subject in pipeline.subjects() {
            subject.verify(self.bytes(trame_encode::stage_name(subject.stage()))?)?;
        }
        let expected: Value =
            compact::from_slice(include_bytes!("../../wire/vectors/expected.trc"))?;
        let actual_hex = pipeline
            .binary()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        require(
            expected["binaryHex"] == actual_hex,
            "encoded split differs from frozen executable",
        )?;
        let tools = trame_wire::parse_tools(self.bytes("tools")?)?;
        require(
            self.bytes("compiler")? == include_bytes!("../../../design/tools/um16.mjs")
                && self.bytes("runner")?
                    == include_bytes!("../../../design/tools/replay-example.mjs")
                && self.bytes("checker")?
                    == include_bytes!("../../../design/tools/test-exchange.mjs"),
            "substituted public tool bytes; attachments are not installed tool authority",
        )?;
        require(
            self.bytes("source")? == include_bytes!("../../wire/vectors/split.trame"),
            "public-import source provenance changed",
        )?;
        v.bind_request(&request, &tools.checker)?;
        require(
            v.status == Status::Reject && v.released.is_none(),
            "public verdict cannot be eligible",
        )?;
        require(
            v.diagnostics
                .iter()
                .map(|d| d.code.as_str())
                .collect::<Vec<_>>()
                == ["intent.example", "review.missing"],
            "required public refusals missing",
        )?;
        let ranges = [(0, 36), (37, 102), (103, 127), (128, 168), (169, 200)];
        require(
            r.clause_map.len() == 5 && o.text.len() == 200,
            "expected exact public clause inventory",
        )?;
        for (span, (start, end)) in r.clause_map.iter().zip(ranges) {
            require(
                (span.start, span.end) == (start, end),
                "shifted public clause span",
            )?;
            for claim in &span.claims {
                require(
                    contract.value().pointer(claim).is_some(),
                    "unresolved clause pointer",
                )?;
            }
        }
        let challenges = trame_wire::parse_challenges(self.bytes("challenge-log")?)?;
        require(
            challenges.len() == 3
                && challenges
                    .iter()
                    .all(|c| !c.finding.is_empty() && !c.witness.is_empty()),
            "missing challenge resolutions",
        )?;
        require(
            c.max_ticks == 16 && c.effects.is_empty() && c.input == "u16",
            "public logical contract changed",
        )?;
        // These closed public attachments carry fixed provenance, never live authority.
        macro_rules! pinned {
            ($name:literal,$file:literal) => {
                require(
                    self.value($name)? == trame_wire::parse_attachment(include_bytes!($file))?,
                    concat!("changed public attachment ", $name),
                )?;
            };
        }
        pinned!("generator", "../../wire/vectors/generator.trc");
        pinned!("generation-log", "../../wire/vectors/generation-log.trc");
        pinned!("environment", "../../wire/vectors/environment.trc");
        pinned!("policy", "../../wire/vectors/policy.trc");
        pinned!("test-plan", "../../wire/vectors/test-plan.trc");
        pinned!("challenge-log", "../../wire/vectors/challenge-log.trc");
        pinned!(
            "challenge-results",
            "../../wire/vectors/challenge-results.trc"
        );
        let mutations = self.value("mutations")?;
        let baseline = trame_vm::Program::from_source(self.bytes("source")?)?;
        let findings = self.value("challenge-results")?;
        for (index, mutation) in mutations["mutations"]
            .as_array()
            .ok_or("mutation list")?
            .iter()
            .enumerate()
        {
            let mut code = baseline.instructions().to_vec();
            code[mutation["index"].as_u64().ok_or("mutation index")? as usize] =
                compact::from_value(mutation["replace"].clone())?;
            let mutant = trame_vm::Program::new(&trame_wire::Program {
                format: "um.program/1".into(),
                profile: "UM16".into(),
                code,
            })?;
            let first = (0..=u16::MAX)
                .find(|k| baseline.run(*k).result != mutant.run(*k).result)
                .ok_or("undetected mutation")?;
            require(
                value!([mutation["id"], first]) == findings["rejected"][index],
                "challenge result witness differs",
            )?;
        }
        let mut code = baseline.instructions().to_vec();
        for edit in mutations["reachability"]["edits"]
            .as_array()
            .ok_or("coverage edits")?
        {
            code[edit["index"].as_u64().ok_or("edit index")? as usize] =
                compact::from_value(edit["replace"].clone())?;
        }
        let mutant = trame_vm::Program::new(&trame_wire::Program {
            format: "um.program/1".into(),
            profile: "UM16".into(),
            code,
        })?;
        let mut zero = 0_u32;
        let mut nonzero = 0_u32;
        for k in 0..=u16::MAX {
            let expected = baseline.run(k);
            let observed = mutant.run(k);
            require(
                (expected.result, expected.ticks) == (observed.result, observed.ticks),
                "coverage-only mutant changed logical observations",
            )?;
            for step in observed.steps {
                if step.pc == 4 {
                    match step.outcome {
                        trame_vm::Outcome::Zero => zero += 1,
                        trame_vm::Outcome::Nonzero => nonzero += 1,
                        _ => {}
                    }
                }
            }
        }
        require(
            zero == 2049
                && nonzero == 0
                && findings["dead"] == value!({"pc":4,"outcome":"nonzero"}),
            "dead outcome finding differs",
        )?;
        for (i, stage) in v.stages.iter().enumerate() {
            let fixture: Value =
                compact::from_slice(include_bytes!("../../wire/vectors/replay.trc"))?;
            require(
                compact::to_value(stage)? == fixture["stages"][i],
                "fixture StageResult differs",
            )?;
            let name = trame_encode::stage_name(stage.stage);
            let vm = if name == "binary" {
                trame_vm::Program::from_image(self.bytes(name)?)?
            } else {
                trame_vm::Program::from_source(self.bytes(name)?)?
            };
            let stream = self.bytes(&format!("{name}-stream"))?;
            stage.replay.verify(stream)?;
            vm.verify_replay(stream)?;
            check_rows(stream)?;
        }
        Ok(())
    }
    fn checker_frame(&self) -> Result<Vec<u8>> {
        let request = self.value("request")?;
        let bindings = value!({"format":"trame.inventory-inputs/1","run":request["run"],"model":"UM16/1","contract":self.reference("contract")?,"independent":self.reference("independent")?,"stages":request["stages"]});
        let mut frame = b"TRINV1\0\0".to_vec();
        let binding_bytes = compact::to_vec(&bindings)?;
        for bytes in std::iter::once(binding_bytes.as_slice()).chain(
            [
                "contract",
                "independent",
                "source",
                "preopt",
                "postopt",
                "target",
                "binary",
            ]
            .iter()
            .map(|n| self.bytes(n).expect("closed registry")),
        ) {
            frame.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
            frame.extend_from_slice(bytes);
        }
        Ok(frame)
    }
}

/// A split-specific third expectation: every field, not just stream hashes.
fn check_rows(stream: &[u8]) -> Result<()> {
    let mut offset = 0;
    for k in 0..=u16::MAX {
        let (result, steps): ([u16; 3], &[(u8, u8)]) = if k <= 2048 {
            (
                [0, k, 2048 - k],
                &[(0, 0), (1, 0), (2, 2), (3, 0), (4, 0), (5, 4)],
            )
        } else {
            ([1, 0, 0], &[(0, 0), (1, 0), (2, 1), (6, 0), (7, 4)])
        };
        let mut row = k.to_le_bytes().to_vec();
        for w in result {
            row.extend_from_slice(&w.to_le_bytes());
        }
        row.push(steps.len() as u8);
        for (pc, tag) in steps {
            row.extend_from_slice(&[*pc, *tag]);
        }
        require(
            stream.get(offset..offset + row.len()) == Some(row.as_slice()),
            format!("split row mismatch k={k}, offset={offset}"),
        )?;
        if k == 2049 {
            require(offset == 43029, "2049 boundary offset changed")?;
        }
        offset += row.len();
    }
    require(
        offset == stream.len() && offset == 1_249_282,
        "trailing or incomplete split stream",
    )
}

/// Explicit locally trusted development build. Never follows fixture tool references.
pub fn build_checker() -> Result<PathBuf> {
    let repo = root();
    let target = repo.join(".trame-build/exchange/checker");
    let output = Command::new("cargo")
        .args(["build", "--locked", "--offline", "--manifest-path"])
        .arg(repo.join("implementation/inventory/Cargo.toml"))
        .arg("--target-dir")
        .arg(&target)
        .output()?;
    require(
        output.status.success(),
        format!(
            "checker build failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ),
    )?;
    Ok(target
        .join("debug")
        .join(format!("trame-inventory{}", std::env::consts::EXE_SUFFIX)))
}
static COUNTER: AtomicU64 = AtomicU64::new(0);
fn output_dir() -> Result<PathBuf> {
    let parent = root().join(".trame-build/exchange/runs");
    std::fs::create_dir_all(&parent)?;
    Ok(parent.join(format!(
        "{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )))
}
fn invoke(checker: &Path, frame: &[u8], out: &Path) -> Result<(i32, Value)> {
    let mut child = Command::new(checker)
        .arg("--stdin")
        .arg(out)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdout = child.stdout.take().expect("stdout");
    let mut stderr = child.stderr.take().expect("stderr");
    let reader = std::thread::spawn(move || {
        let mut b = Vec::new();
        stdout
            .by_ref()
            .take(4 * 1024 * 1024)
            .read_to_end(&mut b)
            .map(|_| b)
    });
    let errors = std::thread::spawn(move || {
        let mut b = Vec::new();
        stderr
            .by_ref()
            .take(1024 * 1024)
            .read_to_end(&mut b)
            .map(|_| b)
    });
    let mut input = child.stdin.take().expect("stdin");
    let frame = frame.to_vec();
    let writer = std::thread::spawn(move || input.write_all(&frame));
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > Duration::from_secs(30) {
            child.kill()?;
            child.wait()?;
            return Err("checker timed out; no successful evidence".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let bytes = reader
        .join()
        .map_err(|_| "checker stdout reader failed")??;
    let err = errors
        .join()
        .map_err(|_| "checker stderr reader failed")??;
    writer.join().map_err(|_| "checker stdin writer failed")??;
    let value: Value = compact::from_slice(&bytes).map_err(|e| {
        format!(
            "invalid checker compact record: {e}; {}",
            String::from_utf8_lossy(&err)
        )
    })?;
    let canonical = compact::to_vec(&value)?;
    require(
        bytes == canonical || bytes.strip_suffix(b"\n") == Some(canonical.as_slice()),
        "checker stdout must be canonical compact with optional framing LF",
    )?;
    Ok((status.code().unwrap_or(6), value))
}

/// Regress the public refusal; success of this function grants no authority.
pub fn run_public(checker: &Path) -> Result<Value> {
    let registry = FixtureRegistry::reconstruct()?;
    registry.validate()?;
    let out = output_dir()?;
    let frame = registry.checker_frame()?;
    let metadata_len = u32::from_le_bytes(frame[8..12].try_into()?) as usize;
    let metadata: Value = compact::from_slice(&frame[12..12 + metadata_len])?;
    let (exit, result) = invoke(checker, &frame, &out)?;
    require(
        exit == 0
            && result["status"] == "checked"
            && result["format"] == "trame.inventory-result/1",
        "checker did not complete successfully",
    )?;
    require(
        result.get("released").is_none(),
        "inventory must not issue released field",
    )?;
    require(
        result["bindings"] == metadata && result["run"] == "public-split-1",
        "checker response is bound to another run or subjects",
    )?;
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir(&out)? {
        let entry = entry?;
        require(entry.file_type()?.is_file(), "nonregular checker output")?;
        names.insert(entry.file_name());
    }
    let expected_names = [
        "source-stream",
        "preopt-stream",
        "postopt-stream",
        "target-stream",
        "binary-stream",
        "stage-results.trc",
    ]
    .into_iter()
    .map(std::ffi::OsString::from)
    .collect();
    require(
        names == expected_names,
        "missing or surplus checker output files",
    )?;
    let expected = registry.value("verdict")?;
    require(
        result["stages"] == expected["stages"],
        "independent checker StageResults differ",
    )?;
    let disk_result = std::fs::read(out.join("stage-results.trc"))?;
    require(
        disk_result == compact::to_vec(&result)?,
        "checker disk/stdout result mismatch or noncanonical disk record",
    )?;
    for stage in result["stages"].as_array().ok_or("missing stage results")? {
        let artifact: Artifact = compact::from_value(stage["replay"].clone())?;
        let role = Role::named(&artifact.name)?;
        let stream = std::fs::read(out.join(role.name()))?;
        artifact.verify(&stream)?;
        require(
            stream == registry.read(role)?,
            format!("independent checker stream mismatch {}", role.name()),
        )?;
        check_rows(&stream)?;
    }
    Ok(
        value!({"format":"trame.exchange-regression/1","roles":30,"stages":5,"inputsPerStage":65536,"streamBytesPerStage":1249282,"verification":"checked","status":"reject","diagnostics":["intent.example","review.missing"],"released":null,"refusalVerified":true,"authority":"public-fixture-only","liveTrial":false}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::OnceLock;
    fn fixture() -> &'static FixtureRegistry {
        static VALUE: OnceLock<FixtureRegistry> = OnceLock::new();
        VALUE.get_or_init(|| FixtureRegistry::reconstruct().unwrap())
    }
    fn checker() -> &'static Path {
        static VALUE: OnceLock<PathBuf> = OnceLock::new();
        VALUE.get_or_init(|| build_checker().unwrap()).as_path()
    }
    fn change(registry: &mut FixtureRegistry, role: &str, mutator: fn(&mut Value)) {
        let mut value = registry.value(role).unwrap();
        mutator(&mut value);
        registry
            .objects
            .insert(Role::named(role).unwrap(), compact::to_vec(&value).unwrap());
    }
    // Rebind references after a forgery, proving that self-consistent hashes grant no authority.
    fn rebind(registry: &mut FixtureRegistry) {
        fn update(value: &mut Value, refs: &BTreeMap<Role, Artifact>) -> bool {
            match value {
                Value::Object(o) if o.contains_key("sha256") => {
                    let Some(name) = o["name"].as_str() else {
                        return false;
                    };
                    let Ok(role) = Role::named(name) else {
                        return false;
                    };
                    let next = compact::to_value(&refs[&role]).unwrap();
                    let changed = *value != next;
                    *value = next;
                    changed
                }
                Value::Object(o) => o.values_mut().fold(false, |any, v| update(v, refs) | any),
                Value::Array(a) => a.iter_mut().fold(false, |any, v| update(v, refs) | any),
                _ => false,
            }
        }
        for _ in 0..30 {
            let refs = registry
                .objects
                .keys()
                .map(|role| (*role, registry.reference(role.name()).unwrap()))
                .collect();
            let mut changed = false;
            for name in NAMES {
                if matches!(name, "compiler" | "runner" | "checker" | "model" | "binary")
                    || name.ends_with("-stream")
                {
                    continue;
                }
                let mut value = registry.value(name).unwrap();
                if update(&mut value, &refs) {
                    registry
                        .objects
                        .insert(Role(name), compact::to_vec(&value).unwrap());
                    changed = true;
                }
            }
            if !changed {
                return;
            }
        }
        panic!("fixture reference propagation failed to stabilize");
    }
    #[test]
    fn all_thirty_roles_and_required_refusal() {
        fixture().validate().unwrap();
        assert_eq!(fixture().objects.len(), 30);
        assert!(Role::named("../../evil").is_err());
    }
    #[test]
    fn compact_only_registry_and_source_headers() {
        for role in NAMES {
            if matches!(role, "compiler" | "runner" | "checker" | "model" | "binary")
                || role.ends_with("-stream")
            {
                continue;
            }
            let raw = fixture().bytes(role).unwrap();
            let expected_header = if matches!(role, "source" | "preopt" | "postopt" | "target") {
                b"!u1".as_slice()
            } else {
                b"!1 ".as_slice()
            };
            assert!(raw.starts_with(expected_header), "{role}");
            let value = fixture().value(role).unwrap();
            assert_eq!(compact::to_vec(&value).unwrap(), raw, "{role}");
            let mut registry = fixture().clone();
            registry
                .objects
                .insert(Role::named(role).unwrap(), b"{}".to_vec());
            assert!(
                registry.value(role).is_err(),
                "legacy JSON accepted: {role}"
            );
        }
        assert!(
            trame_vm::Program::from_source(
                br#"{"format":"um.program/1","profile":"UM16","code":[["ret",0,0,0]]}"#
            )
            .is_err()
        );
        assert!(
            trame_vm::Program::from_source(
                b"!1 (code [[ret 0 0 0]] format um.program/1 profile UM16)"
            )
            .is_err()
        );
    }
    #[test]
    fn self_consistent_forgeries_and_semantic_tamper() {
        type Mutator = fn(&mut Value);
        let cases: [(&str, &str, Mutator); 20] = [
            ("origin", "objective", |v| v["origin"] = value!("human")),
            ("history", "history", |v| {
                let first = v[0].clone();
                v.as_array_mut().unwrap().push(first)
            }),
            ("timing", "contract", |v| v["maxTicks"] = value!(17)),
            ("independent-result", "independent", |v| {
                v["outputs"][0] = value!(7)
            }),
            ("span", "review", |v| v["clauseMap"][0]["end"] = value!(35)),
            ("pointer", "review", |v| {
                v["clauseMap"][0]["claims"] = value!(["/missing"])
            }),
            ("unaligned", "review", |v| {
                v["outcome"] = value!("unresolved")
            }),
            ("stage-order", "request", |v| {
                v["stages"].as_array_mut().unwrap().swap(0, 1)
            }),
            ("exclusion", "request", |v| {
                v["stages"][5]["exclusion"] = value!("skip difficult hardware")
            }),
            ("evidence", "request", |v| {
                v["evidence"]
                    .as_array_mut()
                    .unwrap()
                    .pop()
                    .map(|_| ())
                    .unwrap()
            }),
            ("policy-release", "policy", |v| v["release"] = value!(true)),
            ("policy-auth", "policy", |v| {
                v["authenticatedActors"] = value!(["forged-human"])
            }),
            ("blind-review", "generation-log", |v| {
                v["blindReview"] = value!(true)
            }),
            ("calls", "generation-log", |v| v["modelCalls"] = value!(1)),
            ("generator", "generator", |v| {
                v["mode"] = value!("autonomous")
            }),
            ("model-constants", "environment", |v| {
                v["wordBits"] = value!(32)
            }),
            ("test-domain", "test-plan", |v| {
                v["domain"] = value!([0, 2048])
            }),
            ("challenge", "challenge-log", |v| {
                v[0]["finding"] = value!("waived")
            }),
            ("challenge-results", "challenge-results", |v| {
                v["rejected"][0][1] = value!(2049)
            }),
            ("eligibility", "verdict", |v| {
                v["status"] = value!("eligible");
                v["diagnostics"] = value!([]);
                v["released"] = value!({"name":"binary","bytes":40,"sha256":"431fea184b7db20a3a9935b4a901002a85718d95fd76f519afb0000243774d34"});
            }),
        ];
        for (name, role, mutator) in cases {
            let mut registry = fixture().clone();
            change(&mut registry, role, mutator);
            rebind(&mut registry);
            let error = registry.validate().expect_err(name).to_string();
            if name == "origin" {
                assert!(error.contains("provenance"), "{error}");
            }
        }
        for role in [
            "compiler",
            "runner",
            "checker",
            "model",
            "binary",
            "source-stream",
        ] {
            let mut registry = fixture().clone();
            registry
                .objects
                .get_mut(&Role::named(role).unwrap())
                .unwrap()[0] ^= 1;
            rebind(&mut registry);
            assert!(registry.validate().is_err(), "{role}");
        }
    }
    #[test]
    fn closed_graph_and_raw_tamper() {
        for role in ["objective", "tools", "source", "binary", "binary-stream"] {
            let mut registry = fixture().clone();
            registry
                .objects
                .get_mut(&Role::named(role).unwrap())
                .unwrap()[0] ^= 1;
            assert!(registry.validate().is_err(), "{role}");
        }
        let mut missing = fixture().clone();
        missing.objects.remove(&Role("mutations"));
        assert!(missing.validate().is_err());
        let mut surplus = fixture().clone();
        surplus.objects.insert(Role("extra"), vec![]);
        assert!(surplus.validate().is_err());
    }
    #[test]
    fn replay_boundary_and_stream_defects() {
        let bytes = fixture().bytes("source-stream").unwrap();
        check_rows(bytes).unwrap();
        for offset in [0, 2, 8, 9, 14, 43029, 43031] {
            let mut bad = bytes.to_vec();
            bad[offset] ^= 1;
            assert!(check_rows(&bad).is_err());
        }
        let mut duplicate = bytes.to_vec();
        duplicate[21..23].copy_from_slice(&0_u16.to_le_bytes());
        assert!(check_rows(&duplicate).is_err());
        assert!(check_rows(&bytes[..bytes.len() - 1]).is_err());
        let mut trailing = bytes.to_vec();
        trailing.push(0);
        assert!(check_rows(&trailing).is_err());
    }
    #[test]
    fn actual_checker_process_success_and_rejection() {
        let report = run_public(checker()).unwrap();
        assert_eq!(report["status"], "reject");
        assert_eq!(report["released"], Value::Null);
        let frame = fixture().checker_frame().unwrap();
        let binding_len = u32::from_le_bytes(frame[8..12].try_into().unwrap()) as usize;
        let mut legacy_bindings = frame[..8].to_vec();
        legacy_bindings.extend_from_slice(&2_u32.to_le_bytes());
        legacy_bindings.extend_from_slice(b"{}");
        legacy_bindings.extend_from_slice(&frame[12 + binding_len..]);
        let mut altered = frame.clone();
        *altered.last_mut().unwrap() ^= 1;
        let mut trailing = frame.clone();
        trailing.push(0);
        for bad in [
            &altered[..],
            &frame[..frame.len() - 1],
            &trailing[..],
            &legacy_bindings[..],
        ] {
            let out = output_dir().unwrap();
            let (exit, result) = invoke(checker(), bad, &out).unwrap();
            assert_eq!(exit, 4);
            assert!(!result["diagnostics"].as_array().unwrap().is_empty());
            assert!(!out.exists());
        }
        let out = output_dir().unwrap();
        std::fs::create_dir(&out).unwrap();
        let (exit, _) = invoke(checker(), &frame, &out).unwrap();
        assert_eq!(exit, 6);
        assert!(std::fs::read_dir(out).unwrap().next().is_none());
        // All five candidate identities are rebuilt, so these exercise semantic
        // checking rather than merely stale digest rejection.
        for coverage_only in [false, true] {
            let mut candidate = fixture().value("source").unwrap();
            if coverage_only {
                candidate["code"][4] = value!(["br0", 6, 5]);
                candidate["code"][5] = value!(["ret", 6, 0, 3]);
            } else {
                candidate["code"][1] = value!(["ult", 2, 0, 1]);
            }
            let raw = compact::to_vec(&candidate).unwrap();
            let pipeline = IdentityPipeline::new(&raw).unwrap();
            let mut registry = fixture().clone();
            for subject in pipeline.subjects() {
                registry.objects.insert(
                    Role::named(trame_encode::stage_name(subject.stage())).unwrap(),
                    subject.bytes().to_vec(),
                );
            }
            let mut request = registry.value("request").unwrap();
            request["stages"] = compact::to_value(pipeline.stages()).unwrap();
            registry
                .objects
                .insert(Role("request"), compact::to_vec(&request).unwrap());
            let out = output_dir().unwrap();
            let (exit, result) =
                invoke(checker(), &registry.checker_frame().unwrap(), &out).unwrap();
            assert_eq!(exit, 4, "{result}");
            assert!(!out.exists());
            if coverage_only {
                assert!(
                    result["diagnostics"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| d["code"] == "coverage.outcome"
                            && d["detail"]
                                .as_str()
                                .is_some_and(|s| s.contains("nonzero at PC 4"))),
                    "{result}"
                );
            } else {
                assert!(
                    result["diagnostics"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| d["input"] == 2048),
                    "{result}"
                );
            }
        }
    }
}
