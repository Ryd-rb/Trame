use crate::{
    CLOBBERS, Error, Evidence, PROFILE, Pin, Result, Sealed, audit, bad, check_pins, digest, emit,
    hex, limit,
    storage::{self, Files},
};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use trame_vm::Program;
use trame_wire::{
    Artifact,
    compact::{self, Value, value},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    base: String,
    format: String,
    pins: Vec<(usize, String)>,
    profile: String,
}
#[derive(Debug)]
pub struct Plan {
    pub base: u64,
    pub pins: Vec<Pin>,
}
fn lower(s: &str) -> bool {
    s.bytes()
        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
impl Plan {
    pub fn parse(raw: &[u8]) -> Result<Self> {
        if !raw.starts_with(b"!1 ") {
            return Err(bad("format", "ordinary compact plan required"));
        }
        let r: Record = compact::from_slice(raw)?;
        if r.format != "rivo.m2/1" || r.profile != PROFILE {
            return Err(bad("profile", "require rivo.m2/1 rv64i/1"));
        }
        if r.base.len() != 16 || !lower(&r.base) {
            return Err(bad("base", "16 lower-case hexadecimal digits required"));
        }
        let base = u64::from_str_radix(&r.base, 16).map_err(|e| bad("base", e))?;
        if !base.is_multiple_of(4) {
            return Err(bad("base.alignment", r.base));
        }
        let mut pins = Vec::new();
        let mut end = 0;
        for (offset, s) in r.pins {
            if offset < end
                || !offset.is_multiple_of(4)
                || s.is_empty()
                || !s.len().is_multiple_of(8)
                || !lower(&s)
            {
                return Err(bad("pin.range", offset));
            }
            end = offset
                .checked_add(s.len() / 2)
                .filter(|e| *e <= crate::MAX * 4)
                .ok_or_else(|| bad("pin.range", offset))?;
            let bytes = (0..s.len())
                .step_by(2)
                .map(|p| u8::from_str_radix(&s[p..p + 2], 16).expect("checked lower hex"))
                .collect();
            pins.push(Pin { offset, bytes });
        }
        Ok(Self { base, pins })
    }
}
const NAMES: [&str; 4] = ["source.trame", "source.um16", "post.trame", "plan.trc"];
struct Unit {
    raw: Files,
    plan: Plan,
    source: Program,
    pre: Program,
    post: Program,
}
impl Unit {
    fn open(dir: &Path) -> Result<Self> {
        let raw = storage::read(dir, &NAMES)?;
        let plan = Plan::parse(&raw["plan.trc"])?;
        let parse = |name: &str| -> Result<Program> {
            let b = &raw[name];
            if !b.starts_with(b"!u1") {
                return Err(bad("source", name));
            }
            Program::from_source(b).map_err(|e| bad("source", format!("{name} {e}")))
        };
        let source = parse("source.trame")?;
        let post = parse("post.trame")?;
        let pre = Program::from_image(&raw["source.um16"]).map_err(|e| bad("image", e))?;
        // The decoder checks all reserved fields. Bind the canonical original image too.
        let canonical = trame_encode::emit(&trame_wire::Program {
            format: "um.program/1".into(),
            profile: "UM16".into(),
            code: source.instructions().to_vec(),
        })
        .map_err(|e| bad("image", e))?;
        if canonical != raw["source.um16"] || source.instructions() != pre.instructions() {
            return Err(bad("identity", "source.um16 differs from source.trame"));
        }
        Ok(Self {
            raw,
            plan,
            source,
            pre,
            post,
        })
    }
    fn output(&self, s: &Sealed) -> Result<Files> {
        let rows = s
            .code
            .iter()
            .zip(s.image().as_chunks::<4>().0.iter())
            .enumerate()
            .map(|(i, (op, b))| (4 * i, op.mnemonic(), hex(b)))
            .collect::<Vec<_>>();
        let target = value!({"format":"rivo.target/1","profile":PROFILE,"rows":rows});
        let hash = |n: &str| digest(&self.raw[n]);
        let map = value!({"base":format!("{:016x}",s.base),"format":"rivo.map/1","plan":hash("plan.trc"),"post":hash("post.trame"),"profile":PROFILE,"source":hash("source.trame"),"spans":s.spans(),"um16":hash("source.um16")});
        Ok(Files::from([
            ("code.bin".into(), s.image.clone()),
            ("target.trc".into(), compact::encode(&target)?),
            ("map.trc".into(), compact::encode(&map)?),
        ]))
    }
}
fn selection(s: &Sealed, post: &Program) -> Value {
    let cells = (0u8..16)
        .map(|r| value!({"source":r,"register":13+r/4,"shift":16*(r%4),"bits":16}))
        .collect::<Vec<_>>();
    let spans = s
        .labels
        .windows(2)
        .enumerate()
        .map(|(pc, w)| value!({"source_pc":pc,"first":w[0],"end":w[1]}))
        .collect::<Vec<_>>();
    let tuples = post
        .instructions()
        .iter()
        .map(trame_wire::Instruction::tuple)
        .collect::<Vec<_>>();
    value!({"format":"trame.rv64i-selection/1","profile":PROFILE,"semantics":"trame.rv64i-producer/1; RISC-V unprivileged 20260120, RV64I 2.1",
 "base":format!("{:016x}",s.base),"entry":0,"end":s.image.len(),"sha256":digest(&s.image),"clobbers":CLOBBERS,"cells":cells,"spans":spans,
 "instructions":s.code,"pins":s.pins,"source_instructions":tuples})
}
fn identities(files: &Files) -> Result<compact::Map> {
    let mut subjects = compact::Map::new();
    for (name, bytes) in files {
        let artifact = Artifact::from_bytes(name, bytes).map_err(|e| bad("artifact", e))?;
        subjects.insert(name.clone(), compact::to_value(artifact)?);
    }
    Ok(subjects)
}
/// The legacy development checker speaks a closed ten-file dialect. Its
/// source here is the precise post artifact. Original correspondence is separate.
fn bundle(u: &Unit, s: &Sealed, ev: &Evidence) -> Result<Files> {
    let mut f = Files::new();
    f.insert("source.trame".into(), u.raw["post.trame"].clone());
    f.insert("code.bin".into(), s.image.clone());
    f.insert(
        "selection.trc".into(),
        compact::encode(&selection(s, &u.post))?,
    );
    f.insert("cuts.trc".into(), compact::to_vec(&ev.cuts)?);
    f.insert("producer-replay.trc".into(), compact::to_vec(ev)?);
    let mut target = ev.cuts.clone();
    for row in &mut target {
        for step in &mut row.3 {
            step.1 /= 4
        }
    }
    let binary = target
        .iter()
        .zip(&ev.cuts)
        .map(|(a, b)| (b.0, b.1, &a.3, &b.3, b.4))
        .collect::<Vec<_>>();
    f.insert("target-cuts.trc".into(), compact::to_vec(&target)?);
    f.insert("binary-cuts.trc".into(), compact::to_vec(&binary)?);
    f.insert("loader.trc".into(),b"!1 (continuation exclusive-end-runner-boundary effects [] format trame.rv64i-identity-loader/1 operation identity)".to_vec());
    let ids = identities(&f)?;
    let package = value!({"format":"trame.target-package/1","profile":PROFILE,"assets":[{"id":"code","kind":"code","content":ids["code.bin"],"base":format!("{:016x}",s.base),"alignment":4}],"entry":"code","loader":ids["loader.trc"]});
    f.insert("package.trc".into(), compact::encode(&package)?);
    let subjects = identities(&f)?;
    let root = value!({"format":"trame.rv64i-producer-bundle/1","purpose":"candidate-only","subjects":subjects,
 "relations":[{"from":"source.trame","to":"selection.trc","cuts":"target-cuts.trc"},{"from":"selection.trc","to":"code.bin","cuts":"binary-cuts.trc"}],
 "unresolved":["independent-model replay","approved target protocol parsers","refinement proof","final-code coverage approval","isolated live trial","native and physical evidence"]});
    f.insert("bundle.trc".into(), compact::encode(&root)?);
    Ok(f)
}
fn evidence(u: &Unit, s: &Sealed, ev: &Evidence, out: &Files) -> Result<Files> {
    let mut files = Files::new();
    let actual = s
        .code
        .iter()
        .filter_map(|op| op.destination())
        .collect::<std::collections::BTreeSet<_>>();
    let target_hits = ev
        .native_witnesses
        .iter()
        .map(|&(p, e, k)| (p / 4, e, k))
        .collect::<Vec<_>>();
    let plan = value!({"format":"rivo.rv-plan/1","profile":PROFILE,"isa":"RV64I-2.1","revision":"20260120","endianness":"little","alignment":4,"input":"x10","outputs":["x10","x11","x12"],"allowed":CLOBBERS,"written":actual,
 "entry":0,"exclusiveEnd":s.image.len(),"loader":"identity","base":format!("{:016x}",s.base),"pins":s.pins,"labels":s.labels,"fixups":s.fixups,"module":digest(include_bytes!("../rv.trame")),"guestSteps":s.guest_ticks()});
    files.insert("layout.trc".into(), compact::encode(&plan)?);
    files.insert(
        "selection.trc".into(),
        compact::encode(&selection(s, &u.post))?,
    );
    files.insert("original-post.trc".into(), compact::to_vec(&ev.original)?);
    files.insert("post-binary.trc".into(), compact::to_vec(&ev.cuts)?);
    let reports = value!({"format":"rivo.rv-runs/1","inputs":ev.inputs,"source":ev.original_witnesses,"preopt":ev.original_witnesses,"postopt":ev.logical_witnesses,
 "target":target_hits,"binary":ev.native_witnesses,"circuit":"excluded-pure-isa","faults":"excluded-healthy-model","bytes":s.image.len(),"physical":"unmeasured","authority":"none"});
    files.insert("stages.trc".into(), compact::encode(&reports)?);
    let root = value!({"format":"rivo.rv-evidence/1","input":identities(&u.raw)?,"output":identities(out)?,"proof":identities(&files)?,"purpose":"development"});
    files.insert("evidence.trc".into(), compact::encode(&root)?);
    Ok(files)
}

fn invoke(exe: &Path, args: &[&Path], legacy: bool) -> Result<String> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    storage::peer(exe)?;
    let mut child = Command::new(exe)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let pipe = child
        .stdout
        .take()
        .ok_or_else(|| bad("peer", "no output pipe"))?;
    let (writer, reader) = std::sync::mpsc::sync_channel(1);
    let _reader_thread = std::thread::spawn(move || {
        let mut b = Vec::new();
        let report = pipe
            .take(compact::LIMIT as u64 + 1)
            .read_to_end(&mut b)
            .map(|_| b);
        let _ = writer.send(report);
    });
    let start = Instant::now();
    let exit = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > Duration::from_secs(180) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(limit("peer timeout"));
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let remaining = Duration::from_secs(180).saturating_sub(start.elapsed());
    let b = receive(&reader, remaining)?;
    reply(b, exit.code(), legacy)
}

fn receive(
    reader: &std::sync::mpsc::Receiver<std::io::Result<Vec<u8>>>,
    remaining: std::time::Duration,
) -> Result<Vec<u8>> {
    Ok(reader
        .recv_timeout(remaining)
        .map_err(|_| limit("peer pipe timeout"))??)
}

fn reply(b: Vec<u8>, exit: Option<i32>, legacy: bool) -> Result<String> {
    if b.len() > compact::LIMIT {
        return Err(limit("peer output"));
    }
    if !b.starts_with(b"!1 ") {
        return Err(bad("peer", "ordinary response required"));
    }
    let v = compact::parse(&b)?;
    let response = String::from_utf8(b).map_err(|_| bad("peer", "invalid UTF-8"))?;
    if legacy {
        if v["format"] != "trame.refinement-check/1" {
            return Err(bad("peer", "wrong checker format"));
        }
        match (exit, v["status"].as_str()) {
            (Some(0), Some("ok" | "checked"))
                if v.get("inputs").is_none_or(|n| n.as_u64() == Some(65536))
                    && v.get("eligible").is_none_or(|b| b.as_bool() == Some(false))
                    && v.get("released")
                        .is_none_or(|b| b.is_null() || b.as_bool() == Some(false)) => {}
            (_, Some("human" | "stop" | "unresolved")) => {
                return Err(Error {
                    status: "unresolved",
                    ..bad("checker.stop", response)
                });
            }
            (_, Some("reject" | "rejected")) => return Err(bad("checker.reject", response)),
            _ => return Err(bad("checker.response", response)),
        }
    } else {
        let fields = v
            .as_object()
            .ok_or_else(|| bad("peer", "expected record"))?;
        if fields.len() != 3 || v["code"].as_str().is_none() || v["detail"].as_str().is_none() {
            return Err(bad("peer", "response shape"));
        }
        match (exit, v["status"].as_str()) {
            (Some(0), Some("ok")) => {}
            (Some(4), Some("reject")) => return Err(bad("peer.reject", response)),
            (Some(5), Some("unresolved")) => {
                return Err(Error {
                    status: "unresolved",
                    ..bad("peer.unresolved", response)
                });
            }
            (Some(6), Some("io")) => {
                return Err(Error {
                    status: "io",
                    ..bad("peer.io", response)
                });
            }
            _ => return Err(bad("peer", "exit/status mismatch")),
        }
    }
    Ok(response)
}

/// Arguments are already separated OS paths. No environment or record can choose an executable.
pub fn run(args: &[PathBuf]) -> Result<(&'static str, String)> {
    let usage = || {
        bad(
            "usage",
            "plan U | emit U OUT | seal U OUT BUNDLE | evidence U OUT DIR | submit U OUT BUNDLE CHECKER | verify U OUT PEER",
        )
    };
    let op = args.first().and_then(|p| p.to_str()).ok_or_else(usage)?;
    if !matches!(
        (op, args.len()),
        ("plan", 2) | ("emit", 3) | ("seal" | "evidence" | "verify", 4) | ("submit", 5)
    ) {
        return Err(usage());
    }
    let u = Unit::open(&args[1])?;
    if op == "plan" {
        return Ok((
            "plan",
            format!(
                "rv64i/1 little RV64I 2.1 base {:016x} alignment 4 identity loader {} pins {} post rows",
                u.plan.base,
                u.plan.pins.len(),
                u.post.instructions().len()
            ),
        ));
    }
    let s = emit(&u.post, u.plan.base, &u.plan.pins)?;
    let out = u.output(&s)?;
    if op != "emit" {
        storage::matches(&args[2], &out)?
    }
    let ev = audit::check_all(&s, &u.source, &u.pre)?;
    ev.require_complete()?;
    check_pins(s.image(), &u.plan.pins)?;
    storage::matches(&args[1], &u.raw)?;
    let details = format!(
        "{} bytes sha256 {} inputs {} original cuts {} post cuts {}",
        s.image.len(),
        digest(s.image()),
        ev.inputs,
        ev.original.len(),
        ev.cuts.len()
    );
    match op {
        "emit" => {
            storage::fresh(&args[2], &out, &[&args[1]])?;
            Ok(("emit", details))
        }
        "seal" => {
            storage::fresh(&args[3], &bundle(&u, &s, &ev)?, &[&args[1], &args[2]])?;
            Ok(("seal", details))
        }
        "evidence" => {
            storage::fresh(
                &args[3],
                &evidence(&u, &s, &ev, &out)?,
                &[&args[1], &args[2]],
            )?;
            Ok(("evidence", details))
        }
        "submit" => {
            let expected = bundle(&u, &s, &ev)?;
            storage::matches(&args[3], &expected)?;
            let response = invoke(&args[4], &[Path::new("--bundle"), &args[3]], true)?;
            storage::matches(&args[3], &expected)?;
            storage::matches(&args[1], &u.raw)?;
            storage::matches(&args[2], &out)?;
            Ok(("post.checked", response))
        }
        "verify" => {
            let response = invoke(&args[3], &[Path::new("check"), &args[1], &args[2]], false)?;
            storage::matches(&args[1], &u.raw)?;
            storage::matches(&args[2], &out)?;
            Ok(("peer", response))
        }
        _ => Err(usage()),
    }
}

#[cfg(test)]
mod tests {
    use super::reply;
    #[test]
    fn response_doubles_are_not_integration() {
        let (_hold, reader) = std::sync::mpsc::sync_channel(1);
        assert_eq!(
            super::receive(&reader, std::time::Duration::ZERO)
                .unwrap_err()
                .status,
            "unresolved"
        );
        assert_eq!(
            reply(vec![0; super::compact::LIMIT + 1], Some(0), false)
                .unwrap_err()
                .status,
            "unresolved"
        );
        let checker =
            |body: &str| format!("!1 (format trame.refinement-check/1 {body})").into_bytes();
        for body in [
            "",
            "status 0",
            "status unknown",
            "status checked inputs 1",
            "status checked eligible +",
            "status checked released +",
            "status checked status checked",
        ] {
            assert!(reply(checker(body), Some(0), true).is_err());
        }
        assert!(reply(checker("status checked inputs 65536"), Some(0), true).is_ok());
        assert!(reply(checker("status checked"), Some(4), true).is_err());
        for status in ["human", "stop", "unresolved"] {
            let err = reply(checker(&format!("status {status}")), Some(0), true).unwrap_err();
            assert_eq!(err.status, "unresolved");
            assert!(err.detail.contains(status));
        }
        for (exit, status) in [(0, "ok"), (4, "reject"), (5, "unresolved"), (6, "io")] {
            let bytes = format!("!1 (code demo detail 'peer detail' status {status})").into_bytes();
            assert!(reply(bytes.clone(), Some(7), false).is_err());
            let result = reply(bytes, Some(exit), false);
            if exit == 0 {
                assert!(result.is_ok())
            } else {
                assert_eq!(result.unwrap_err().status, status)
            }
        }
        for s in [
            "!1 (code demo detail x status ok extra 1)",
            "!1 (status ok)",
            "!1 (code x detail y status ok) ~",
            "{}",
        ] {
            assert!(reply(s.as_bytes().to_vec(), Some(0), false).is_err())
        }
    }
}
