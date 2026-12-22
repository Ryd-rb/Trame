//! Public replay port. This exercise cannot establish host isolation.
#![forbid(unsafe_code)]
use rivo_sys::compile;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};
use trame_wire::compact::{self, Value, value};

fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn raw(v: Value) -> Vec<u8> {
    compact::to_vec(&v).unwrap()
}
fn read_only(p: &Path, b: &[u8]) -> fs::Permissions {
    fs::write(p, b).unwrap();
    let permissions = p.metadata().unwrap().permissions();
    let mut ro = permissions.clone();
    ro.set_readonly(true);
    fs::set_permissions(p, ro).unwrap();
    permissions
}
fn erase(p: &Path, mode: fs::Permissions) {
    fs::set_permissions(p, mode).unwrap();
    fs::remove_file(p).unwrap();
}
fn hex(data: &[u8]) -> String {
    use std::fmt::Write;
    data.iter().fold(String::new(), |mut s, b| {
        write!(&mut s, "{b:02x}").unwrap();
        s
    })
}
#[test]
fn observed_bytes_challenge_and_path_guards() {
    let root = std::env::temp_dir().join(format!("rivo-observe-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let src = root.join("S");
    fs::create_dir(&src).unwrap();
    let module=b"!s1 (name A entry put decls [[fn put [ptr ptr] [u8] c [
       [entry [[s ptr] [p ptr]] [[b [[x u8]] [load u8] [s]] [a [] [store u8] [p x]]] [r ret [x]]]]]])";
    let m = raw(
        value!({"main":"A","format":"rivo.systems/1","modules":[["A","a.trame",digest(module)]],
        "signatures":[["c",["ptr","ptr"],["u8"]]]}),
    );
    fs::write(src.join("manifest.trc"), &m).unwrap();
    fs::write(src.join("a.trame"), module).unwrap();
    let frozen = compile(&src).unwrap();
    let frame = frozen.frame();
    let size = frame.len();
    let challenge = "a".repeat(64);
    let request = value!({"binding":challenge,"generation":1,"operation":"run","policy":"1".repeat(64),"format":"rivo.replay/1"});
    let job = value!({"format":"rivo.job/1","args":[["ptr",0,0],["ptr",1,0]],
      "buffers":[[size,hex(&frame),size,0],[4,"",0,4]],"fuel":3});
    let good = frozen.image().run(&raw(job.clone())).unwrap();
    let dir = root.join("op");
    let image = dir.join("compiler");
    let input = dir.join("job.trc");
    let result = dir.join("actual.trc");
    for (mode, rc) in [
        ("ok", 0),
        ("wrong-role", 4),
        ("path", 4),
        ("binding", 4),
        ("code", 4),
        ("service", 5),
        ("object", 4),
        ("frame", 4),
        ("out", 4),
        ("write", 5),
        ("grant", 4),
        ("budget", 5),
        ("extra", 4),
    ] {
        fs::create_dir(&dir).unwrap();
        fs::create_dir(&image).unwrap();
        fs::create_dir(dir.join("host")).unwrap();
        let mut req = request.clone();
        let mut j = job.clone();
        let mut code = frozen.image().bytes().to_vec();
        let mut manifest = compact::parse(&frozen.image().manifest().unwrap()).unwrap();
        let mut deps = value!({"files":[],"format":"rivo.deps/1"});
        match mode {
            "wrong-role" => req["operation"] = value!("check"),
            "binding" => manifest["source"] = value!("0".repeat(64)),
            "code" => {
                code[0] ^= 1;
                manifest["code"] = value!(digest(&code))
            }
            "service" => deps["files"] = value!([["unavailable", "1".repeat(64)]]),
            "object" => manifest["sites"][1][1] = value!("other"),
            "frame" => {
                let mut b = frame.clone();
                b[0] ^= 1;
                j["buffers"][0][1] = value!(hex(&b))
            }
            "grant" => j["buffers"][0][3] = value!(1),
            "budget" => j["fuel"] = value!(65537),
            "out" => fs::write(&result, b"kept").unwrap(),
            "extra" => fs::write(dir.join("unrelated"), b"kept").unwrap(),
            _ => {}
        }
        let mut inputs = vec![];
        for (p, bytes) in [
            (image.join("manifest.trc"), raw(manifest)),
            (image.join("code.bin"), code),
            (dir.join("request.trc"), raw(req)),
            (dir.join("dependencies.trc"), raw(deps)),
            (input.clone(), raw(j)),
        ] {
            let mode0 = read_only(&p, &bytes);
            if mode == "write" && p == input {
                fs::set_permissions(&p, mode0.clone()).unwrap()
            }
            inputs.push((p, bytes, mode0));
        }
        let r = Command::new(env!("CARGO_BIN_EXE_rivo-observe"))
            .current_dir(&dir)
            .env_clear()
            .arg("run")
            .arg(&image)
            .arg(&input)
            .arg(if mode == "path" {
                root.join("untrusted")
            } else {
                result.clone()
            })
            .output()
            .unwrap();
        let response = compact::parse(&r.stdout).unwrap();
        assert_eq!(r.status.code(), Some(rc), "{mode} {response:?}");
        if rc == 0 {
            assert_eq!(
                response,
                value!({"code":"run.observed","detail":challenge,"status":"ok"})
            );
            assert_eq!(fs::read(&result).unwrap(), good.result);
        } else {
            assert!(
                response["detail"]
                    .as_str()
                    .unwrap()
                    .starts_with(&format!("{challenge} "))
            );
            if mode == "out" {
                assert_eq!(fs::read(&result).unwrap(), b"kept")
            } else {
                assert!(!result.exists())
            }
            assert!(!root.join("untrusted").exists());
        }
        for (p, bytes, mode) in inputs {
            assert_eq!(fs::read(&p).unwrap(), bytes);
            erase(&p, mode);
        }
        if mode == "extra" {
            fs::remove_file(dir.join("unrelated")).unwrap()
        }
        if mode == "out" || rc == 0 {
            fs::remove_file(&result).unwrap()
        }
        fs::remove_dir(&image).unwrap();
        fs::remove_dir(dir.join("host")).unwrap();
        fs::remove_dir(&dir).unwrap();
    }
    fs::remove_file(src.join("manifest.trc")).unwrap();
    fs::remove_file(src.join("a.trame")).unwrap();
    fs::remove_dir(src).unwrap();
    fs::remove_dir(root).unwrap()
}
