//! Public synthetic controls. Every mutation below either re-seals the enclosing
//! records or explicitly tests a broken digest. No fixtures constitute integration.
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::tempdir;
use trame_checker_core::compact;
const AUDIT: &str = env!("CARGO_BIN_EXE_rivo-audit");
const SOURCE: &str = "!s1 (name Toy entry emit decls [[fn emit [ptr ptr] [] spec [[start [[src ptr] [out ptr]] [[write [] [store u8] [out [u8 '144']]]] [done ret []]]]]])";
fn hash(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn quote(p: &Path) -> String {
    format!(
        "'{}'",
        p.to_str()
            .unwrap()
            .replace('\\', "\\\\")
            .replace('\'', "\\'")
    )
}
fn build(dir: &Path, role: &str) -> PathBuf {
    let exe = dir.join(format!("{}{}", role, std::env::consts::EXE_SUFFIX));
    assert!(
        Command::new("rustc")
            .args([
                "--edition=2024",
                "--cfg",
                role,
                "tests/support/double.rs",
                "-o"
            ])
            .arg(&exe)
            .status()
            .unwrap()
            .success()
    );
    exe
}
fn expect(mut cmd: Command, exit: i32, code: &str) -> String {
    let out = cmd.output().unwrap();
    let msg = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(exit),
        "{msg} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v = compact::parse(&out.stdout).unwrap();
    let r = v.fields(&["code", "detail", "status"]).unwrap();
    if !code.is_empty() {
        assert_eq!(r["code"].string().unwrap(), code, "{msg}")
    }
    assert_eq!(
        r["status"].string().unwrap(),
        match exit {
            0 => "ok",
            4 => "reject",
            5 => "unresolved",
            _ => "io",
        }
    );
    for line in String::from_utf8_lossy(&out.stderr).lines() {
        let path = line
            .strip_prefix("retained private peer stage ")
            .expect("bounded staging diagnostic");
        assert!(Path::new(path).is_absolute() && Path::new(path).is_dir());
    }
    r["detail"].string().unwrap().into()
}
fn run(c: &Path, p: &Path) -> Command {
    let mut cmd = Command::new(AUDIT);
    cmd.arg("check")
        .arg(c)
        .env("RIVO_AUDIT_POLICY", p)
        .env("RIVO_AUDIT_POLICY_SHA256", hash(fs::read(p).unwrap()));
    cmd
}
fn put(path: PathBuf, value: impl AsRef<[u8]>) -> String {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, &value).unwrap();
    hash(value)
}
fn fixture(c: &Path, mode: &str) -> String {
    let source = match mode {
        "change" => format!("{SOURCE} "),
        "mixed" => SOURCE.replacen("!s1 ", "!1 ", 1),
        "invalid" => SOURCE.replace("'144'", "'256'"),
        "edge" => SOURCE.replace("done ret []", "done go [no []]"),
        _ => SOURCE.into(),
    };
    let sh = put(c.join("frozen/toy.trame"), &source);
    let manifest = format!(
        "!1 (format rivo.systems/1 main Toy modules [[Toy toy.trame '{sh}']] signatures [[spec [ptr ptr] []]])"
    );
    let mh = put(c.join("frozen/manifest.trc"), &manifest);
    let mut frame = vec![];
    for bytes in [&manifest, &source] {
        frame.extend((bytes.len() as u64).to_le_bytes());
        frame.extend(bytes.as_bytes())
    }
    let n = frame.len();
    let frame_hash = hash(&frame);
    if mode == "frame" {
        frame[0] ^= 1
    }
    let encoded = frame
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect::<Vec<_>>()
        .join("");
    let input = format!("[{n} '{encoded}' {n} 0]");
    let output = if mode == "wrong" { "91" } else { "90" };
    let mut rows = vec![];
    let mut pins = vec![];
    for i in 0..3 {
        let dir = c.join(format!("gen{i}"));
        let byte = match (i, mode) {
            (0, "swapped") => 0x90,
            (0, "wrong") => 0x81,
            (0, _) => 0x80,
            (1, "swapped") => 0x80,
            (_, "wrong") => 0x91,
            _ => 0x90,
        };
        let digest = put(dir.join("compiler/code.bin"), [byte]);
        let end = if mode == "gap" { 2 } else { 1 };
        let im = put(
            dir.join("compiler/manifest.trc"),
            format!(
                "!1 (abi rivo.sys-x64/1 base '0000000000010000' code '{digest}' entry 0 format rivo.sys-image/1 sites [[Toy emit write 0 {end}]] source '{mh}')"
            ),
        );
        let grant = if mode == "grant" { 0 } else { 1 };
        let job = put(
            dir.join("job.trc"),
            format!(
                "!1 (args [[ptr 0 0] [ptr 1 0]] buffers [{input} [1 '' 0 {grant}]] format rivo.job/1 fuel 2)"
            ),
        );
        let actual = if mode == "result" { "91" } else { output };
        let mut witness = format!(
            "!1 (buffers [{input} [1 '{actual}' 0 1]] format rivo.result/1 returns [] status ok ticks 2 trace [[Toy emit write] [Toy emit done]])"
        );
        if mode == "trace" {
            witness = witness.replace("emit done", "emit write")
        }
        if mode == "fault" {
            witness = witness.replace("status ok", "status overflow")
        }
        if matches!(mode, "rolled" | "bogus") {
            witness = witness.replace("[1 '90' 0 1]", "[1 '' 0 1]").replace(
                "status ok",
                if mode == "rolled" {
                    "status memory.bounds"
                } else {
                    "status nonsense"
                },
            );
        }
        if let Some(status) = mode.strip_prefix("stopped:") {
            witness = witness
                .replace("[1 '90' 0 1]", "[1 '' 0 1]")
                .replace("status ok", &format!("status {status}"));
        }
        if i == 2 && mode == "confirmation" {
            witness.push(' ')
        }
        if mode == "ticks" {
            witness = witness.replace("ticks 2", "ticks 3")
        }
        let result = put(dir.join("result.trc"), witness);
        let host = match mode {
            "runtime" | "stale" | "staleFail" | "late" | "extra" | "false" | "human"
            | "attempt" | "delay" | "surplus" => mode.as_bytes(),
            "stage0" => &[0x80],
            _ => b"trusted",
        };
        let runtime = put(dir.join("host/runtime"), host);
        let row = format!("[runtime '{runtime}']");
        let files = match mode {
            "duplicate" => format!("{row} {row}"),
            "traversal" => format!("[../runtime '{runtime}']"),
            _ => row,
        };
        let deps = put(
            dir.join("dependencies.trc"),
            format!("!1 (files [{files}] format rivo.deps/1)"),
        );
        rows.push(format!("['{im}' '{job}' '{result}' '{deps}']"));
        pins.push(format!("['{im}' '{job}' '{deps}']"));
    }
    put(
        c.join("manifest.trc"),
        format!(
            "!1 (format rivo.chain/1 generations [{}] source '{mh}')",
            rows.join(" ")
        ),
    );
    let grammar = [
        hash(include_bytes!("../../../../progress/0001-compact.md")),
        hash(include_bytes!(
            "../../../../design/spec/13-systems-format.md"
        )),
        hash(include_bytes!("../../../../design/spec/15-lowering.md")),
    ];
    format!(
        "generations [{}] grammar ['{}'] limits [65536 2 10000] source '{frame_hash}'",
        pins.join(" "),
        grammar.join("' '")
    )
}

#[test]
fn structural_mutations() {
    let tmp = tempdir().unwrap();
    let c = tmp.path().join("C");
    let p = tmp.path().join("policy");
    put(p.clone(), "unused");
    for (mode, code) in [
        ("mixed", "source.header"),
        ("invalid", "integer.range"),
        ("edge", "edge.signature"),
        ("frame", "frame.input"),
        ("grant", "job.grants"),
        ("gap", "sites.range"),
        ("swapped", "lineage"),
        ("result", "lineage"),
        ("ticks", "ticks"),
        ("fault", "fault.commit"),
        ("bogus", "fault.name"),
        ("confirmation", "confirmation.result"),
        ("duplicate", "host.order"),
        ("traversal", "path.component"),
    ] {
        fixture(&c, mode);
        expect(run(&c, &p), 4, code);
    }
    fixture(&c, "rolled");
    expect(run(&c, &p), 5, "run.stopped");
    for fault in [
        "bounds",
        "alignment",
        "uninitialized",
        "grant",
        "division-by-zero",
        "shift",
        "cast",
        "identity",
        "boolean",
        "overflow",
        "fuel",
        "ask_human",
        "stop",
    ] {
        fixture(&c, &format!("stopped:{fault}"));
        let detail = expect(run(&c, &p), 5, "run.stopped");
        assert!(detail.contains(fault));
    }
    fixture(&c, "normal");
    let mut relative = run(&c, &p);
    relative
        .current_dir(tmp.path())
        .env("RIVO_AUDIT_POLICY", "policy");
    expect(relative, 4, "policy.absolute");
    expect(
        {
            let mut cmd = run(&c, &p);
            cmd.env_remove("RIVO_AUDIT_POLICY");
            cmd
        },
        5,
        "trust.missing",
    );
    put(c.join("gen2/host/hidden"), "helper");
    expect(run(&c, &p), 4, "tree.surplus");
}
#[test]
#[cfg_attr(
    windows,
    ignore = "Windows harness denies hard-link creation, rerun with link capability"
)]
fn hard_links() {
    let tmp = tempdir().unwrap();
    let c = tmp.path().join("C");
    fixture(&c, "normal");
    let p = c.join("manifest.trc");
    fs::hard_link(c.join("manifest.trc"), c.join("alias")).unwrap();
    expect(run(&c, &p), 4, "path.hardlink");
}
#[cfg(unix)]
#[test]
fn symlink_refused() {
    let d = tempdir().unwrap();
    let c = d.path().join("C");
    fixture(&c, "normal");
    std::os::unix::fs::symlink(c.join("manifest.trc"), c.join("link")).unwrap();
    expect(run(&c, &c.join("manifest.trc")), 4, "path.link");
}
#[cfg(windows)]
#[test]
fn ads_refused() {
    let d = tempdir().unwrap();
    let c = d.path().join("C");
    fixture(&c, "normal");
    fs::write(c.join("manifest.trc:unexpected"), "payload").unwrap();
    expect(run(&c, &c.join("manifest.trc")), 4, "path.stream");
}
#[test]
fn process_replay() {
    let d = tempdir().unwrap();
    let c = d.path().join("test chain");
    let p = d.path().join("my policy.trc");
    let runner = build(d.path(), "runner");
    let checker = build(d.path(), "checker");
    let tool = |f: &Path| format!("[{} '{}']", quote(f), hash(fs::read(f).unwrap()));
    let pins = |part: &str| {
        format!(
            "!1 (abi rivo.sys-x64/1 checker {} class frozen-recompile/1 format rivo.audit/1 runner {} {part})",
            tool(&checker),
            tool(&runner)
        )
    };
    let first = fixture(&c, "normal");
    let policy = pins(&first);
    put(p.clone(), &policy);
    let detail = expect(run(&c, &p), 0, "replay.match");
    assert_eq!(detail.matches("translation=checked").count(), 3);
    assert!(detail.contains("theorem=unresolved") && detail.contains("replayFixedPoint=equal"));
    for (mode, code) in [
        ("change", "policy.source"),
        ("runtime", "policy.host"),
        ("trace", "replay.difference"),
    ] {
        fixture(&c, mode);
        expect(run(&c, &p), 4, code);
    }
    fixture(&c, "normal");
    put(
        p.clone(),
        policy.replace(
            &hash(include_bytes!("../../../../progress/0001-compact.md")),
            &"0".repeat(64),
        ),
    );
    expect(run(&c, &p), 4, "policy.grammar");
    put(p.clone(), policy.replace("[65536 2", "[65536 1"));
    expect(run(&c, &p), 4, "policy.budget");
    let mut cmd = run(&c, &p);
    cmd.env("RIVO_AUDIT_POLICY_SHA256", "stale");
    expect(cmd, 4, "policy.pin");
    put(p.clone(), pins(&fixture(&c, "wrong")));
    wrong_twice(|| run(&c, &p), "bad.translation Toy/emit/write expected 90");
    for (mode, exit, code, why) in [
        ("stage0", 4, "host.stage0", "partial bootstrap"),
        ("stale", 4, "tool.stale", "gen0"),
        ("staleFail", 4, "tool.stale", "gen0"),
        ("late", 4, "peer.verdict", "final-witness"),
        ("false", 4, "tool.status", "gen0"),
        ("extra", 4, "", "gen0"),
        ("human", 5, "peer.verdict", "ask_human"),
        ("delay", 5, "tool.timeout", "gen0"),
    ] {
        let data = fixture(&c, mode);
        let mut record = pins(&data);
        if mode == "delay" {
            record = record.replace("2 10000]", "2 1200]")
        }
        put(p.clone(), record);
        let detail = expect(run(&c, &p), exit, code);
        if mode == "late" {
            assert_eq!(detail.matches("translation=checked").count(), 2);
            assert!(detail.contains("gen2"))
        }
        assert!(detail.contains(why), "{detail}");
    }
    #[cfg(any(windows, all(target_os = "linux", target_arch = "x86_64")))]
    {
        put(p.clone(), pins(&fixture(&c, "attempt")));
        expect(run(&c, &p), 4, "job.child");
    }
    put(p.clone(), pins(&fixture(&c, "surplus")));
    let surplus = run(&c, &p).output().unwrap();
    assert_eq!(surplus.status.code(), Some(4));
    let record = compact::parse(&surplus.stdout).unwrap();
    assert_eq!(
        record.fields(&["code", "detail", "status"]).unwrap()["code"]
            .string()
            .unwrap(),
        "stage.changed"
    );
    let stderr = String::from_utf8(surplus.stderr).unwrap();
    let retained = Path::new(
        stderr
            .trim()
            .strip_prefix("retained private peer stage ")
            .unwrap(),
    );
    assert_eq!(
        fs::read(retained.join("inputs/unexpected")).unwrap(),
        b"retain this"
    );
    assert_eq!(
        fs::read(retained.join("inputs/compiler/code.bin")).unwrap(),
        [0x80]
    );
    assert!(retained.join("inputs/request.trc").is_file());
    put(p.clone(), pins(&fixture(&c, "normal")));
    fs::copy(&runner, &checker).unwrap();
    expect(run(&c, &p), 4, "tool.pin");
    put(p.clone(), pins(&first));
    expect(run(&c, &p), 4, "tool.roles");
}

#[test]
#[ignore = "requires separately built and externally pinned provisional UM16 checker"]
fn installed_um16() {
    let d = tempdir().unwrap();
    let source = d.path().join("tiny.trame");
    let product = d.path().join("tiny.um16");
    let invoke = |refuse: bool| {
        let mut cmd = Command::new(AUDIT);
        cmd.arg("um16").arg(&source).arg(if refuse {
            Path::new("--rejected")
        } else {
            &product
        });
        cmd
    };
    put(source.clone(), "!u1\nret 0 0 0\n");
    put(product.clone(), b"UM16\x01\x00\x01\x00\x12\x00\x00\x00");
    expect(invoke(false), 0, "um16.translation");
    expect(invoke(true), 4, "um16.incorrect");
    put(source.clone(), "!u1\nret 16 0 0\n");
    expect(invoke(false), 4, "um16.incorrect");
    expect(invoke(true), 0, "um16.refusal");
}

#[test]
#[ignore = "requires real packet 5/8/9 installation, approved external policy and frozen chain"]
fn installed_chain() {
    let mut cmd = Command::new(AUDIT);
    cmd.arg("check")
        .arg(std::env::var_os("RIVO_CHAIN").expect("RIVO_CHAIN"));
    let report = expect(cmd, 0, "replay.match");
    assert_eq!(report.matches("translation=checked").count(), 3);
    assert!(report.contains("replayFixedPoint=equal"));
}

// A generic reject (including a policy error or a runner refusal) cannot
// satisfy this control. Check the first stage and exact independent witness.
fn wrong_twice(command: impl Fn() -> Command, witness: &str) {
    let (code, diagnostic) = witness
        .split_once(' ')
        .expect("checker code and diagnostic");
    assert!(!code.is_empty() && !diagnostic.trim().is_empty());
    for _ in 0..2 {
        let detail = expect(command(), 4, "peer.verdict");
        let (prefix, stage) = detail.split_once(" gen0 image=").expect("gen0 replay");
        assert!(prefix.contains("recordedFixedPoint=equal"));
        let mut fields = stage.splitn(4, ' ');
        let _image = fields.next().unwrap();
        assert!(fields.next().unwrap().starts_with("job="));
        assert!(fields.next().unwrap().starts_with("host="));
        assert_eq!(fields.next().unwrap(), format!("check {witness}"));
    }
}

#[test]
#[ignore = "requires approved equal-wrong chain, policy and independently derived witness"]
fn installed_wrong() {
    let path = std::env::var_os("RIVO_CHAIN").expect("RIVO_CHAIN");
    let witness = std::env::var("RIVO_WRONG_WITNESS").expect("RIVO_WRONG_WITNESS");
    wrong_twice(
        || {
            let mut cmd = Command::new(AUDIT);
            cmd.arg("check").arg(&path);
            cmd
        },
        &witness,
    );
}
