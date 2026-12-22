use rivo_x64::{branch, encode_rr};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;
use std::process::Command;
use trame_bootstrap::Bootstrap;
use trame_compact::parse;

#[test]
fn shared_library_signatures_and_bytes() {
    type Rr = fn(&str, u8, u8, u8) -> Result<Vec<u8>, String>;
    type Branch = fn(Option<u8>, i32) -> Result<Vec<u8>, String>;
    let rr: Rr = encode_rr;
    let j: Branch = branch;
    assert_eq!(rr("mov", 32, 2, 7).unwrap(), [0x89, 0xfa]);
    assert_eq!(rr("imul", 64, 10, 3).unwrap(), [0x4c, 0x0f, 0xaf, 0xd3]);
    assert_eq!(rr("sub", 64, 15, 12).unwrap(), [0x4d, 0x29, 0xe7]);
    assert_eq!(j(Some(4), -6).unwrap(), [15, 0x84, 250, 255, 255, 255]);
    for (name, op) in [
        ("mov", 137),
        ("add", 1),
        ("sub", 41),
        ("and", 33),
        ("or", 9),
        ("xor", 49),
        ("cmp", 57),
        ("test", 133),
        ("imul", 175),
    ] {
        for w in [32, 64] {
            for d in 0..16 {
                for s in 0..16 {
                    let (g, m) = if op == 175 { (d, s) } else { (s, d) };
                    let rex = 64 + 8 * u8::from(w == 64) + (g / 8) * 4 + m / 8;
                    let mut expected = vec![];
                    if rex != 64 {
                        expected.push(rex)
                    }
                    if op == 175 {
                        expected.push(15)
                    }
                    expected.extend([op, 192 + (g % 8) * 8 + (m % 8)]);
                    assert_eq!(rr(name, w, d, s).unwrap(), expected);
                }
            }
        }
    }
    for cc in (0..16).map(Some).chain([None]) {
        for delta in [i32::MIN, -129, -128, -1, 0, 127, 128, i32::MAX] {
            let mut v = cc.map_or_else(|| vec![233], |c| vec![15, 128 + c]);
            v.extend(delta.to_le_bytes());
            assert_eq!(j(cc, delta).unwrap(), v);
        }
    }
    assert!(j(Some(16), 0).is_err());
    for (op, w, d, s) in [
        ("mov", 16, 1, 1),
        ("xchg", 64, 1, 1),
        ("mov", 32, 16, 0),
        ("cmp", 32, 0, 16),
    ] {
        assert!(rr(op, w, d, s).is_err());
    }
}

fn invoke(input: &Path, out: &Path, exit: i32) {
    let result = Command::new(env!("CARGO_BIN_EXE_rivo-x64"))
        .arg("emit")
        .arg(input)
        .arg(out)
        .output()
        .unwrap();
    let v = parse(&result.stdout).unwrap();
    assert_eq!(result.status.code(), Some(exit), "{v:?}");
    assert_eq!(v.as_object().unwrap().len(), 3);
    assert_eq!(
        v["status"],
        match exit {
            0 => "ok",
            4 => "reject",
            5 => "unresolved",
            _ => "io",
        }
    );
}
#[test]
fn exact_closed_files_and_refusals() {
    let root = std::env::temp_dir().join(format!(
        "rivo-port-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let u = root.join("in put");
    fs::create_dir(&u).unwrap();
    let src = include_bytes!("../../../../examples/split.trame");
    let image = Bootstrap::installed()
        .unwrap()
        .interpret(src, 264)
        .unwrap()
        .image
        .unwrap();
    let p = "!1 (profile x86-64/1 pins [[15 '89fa']] format rivo.m2/1 base '0000000000010000')\r\n";
    for (n, b) in [
        ("source.trame", src.as_slice()),
        ("source.um16", &image),
        ("post.trame", src),
        ("plan.trc", p.as_bytes()),
    ] {
        fs::write(u.join(n), b).unwrap()
    }
    let out = root.join("out");
    invoke(&u, &out, 0);
    assert_eq!(fs::read_dir(&out).unwrap().count(), 3);
    let code = fs::read(out.join("code.bin")).unwrap();
    assert_eq!(code.len(), 39);
    let map = parse(&fs::read(out.join("map.trc")).unwrap()).unwrap();
    assert_eq!(map["plan"], format!("{:x}", Sha256::digest(p.as_bytes())));
    let target = parse(&fs::read(out.join("target.trc")).unwrap()).unwrap();
    assert_eq!(target["rows"][4][2], "89fa");
    let mut end = 0;
    for s in map["spans"].as_array().unwrap() {
        assert_eq!(s[1], end);
        end = s[2].as_u64().unwrap();
        assert!(s[1].as_u64().unwrap() < end);
    }
    assert_eq!(end, 39);
    invoke(&u, &out, 4);
    assert_eq!(fs::read(out.join("code.bin")).unwrap(), code);
    let no = root.join("absent");
    invoke(&u, &u.join("out"), 4);
    invoke(&u, &u.join("..").join("absent"), 4);
    invoke(&no, &root.join("other"), 6);
    fs::write(u.join("extra"), b"x").unwrap();
    invoke(&u, &no, 4);
    fs::remove_file(u.join("extra")).unwrap();
    fs::hard_link(u.join("post.trame"), root.join("link")).unwrap();
    invoke(&u, &no, 4);
    fs::remove_file(root.join("link")).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&u, root.join("alias")).unwrap();
        invoke(&root.join("alias"), &no, 4);
        fs::remove_file(root.join("alias")).unwrap();
    }
    for bad in [
        p.replace("x86-64/1", "rv64i/1"),
        p.replace("pins", "'p\\u{69}ns' [] pins"),
        p.replace("base", "other 0 base"),
        p.replace("!1 ", "!s1 "),
        p.replace("89fa", "8bd7"),
    ] {
        fs::write(u.join("plan.trc"), bad).unwrap();
        invoke(&u, &no, 4);
        assert!(!no.exists());
    }
    fs::write(u.join("plan.trc"), p).unwrap();
    fs::write(u.join("source.um16"), &image[..image.len() - 1]).unwrap();
    invoke(&u, &no, 4);
    fs::write(u.join("source.um16"), image).unwrap();
    for post in [
        "!u1\n",
        "!u1\nret 0 0 0\nshl 2 0 16\nret 0 0 0\n",
        "!u1\njmp 0\nret 0 1 2\n",
        "!u1\nret 0 16 1\n",
        "!u1\nmov 0 0\n",
    ] {
        fs::write(u.join("post.trame"), post).unwrap();
        invoke(&u, &no, 4);
    }
    fs::write(u.join("post.trame"), vec![b' '; 32769]).unwrap();
    invoke(&u, &no, 5);
    assert!(!no.exists());
    for (dir, names) in [
        (
            &u,
            &["source.trame", "source.um16", "post.trame", "plan.trc"][..],
        ),
        (&out, &["code.bin", "target.trc", "map.trc"][..]),
    ] {
        for n in names {
            fs::remove_file(dir.join(n)).unwrap()
        }
        fs::remove_dir(dir).unwrap();
    }
    fs::remove_dir(root).unwrap();
}
