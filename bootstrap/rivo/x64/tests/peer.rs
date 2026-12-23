//! Optional installed checker. The trusted harness supplies an absolute path
//! and an independently obtained binary digest. No checker library is linked.
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, process::Command};
use trame_compact::parse;

const PLAN: &[u8] = b"!1 (base '0000000000010000' format rivo.m2/1 pins [] profile x86-64/1)";
const LEAVES: &[(&str, &[u8])] = &[
    ("fields", b"!u1\nconst 1 127\nconst 2 31\nshr 3 0 12\nshr 4 0 7\nand 4 4 2\nand 5 0 1\nret 3 4 5\n"),
    ("polynomial", b"!u1\nconst 1 65535\naddw 2 0 1\nmulw 2 2 0\nsubw 2 2 1\nmulw 3 2 2\nret 3 2 0\n"),
    ("alias", b"!u1\nshl 2 0 15\nmov 1 2\nshr 2 2 15\nshl 3 1 0\nshr 4 3 0\nxor 4 4 0\nor 4 4 2\nret 1 2 4\n"),
    ("predicates", b"!u1\nconst 1 65535\naddw 2 0 1\nsubw 3 0 1\nult 4 2 3\nule 5 3 0\neq 6 2 1\nret 4 5 6\n"),
    ("copies", b"!u1\nmov 2 0\nconst 0 65535\naddw 0 0 2\nret 2 15 2\n"),
];

fn leaf_image(src: &[u8]) -> Vec<u8> {
    trame_bootstrap::Bootstrap::installed()
        .unwrap()
        .interpret(src, 264)
        .unwrap()
        .image
        .unwrap()
}

#[test]
fn leaf_costs() {
    use rivo_x64::{Inputs, Selection, plan};
    for &(name, src) in LEAVES {
        let bytes = leaf_image(src);
        let emit = |mode| {
            plan(Inputs {
                source: src,
                um16: &bytes,
                post: src,
                plan: PLAN,
            })
            .unwrap()
            .select(mode)
            .unwrap()
            .seal()
            .unwrap()
            .submit()
            .unwrap()
        };
        let p = emit(Selection::Packed);
        let q = emit(Selection::Auto);
        let old = parse(&p.cut(0).unwrap()).unwrap();
        let new = parse(&q.cut(0).unwrap()).unwrap();
        assert_eq!((p.cut_count(), q.cut_count()), (1, 1));
        assert_eq!(old["ticks"], new["ticks"]);
        assert_eq!(old["source"], new["source"]);
        let steps = old["physicalSteps"].as_u64().unwrap();
        let selected = new["physicalSteps"].as_u64().unwrap();
        let report = parse(&q.evidence().unwrap()).unwrap();
        assert!(report["lanes"].as_array().unwrap().is_empty());
        assert_eq!(report["arithmeticFlags"], name != "copies");
        println!(
            "{name} bytes {} -> {}, modeled instructions {steps} -> {selected}, ticks {}",
            p.code().len(),
            q.code().len(),
            new["ticks"].as_u64().unwrap()
        );
        assert!(q.code().len() < p.code().len());
        assert!(selected < steps);
    }
}

fn identity(dir: &Path) -> Vec<(std::ffi::OsString, Vec<u8>)> {
    let mut files = fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            assert!(e.file_type().unwrap().is_file());
            (e.file_name(), fs::read(e.path()).unwrap())
        })
        .collect::<Vec<_>>();
    files.sort();
    files
}
fn verify(u: &Path, out: &Path, report: &Path, expected: i32) {
    let exe = env::var_os("RIVO_VERIFY").expect("trusted verifier path");
    let path = Path::new(&exe);
    assert!(path.is_absolute() && fs::symlink_metadata(path).unwrap().is_file());
    assert_eq!(
        format!("{:x}", Sha256::digest(fs::read(path).unwrap())),
        env::var("RIVO_VERIFY_SHA256").unwrap()
    );
    assert!(!report.try_exists().unwrap());
    let before = (identity(u), identity(out));
    let mut command = Command::new(path);
    let args = env::var("RIVO_VERIFY_ARGS").unwrap_or_else(|_| "check U OUT".to_owned());
    let mut supplied = [false; 2];
    for key in args.split_ascii_whitespace() {
        match key {
            "U" => {
                supplied[0] = true;
                command.arg(u);
            }
            "OUT" => {
                supplied[1] = true;
                command.arg(out);
            }
            "REPORT" => {
                command.arg(report);
            }
            _ => {
                command.arg(key);
            }
        }
    }
    assert_eq!(supplied, [true, true]);
    let r = command.output().unwrap();
    assert_eq!(before, (identity(u), identity(out)));
    let v = parse(&r.stdout).unwrap();
    assert!(r.stdout.starts_with(b"!1 "));
    assert_eq!(v.as_object().unwrap().len(), 3);
    for f in ["code", "detail", "status"] {
        assert!(v[f].as_str().is_some())
    }
    assert_eq!(r.status.code(), Some(expected), "{v:?}");
    assert_eq!(
        v["status"],
        if expected == 0 { "ok" } else { "reject" },
        "{v:?}"
    );
}
#[test]
#[ignore = "requires externally pinned RIVO-05 and a new RIVO_CASE directory"]
fn installed_checker() {
    let root = std::path::PathBuf::from(env::var_os("RIVO_CASE").unwrap());
    assert!(root.is_absolute());
    fs::create_dir(&root).unwrap();
    let u = root.join("U");
    let out = root.join("OUT");
    fs::create_dir(&u).unwrap();
    let src = include_bytes!("../../../../examples/split.trame");
    let image = trame_bootstrap::Bootstrap::installed()
        .unwrap()
        .interpret(src, 264)
        .unwrap()
        .image
        .unwrap();
    fs::write(u.join("source.um16"), image).unwrap();
    fs::write(u.join("source.trame"), src).unwrap();
    fs::write(u.join("post.trame"), src).unwrap();
    fs::write(
        u.join("plan.trc"),
        b"!1 (base '0000000000010000' format rivo.m2/1 pins [[15 '89fa']] profile x86-64/1)",
    )
    .unwrap();
    let s = rivo_x64::emit(&u, &out).unwrap();
    verify(&u, &out, &root.join("good"), 0);
    for &(name, source) in LEAVES {
        let dir = root.join(name);
        let input = dir.join("U");
        let output = dir.join("OUT");
        fs::create_dir(&dir).unwrap();
        fs::create_dir(&input).unwrap();
        fs::write(input.join("source.um16"), leaf_image(source)).unwrap();
        fs::write(input.join("source.trame"), source).unwrap();
        fs::write(input.join("post.trame"), source).unwrap();
        fs::write(input.join("plan.trc"), PLAN).unwrap();
        rivo_x64::emit(&input, &output).unwrap();
        verify(&input, &output, &dir.join("good"), 0);
    }
    for (i, (name, offset)) in [("code.bin", 7), ("target.trc", 0), ("map.trc", 0)]
        .into_iter()
        .enumerate()
    {
        let dir = root.join(format!("changed-{i}"));
        fs::create_dir(&dir).unwrap();
        for (f, data) in [
            ("code.bin", s.code()),
            ("target.trc", s.target()),
            ("map.trc", s.map()),
        ] {
            let mut v = data.to_vec();
            if name == f {
                v[offset] ^= 1
            }
            fs::write(dir.join(f), v).unwrap();
        }
        verify(&u, &dir, &root.join(format!("bad-{i}")), 4);
    }
}
