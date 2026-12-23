use super::*;
use isa::Inst::*;
const SPLIT: &[u8] = include_bytes!("../../../../examples/split.trame");
const FIXTURE: &[u8] = include_bytes!(
    "../../../../progress/provisional/isa-models/rvmodel-02/work/tests/lowering.trc"
);
const PLAN: &[u8] = b"!1 (base '0000000000010000' format rivo.m2/1 pins [] profile x86-64/1)";
fn prepare(source: &[u8], post: &[u8], p: &[u8]) -> Result<Plan> {
    let b = Bootstrap::installed()
        .unwrap()
        .interpret(source, 264)
        .unwrap();
    let data = b.image.unwrap_or_default();
    plan(Inputs {
        source,
        um16: &data,
        post,
        plan: p,
    })
}
fn compile(source: &[u8], mode: Selection) -> Result<Submission> {
    prepare(source, source, PLAN)?
        .select(mode)?
        .seal()?
        .submit()
}
#[test]
fn split_and_mutations() {
    let f = compact::parse(FIXTURE).unwrap();
    let x = &f["regions"][2];
    let mut p = compact::parse(PLAN).unwrap();
    p["pins"] = x["pins"].clone();
    let pinned = record(p).unwrap();
    let original = prepare(SPLIT, SPLIT, &pinned)
        .unwrap()
        .select(Selection::Auto)
        .unwrap()
        .seal()
        .unwrap()
        .submit()
        .unwrap();
    assert_eq!(hex(&original.code), x["image"].as_str().unwrap());
    assert_eq!(original.cut_count(), 2);
    for (i, (ticks, n)) in [(6, 7), (5, 5)].into_iter().enumerate() {
        let cut = compact::parse(&original.cut(i).unwrap()).unwrap();
        assert_eq!(cut["source"], f["logical"][i]["steps"]);
        assert_eq!(cut["ticks"], ticks);
        assert_eq!(cut["physicalSteps"], n);
        let pcs = cut["binary"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t[1].clone())
            .collect();
        assert_eq!(Value::Array(pcs), x["paths"][i]);
    }
    let variant = compile(SPLIT, Selection::ReverseCopy).unwrap();
    assert_eq!(&variant.code[15..17], &[0x8b, 0xd7]);
    let e = prepare(SPLIT, SPLIT, &pinned)
        .unwrap()
        .select(Selection::ReverseCopy)
        .unwrap()
        .seal()
        .err()
        .unwrap();
    assert_eq!(e.code, "pin");
    assert_eq!(e.detail, "pin 15 expected 89fa got 8bd7");
    let mut count = 0;
    for m in f["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["region"] == "x86-split")
    {
        let mut layout = Layout {
            bytes: original.code.clone(),
            offsets: original.seal.layout.offsets.clone(),
        };
        let off = m["patch"][0].as_u64().unwrap() as usize;
        let s = m["patch"][1].as_str().unwrap();
        let data = (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        layout
            .bytes
            .resize(layout.bytes.len().max(off + data.len()), 0);
        layout.bytes[off..off + data.len()].copy_from_slice(&data);
        let error = decode::decode(&layout)
            .and_then(|ops| decode::check(&ops))
            .and_then(|_| check_pins(&layout, &[(15, "89fa".into())]).map_err(|e| e.detail))
            .unwrap_err();
        assert!(error.starts_with(m["expect"].as_str().unwrap()), "{error}");
        count += 1;
    }
    assert_eq!(count, 4);
    let s = compile(SPLIT, Selection::Packed).unwrap();
    assert_eq!(s.cut_count(), 2);
    let rows = compact::parse(&s.evidence().unwrap()).unwrap();
    assert_eq!(rows["lanes"].as_array().unwrap().len(), 16);
    assert_eq!(rows["first"][0][2], value!([0, 2049]));
}

#[test]
fn full_pressure_and_decisions() {
    let mut src = String::from("!u1\n");
    for i in 1..16 {
        src.push_str(&format!("const {i} {}\n", 65536 - i))
    }
    // All sixteen registers are live at the first addition. Every subsequent
    // operation is a permutation of the input, including multiply by an odd value.
    for i in 1..16 {
        src.push_str(&format!("addw 0 0 {i}\n"));
    }
    for i in 0..33 {
        let op = ["xor", "subw", "mulw", "addw"][i % 4];
        let cell = 1 + 2 * (i % 8);
        src.push_str(&format!("{op} 0 0 {cell}\n"));
    }
    src.push_str("ret 15 0 7\n");
    let s = compile(src.as_bytes(), Selection::Packed).unwrap();
    assert_eq!(s.runs.cuts[0].ticks, 64);
    let auto = prepare(src.as_bytes(), src.as_bytes(), PLAN)
        .unwrap()
        .select(Selection::Auto)
        .unwrap();
    assert!(auto.packed);
    assert_eq!(auto.seal().unwrap().layout.bytes, s.code);
    src.push_str("ret 0 1 2\n");
    let b = Bootstrap::installed().unwrap();
    assert_eq!(b.interpret(src.as_bytes(), 264).unwrap().status, 5);
    let one = compile(b"!u1\nret 0 1 15\n", Selection::Packed).unwrap();
    assert_eq!(one.runs.cuts[0].ticks, 1);
    let same = b"!u1\nbr0 0 1\njmp 2\nret 0 0 0\n";
    let x = compile(same, Selection::Auto).unwrap();
    assert_eq!(x.cut_count(), 2);
    for (i, edge) in ["taken", "fallthrough"].iter().enumerate() {
        let row = compact::parse(&x.cut(i).unwrap()).unwrap();
        assert!(
            row["target"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t[2] == *edge)
        );
    }
    let early = b"!u1\nbr0 0 2\nret 0 1 0\nret 0 0 1\n";
    assert_eq!(compile(early, Selection::Packed).unwrap().cut_count(), 2);
}
#[test]
fn overlap_partitions() {
    for dst in [0, 15] {
        for instr in [
            format!("mov {dst} 0"),
            format!("shr {dst} 0 0"),
            format!("shr {dst} 0 15"),
            format!("shl {dst} 0 0"),
            format!("shl {dst} 0 15"),
        ] {
            let program = format!("!u1\n{instr}\nret {dst} 0 15\n");
            compile(program.as_bytes(), Selection::Packed).unwrap();
        }
    }
    // All five equality partitions of (destination, left, right), including
    // adjacent lanes and different banks. Return the updated cell and both inputs.
    for &(d, b, c) in &[(0, 0, 0), (0, 0, 1), (1, 0, 1), (15, 0, 0), (15, 0, 1)] {
        for op in [3, 4, 5, 6, 7, 8, 9, 12, 13, 18] {
            let ret = [18, d, b, c];
            let mut rows = vec![[1, 1, 255, 255], [1, 15, 2, 128]];
            if op != 18 {
                rows.push([op, d, b, c])
            }
            rows.push(ret);
            let stream = isa::select(&rows).unwrap();
            let l = isa::seal(&stream.ops).unwrap();
            let loaded = decode::decode(&l).unwrap();
            assert_eq!(loaded, stream.ops);
            decode::check(&loaded).unwrap();
            replay::compare(&rows, &rows, &stream.ops, &loaded).unwrap();
            let leaf = leaf::select(&rows).unwrap();
            let loaded = decode::decode(&isa::seal(&leaf.ops).unwrap()).unwrap();
            assert_eq!(loaded, leaf.ops);
            decode::check(&loaded).unwrap();
            replay::compare(&rows, &rows, &leaf.ops, &loaded).unwrap();
        }
    }
}
#[test]
fn state_and_ranges() {
    assert_eq!(Word(2, 9).bytes(0).unwrap(), [0x41, 0x0f, 0xb7, 0xd1]);
    assert_eq!(
        decode::check(&[Rr("cmp", 32, 7, 7), Set(4, 8), Word(0, 8)]).unwrap_err(),
        "undefined read"
    );
    let nested = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
    assert_eq!(
        prepare(SPLIT, SPLIT, nested.as_bytes())
            .err()
            .unwrap()
            .status,
        "unresolved"
    );
    assert_eq!(decode::check(&[Set(4, 0)]).unwrap_err(), "stale flags");
    assert_eq!(
        decode::check(&[Rr("cmp", 32, 7, 7), Mov(0, 0), Set(4, 0)]).unwrap_err(),
        "stale flags"
    );
    assert_eq!(
        decode::check(&[Rr("cmp", 32, 7, 7), Set(4, 0), Rr("mov", 64, 1, 0)]).unwrap_err(),
        "undefined read"
    );
    assert_eq!(decode::check(&[Mov(4, 0)]).unwrap_err(), "clobber");
    assert_eq!(
        decode::decode(&Layout {
            bytes: vec![15, 148, 198],
            offsets: vec![0, 3]
        })
        .unwrap_err(),
        "byte register"
    );
    let s = b"!u1\nconst 1 65535\nmulw 1 1 1\nshl 2 0 15\nshr 3 2 0\nret 1 2 3\n";
    compile(s, Selection::Packed).unwrap();
    let dead = compile(b"!u1\nret 0 1 2\nret 1 2 3\n", Selection::Packed)
        .err()
        .unwrap();
    assert_eq!(
        (dead.code, dead.detail.as_str()),
        ("state", "dead instruction")
    );
    let never = compile(b"!u1\nbr0 1 1\nret 0 1 2\n", Selection::Packed)
        .err()
        .unwrap();
    assert_eq!(never.code, "replay");
    assert_eq!(
        never.detail,
        "coverage source pc 0 missing nonzero/fallthrough"
    );
    let p = String::from_utf8_lossy(PLAN).replace("0000000000010000", "ffffffffffffffff");
    let e = prepare(SPLIT, SPLIT, p.as_bytes())
        .unwrap()
        .select(Selection::Auto)
        .unwrap()
        .seal()
        .err()
        .unwrap();
    assert_eq!(e.code, "address");
    for pins in [
        "[[16 fa]]",
        "[[15 '89']]",
        "[[15 '89fa'] [16 fa]]",
        "[[15 '89FA']]",
        "[[2 '']]",
        "[[0 '81ff000800007710'] [0 aa]]",
    ] {
        let p = String::from_utf8_lossy(PLAN).replace("[]", pins);
        assert!(
            prepare(SPLIT, SPLIT, p.as_bytes())
                .and_then(|p| p.select(Selection::Auto)?.seal())
                .is_err()
        )
    }
}
#[test]
fn optimized_paths_still_cost_original_ticks() {
    let post=b"!u1\nconst 1 2048\nule 2 0 1\nconst 3 1\nsubw 4 3 2\nsubw 5 1 0\nmulw 5 5 2\nmulw 6 0 2\nret 4 6 5\n";
    let s = prepare(SPLIT, post, PLAN)
        .unwrap()
        .select(Selection::Auto)
        .unwrap()
        .seal()
        .unwrap()
        .submit()
        .unwrap();
    assert_eq!(s.cut_count(), 2);
    assert!(!s.seal.selected.packed);
    let c = compact::parse(&s.cut(1).unwrap()).unwrap();
    assert_eq!(c["lo"], 2049);
    assert_eq!(c["ticks"], 5);
    let mut wrong = c.clone();
    wrong["ticks"] = value!(6);
    let err = s.check_cut(1, &record(wrong).unwrap()).unwrap_err();
    assert_eq!(err.detail, "ticks 2049");
    s.check_cut(1, &s.cut(1).unwrap()).unwrap();
    assert_eq!(c["postopt"].as_array().unwrap().len(), 8);
    let different = String::from_utf8_lossy(post).replace("ule", "ult");
    let e = prepare(SPLIT, different.as_bytes(), PLAN)
        .unwrap()
        .select(Selection::Packed)
        .unwrap()
        .seal()
        .unwrap()
        .submit()
        .err()
        .unwrap();
    assert!(e.detail.starts_with("result 2048 postopt"));
}

#[test]
fn leaf_pins_and_bad_projection() {
    let src = b"!u1\naddw 1 0 0\nret 1 0 15\n";
    let packed = compile(src, Selection::Packed).unwrap();
    let end = packed.seal.layout.offsets[1];
    let mut pins = compact::parse(PLAN).unwrap();
    pins["pins"] = value!([[0, hex(&packed.code[..end])]]);
    let pinned = prepare(src, src, &record(pins).unwrap())
        .unwrap()
        .select(Selection::Auto)
        .unwrap()
        .seal()
        .unwrap()
        .submit()
        .unwrap();
    assert_eq!(pinned.code, packed.code);

    // Both producer streams agree on this deliberate narrowing error.
    // Comparison with the independently evaluated UM16 returns must fail.
    let mut s = prepare(src, src, PLAN)
        .unwrap()
        .select(Selection::Auto)
        .unwrap();
    for inst in &mut s.stream.ops {
        if let Word(d, r) = *inst {
            *inst = Zx(d, r);
        }
    }
    let error = s.seal().unwrap().submit().err().unwrap();
    assert_eq!(error.code, "replay");
    assert!(error.detail.starts_with("result 128 target"));
}
