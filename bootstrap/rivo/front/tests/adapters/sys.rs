//! Optional packet-07 process adapter. Never load or execute image bytes.
use super::{Case, SIMPLE};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};
use trame_systems_ir_provisional::transport::record;
fn hash(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}
fn reply(rc: i32, raw: &[u8]) -> bool {
    let Ok(r) = record(raw) else { return false };
    r.as_object().is_some_and(|o| o.len() == 3)
        && r["detail"].is_string()
        && r["code"].as_str().is_some_and(|s| !s.is_empty())
        && matches!(
            (rc, r["status"].as_str()),
            (0, Some("ok")) | (4, Some("reject")) | (5, Some("unresolved")) | (6, Some("io"))
        )
}
fn image(raw: &[u8], code: &[u8], src: &[u8]) -> bool {
    let Ok(m) = record(raw) else { return false };
    if m.as_object().is_none_or(|o| o.len() != 7)
        || m["format"] != "rivo.sys-image/1"
        || m["abi"] != "rivo.sys-x64/1"
        || m["base"] != "0000000000010000"
        || m["code"].as_str() != Some(&hash(code))
        || m["source"].as_str() != Some(&hash(src))
        || m["entry"].as_u64().is_none_or(|n| n >= code.len() as u64)
    {
        return false;
    }
    let Some(sites) = m["sites"].as_array() else {
        return false;
    };
    let mut at = 0;
    for site in sites {
        let Some([m, f, s, start, end]) = site.as_array().map(Vec::as_slice) else {
            return false;
        };
        let Some(next) = end.as_u64() else {
            return false;
        };
        if ![m, f, s]
            .iter()
            .all(|n| n.as_str().is_some_and(|v| !v.is_empty()))
            || start.as_u64() != Some(at)
            || next <= at
        {
            return false;
        }
        at = next;
    }
    at == code.len() as u64
}
#[test]
fn explicit_response_double() {
    let ok = b"!1 (code compiled detail '' status ok)";
    assert!(reply(0, ok));
    assert!(!reply(4, ok));
    assert!(!reply(0, b"!1 (code ok status ok)"));
    assert!(reply(
        5,
        b"!1 (code budget detail 'human stop' status unresolved)"
    ));
    let data = format!(
        "!1 (abi rivo.sys-x64/1 base '0000000000010000' code '{}' entry 0 format rivo.sys-image/1 sites [[M f r 0 2]] source '{}')",
        hash(b"XX"),
        hash(b"test")
    );
    let valid = |text: &str| image(text.as_bytes(), b"XX", b"test");
    assert!(valid(&data));
    assert!(!valid(&data.replace("0 2", "1 2")));
    assert!(!valid(&data.replace("entry 0", "entry 2")));
    assert!(!image(data.as_bytes(), b"Xx", b"test"));
    assert!(!image(data.as_bytes(), b"XX", b"TEST"));
}
#[test]
#[ignore = "requires externally pinned RIVO_SYS and RIVO_SYS_SHA256"]
fn installed_sys() {
    let path = std::env::var_os("RIVO_SYS").unwrap();
    let exe = Path::new(&path);
    assert!(exe.is_absolute() && exe.symlink_metadata().unwrap().is_file());
    assert_eq!(
        hash(&fs::read(exe).unwrap()),
        std::env::var("RIVO_SYS_SHA256").unwrap()
    );
    let c = Case::new();
    c.write(&[("M", SIMPLE)], "[c [] []]");
    c.cli(0, "front.validated");
    let out = c.0.join("image");
    let r = Command::new(exe)
        .arg("compile")
        .arg(c.output())
        .arg(&out)
        .output()
        .unwrap();
    let rc = r.status.code().unwrap();
    assert!(reply(rc, &r.stdout), "{r:?}");
    assert_eq!(rc, 0, "{}", String::from_utf8_lossy(&r.stdout));
    let code = out.join("code.bin");
    let manifest = out.join("manifest.trc");
    assert_eq!(fs::read_dir(&out).unwrap().count(), 2);
    for p in [&code, &manifest] {
        assert!(p.symlink_metadata().unwrap().is_file())
    }
    assert!(image(
        &fs::read(&manifest).unwrap(),
        &fs::read(&code).unwrap(),
        &fs::read(c.manifest()).unwrap()
    ));
    fs::remove_file(manifest).unwrap();
    fs::remove_file(code).unwrap();
    fs::remove_dir(out).unwrap();
}
