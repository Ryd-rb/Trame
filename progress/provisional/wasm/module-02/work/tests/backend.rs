use std::{
    io::Write,
    process::{Command, Stdio},
};
use trame_wasm::{lower, verify_parts};
use trame_wire::compact::{self, Value, value};

fn source(code: Value) -> Vec<u8> {
    let mut out = String::from("!u1\n");
    for row in code.as_array().unwrap() {
        out.push_str(
            &row.as_array()
                .unwrap()
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| v.as_u64().unwrap().to_string())
                })
                .collect::<Vec<_>>()
                .join(" "),
        );
        out.push('\n');
    }
    out.into_bytes()
}
fn case(name: &str, code: Value, exhaustive: bool) -> Value {
    let source = source(code);
    let c = lower(&source).unwrap();
    c.verify().unwrap();
    value!({"name":name,"exhaustive":exhaustive,"source":String::from_utf8(source.clone()).unwrap(),"preopt":String::from_utf8(source.clone()).unwrap(),"postopt":String::from_utf8(source).unwrap(),"target":String::from_utf8(c.target().into()).unwrap(),"map":String::from_utf8(c.map().into()).unwrap(),"binary":c.binary()})
}
#[test]
fn engine_domain_and_aliasing() {
    let split: Value = compact::parse(include_bytes!(
        "../../../../../../implementation/wire/vectors/split.trame"
    ))
    .unwrap();
    let mut cases = vec![
        case("split", split["code"].clone(), true),
        case(
            "quadratic",
            value!([
                ["mulw", 1, 0, 0],
                ["addw", 1, 1, 0],
                ["const", 2, 65535],
                ["subw", 2, 2, 0],
                ["shr", 3, 0, 7],
                ["mov", 0, 1],
                ["ret", 0, 2, 3]
            ]),
            true,
        ),
        case(
            "crossing",
            value!([
                ["const", 1, 32768],
                ["ult", 2, 0, 1],
                ["br0", 2, 5],
                ["eq", 3, 0, 15],
                ["br0", 3, 7],
                ["xor", 0, 0, 1],
                ["jmp", 8],
                ["addw", 0, 0, 1],
                ["ret", 0, 2, 3]
            ]),
            true,
        ),
        case(
            "converging",
            value!([["br0", 0, 1], ["ret", 0, 0, 0]]),
            true,
        ),
        case("single", value!([["ret", 0, 0, 15]]), true),
    ];
    let mut maximum = vec![value!(["mov", 15, 0]); 63];
    maximum.push(value!(["ret", 15, 0, 15]));
    cases.push(case("maximum64", value!(maximum), true));
    for op in [
        "addw", "subw", "mulw", "ule", "ult", "eq", "and", "or", "xor",
    ] {
        for (a, b, c) in [(0, 0, 0), (0, 0, 1), (0, 1, 0), (1, 0, 1), (2, 0, 1)] {
            cases.push(case(
                &format!("{op}-{a}-{b}-{c}"),
                value!([["const", 1, 65535], [op, a, b, c], ["ret", a, 0, 1]]),
                false,
            ));
        }
    }
    for op in ["shl", "shr"] {
        for shift in [0, 1, 7, 15] {
            cases.push(case(
                &format!("{op}-{shift}"),
                value!([[op, 0, 0, shift], ["ret", 0, 0, 0]]),
                false,
            ));
        }
    }
    let mut child = Command::new("node")
        .arg(format!("{}/tests/engine.mjs", env!("CARGO_MANIFEST_DIR")))
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&compact::to_vec(&cases).unwrap())
        .unwrap();
    assert!(child.wait().unwrap().success());
}
#[test]
fn sealed_bindings_and_invalid_sources() {
    let raw = source(value!([
        ["const", 1, 65535],
        ["addw", 0, 0, 1],
        ["ret", 0, 1, 0]
    ]));
    let c = lower(&raw).unwrap();
    verify_parts(&raw, c.target(), c.binary(), c.map()).unwrap();
    for index in 0..c.binary().len() {
        let mut changed = c.binary().to_vec();
        changed[index] ^= 1;
        assert!(verify_parts(&raw, c.target(), &changed, c.map()).is_err());
    }
    for code in [
        value!([]),
        value!([["jmp", 0], ["ret", 0, 0, 0]]),
        value!([["ret", 0, 0, 0], ["mov", 0, 1]]),
        value!([["shl", 0, 0, 16], ["ret", 0, 0, 0]]),
        value!([["ret", 16, 0, 0]]),
    ] {
        assert!(lower(&source(code)).is_err());
    }
    let mut map: Value = compact::from_slice(c.map()).unwrap();
    map["cuts"][0]["tick_delta"] = value!(0);
    assert!(
        verify_parts(
            &raw,
            c.target(),
            c.binary(),
            &compact::to_vec(&map).unwrap()
        )
        .is_err()
    );
    assert!(trame_wire::parse_record(trame_wire::Kind::Program, c.binary()).is_err());
    assert!(trame_vm::Program::from_image(c.binary()).is_err());
    let attachments = trame_wasm::request::attachments(&c).unwrap();
    for a in &attachments {
        assert_eq!(
            trame_wasm::request::resolve(&attachments, a.reference()).unwrap(),
            a.bytes()
        );
    }
}

#[test]
fn absolute_cut_offsets_account_for_final_bytes_and_administrative_ops() {
    let c = lower(include_bytes!(
        "../../../../../../implementation/wire/vectors/split.trame"
    ))
    .unwrap();
    let bytes = c.binary();
    fn leb(bytes: &[u8], p: &mut usize) -> usize {
        let mut n = 0;
        let mut s = 0;
        loop {
            let b = bytes[*p];
            *p += 1;
            n |= usize::from(b & 127) << s;
            s += 7;
            if b & 128 == 0 {
                return n;
            }
        }
    }
    let mut p = 8;
    loop {
        let id = bytes[p];
        p += 1;
        let len = leb(bytes, &mut p);
        if id == 10 {
            break;
        }
        p += len;
    }
    assert_eq!(leb(bytes, &mut p), 1);
    let length = leb(bytes, &mut p);
    let end = p + length;
    assert_eq!(leb(bytes, &mut p), 1);
    assert_eq!(leb(bytes, &mut p), 16);
    assert_eq!(bytes[p], 0x7f);
    p += 1;
    let mut offsets = Vec::new();
    while p < end {
        offsets.push(p);
        let op = bytes[p];
        p += 1;
        match op {
            0x02 => {
                assert_eq!(bytes[p], 0x40);
                p += 1;
            }
            0x41 | 0x20 | 0x21 | 0x0c | 0x0d => {
                while bytes[p] & 128 != 0 {
                    p += 1;
                }
                p += 1;
            }
            _ => {}
        }
    }
    offsets.push(p);
    assert_eq!(p, end);
    assert_eq!(p, bytes.len());
    let map: trame_wasm::Map = compact::from_slice(c.map()).unwrap();
    let target: trame_wasm::Target = compact::from_slice(c.target()).unwrap();
    assert_eq!(target.ops.len() + 1, offsets.len());
    let mut accounted = vec![0; target.ops.len()];
    for cut in &map.cuts {
        assert_eq!(cut.binary_start, offsets[cut.target_start]);
        assert_eq!(cut.binary_end, offsets[cut.target_end]);
        for count in &mut accounted[cut.target_start..cut.target_end] {
            *count += 1;
        }
    }
    for administrative in map.administrative_ops {
        accounted[administrative] += 1;
    }
    assert!(accounted.iter().all(|count| *count == 1));
}

#[test]
fn review_byte_fixtures_are_refused_at_canonical_producer_seam() {
    let c = lower(include_bytes!("../fixtures/source.trame")).unwrap();
    let fixtures: Value = compact::from_slice(include_bytes!("negative-vectors.trc")).unwrap();
    for fixture in fixtures["fixtures"].as_array().unwrap() {
        let bytes: Vec<u8> = compact::from_value(fixture["binary"].clone()).unwrap();
        assert!(
            verify_parts(c.source(), c.target(), &bytes, c.map()).is_err(),
            "{}",
            fixture["name"]
        );
    }
}
#[test]
fn source_transport_identity_and_profile_are_enforced() {
    let raw = include_bytes!("../fixtures/source.trame");
    let alternate = String::from_utf8(raw.to_vec())
        .unwrap()
        .replace(' ', "\t")
        .replace('\n', "\r\n");
    let a = lower(raw).unwrap();
    let b = lower(alternate.as_bytes()).unwrap();
    assert_eq!(a.binary(), b.binary());
    assert_eq!(a.target(), b.target());
    assert_ne!(a.references().unwrap()[0], b.references().unwrap()[0]);
    assert_ne!(a.map(), b.map());
    for bad in [
        br#"{"format":"um.program/1","profile":"UM16","code":[["ret",0,0,0]]}"#.as_slice(),
        b"!1 (format um.program/1 profile UM16 code [[ret 0 0 0]])",
        b"!u2\nret 0 0 0\n",
    ] {
        assert!(lower(bad).is_err());
    }
}
