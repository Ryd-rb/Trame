use super::*;
use std::{fs, path::Path, process::Command};
fn install(dir: &Path, c: &Closure) {
    fs::create_dir(dir).unwrap();
    for (name, data) in c {
        fs::write(dir.join(name), data).unwrap()
    }
}
fn invoke(u: &Path, out: &Path, exit: i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_rivo-verify"))
        .arg("check")
        .arg(u)
        .arg(out)
        .output()
        .unwrap();
    let s = String::from_utf8(o.stdout).unwrap();
    assert_eq!(o.status.code(), Some(exit), "{s} {:?}", o.stderr);
    assert_eq!(s.lines().count(), 1);
    let v: wire::Value = wire::from_slice(s.as_bytes()).unwrap();
    assert_eq!(s.trim_end(), wire::to_string(&v).unwrap());
    assert!(s.contains(match exit {
        0 => "status ok",
        4 => "status reject",
        5 => "status unresolved",
        _ => "status io",
    }));
}
#[test]
fn cli_closed_read_only() {
    let tmp = tempfile::tempdir().unwrap();
    let u = tmp.path().join("unit with spaces");
    let out = tmp.path().join("sealed");
    let fixture = &public().regions[2];
    let (a, b) = witness(fixture, &fixture.image, true);
    install(&u, &a);
    install(&out, &b);
    invoke(&u, &out, 0);
    for (name, data) in &b {
        assert_eq!(fs::read(out.join(name)).unwrap(), *data)
    }
    invoke(&u, &out.join("..").join("sealed"), 4);
    invoke(&u, &tmp.path().join("absent"), 6);
    fs::write(out.join("results.trc"), b"!1 +").unwrap();
    invoke(&u, &out, 4);
    fs::remove_file(out.join("results.trc")).unwrap();
    let plan = u.join("plan.trc");
    for h in [
        "{}",
        "!1 (a 0 '\\u{61}' 1)",
        "!1 () ~",
        "!1 (profile rv64i/1)",
        "!1 (base 0001)",
    ] {
        fs::write(&plan, h).unwrap();
        invoke(&u, &out, 4)
    }
    fs::write(&plan, format!("!1 {}0{}", "[".repeat(129), "]".repeat(129))).unwrap();
    invoke(&u, &out, 5);
    fs::write(&plan, &a["plan.trc"]).unwrap();
}
#[test]
#[cfg_attr(windows, ignore = "requires hard-link creation permission")]
fn link_refusals() {
    let tmp = tempfile::tempdir().unwrap();
    let u = tmp.path().join("U");
    let out = tmp.path().join("OUT");
    let fixture = &public().regions[2];
    let (a, b) = witness(fixture, &fixture.image, true);
    install(&u, &a);
    install(&out, &b);
    fs::hard_link(out.join("code.bin"), tmp.path().join("other.bin")).unwrap();
    invoke(&u, &out, 4);
    #[cfg(unix)]
    {
        fs::remove_file(tmp.path().join("other.bin")).unwrap();
        std::os::unix::fs::symlink(&out, tmp.path().join("link")).unwrap();
        invoke(&u, &tmp.path().join("link"), 4);
    }
}

#[test]
#[ignore = "requires externally pinned real peers, set RIVO_RV, RIVO_X64 and RIVO_ARM"]
fn installed_peers() {
    for (var, p) in [
        ("RIVO_RV", "rv64i/1"),
        ("RIVO_X64", "x86-64/1"),
        ("RIVO_ARM", "aarch64/1"),
    ] {
        let exe = std::path::PathBuf::from(std::env::var_os(var).expect("peer missing"));
        assert!(exe.is_absolute() && exe.is_file());
        for text in [SPLIT, b"!u1\nret 0 0 0\n", b"!u1\nmulw 1 0 0\nret 0 1 1\n"] {
            let tmp = tempfile::tempdir().unwrap();
            let u = tmp.path().join("U");
            let out = tmp.path().join("OUT");
            let files = unit(text, text, p, &[]);
            install(&u, &files);
            let res = Command::new(&exe)
                .arg("emit")
                .arg(&u)
                .arg(&out)
                .output()
                .unwrap();
            assert!(
                res.status.success(),
                "{var}: {:?}",
                String::from_utf8_lossy(&res.stdout)
            );
            let status: wire::Value = wire::from_slice(&res.stdout).unwrap();
            assert_eq!(status["status"], wire::Value::String("ok".into()));
            for (name, data) in files {
                assert_eq!(fs::read(u.join(name)).unwrap(), data)
            }
            invoke(&u, &out, 0);
        }
    }
}
