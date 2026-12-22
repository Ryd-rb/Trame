use rivo_opt::{
    replay::{check_cuts, screen},
    unit::{FILES, Plan, Unit},
};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};
use trame_vm::{Instruction as I, Program};
use trame_wire::compact::{self, Value};

const SPLIT: &[u8] = include_bytes!("../../../../examples/split.trame");
const PLAN: &str = "!1 (base '0000000000010000' format rivo.m2/1 pins [] profile rv64i/1)";
struct Case(PathBuf);
impl Case {
    fn new(source: &[u8]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = env::temp_dir().join(format!(
            "rivo-case-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let u = root.join("U");
        fs::create_dir(&u).unwrap();
        let p = Program::from_source(source).unwrap();
        let img = trame_encode::emit(&trame_wire::Program {
            format: "um.program/1".into(),
            profile: "UM16".into(),
            code: p.instructions().to_vec(),
        })
        .unwrap();
        for (f, data) in FILES
            .into_iter()
            .zip([source, &img, source, PLAN.as_bytes()])
        {
            fs::write(u.join(f), data).unwrap()
        }
        Self(root)
    }
    fn cli(&self, name: &str, budget: usize) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rivo-opt"));
        c.arg("search")
            .arg(self.0.join("U"))
            .arg(self.0.join(name))
            .env_remove("RIVO_OPT_EMITTER")
            .env_remove("RIVO_OPT_VERIFY")
            .env("RIVO_OPT_BUDGET", budget.to_string());
        c
    }
    fn run(&self, name: &str, budget: usize) -> Output {
        let output = self.cli(name, budget).output().unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{:?}",
            String::from_utf8_lossy(&output.stdout)
        );
        let v: Value = compact::parse(&output.stdout).unwrap();
        assert_eq!(v["status"].as_str(), Some("ok"));
        assert!(v["detail"].as_str().unwrap().contains("proposal-only"));
        output
    }
    fn posts(&self, name: &str) -> Vec<Vec<u8>> {
        let root = self.0.join(name);
        let source = Unit::load(&self.0.join("U")).unwrap();
        let count = fs::read_dir(&root).unwrap().count();
        assert!((1..=17).contains(&count));
        (0..count)
            .map(|i| {
                let path = root.join(format!("{i:04}"));
                let c = Unit::load(&path).unwrap();
                source.unchanged(&path, &c.raw[2]).unwrap();
                if i == 0 {
                    assert_eq!(source.raw[0], c.raw[2])
                }
                c.raw[2].clone()
            })
            .collect()
    }
}
impl Drop for Case {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}

fn vm(src: &[u8]) -> Program {
    Program::from_source(src).unwrap()
}
fn read(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap()
}

#[test]
fn split_determinism_mask_and_a32() {
    let c = Case::new(SPLIT);
    let a = c.run("A", 5);
    let b = c.run("B", 5);
    assert_eq!(a.stdout, b.stdout);
    assert_eq!(a.stderr, b.stderr);
    let posts = c.posts("A");
    assert_eq!(posts, c.posts("B"));
    let p = vm(SPLIT);
    let masked = posts
        .iter()
        .map(|s| vm(s))
        .find(|x| !x.instructions().iter().any(|op| matches!(op, I::Br0(..))))
        .unwrap();
    let mut r = screen(&p, &masked).unwrap();
    assert_eq!(r.cuts.len(), 2);
    assert_eq!((r.cuts[0].hi, r.cuts[1].lo), (2048, 2049));
    assert_eq!((r.cuts[0].logical_ticks, r.cuts[1].logical_ticks), (6, 5));
    assert_eq!(r.cuts[0].post, r.cuts[1].post);
    assert_eq!(
        r.cuts[0].original.iter().map(|s| s.pc).collect::<Vec<_>>(),
        [0, 1, 2, 3, 4, 5]
    );
    assert_eq!(
        r.cuts[1].original.iter().map(|s| s.pc).collect::<Vec<_>>(),
        [0, 1, 2, 6, 7]
    );
    check_cuts(&p, &masked, &r.cuts).unwrap();
    r.cuts[1].logical_ticks = 6;
    let err = check_cuts(&p, &masked, &r.cuts).unwrap_err();
    assert_eq!(err.code, "ticks");
    assert!(err.detail.starts_with("k=2049 "));
    r.cuts[1].lo = 2048;
    assert_eq!(
        check_cuts(&p, &masked, &r.cuts).unwrap_err().code,
        "partition"
    );
}

#[test]
fn wrong_order_and_equal_successor_observations() {
    let a = vm(b"!u1\nmov 1 0\nconst 0 0\nret 0 1 0\n");
    let b = vm(b"!u1\nconst 0 0\nmov 1 0\nret 0 1 0\n");
    assert!(screen(&a, &b).unwrap_err().detail.starts_with("k=1 "));
    let src = b"!u1\nbr0 0 1\njmp 2\nret 0 0 0\n";
    let p = vm(src);
    let mut r = screen(&p, &p).unwrap();
    assert_eq!(r.cuts.len(), 2);
    assert_eq!(r.cuts[0].hi, 0);
    assert_ne!(r.cuts[0].original[0], r.cuts[1].original[0]);
    r.cuts[1].original[0] = r.cuts[0].original[0];
    assert_eq!(check_cuts(&p, &p, &r.cuts).unwrap_err().code, "path");
    let dead = vm(b"!u1\nbr0 1 1\nret 0 0 0\n");
    assert_eq!(screen(&dead, &dead).unwrap_err().code, "coverage");
}

#[test]
fn budget_no_gain_seed_failure_and_immutable_inputs() {
    let c = Case::new(b"!u1\r\n  ret 0\t0 1  \r\n");
    c.run("zero", 0);
    c.run("no-gain", 8);
    assert_eq!(c.posts("zero"), c.posts("no-gain"));
    assert_eq!(c.posts("zero").len(), 1);
    fs::write(c.0.join("U/post.trame"), b"!u1\nret 1 0 1\n").unwrap();
    let bad = c.run("seed", 1);
    assert!(String::from_utf8_lossy(&bad.stderr).contains("k=1 "));
    assert_eq!(c.posts("seed").len(), 1);
    for dest in ["zero", "U/nested", "U/../escape"] {
        assert_eq!(c.cli(dest, 0).status().unwrap().code(), Some(4))
    }
    assert_eq!(c.cli("over", 17).status().unwrap().code(), Some(4));
    let missing = c
        .cli("partial", 1)
        .env("RIVO_OPT_EMITTER", "absent")
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(5));
    assert!(!c.0.join("partial").exists());
    let path = c.0.join("U/source.um16");
    let mut bytes = read(&path);
    bytes[9] = 1;
    fs::write(&path, bytes).unwrap();
    assert_eq!(c.cli("out", 1).status().unwrap().code(), Some(4));
    assert!(!c.0.join("out").exists());
}

#[test]
fn rejects_alias_paths_and_extra_entries() {
    let c = Case::new(SPLIT);
    let u = c.0.join("U");
    let extra = u.join("extra");
    fs::write(&extra, b"x").unwrap();
    assert_eq!(Unit::load(&u).err().unwrap().code, "shape");
    fs::remove_file(extra).unwrap();
    fs::hard_link(u.join("source.um16"), c.0.join("alias")).unwrap();
    assert_eq!(Unit::load(&u).err().unwrap().code, "link");
    #[cfg(unix)]
    {
        let alias = c.0.join("symlink");
        std::os::unix::fs::symlink(&u, &alias).unwrap();
        assert_eq!(Unit::load(&alias).err().unwrap().code, "link");
    }
}
#[test]
fn plans_are_closed() {
    let nested = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
    assert_eq!(
        Plan::parse(nested.as_bytes()).unwrap_err().status,
        "unresolved"
    );
    for s in [
        "[[0 'F0F0F0F0']]",
        "[[4 '01020304'] [0 '01020304']]",
        "[[0 '12345678'] [0 '12345678']]",
        "[[2 '01020304']]",
        "[[0 '']]",
        "[[0 '010']]",
        "[[0 '01']]",
        "[[0 '12345678' 1]]",
        "[[18446744073709551615 '12345678']]",
    ] {
        assert!(
            Plan::parse(PLAN.replace("[]", s).as_bytes()).is_err(),
            "{s}"
        );
    }
    for s in [
        PLAN.replace("0000000000010000", "fffffffffffffffc"),
        PLAN.replace("base", "base x base"),
        PLAN.replace("pins []", "pins [] alias x"),
        PLAN.replace("rv64i/1", "other"),
        format!("{PLAN} -"),
    ] {
        assert!(Plan::parse(s.as_bytes()).is_err())
    }
    for t in ["x86-64/1", "aarch64/1", "rv64i/1"] {
        assert!(Plan::parse(PLAN.replace("rv64i/1", t).as_bytes()).is_ok())
    }
}
#[test]
fn every_opcode_aliases_wrap_and_bounds() {
    let src=b"!u1\nconst 1 65535\nmov 2 0\naddw 2 2 1\nsubw 3 2 0\nule 4 3 1\neq 5 0 2\nand 6 3 1\nxor 7 6 6\nor 8 7 0\nshr 9 8 15\nshl 10 8 15\nmulw 11 8 8\nult 12 0 11\nbr0 12 15\njmp 15\nret 11 10 9\n";
    let c = Case::new(src);
    c.run("ops", 1);
    let posts = c.posts("ops");
    assert_eq!(posts.len(), 2);
    let p = vm(src);
    let q = vm(&posts[1]);
    for k in 0..=u16::MAX {
        assert_eq!(p.run(k).result, [k.wrapping_mul(k), k << 15, k >> 15]);
        assert_eq!(p.run(k).result, q.run(k).result);
    }
    for bad in [
        "!u1\nret 0 0 0\nshl 0 0 16\nret 0 0 0\n",
        "!u1\nret 0 0 0\njmp 1\n",
        "!u1\nmov 1 16\nret 1 1 1\n",
        "!u1\n",
    ] {
        assert!(Program::from_source(bad.as_bytes()).is_err())
    }
    let full = format!("!u1\n{}ret 15 0 1\n", "mov 15 0\n".repeat(63));
    assert_eq!(vm(full.as_bytes()).instructions().len(), 64);
    assert!(Program::from_source(format!("{full}ret 0 0 0\n").as_bytes()).is_err());
}
#[test]
fn independent_schedule_and_overflow() {
    let src = b"!u1\nconst 1 65535\nconst 2 2\naddw 3 1 2\nmulw 4 0 2\naddw 0 0 3\nret 3 4 0\n";
    let c = Case::new(src);
    c.run("out", 5);
    let posts = c.posts("out");
    assert!(
        posts
            .iter()
            .any(|s| s.starts_with(b"!u1\nconst 2 2\nconst 1 65535\n"))
    );
    assert!(
        posts
            .iter()
            .any(|s| String::from_utf8_lossy(s).contains("shl 4 0 1"))
    );
    for s in posts {
        let p = vm(&s);
        for k in 0..=u16::MAX {
            assert_eq!(p.run(k).result, [1, k.wrapping_mul(2), k.wrapping_add(1)])
        }
    }
}
#[test]
#[ignore = "requires externally pinned real RIVO binaries"]
fn installed_composition() {
    for (name, profile) in [
        ("RIVO_RV", "rv64i/1"),
        ("RIVO_X64", "x86-64/1"),
        ("RIVO_ARM", "aarch64/1"),
    ] {
        let c = Case::new(SPLIT);
        fs::write(c.0.join("U/plan.trc"), PLAN.replace("rv64i/1", profile)).unwrap();
        let result = c
            .cli("real", 8)
            .env("RIVO_OPT_EMITTER", env::var_os(name).expect(name))
            .env(
                "RIVO_OPT_VERIFY",
                env::var_os("RIVO_VERIFY").expect("RIVO_VERIFY"),
            )
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stdout)
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("peer-screened"));
        let posts = c.posts("real");
        assert!(posts.len() > 1, "at least one checked alternative required");
        assert!(
            posts.iter().any(|s| !vm(s)
                .instructions()
                .iter()
                .any(|op| matches!(op, I::Br0(..)))),
            "masked alternative required"
        );
    }
}
