use super::*;
use isa::{Inst, Op::*};
use trame_wire::{Kind, Record, parse_record};
const SPLIT: &[u8] = include_bytes!("../../../../examples/split.trame");
const FIXTURE: &[u8] = include_bytes!(
    "../../../../progress/provisional/isa-models/rvmodel-02/work/tests/lowering.trc"
);
fn plan(pins: &str) -> Vec<u8> {
    format!("!1 (base '0000000000010000' format rivo.m2/1 pins [{pins}] profile aarch64/1)")
        .into_bytes()
}
fn inputs(s: &[u8]) -> [Vec<u8>; 4] {
    let Record::Program(program) = parse_record(Kind::Program, s).unwrap().record().clone() else {
        panic!()
    };
    [
        s.to_vec(),
        trame_encode::emit(&program).unwrap(),
        s.to_vec(),
        plan(""),
    ]
}
fn unhex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
#[test]
fn chapter_15() {
    let mut raw = inputs(SPLIT);
    raw[3] = plan("[8 a8000054]");
    let c = submit(&raw).unwrap();
    let fixture = compact::parse(FIXTURE).unwrap();
    let region = fixture["regions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == "arm-split")
        .unwrap();
    assert_eq!(region["image"], hex(&c.code).as_str());
    assert_eq!(c.history.intervals, [(0, 2048, 0), (2049, 65535, 1)]);
    for (i, p) in c.history.paths.iter().enumerate() {
        assert_eq!(value!(p[0]), fixture["logical"][i]["steps"]);
        assert_eq!(
            value!(p[2].iter().map(|(pc, _)| pc * 4).collect::<Vec<_>>()),
            region["paths"][i]
        );
        assert_eq!(value!(p[0].len()), region["ticks"][i]);
    }
    let source = words(&raw[1]).unwrap();
    let target = isa::decode(&c.code).unwrap();
    let p = Plan::parse(&raw[3]).unwrap();
    let mut n = 0;
    for mutant in fixture["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["region"] == "arm-split")
    {
        let mut bytes = c.code.clone();
        let at = mutant["patch"][0].as_u64().unwrap() as usize;
        let patch = unhex(mutant["patch"][1].as_str().unwrap());
        bytes[at..at + patch.len()].copy_from_slice(&patch);
        let err = p
            .check_pins(&bytes)
            .and_then(|_| replay::screen(source, source, source, &target, &bytes).map(drop))
            .unwrap_err();
        assert!(
            err.detail.starts_with(mutant["expect"].as_str().unwrap()),
            "{err:?}"
        );
        n += 1;
    }
    assert_eq!(n, 3);
    let check_ticks = |claim: &Value| -> Result<()> {
        let ticks: Vec<usize> = compact::from_value(claim.clone()).map_err(unresolved)?;
        ensure(ticks.len() == c.history.intervals.len(), "ticks.shape")?;
        for (&(lo, _, id), charged) in c.history.intervals.iter().zip(ticks) {
            if c.history.paths[id][0].len() != charged {
                return Err(reject("ticks", format!("ticks {lo}")));
            }
        }
        Ok(())
    };
    check_ticks(&region["ticks"]).unwrap();
    let wrong = fixture["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "source-ticks")
        .unwrap();
    assert_eq!(
        check_ticks(&wrong["ticks"]).unwrap_err().detail,
        wrong["expect"].as_str().unwrap()
    );
    raw[3] = plan("[0 e303002a]");
    let packed = submit(&raw).unwrap();
    assert!(packed.code.len() > 40);
    assert_eq!(hex(&packed.code[..4]), "e303002a");
}
#[test]
fn register_pressure_wrapping_and_displacement() {
    let mut s = String::from("!u1\n");
    for i in 1..16 {
        s += &format!("const {i} {}\n", 65536 - i)
    }
    for i in 1..16 {
        s += &format!("addw 0 0 {i}\n")
    }
    for i in 0..33 {
        s += &format!("mulw {} {} {}\n", i % 16, i % 16, (i + 1) % 16)
    }
    s += "ret 15 0 15\n";
    let c = submit(&inputs(s.as_bytes())).unwrap();
    assert!(c.code.len() > 1024);
    assert_eq!(c.history.paths[0][0].len(), 64);
}
#[test]
fn all_operations() {
    let s=b"!u1\nconst 3 65535\nmov 1 0\naddw 0 0 3\nsubw 3 0 3\nule 5 0 3\neq 6 3 1\nand 7 3 1\nxor 8 7 5\nor 9 8 6\nshr 10 3 0\nshl 11 10 0\nshr 12 11 15\nshl 13 12 15\nmulw 14 9 13\nult 15 0 3\nbr0 12 18\njmp 17\nret 15 14 13\nret 6 8 11\n";
    let c = submit(&inputs(s)).unwrap();
    assert_eq!(c.history.paths.len(), 2);
    assert_eq!(c.history.intervals[1].0, 32768);
}
#[test]
fn overlap_classes() {
    // Partition a,b,c by equality, including a=b=c; preserve operands in packed lanes.
    for [d, b, c] in [[0, 0, 0], [0, 0, 1], [0, 1, 0], [0, 1, 1], [2, 0, 1]] {
        let mut s = String::from("!u1\nconst 1 65533\n");
        for op in [
            "addw", "subw", "mulw", "and", "or", "xor", "ult", "ule", "eq",
        ] {
            s += &format!("{op} {d} {b} {c}\n")
        }
        s += &format!("ret {d} {b} {c}\n");
        let raw = inputs(s.as_bytes());
        let program = words(&raw[1]).unwrap();
        let selected = select::emit(program, false).unwrap();
        let code = select::seal(&Plan::parse(&raw[3]).unwrap(), &selected).unwrap();
        replay::screen(program, program, program, &selected.resolved, &code).unwrap();
    }
}
#[test]
fn same_destination_and_eliminated_decision() {
    let mut raw = inputs(b"!u1\nbr0 0 1\nret 0 0 0\n");
    raw[2] = b"!u1\nret 0 0 0\n".to_vec();
    let c = submit(&raw).unwrap();
    assert_eq!(c.history.intervals, [(0, 0, 0), (1, 65535, 1)]);
    assert_eq!(c.history.paths[0][0][0].1, 1);
    assert_eq!(c.history.paths[1][0][0].1, 2);
    assert_eq!(c.history.paths[0][1].len(), 1);
    raw[2] = raw[0].clone();
    assert_eq!(submit(&raw).unwrap().history.paths.len(), 2);
}
#[test]
fn different_diamond_and_counterexample() {
    let mut raw = inputs(
        b"!u1\nmov 9 0\nconst 11 32769\nult 9 9 11\nbr0 9 6\nsubw 0 11 0\nret 0 9 0\nret 0 0 11\n",
    );
    let c = submit(&raw).unwrap();
    assert_eq!(c.code.len(), 40);
    assert_eq!(c.history.intervals[1].0, 32769);
    raw[2] = b"!u1\nret 0 0 0\n".to_vec();
    assert_eq!(submit(&raw).err().unwrap().code, "result");
}
#[test]
fn bad_sources_and_coverage() {
    for s in [
        "ret 0 0 0\nmov 16 0",
        "jmp 0",
        "br0 1 2\nret 0 0 0",
        "shl 0 0 16",
        "const 0 65536",
        "mov 0 0",
        "bogus",
        "",
    ] {
        let mut raw = inputs(SPLIT);
        raw[2] = format!("!u1\n{s}").into_bytes();
        let e = submit(&raw).err().unwrap();
        assert_eq!(e.status, "reject");
        assert!(
            e.code.starts_with("source.")
                || e.code.starts_with("program.")
                || e.code == "schema.invalid",
            "{e:?}"
        );
    }
    for (s, why) in [
        ("ret 0 0 0\nret 0 0 0", "coverage.site"),
        ("br0 1 1\nret 0 0 0", "coverage.edge"),
    ] {
        assert_eq!(
            submit(&inputs(format!("!u1\n{s}\n").as_bytes()))
                .err()
                .unwrap()
                .code,
            why
        )
    }
}
#[test]
fn signed_scaled_extremes() {
    for n in [19, 26] {
        let size = 1u64 << (n + 1);
        assert_eq!(isa::displacement(size, 0, n).unwrap(), 1 << (n - 1));
        assert_eq!(
            isa::displacement(0, size - 4, n).unwrap(),
            (1 << (n - 1)) - 1
        );
        for (a, b) in [(0, size), (size + 4, 0), (0, 1), (2, 6)] {
            assert!(isa::displacement(a, b, n).is_err())
        }
    }
}
#[test]
fn encoding_and_defined_state() {
    for w in [
        0x1200fc00u32,
        0x12003c1f,
        0x53200000,
        0x53008000,
        0x52c00000,
        0x54000010,
        0x5400002f,
        0x1b000000,
        0xd65f03c0,
        0x14000000,
        0x17ffffff,
        0x52800010,
    ] {
        assert!(isa::decode(&w.to_le_bytes()).is_err(), "{w:08x}")
    }
    assert!(isa::decode(&[0; 3]).is_err());
    let br = Inst::new(Cbz, 0, 0, 0, 8);
    let x4 = Inst::new(Movz, 4, 0, 0, 4);
    let cmp = Inst::new(Subs, 31, 0, 4, 0);
    for seq in [
        vec![br, x4, cmp],
        vec![Inst::new(BCond, 8, 0, 0, 4)],
        vec![Inst::new(BfmX, 3, 0, 15, 0)],
    ] {
        assert_eq!(isa::flow(&seq).unwrap_err().code, "undefined.read")
    }
    assert_eq!(
        isa::flow(&[Inst::new(B, 0, 0, 0, 8)]).unwrap_err().code,
        "destination"
    );
}
#[test]
fn pins_and_layout() {
    let nested = format!("!1 {}0{}", "[".repeat(129), "]".repeat(129));
    assert_eq!(
        Plan::parse(nested.as_bytes()).unwrap_err().status,
        "unresolved"
    );
    for pins in [
        "[1 '00000000']",
        "[0 '']",
        "[0 '123']",
        "[0 'AAAAAAAA']",
        "[8 '00000000'] [4 '00000000']",
        "[0 '0000000000000000'] [4 '00000000']",
    ] {
        assert!(Plan::parse(&plan(pins)).is_err())
    }
    let mut raw = inputs(SPLIT);
    raw[3] = plan("[8 a80000546200004b]");
    assert!(submit(&raw).is_ok());
    raw[3] = plan("[8 a2000054]");
    assert_eq!(submit(&raw).err().unwrap().code, "pin");
    let s = String::from_utf8(plan("")).unwrap();
    for (base, code) in [
        ("0000000000010002", "base.alignment"),
        ("fffffffffffffffc", "base.overflow"),
    ] {
        raw[3] = s.replace("0000000000010000", base).into_bytes();
        assert_eq!(submit(&raw).err().unwrap().code, code)
    }
}

// Negative capability and budget probes for the host/guest boundary.
#[test]
fn no_ambient_service() {
    use trame_systems_ir_provisional::{Module, ir::Contracts};
    for name in ["open", "spawn", "sha256", "rename"] {
        let text = format!(
            "!s1 (name Probe entry f decls [[fn f [] [] f_contract [[b [] [[s [] [{name}] []]] [t ret []]]]]])"
        );
        let mut registry = Contracts::new();
        registry.insert("f_contract".to_owned(), Default::default());
        assert!(
            Module::decode(text.as_bytes())
                .and_then(|m| m.validate(&registry))
                .is_err()
        );
    }
    let mut huge = b"!u1\n".to_vec();
    huge.resize(32769, b' ');
    huge.extend_from_slice(b"ret 0 0 0\n");
    assert_eq!(
        translate(&Bootstrap::installed().unwrap(), &huge)
            .unwrap_err()
            .status,
        "unresolved"
    );
}
#[test]
fn all_lanes_and_zeroed_high_halves() {
    let mut rows = Vec::new();
    for r in 0u8..16 {
        rows.push([1, r, r + 1, 255 - r]);
    }
    for r in 0u8..16 {
        let mut p = rows.clone();
        let other = (r + 1) % 16;
        p.push([18, r, other, r]);
        let s = select::emit(&p, false).unwrap();
        let bin = select::seal(&Plan::parse(&plan("")).unwrap(), &s).unwrap();
        let decoded = isa::decode(&bin).unwrap();
        assert_eq!(s.resolved, decoded);
        let value = |j: u8| u64::from(u16::from_le_bytes([j + 1, 255 - j]));
        assert_eq!(
            replay::native(&decoded, 65535, &mut Vec::new(), u64::MAX),
            [value(r), value(other), value(r)]
        );
    }
}
#[test]
fn independent_expression_observations() {
    for op in [3, 4, 5, 6, 7, 8, 9, 12, 13] {
        let mut p = Vec::new();
        for [d, b, c] in [[0, 0, 0], [0, 0, 1], [0, 1, 0], [0, 1, 1], [2, 0, 1]] {
            p.extend([
                [1, 0, 0xff, 0xff],
                [1, 1, 1, 0x80],
                [op, d, b, c],
                [2, 3 + p.len() as u8 / 4, d, 0],
            ]);
        }
        p.push([18, 3, 4, 5]);
        for regs in [[3, 4, 5], [6, 7, 7]] {
            *p.last_mut().unwrap() = [18, regs[0], regs[1], regs[2]];
            let selected = select::emit(&p, false).unwrap();
            let code = select::seal(&Plan::parse(&plan("")).unwrap(), &selected).unwrap();
            let a = isa::decode(&code).unwrap();
            let apply = |x: u16, y: u16| {
                u64::from(match op {
                    3 => x.wrapping_add(y),
                    4 => x.wrapping_sub(y),
                    5 => u16::from(x <= y),
                    6 => u16::from(x == y),
                    7 => x & y,
                    8 => x ^ y,
                    9 => x | y,
                    12 => x.wrapping_mul(y),
                    _ => u16::from(x < y),
                })
            };
            let expected = regs.map(|i| match i {
                3 => apply(65535, 65535),
                4 | 7 => apply(65535, 32769),
                5 => apply(32769, 65535),
                _ => apply(32769, 32769),
            });
            assert_eq!(replay::native(&a, 0, &mut Vec::new(), u64::MAX), expected);
        }
    }
}
#[test]
fn write_failure_rolls_back() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
        .join(".trame-build/rivo-arm")
        .join(format!("fault-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let dst = root.join("fresh");
    let err = files::install(&dst, |tmp| {
        files::put(tmp, "code.bin", b"prefix")?;
        files::put(tmp, "code.bin", b"collision")
    })
    .unwrap_err();
    assert_eq!(err.status, "io");
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    std::fs::remove_dir(&root).unwrap();
}

#[test]
fn conditional_folding_handles_equality_and_all_parallel_results() {
    // The comparison overwrites its own right operand. Three independent
    // output choices, including duplicates, cover all 27 ordered triples.
    for x in 0..27 {
        let (a, b, c) = (x % 3, (x / 3) % 3, x / 9);
        let rows = [
            [1, 2, 3, 0],
            [6, 2, 0, 2],
            [16, 2, 4, 0],
            [18, a, b, c],
            [18, b, c, a],
        ];
        let selected = select::emit(&rows, true).unwrap();
        assert!(!selected.packed);
        let bytes = select::seal(&Plan::parse(&plan("")).unwrap(), &selected).unwrap();
        assert_eq!(bytes[8..12], 0x540000a1u32.to_le_bytes());
        let h = replay::screen(&rows, &rows, &rows, &selected.resolved, &bytes).unwrap();
        assert_eq!(h.intervals, [(0, 2, 0), (3, 3, 1), (4, 65535, 0)]);
    }
}
#[test]
fn forward_cbz_and_b_across_a_full_program() {
    for early in [false, true] {
        let mut rows = vec![[16, 0, if early { 2 } else { 63 }, 0]];
        if early {
            rows.push([18, 0, 1, 2])
        }
        rows.extend([[3, 0, 0, 0]; 61]);
        if !early {
            rows.push([18, 0, 1, 2])
        }
        rows.push([18, 2, 1, 0]);
        let s = select::emit(&rows, true).unwrap();
        let bytes = select::seal(&Plan::parse(&plan("")).unwrap(), &s).unwrap();
        assert_eq!(bytes.len(), 1272);
        if early {
            assert_eq!(s.fixups[1], [36, 64, 1272]);
            assert_eq!(bytes[36..40], 0x14000135u32.to_le_bytes());
        } else {
            assert_eq!(s.fixups[0], [20, 63, 1260]);
            assert_eq!(bytes[20..24], 0x340026c7u32.to_le_bytes());
        }
        replay::screen(&rows, &rows, &rows, &s.resolved, &bytes).unwrap();
    }
}
#[test]
fn exact_bad_fields() {
    let b = Bootstrap::installed().unwrap();
    for (s, code, position) in [
        ("!u1\njmp 0", "program.successor", "0"),
        ("!u1\nmov 1 0", "program.fallthrough", "0"),
        ("!u1\nret 0 0 0\njmp 1", "program.successor", "1"),
    ] {
        let e = translate(&b, s.as_bytes()).unwrap_err();
        assert_eq!((e.code, e.detail.as_str()), (code, position))
    }
    for raw in [b"!1 (base a 'b\\u{61}se' b)".as_slice(), b"!1 (\xff a)"] {
        assert_eq!(Plan::parse(raw).unwrap_err().code, "plan.record");
        assert!(compact::parse(raw).is_err());
    }
}
