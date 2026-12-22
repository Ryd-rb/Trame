//! Public chapter 15 interchange probes. Every control must first be accepted by
//! the installed peer. A different refusal never counts as the expected one.
use super::*;
use std::fs;
use trame_wire::compact::{self, Value};

const DATA: &[u8] = include_bytes!(
    "../../../../progress/provisional/isa-models/rvmodel-02/work/tests/lowering.trc"
);
const SOURCE: &[u8] = include_bytes!("../../../../examples/split.trame");
// Public chapter 09 control. Keep the original program and image in U.
const MASK: &[u8] = b"!u1\nconst 1 2048\nult 2 1 0\nconst 3 1\nsubw 3 2 3\nand 4 0 3\nsubw 5 1 0\nand 5 5 3\nret 2 4 5\n";
fn post(region: &Value) -> &'static [u8] {
    if get(&region["id"]) == "rv-mask" {
        MASK
    } else {
        SOURCE
    }
}
const IMAGE: &[u8] =
    include_bytes!("../../../../progress/provisional/self-host/encoder-01/work/example/split.um16");

fn get(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn shapes(name: &str) -> (&'static str, &'static [usize], &'static [usize]) {
    match name {
        "rv-split" => (
            "addi slli bltu sub addi addi jal addi addi addi",
            &[4; 10],
            &[0, 0, 2, 3, 4, 5, 5, 6, 7, 7],
        ),
        "rv-mask" => (
            "addi slli sltu addi and sub and addi",
            &[4; 8],
            &[0, 0, 1, 3, 4, 5, 6, 7],
        ),
        "x86-split" => (
            "cmp ja mov sub mov mov jmp mov mov mov",
            &[6, 2, 5, 2, 2, 5, 2, 5, 5, 5],
            &[1, 2, 0, 3, 4, 5, 5, 6, 7, 7],
        ),
        "arm-split" => (
            "movz subs b.cond sub orr movz b movz movz movz",
            &[4; 10],
            &[0, 1, 2, 3, 4, 5, 5, 6, 7, 7],
        ),
        _ => panic!("unknown fixture"),
    }
}

fn probe(region: &Value, mutation: Option<&Value>) -> [Vec<u8>; 3] {
    let (ops, widths, pcs) = shapes(get(&region["id"]));
    let mut image = hex(get(&region["image"])).unwrap();
    let mut names: Vec<_> = ops.split_ascii_whitespace().collect();
    if let Some(m) = mutation {
        let at = m["patch"][0].as_u64().unwrap() as usize;
        let patch = hex(get(&m["patch"][1])).unwrap();
        image.resize(image.len().max(at + patch.len()), 0);
        image[at..at + patch.len()].copy_from_slice(&patch);
        if m["id"].as_str() == Some("rv-no-multiply") {
            names[5] = "mul"
        }
    }
    let mut offset = 0;
    let mut rows = Vec::new();
    let mut spans = Vec::new();
    for ((name, &width), &pc) in names.into_iter().zip(widths).zip(pcs) {
        let end = offset + width;
        let encoded = image[offset..end].iter().fold(String::new(), |mut s, b| {
            use std::fmt::Write;
            write!(s, "{b:02x}").unwrap();
            s
        });
        rows.push((offset, name, encoded));
        spans.push([pc, offset, end]);
        offset = end;
    }
    if offset < image.len() {
        rows.push((offset, "ret", "c3".into()));
        spans.push([64, offset, image.len()])
    }
    let profile = get(&region["profile"]);
    let base = "0000000000010000";
    let plan = compact::encode(
        &value!({"base":base,"format":"rivo.m2/1","profile":profile,"pins":region["pins"]}),
    )
    .unwrap();
    let stream = value!({"format":"rivo.target/1","profile":profile,"rows":rows});
    let map = value!({"format":"rivo.map/1","profile":profile,"base":base,"plan":hash(&plan),"post":hash(post(region)),"source":hash(SOURCE),"um16":hash(IMAGE),"spans":spans});
    [
        image,
        compact::encode(&stream).unwrap(),
        compact::encode(&map).unwrap(),
    ]
}

fn run_all(verifier: Option<PathBuf>) {
    let fixture = compact::parse(DATA).unwrap();
    assert_eq!(get(&fixture["program"]["sha256"]), hash(SOURCE));
    let root = std::env::temp_dir().join(format!(
        "rivo-vectors-{}-{}",
        std::process::id(),
        verifier.is_some()
    ));
    let stage = io::Stage::new(&root).unwrap();
    let mut count = 0;
    for r in fixture["regions"].as_array().unwrap() {
        let id = get(&r["id"]);
        let u = stage.path().join(id);
        fs::create_dir(&u).unwrap();
        let plan=compact::encode(&value!({"base":"0000000000010000","format":"rivo.m2/1","profile":r["profile"],"pins":r["pins"]})).unwrap();
        for (f, data) in crate::unit::FILES
            .into_iter()
            .zip([SOURCE, IMAGE, post(r), &plan])
        {
            io::put(&u, f, data).unwrap()
        }
        let unit = Unit::load(&u).unwrap();
        let paths = crate::replay::screen(&unit.source, &unit.post).unwrap();
        assert_eq!(paths.cuts.len(), 2);
        for (c, w) in paths
            .cuts
            .iter()
            .zip(fixture["logical"].as_array().unwrap())
        {
            assert_eq!(Some(u64::from(c.lo)), w["first"].as_u64());
            assert_eq!(Some(u64::from(c.hi)), w["last"].as_u64());
            let steps = c
                .original
                .iter()
                .map(|s| [s.pc, s.outcome as u8])
                .collect::<Vec<_>>();
            assert_eq!(compact::to_value(steps).unwrap(), w["steps"]);
        }
        let check = |m: Option<&Value>| {
            let files = probe(r, m);
            let projected = projection(&unit, post(r), &files);
            if let Some(m) = m
                && get(&m["expect"]).starts_with("pin ")
            {
                let e = projected.unwrap_err();
                assert_eq!(e.code, "pin.conflict");
                assert_eq!(e.detail, get(&m["expect"]));
            } else {
                projected.unwrap();
            }
            if let Some(exe) = &verifier {
                let name = m.map(|v| get(&v["id"])).unwrap_or("control");
                let dir = stage.path().join(format!("{id}-{name}"));
                fs::create_dir(&dir).unwrap();
                for (file, data) in OUTPUT.into_iter().zip(&files) {
                    io::put(&dir, file, data).unwrap()
                }
                let result = invoke(exe, "check", &u, &dir, Duration::from_secs(30));
                unit.unchanged(&u, post(r)).unwrap();
                assert_eq!(files, blobs(&dir).unwrap());
                if m.is_some() {
                    let err = result.unwrap_err();
                    assert_eq!(err.code, "peer.reject");
                    let expected = match name {
                        "rv-clobber" => "clobber",
                        "rv-order" => "input 1 ",
                        "rv-jump" => "input 0 ",
                        "rv-no-multiply" | "x86-trailing" => "encoding",
                        "x86-bad-edge" => "destination",
                        "x86-equal-move" => "pin",
                        "x86-unknown" | "arm-unknown" => "undefined",
                        "arm-bad-bound" => "input 0 ",
                        "arm-pin" => "pin",
                        _ => panic!("unknown mutation"),
                    };
                    assert!(err.detail.contains(expected), "{name} {:?}", err);
                } else {
                    result.unwrap()
                }
            }
        };
        check(None);
        for m in fixture["mutants"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| get(&m["region"]) == id && m["patch"].is_array())
        {
            check(Some(m));
            count += 1;
        }
    }
    assert_eq!(count, 11); // source-ticks is exercised at the cut boundary.
}
#[test]
fn public_projections_and_pins() {
    run_all(None)
}
#[test]
#[ignore = "requires externally pinned verifier accepting public projections"]
fn installed_mutants() {
    run_all(Some(
        std::env::var_os("RIVO_VERIFY").expect("RIVO_VERIFY").into(),
    ))
}
