use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn root() -> PathBuf {
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "case-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&dir).unwrap();
    dir
}
fn invoke(paths: &[PathBuf], private: bool, exit: i32) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rivo-scheck"));
    cmd.arg("check")
        .args(paths)
        .env_remove("RIVO_SCHECK_INPUTS");
    if private {
        cmd.env("RIVO_SCHECK_INPUTS", "private-readonly-v1");
    }
    let result = cmd.output().unwrap();
    let s = String::from_utf8(result.stdout).unwrap();
    assert_eq!(result.status.code(), Some(exit), "{s}");
    assert!(
        s.starts_with("!1 (code ")
            && !s.contains('\n')
            && s.ends_with(&format!(
                " status {})",
                match exit {
                    0 => "ok",
                    4 => "reject",
                    5 => "unresolved",
                    6 => "io",
                    _ => panic!(),
                }
            ))
    );
}
fn vector(n: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("vectors")
        .join(n)
}
#[test]
fn literal_x64_and_read_only_port() {
    let root = root();
    let out = root.join("image");
    fs::create_dir(&out).unwrap();
    let source = vector("echo");
    let j = root.join("job.trc");
    let r = root.join("result.trc");
    // Independent fixed x64 vector, counted by hand. No test assembler.
    let b: [u8; 84] = [
        0x48, 0xc7, 7, 0, 0, 0, 0, 0xe8, 5, 0, 0, 0, 0xe9, 67, 0, 0, 0, 0x48, 0x83, 0x7f, 16, 0,
        0x0f, 0x84, 49, 0, 0, 0, 0x48, 0x8b, 0x87, 48, 0, 0, 0, 0x48, 0x89, 0x87, 0, 16, 0, 0,
        0x48, 0x8b, 0x87, 56, 0, 0, 0, 0x48, 0x89, 0x87, 8, 16, 0, 0, 0x48, 0xff, 0x4f, 16, 0x48,
        0xff, 0x47, 32, 0xb8, 130, 0, 0, 0, 0xba, 1, 0, 0, 0, 15, 11, 195, 0x48, 0xc7, 7, 1, 0, 0,
        0,
    ];
    fs::write(out.join("code.bin"), b).unwrap();
    let m = format!(
        "!1 (abi rivo.sys-x64/1 base '0000000000010000' code '{}' entry 0 format rivo.sys-image/1 sites [[host host entry 0 17] [Echo run done 17 77] [host host fuel 77 84]] source '{}')",
        sha(&b),
        sha(&fs::read(source.join("manifest.trc")).unwrap())
    );
    fs::write(out.join("manifest.trc"), &m).unwrap();
    fs::write(
        &j,
        "!1 (args [[int '7']] buffers [] format rivo.job/1 fuel 1)",
    )
    .unwrap();
    let answer = "!1 (buffers [] format rivo.result/1 returns [[int '7']] status ok ticks 1 trace [[Echo run done]])";
    fs::write(&r, answer).unwrap();
    let mut paths = [source, out.clone(), j.clone(), r.clone()];
    invoke(&paths, false, 5);
    invoke(&paths, true, 0);
    assert_eq!(fs::read(out.join("code.bin")).unwrap(), b);
    assert_eq!(fs::read_to_string(out.join("manifest.trc")).unwrap(), m);
    assert_eq!(fs::read_to_string(&r).unwrap(), answer);
    fs::write(&r, answer.replace("ticks 1", "ticks 0")).unwrap();
    invoke(&paths, true, 4);
    paths[3] = root.join("missing");
    invoke(&paths, true, 6);
    paths[3] = j.clone();
    invoke(&paths, true, 4);
    paths[3] = out.join("..").join("result.trc");
    invoke(&paths, true, 4);
    paths[3] = r;
    fs::hard_link(&j, root.join("alias")).unwrap();
    invoke(&paths, true, 4);
}
#[test]
#[ignore = "requires externally pinned packet 7 and isolated launcher"]
fn packet7() {
    // No shell. Both the installed peer and the input directory are pinned by the caller.
    assert_eq!(
        std::env::var("RIVO_SCHECK_INPUTS").unwrap(),
        "private-readonly-v1"
    );
    let sys = PathBuf::from(std::env::var_os("RIVO_SYS").unwrap());
    assert!(sys.is_absolute() && sys.is_file() && !sys.is_symlink());
    assert_eq!(
        sha(&fs::read(&sys).unwrap()),
        std::env::var("RIVO_SYS_SHA256").unwrap()
    );
    let tmp = root();
    let s = vector("scan");
    let out = tmp.join("out");
    let status = Command::new(sys)
        .arg("compile")
        .arg(&s)
        .arg(&out)
        .status()
        .unwrap();
    assert!(status.success());
    invoke(
        &[s, out, vector("scan-job.trc"), vector("scan-result.trc")],
        true,
        0,
    );
}

#[test]
fn audit_challenge_requires_fresh_independent_check() {
    let root = root();
    let frozen = root.join("frozen");
    let image = root.join("compiler");
    fs::create_dir(&frozen).unwrap();
    fs::create_dir(&image).unwrap();
    fs::create_dir(root.join("host")).unwrap();
    for item in fs::read_dir(vector("echo")).unwrap() {
        let item = item.unwrap();
        fs::copy(item.path(), frozen.join(item.file_name())).unwrap();
    }
    let b: [u8; 84] = [
        0x48, 0xc7, 7, 0, 0, 0, 0, 0xe8, 5, 0, 0, 0, 0xe9, 67, 0, 0, 0, 0x48, 0x83, 0x7f, 16, 0,
        0x0f, 0x84, 49, 0, 0, 0, 0x48, 0x8b, 0x87, 48, 0, 0, 0, 0x48, 0x89, 0x87, 0, 16, 0, 0,
        0x48, 0x8b, 0x87, 56, 0, 0, 0, 0x48, 0x89, 0x87, 8, 16, 0, 0, 0x48, 0xff, 0x4f, 16, 0x48,
        0xff, 0x47, 32, 0xb8, 130, 0, 0, 0, 0xba, 1, 0, 0, 0, 15, 11, 195, 0x48, 0xc7, 7, 1, 0, 0,
        0,
    ];
    fs::write(image.join("code.bin"), b).unwrap();
    fs::write(image.join("manifest.trc"),format!("!1 (abi rivo.sys-x64/1 base '0000000000010000' code '{}' entry 0 format rivo.sys-image/1 sites [[host host entry 0 17] [Echo run done 17 77] [host host fuel 77 84]] source '{}')",sha(&b),sha(&fs::read(frozen.join("manifest.trc")).unwrap()))).unwrap();
    let job = root.join("job.trc");
    let result = root.join("result.trc");
    let request = root.join("request.trc");
    fs::write(
        &job,
        "!1 (args [[int '7']] buffers [] format rivo.job/1 fuel 1)",
    )
    .unwrap();
    let good = "!1 (buffers [] format rivo.result/1 returns [[int '7']] status ok ticks 1 trace [[Echo run done]])";
    fs::write(&result, good).unwrap();
    fs::write(
        root.join("dependencies.trc"),
        "!1 (files [] format rivo.deps/1)",
    )
    .unwrap();
    let binding = "ab".repeat(32);
    let valid = format!(
        "!1 (binding '{binding}' format rivo.replay/1 generation 1 operation check policy '{}')",
        "cd".repeat(32)
    );
    fs::write(&request, &valid).unwrap();
    let write = |p: &Path, data: &str| {
        let mut perm = fs::metadata(p).unwrap().permissions();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            perm.set_mode(0o600);
        }
        #[cfg(windows)]
        #[allow(
            clippy::permissions_set_readonly_false,
            reason = "Windows-only fixture attribute; Unix explicitly uses owner-only mode above"
        )]
        perm.set_readonly(false);
        fs::set_permissions(p, perm).unwrap();
        fs::write(p, data).unwrap();
        let mut perm = fs::metadata(p).unwrap().permissions();
        perm.set_readonly(true);
        fs::set_permissions(p, perm).unwrap();
    };
    let run = |exit: i32, detail: &str| {
        let out = Command::new(env!("CARGO_BIN_EXE_rivo-scheck-audit"))
            .current_dir(&root)
            .arg("check")
            .args([&frozen, &image, &job, &result])
            .env_clear()
            .output()
            .unwrap();
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(exit), "{text}");
        assert!(text.contains(detail), "{text}");
        text
    };
    run(4, "audit-readonly");
    for dir in [&root, &frozen, &image] {
        for entry in fs::read_dir(dir).unwrap() {
            let p = entry.unwrap().path();
            if p.is_file() {
                let mut perm = fs::metadata(&p).unwrap().permissions();
                perm.set_readonly(true);
                fs::set_permissions(p, perm).unwrap();
            }
        }
    }
    let receipt = run(0, "translation.checked");
    assert!(receipt.contains(&binding));
    write(&result, &good.replace("ticks 1", "ticks 0"));
    let denial = run(4, &binding);
    assert_ne!(receipt, denial);
    write(&result, good);
    for bad in [
        valid.replace("generation 1", "generation 3"),
        valid.replace("operation check", "operation run"),
        valid.replace("policy", "extra 0 policy"),
    ] {
        write(&request, &bad);
        run(4, "status reject");
    }
    write(&request, &valid);
    write(
        &job,
        "!1 (args [[int '7']] buffers [] format rivo.job/1 fuel 0)",
    );
    write(
        &result,
        "!1 (buffers [] format rivo.result/1 returns [] status fuel ticks 0 trace [])",
    );
    run(5, "fuel");
}
