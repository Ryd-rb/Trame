//! Explicit transport doubles only. The test binary doubles as the child so
//! no test peer is installed alongside the product or resolved through PATH.
use rivo_opt::{
    peer::Peers,
    unit::{FILES, Unit, hash},
};
use std::{
    env, fs,
    path::Path,
    process::{self, Command},
    time::Duration,
};
use trame_wire::compact::{self, value};

fn respond(code: &str, status: &str, detail: &str, rc: i32) -> ! {
    print!(
        "{}",
        compact::to_string(&value!({"code":code,"detail":detail,"status":status})).unwrap()
    );
    process::exit(rc)
}

fn child(verb: &str, u: &Path, e: &Path, mode: &str) -> ! {
    let unit = Unit::load(u).unwrap();
    if verb == "emit" {
        match mode {
            "crash" => process::exit(19),
            "junk" => {
                print!("garbage");
                process::exit(0)
            }
            "huge" => {
                print!("{}", "x".repeat(compact::LIMIT + 1));
                process::exit(0)
            }
            "mismatch" => respond("bad", "reject", "peer", 0),
            "human" => respond("ask_human", "unresolved", "meaning", 5),
            "deny" => respond("clobber", "reject", "x4", 4),
            "alter" => fs::write(u.join("source.um16"), b"bad").unwrap(),
            _ => {}
        }
        fs::create_dir(e).unwrap();
        let data = [0x89u8, 0xfa];
        fs::write(e.join("code.bin"), data).unwrap();
        let word = if mode == "row" { "8bd7" } else { "89fa" };
        let row =
            value!({"format":"rivo.target/1","profile":"x86-64/1","rows":[[0u64,"mov",word]]});
        let end = if mode == "span" { 1u64 } else { 2 };
        let m = value!({"base":unit.plan.base,"format":"rivo.map/1","profile":"x86-64/1",
            "source":hash(&unit.raw[0]),"um16":hash(&unit.raw[1]),"post":hash(&unit.raw[2]),
            "plan":if mode=="binding"{hash(b"x")}else{hash(&unit.raw[3])},"spans":[[0u64,0u64,end]]});
        for (f, v) in [("target.trc", row), ("map.trc", m)] {
            fs::write(e.join(f), compact::encode(&v).unwrap()).unwrap()
        }
        if mode == "extra" {
            fs::write(e.join("extra"), b"x").unwrap()
        }
    } else {
        assert_eq!(verb, "check");
        assert_eq!(fs::read(e.join("code.bin")).unwrap(), [0x89, 0xfa]);
        match mode {
            "tamper" => fs::write(e.join("code.bin"), [0x8b, 0xd7]).unwrap(),
            "deny-verify" => respond("undefined", "reject", "undefined read", 4),
            "reject-edit" if unit.raw[2] != unit.raw[0] => {
                respond("reject", "reject", "bad edit", 4)
            }
            _ => {}
        }
    }
    respond("double", "ok", "fixture-only", 0)
}

fn main() {
    let args: Vec<_> = env::args_os().collect();
    if args.len() == 4 && (args[1] == "emit" || args[1] == "check") {
        child(
            args[1].to_str().unwrap(),
            Path::new(&args[2]),
            Path::new(&args[3]),
            &env::var("RIVO_DOUBLE").unwrap_or_default(),
        );
    }
    let root = env::temp_dir().join(format!("rivo-process-{}", process::id()));
    fs::create_dir(&root).unwrap();
    let u = root.join("U");
    fs::create_dir(&u).unwrap();
    let src = b"!u1\nmov 1 0\nret 1 1 1\n".as_slice();
    let image = b"UM16\x01\x00\x02\x00\x02\x01\x00\x00\x12\x01\x01\x01".as_slice();
    let plan = b"!1 (base '0000000000010000' format rivo.m2/1 pins [[0 '89fa']] profile x86-64/1)"
        .as_slice();
    for (name, data) in FILES.into_iter().zip([src, image, src, plan]) {
        fs::write(u.join(name), data).unwrap()
    }
    let exe = env::current_exe().unwrap();
    // Copies of cargo-built executables may be hard-linked by the build tool.
    let peer = root.join(format!("double{}", env::consts::EXE_SUFFIX));
    fs::copy(&exe, &peer).unwrap();
    let run = |mode: &str, expected: i32, code: &str| {
        let retained = || {
            fs::read_dir(&root)
                .unwrap()
                .filter(|d| {
                    d.as_ref()
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".rivo-opt-")
                })
                .count()
        };
        let before = retained();
        let dest = root.join(mode);
        let result = Command::new(env!("CARGO_BIN_EXE_rivo-opt"))
            .arg("search")
            .arg(&u)
            .arg(&dest)
            .env("RIVO_DOUBLE", mode)
            .env("RIVO_OPT_BUDGET", "1")
            .env("RIVO_OPT_EMITTER", &peer)
            .env("RIVO_OPT_VERIFY", &peer)
            .output()
            .unwrap();
        let msg = compact::parse(&result.stdout).unwrap();
        assert_eq!(result.status.code(), Some(expected), "{mode} {msg:?}");
        assert_eq!(msg["code"].as_str(), Some(code), "{mode} {msg:?}");
        assert_eq!(dest.exists(), expected == 0);
        if expected == 0 {
            assert!(msg["detail"].as_str().unwrap().contains("peer-screened"));
            assert_eq!(dest.join("0001").exists(), mode == "pass");
        }
        assert_eq!(retained(), before + usize::from(mode == "extra"));
    };
    for (mode, rc, code) in [
        ("pass", 0, "searched"),
        ("reject-edit", 0, "searched"),
        ("alter", 4, "changed"),
        ("junk", 5, "peer.record"),
        ("crash", 5, "peer.record"),
        ("huge", 5, "peer.size"),
        ("mismatch", 5, "peer.protocol"),
        ("human", 5, "peer.unresolved"),
        ("deny", 4, "peer.reject"),
        ("extra", 4, "shape"),
        ("span", 4, "peer.span"),
        ("binding", 4, "peer.binding"),
        ("row", 4, "peer.row"),
        ("tamper", 4, "peer.changed"),
        ("deny-verify", 4, "peer.reject"),
    ] {
        run(mode, rc, code)
    }
    let ports = Peers {
        emitter: peer.clone(),
        verifier: peer.clone(),
        timeout: Duration::ZERO,
    };
    let unit = Unit::load(&u).unwrap();
    let error = ports
        .assess(&unit, src, &u, &root.join("timeout"))
        .unwrap_err();
    assert_eq!(error.code, "peer.timeout");
    for (i, pin) in ["0 '8bd7'", "1 fa", "0 '89'", "2 '89fa'"]
        .iter()
        .enumerate()
    {
        fs::write(
            u.join("plan.trc"),
            String::from_utf8_lossy(plan).replace("0 '89fa'", pin),
        )
        .unwrap();
        run(&format!("pin{i}"), 4, "pin.conflict");
    }
    fs::remove_dir_all(&root).unwrap();
}
