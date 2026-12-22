//! Optional installed checker. The trusted harness supplies an absolute path
//! and an independently obtained binary digest. No checker library is linked.
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, process::Command};
use trame_compact::parse;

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
