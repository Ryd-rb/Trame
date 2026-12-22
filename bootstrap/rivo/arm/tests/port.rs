//! Public, synthetic data only. No private checker imports or execution of regions.
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use trame_compact::{self as wire, Value, value};
const SPLIT: &[u8] = include_bytes!("../../../../examples/split.trame");
const PLAN: &[u8] =
    b"!1 (base '0000000000010000' format rivo.m2/1 pins [[8 a8000054]] profile aarch64/1)";
const APP: &str = env!("CARGO_BIN_EXE_rivo-arm");
fn digest(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn read(p: &Path, file: &str) -> Vec<u8> {
    fs::read(p.join(file)).unwrap()
}
struct Case {
    root: PathBuf,
    u: PathBuf,
    out: PathBuf,
}
impl Case {
    fn new(name: &str, src: &[u8], plan: &[u8]) -> Self {
        let base = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .unwrap()
            .join(".trame-build/rivo-arm");
        fs::create_dir_all(&base).unwrap();
        let root = base.join(format!(
            "case-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let u = root.join("input data");
        let out = root.join("arm out");
        fs::create_dir(&u).unwrap();
        let trame_wire::Record::Program(program) =
            trame_wire::parse_record(trame_wire::Kind::Program, src)
                .unwrap()
                .record()
                .clone()
        else {
            panic!()
        };
        let image = trame_encode::emit(&program).unwrap();
        for (name, data) in [
            ("source.trame", src),
            ("post.trame", src),
            ("source.um16", &image),
            ("plan.trc", plan),
        ] {
            fs::write(u.join(name), data).unwrap();
        }
        Self { root, u, out }
    }
    fn run(&self, exit: i32, code: &str) {
        let output = Command::new(APP)
            .arg("emit")
            .arg(&self.u)
            .arg(&self.out)
            .output()
            .unwrap();
        verify_record(&output, exit);
        let r = wire::parse(&output.stdout).unwrap();
        assert_eq!(r["code"], code, "{r:?}");
        if exit != 0 && code != "collision" {
            assert!(!self.out.exists());
        }
    }
}
fn verify_record(output: &std::process::Output, exit: i32) {
    let r = wire::parse(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(exit), "{r:?}");
    assert!(output.stdout.starts_with(b"!1 "));
    assert_eq!(r.as_object().unwrap().len(), 3);
    assert_eq!(
        r["status"],
        match exit {
            0 => "ok",
            4 => "reject",
            5 => "unresolved",
            6 => "io",
            _ => panic!(),
        }
    );
    assert!(r["code"].as_str().is_some_and(|s| !s.is_empty()) && r["detail"].as_str().is_some());
}
#[test]
fn command_and_exact_bindings() {
    let c = Case::new("split", SPLIT, PLAN);
    c.run(0, "emitted");
    assert_eq!(fs::read_dir(&c.out).unwrap().count(), 3);
    let code = read(&c.out, "code.bin");
    assert_eq!(
        digest(&code),
        "2a15f85fabede02fd61a2ecdf24d26cdc956bb7b2c6d5a852b28210fb79a5076"
    );
    let target = wire::parse(&read(&c.out, "target.trc")).unwrap();
    assert_eq!(target["rows"][2], value!([8, "b.cond", "a8000054"]));
    let map = wire::parse(&read(&c.out, "map.trc")).unwrap();
    for (field, name) in [
        ("source", "source.trame"),
        ("plan", "plan.trc"),
        ("post", "post.trame"),
        ("um16", "source.um16"),
    ] {
        assert_eq!(map[field], digest(&read(&c.u, name)).as_str());
    }
    let mut end = 0;
    for span in map["spans"].as_array().unwrap() {
        assert_eq!(span[1].as_u64(), Some(end));
        let next = span[2].as_u64().unwrap();
        assert!(next > end && next.is_multiple_of(4));
        end = next;
    }
    assert_eq!(end as usize, code.len());
    c.run(4, "collision");
    assert_eq!(read(&c.out, "code.bin"), code);
    let e = c.root.join("separate");
    rivo_arm::produce(&c.u, &e, true).unwrap();
    let report = wire::parse(&read(&e, "evidence.trc")).unwrap();
    assert_eq!(report["code"], digest(&code).as_str());
    let cuts = wire::parse(&read(&e, "cuts-0000.trc")).unwrap();
    assert_eq!(cuts["original"][1][4].as_u64(), Some(5));
    let read_record = |name| wire::parse(&read(&e, name)).unwrap();
    let handoff = read_record("handoff.trc");
    assert_eq!(handoff["status"], "unresolved");
    assert_eq!(handoff["stageRecords"].as_array().unwrap().len(), 7);
    for (field, name) in [
        ("plan", "target-plan.trc"),
        ("package", "target-package.trc"),
        ("maps", "target-maps.trc"),
    ] {
        assert_eq!(handoff[field]["sha256"], digest(&read(&e, name)).as_str());
    }
    let package = read_record("target-package.trc");
    assert_eq!(
        package["assets"][0]["content"]["sha256"],
        digest(&code).as_str()
    );
    assert_eq!(read(&e, "pin-0.bin"), &code[8..12]);
    let maps = read_record("target-maps.trc");
    let relations = maps["relations"].as_array().unwrap();
    assert_eq!(relations.len(), 4);
    for (i, relation) in relations.iter().enumerate() {
        assert_eq!(relation["from"], handoff["stageRecords"][i]);
        assert_eq!(relation["to"], handoff["stageRecords"][i + 1]);
        let idx = read_record(relation["cuts"]["name"].as_str().unwrap());
        assert_eq!(
            idx["parts"][0]["sha256"],
            digest(&read(&e, "cuts-0000.trc")).as_str()
        );
        assert_eq!(
            cuts[idx["projection"].as_str().unwrap()]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }
}
#[test]
fn hostile_transport() {
    let c = Case::new("negative", SPLIT, PLAN);
    for (data, reason) in [
        ("!1 (base a base b)", "plan.record"),
        ("!1 [a b c d]", "plan.record"),
        (
            "!1 (base '0000000000010000' format rivo.m2/1 pins [] profile aarch64/1 more ~)",
            "plan.record",
        ),
        (
            "!1 (base '0000000000010000' format rivo.m2/1 pins [] profile rv64i/1)",
            "plan.profile",
        ),
        (
            "!1 (base '0000000000010000' format rivo.m2/1 pins [] profile aarch64/1) +",
            "plan.record",
        ),
        ("{}", "plan.header"),
    ] {
        fs::write(c.u.join("plan.trc"), data).unwrap();
        c.run(4, reason)
    }
    let large = format!("!1 ({} ~)", "a".repeat(wire::LIMIT - 7));
    assert_eq!(large.len(), wire::LIMIT);
    fs::write(c.u.join("plan.trc"), large).unwrap();
    c.run(4, "plan.record");
    fs::write(c.u.join("plan.trc"), PLAN).unwrap();
    fs::write(c.u.join("post.trame"), vec![b' '; 32769]).unwrap();
    c.run(5, "resource");
    fs::write(c.u.join("post.trame"), SPLIT).unwrap();
    fs::write(c.u.join("source.um16"), b"UM16").unwrap();
    c.run(4, "um16.mismatch");
    fs::write(c.u.join("extra"), b"x").unwrap();
    c.run(4, "input.shape");
    assert_eq!(fs::read_dir(&c.root).unwrap().count(), 1);
    verify_record(
        &Command::new(APP)
            .arg("emit")
            .arg(c.root.join("missing"))
            .arg(&c.out)
            .output()
            .unwrap(),
        6,
    );
}
#[test]
fn links_and_traversal() {
    let mut c = Case::new("path", SPLIT, PLAN);
    c.out = c.u.join("inside");
    c.run(4, "path.input");
    c.out = c.u.join("../escape");
    c.run(4, "path.traversal");
    #[cfg(windows)]
    for name in ["NUL", "lpt1.result", "aux.ext", "COM9", "CON", "prn.data"] {
        c.out = c.root.join(name);
        let err = rivo_arm::produce(&c.u, &c.out, false).unwrap_err();
        assert_eq!(err.code, "path.output");
    }
    #[cfg(unix)]
    {
        let mut d = Case::new("sym", SPLIT, PLAN);
        std::os::unix::fs::symlink(&d.u, d.root.join("linked")).unwrap();
        d.u = d.root.join("linked");
        d.run(4, "path.directory");
    }
}
#[test]
#[cfg_attr(
    windows,
    ignore = "requires permission to create a hard link on Windows"
)]
fn real_hard_link() {
    let c = Case::new("hardlink", SPLIT, PLAN);
    fs::hard_link(c.u.join("source.trame"), c.root.join("alias")).unwrap();
    c.run(4, "input.link");
}
fn llvm(name: &str, args: &[&str], input: &[u8]) -> Vec<u8> {
    let program = PathBuf::from(std::env::var_os("RIVO_LLVM_BIN").unwrap())
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    assert!(program.is_absolute());
    let mut p = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(input).unwrap();
    let r = p.wait_with_output().unwrap();
    assert!(r.status.success());
    r.stdout
}
fn object(lines: impl Iterator<Item = String>) -> Vec<u8> {
    let mut ir =
        String::from("target triple = \"aarch64-unknown-linux-gnu\"\nmodule asm \".text\"\n");
    for line in lines {
        ir += &format!("module asm \"{line}\"\n")
    }
    llvm("llc", &["-filetype=obj", "-o", "-", "-"], ir.as_bytes())
}
#[test]
#[ignore = "trusted external LLVM tools in RIVO_LLVM_BIN"]
fn cross_llvm() {
    let split = Case::new("llvm", SPLIT, PLAN);
    split.run(0, "emitted");
    let independent = object(
        [
            "movz w3,#2048",
            "cmp w0,w3",
            "b.hi fail",
            "sub w2,w3,w0",
            "mov w1,w0",
            "mov w0,#0",
            "b done",
            "fail:",
            "mov w0,#1",
            "mov w1,#0",
            "mov w2,#0",
            "done:",
        ]
        .into_iter()
        .map(String::from),
    );
    let text = llvm(
        "llvm-objcopy",
        &["-O", "binary", "--only-section=.text", "-", "-"],
        &independent,
    );
    assert_eq!(text, read(&split.out, "code.bin"));
    let other=Case::new("packed",b"!u1\nconst 15 65535\naddw 15 0 15\nshl 4 15 15\nshr 5 4 15\nult 6 0 15\nmulw 12 0 15\nbr0 5 8\nret 15 12 6\nret 4 5 0\n",b"!1 (base '0000000000010000' format rivo.m2/1 pins [] profile aarch64/1)");
    other.run(0, "emitted");
    for c in [split, other] {
        let code = read(&c.out, "code.bin");
        let obj = object(
            code.as_chunks::<4>()
                .0
                .iter()
                .map(|w| format!(".inst 0x{:08x}", u32::from_le_bytes(*w))),
        );
        let asm = String::from_utf8(llvm("llvm-objdump", &["-d", "-M", "no-aliases", "-"], &obj))
            .unwrap();
        println!("{asm}");
        assert!(!asm.contains("unknown"));
        assert_eq!(
            asm.lines()
                .filter(
                    |l| l.split_whitespace().next().is_some_and(|x| x.ends_with(':')
                        && usize::from_str_radix(x.trim_end_matches(':'), 16).is_ok())
                )
                .count(),
            code.len() / 4
        );
        for instr in if code.len() == 40 {
            &["b.hi", "subs", "orr"][..]
        } else {
            &[
                "ubfm|ubfx",
                "bfm|bfi|bfxil",
                "csinc|cset",
                "madd|mul",
                "cbz",
                "and",
            ][..]
        } {
            assert!(
                instr.split('|').any(|alias| asm
                    .lines()
                    .any(|line| line.split_ascii_whitespace().nth(2) == Some(alias))),
                "{instr}"
            )
        }
    }
}
fn checker(exe: &Path, sha: &str, c: &Case, exit: i32) -> Value {
    assert!(exe.is_absolute() && exe.is_file() && !exe.is_symlink());
    assert_eq!(digest(&fs::read(exe).unwrap()), sha);
    let output = Command::new(exe)
        .arg("check")
        .arg(&c.u)
        .arg(&c.out)
        .output()
        .unwrap();
    verify_record(&output, exit);
    wire::parse(&output.stdout).unwrap()
}
#[test]
#[ignore = "external independent verifier, digest and agreed argv required"]
fn installed_peer() {
    let exe = PathBuf::from(std::env::var_os("RIVO_VERIFY").unwrap());
    let sha = std::env::var("RIVO_VERIFY_SHA256").unwrap();
    let c = Case::new("real", SPLIT, PLAN);
    c.run(0, "emitted");
    println!("{:?}", checker(&exe, &sha, &c, 0));
    let mut changed = read(&c.out, "code.bin");
    changed[8] ^= 10;
    fs::write(c.out.join("code.bin"), changed).unwrap();
    println!("{:?}", checker(&exe, &sha, &c, 4));
}
