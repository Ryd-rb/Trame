use rivo_rv::Plan;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};
use trame_wire::{Kind, Record, compact, parse_record};
const SOURCE: &[u8] = include_bytes!("../../../../examples/split.trame");
const PLAN: &str = "!1 (base '0000000000010000' format rivo.m2/1 pins [] profile rv64i/1)";
const BIN: &str = env!("CARGO_BIN_EXE_rivo-rv");
struct Case {
    root: PathBuf,
    u: PathBuf,
    out: PathBuf,
}
impl Case {
    fn new() -> Self {
        static ID: AtomicU64 = AtomicU64::new(0);
        let package = Path::new(env!("CARGO_MANIFEST_DIR"));
        let base = package
            .ancestors()
            .nth(3)
            .unwrap()
            .join(".trame-build/rivo-rv");
        fs::create_dir_all(&base).unwrap();
        let root = base.join(format!(
            "port {}-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let u = root.join("U");
        fs::create_dir(&u).unwrap();
        let out = root.join("OUT");
        let record = parse_record(Kind::Program, SOURCE).unwrap();
        let Record::Program(program) = record.record() else {
            panic!()
        };
        fs::write(u.join("source.um16"), trame_encode::emit(program).unwrap()).unwrap();
        fs::write(u.join("source.trame"), SOURCE).unwrap();
        fs::write(u.join("post.trame"), SOURCE).unwrap();
        fs::write(u.join("plan.trc"), PLAN).unwrap();
        Self { root, u, out }
    }
    fn run(&self, op: &str, tail: &[&Path], expect: i32) -> compact::Value {
        let mut c = Command::new(BIN);
        c.arg(op).arg(&self.u);
        if op != "plan" {
            c.arg(&self.out);
        }
        let r = c.args(tail).output().unwrap();
        assert_eq!(
            r.status.code(),
            Some(expect),
            "{op}: {} {}",
            String::from_utf8_lossy(&r.stdout),
            String::from_utf8_lossy(&r.stderr)
        );
        let v = compact::parse(&r.stdout).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 3);
        assert_eq!(
            v["status"].as_str(),
            Some(match expect {
                0 => "ok",
                4 => "reject",
                5 => "unresolved",
                6 => "io",
                _ => panic!(),
            })
        );
        v
    }
}
fn record(p: &Path, n: &str) -> compact::Value {
    compact::parse(&fs::read(p.join(n)).unwrap()).unwrap()
}
#[test]
fn exact_closed_port_including_alternate_source_spelling() {
    let c = Case::new();
    let crlf = std::str::from_utf8(SOURCE).unwrap().replace('\n', "\r\n");
    fs::write(c.u.join("source.trame"), &crlf).unwrap();
    c.run("plan", &[], 0);
    c.run("emit", &[], 0);
    assert_eq!(fs::read_dir(&c.out).unwrap().count(), 3);
    let code = fs::read(c.out.join("code.bin")).unwrap();
    assert_eq!(
        &code[..],
        include_bytes!(
            "../../../../progress/provisional/rv64i/select-02/work/candidates/split/code.bin"
        )
    );
    let map = record(&c.out, "map.trc");
    let target = record(&c.out, "target.trc");
    assert_eq!(map.as_object().unwrap().len(), 8);
    assert_eq!(target.as_object().unwrap().len(), 3);
    for (key, n) in [
        ("plan", "plan.trc"),
        ("source", "source.trame"),
        ("um16", "source.um16"),
        ("post", "post.trame"),
    ] {
        let hash = format!("{:x}", Sha256::digest(fs::read(c.u.join(n)).unwrap()));
        assert_eq!(map[key].as_str().unwrap(), hash);
    }
    let spans = map["spans"].as_array().unwrap();
    let mut end = 0;
    for (i, s) in spans.iter().enumerate() {
        assert_eq!(
            s[0].as_u64().unwrap(),
            if i == 0 { 64 } else { i as u64 - 1 }
        );
        assert_eq!(s[1].as_u64().unwrap(), end);
        let next = s[2].as_u64().unwrap();
        assert!(next > end && next % 4 == 0);
        end = next;
    }
    assert_eq!(end as usize, code.len());
    let rows = target["rows"].as_array().unwrap();
    assert_eq!(rows.len() * 4, code.len());
    for (i, (r, op)) in rows.iter().zip(rivo_rv::decode(&code).unwrap()).enumerate() {
        assert_eq!(r[0].as_u64().unwrap(), i as u64 * 4);
        assert_eq!(r[1].as_str().unwrap(), op.mnemonic());
        assert_eq!(
            r[2].as_str().unwrap(),
            format!(
                "{:08x}",
                u32::from_be_bytes(code[4 * i..4 * i + 4].try_into().unwrap())
            )
        );
    }
    let evidence = c.root.join("evidence");
    c.run("evidence", &[&evidence], 0);
    assert_eq!(
        record(&evidence, "original-post.trc")
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(c.run("emit", &[], 4)["code"], "collision");
    let dir = c.root.join("bundle");
    c.run("seal", &[&dir], 0);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 10);
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../progress/provisional/rv64i/select-02/work/candidates/split");
    for item in fs::read_dir(&dir).unwrap() {
        let item = item.unwrap();
        assert_eq!(
            fs::read(item.path()).unwrap(),
            fs::read(fixture.join(item.file_name())).unwrap(),
            "{:?}",
            item.file_name()
        );
    }
    fs::write(c.out.join("map.trc"), b"!1 ()").unwrap();
    let absent = c.root.join("absent");
    assert_eq!(c.run("seal", &[&absent], 4)["code"], "changed");
    assert!(!absent.exists());
}
#[test]
fn malformed_plans_are_closed() {
    for raw in [
        PLAN.replace("rv64i/1", "aarch64/1"),
        PLAN.replace("0000'", "0002'"),
        PLAN.replace("0000'", "000A'"),
        PLAN.replace("!1 ", ""),
        PLAN.replace("[]", "[[4 '00000000'] [0 '00000000']]"),
        PLAN.replace("[]", "[[0 'A0000000']]"),
        PLAN.replace("[]", "[[0 '00']]"),
        PLAN.replace("[]", "[[0 '00000000'] [0 '00000000']]"),
        PLAN.replace("pins", "pins [] 'p\\u{69}ns'"),
        PLAN.replace("pins", "extra 1 pins"),
        format!("{PLAN} ~"),
        "!1 ['0000000000010000' rivo.m2/1 [] rv64i/1]".to_string(),
    ] {
        assert!(Plan::parse(raw.as_bytes()).is_err(), "{raw}");
    }
}
#[test]
fn no_partials_even_on_pin_failure_or_unobserved_branch() {
    let c = Case::new();
    fs::write(c.u.join("plan.trc"), PLAN.replace("[]", "[[0 '00000000']]")).unwrap();
    assert_eq!(c.run("emit", &[], 4)["code"], "pin.mismatch");
    fs::write(c.u.join("plan.trc"), PLAN).unwrap();
    fs::write(
        c.u.join("post.trame"),
        b"!u1\nret 0 0 0\nconst 16 1\nret 0 0 0\n",
    )
    .unwrap();
    assert_eq!(c.run("emit", &[], 4)["code"], "source");
    let mut dead = b"!u1\njmp 2\nret 0 0 0\n".to_vec();
    dead.extend_from_slice(
        std::str::from_utf8(SOURCE)
            .unwrap()
            .trim_start_matches("!u1\n")
            .replace("br0 2 6", "br0 2 8")
            .as_bytes(),
    );
    fs::write(c.u.join("post.trame"), dead).unwrap();
    assert_eq!(c.run("emit", &[], 5)["code"], "coverage");
    fs::write(c.u.join("post.trame"), SOURCE).unwrap();
    let mut image = fs::read(c.u.join("source.um16")).unwrap();
    image[11] ^= 1;
    fs::write(c.u.join("source.um16"), image).unwrap();
    assert_eq!(c.run("emit", &[], 4)["code"], "identity");
    fs::write(c.u.join("spare"), b"x").unwrap();
    assert_eq!(c.run("emit", &[], 4)["code"], "shape");
    assert!(!c.out.exists());
    assert_eq!(fs::read_dir(c.root).unwrap().count(), 1);
}
#[test]
fn links_and_traversal() {
    let mut c = Case::new();
    c.out = c.u.join("bad-output");
    assert_eq!(c.run("emit", &[], 4)["code"], "collision");
    assert!(!c.out.exists());
    assert_eq!(fs::read_dir(&c.u).unwrap().count(), 4);
    let real = c.u.clone();
    c.u = c.root.join("U/../U");
    assert_eq!(c.run("plan", &[], 4)["code"], "path");
    c.u = real;
    fs::hard_link(c.u.join("source.trame"), c.root.join("alias")).unwrap();
    assert_eq!(c.run("plan", &[], 4)["code"], "link");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&c.u, c.root.join("linked")).unwrap();
        c.u = c.root.join("linked");
        assert_eq!(c.run("plan", &[], 4)["code"], "link");
    }
}
#[test]
#[ignore = "set RIVO_CHECKER to a trusted absolute cuts-02 binary"]
fn pinned_checker() {
    let c = Case::new();
    let dir = c.root.join("bundle");
    let exe = PathBuf::from(std::env::var_os("RIVO_CHECKER").expect("RIVO_CHECKER"));
    c.run("emit", &[], 0);
    c.run("seal", &[&dir], 0);
    c.run("submit", &[&dir, &exe], 0);
    fs::write(dir.join("code.bin"), [0; 4]).unwrap();
    assert_eq!(c.run("submit", &[&dir, &exe], 4)["code"], "changed");
}
#[test]
#[ignore = "set RIVO_VERIFY to a trusted absolute M2 verifier executable"]
fn installed_peer() {
    let c = Case::new();
    c.run("emit", &[], 0);
    let exe = PathBuf::from(std::env::var_os("RIVO_VERIFY").expect("RIVO_VERIFY"));
    c.run("verify", &[&exe], 0);
}
