use rivo_rv::{
    Inst::{self, *},
    Pin, check_paths, check_pins, decode, emit, encode, replay, seal,
};
use trame_vm::Program;
use trame_wire::{Instruction as I, compact};
const SOURCE: &[u8] = include_bytes!("../../../../examples/split.trame");
const LOWERING: &[u8] = include_bytes!(
    "../../../../progress/provisional/isa-models/rvmodel-02/work/tests/lowering.trc"
);
fn bytes(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn source(code: Vec<I>) -> Program {
    Program::new(&trame_wire::Program {
        format: "um.program/1".into(),
        profile: "UM16".into(),
        code,
    })
    .unwrap()
}
fn compare(program: &Program, base: u64) -> rivo_rv::Sealed {
    let s = emit(program, base, &[]).unwrap();
    let control = trame_rv64i::emit(program, base, &[]).unwrap();
    assert_eq!(s.image(), control.image());
    assert_eq!(
        compact::to_vec(s.instructions()).unwrap(),
        compact::to_vec(&control.manifest().instructions).unwrap()
    );
    for k in [0, 1, 2, 127, 2048, 2049, 32767, 32768, 65534, 65535] {
        assert_eq!(
            replay(s.image(), k).unwrap().0,
            program.run(k).result.map(u64::from)
        );
    }
    s
}
fn streams() -> [Vec<Inst>; 2] {
    [
        vec![
            Addi(5, 0, 1),
            Slli(5, 5, 11),
            Bltu(5, 10, 20),
            Sub(12, 5, 10),
            Addi(11, 10, 0),
            Addi(10, 0, 0),
            Jal(16),
            Addi(10, 0, 1),
            Addi(11, 0, 0),
            Addi(12, 0, 0),
        ],
        vec![
            Addi(5, 0, 1),
            Slli(5, 5, 11),
            Sltu(6, 5, 10),
            Addi(7, 6, -1),
            And(11, 10, 7),
            Sub(12, 5, 10),
            And(12, 12, 7),
            Addi(10, 6, 0),
        ],
    ]
}
#[test]
fn exact_streams_and_chapter_15() {
    let f = compact::parse(LOWERING).unwrap();
    let split = Program::from_source(SOURCE).unwrap();
    let public = streams();
    let mut reports = vec![];
    for (i, ops) in public.iter().enumerate() {
        let region = &f["regions"][i];
        let pins = if i == 0 {
            vec![Pin {
                offset: 8,
                bytes: bytes("63eaa200"),
            }]
        } else {
            vec![]
        };
        let s = seal(ops, 0x10000, &pins).unwrap();
        assert_eq!(s.image(), bytes(region["image"].as_str().unwrap()));
        let e = s.check(&split).unwrap();
        e.require_complete().unwrap();
        assert_eq!(e.inputs, 65536);
        assert_eq!(e.cuts.len(), 2);
        for (j, row) in e.cuts.iter().enumerate() {
            assert_eq!(compact::to_value(&row.2).unwrap(), f["logical"][j]["steps"]);
            assert_eq!(
                compact::to_value(row.3.iter().map(|t| t.1).collect::<Vec<_>>()).unwrap(),
                region["paths"][j]
            );
            assert_eq!(row.2.len() as u64, region["ticks"][j].as_u64().unwrap());
        }
        assert_eq!(
            (e.cuts[0].0, e.cuts[0].1, e.cuts[1].0, e.cuts[1].1),
            (0, 2048, 2049, 65535)
        );
        reports.push(e);
    }
    let mut count = 0;
    for mutant in f["mutants"].as_array().unwrap() {
        let region = mutant["region"].as_str().unwrap();
        if !region.starts_with("rv-") {
            continue;
        }
        count += 1;
        let i = usize::from(region == "rv-mask");
        let e = &reports[i];
        let mut changed = e.cuts.clone();
        let reason = if mutant["id"] == "source-ticks" {
            changed[1]
                .2
                .resize(mutant["ticks"][1].as_u64().unwrap() as usize, (7, 4));
            let err = check_paths(&e.cuts, &changed).unwrap_err();
            format!("{} {}", err.code, err.detail)
        } else {
            let mut image = bytes(f["regions"][i]["image"].as_str().unwrap());
            let at = mutant["patch"][0].as_u64().unwrap() as usize;
            let change = bytes(mutant["patch"][1].as_str().unwrap());
            image[at..at + change.len()].copy_from_slice(&change);
            match decode(&image) {
                Err(err) => err.code.to_owned(),
                Ok(ops) => {
                    let path = replay(&image, 0).unwrap().1;
                    if path != e.cuts[0].3 {
                        changed[0].3 = path;
                        let err = check_paths(&e.cuts, &changed).unwrap_err();
                        format!("{} {}", err.code, err.detail)
                    } else {
                        let err = seal(&ops, 0, &[]).unwrap().check(&split).unwrap_err();
                        assert!(err.detail.starts_with("input 1 "));
                        format!("{} 1", err.code)
                    }
                }
            }
        };
        assert_eq!(reason, mutant["expect"].as_str().unwrap());
    }
    assert_eq!(count, 5);
}
#[test]
fn all_isa_admissions() {
    let table = compact::parse(include_bytes!(
        "../../../../implementation/wire/vectors/isa.trc"
    ))
    .unwrap();
    let (mut valid, mut invalid) = (0, 0);
    for row in table["vectors"].as_array().unwrap() {
        let p = Program::from_image(&bytes(row["hex"].as_str().unwrap()));
        if row.get("invalid").is_some() {
            assert!(p.is_err());
            invalid += 1;
            continue;
        }
        let p = p.unwrap();
        let s = compare(&p, 0);
        let k = row["k"].as_u64().unwrap() as u16;
        assert_eq!(
            compact::to_value(replay(s.image(), k).unwrap().0).unwrap(),
            row["expected"]
        );
        assert_eq!(u64::from(p.run(k).ticks), row["ticks"].as_u64().unwrap());
        valid += 1;
    }
    assert_eq!((valid, invalid), (16, 33));
}
#[test]
fn encodings_limits_and_restrictions() {
    let mut code = vec![
        Lui(31, 0xfffff),
        Slli(31, 0, 63),
        Srli(0, 31, 0),
        Addi(5, 0, -2048),
        Addi(5, 5, 2047),
        Beq(1, 2, -4096),
        Bne(0, 0, 4092),
        Bltu(31, 0, -4),
        Jal(-1048576),
        Jal(1048572),
    ];
    for v in [-2048, -1, 0, 1, 2047] {
        code.extend([Xori(1, 2, v), Andi(4, 5, v), Sltiu(6, 7, v)])
    }
    let control: Vec<trame_rv64i::Inst> =
        compact::from_slice(&compact::to_vec(&code).unwrap()).unwrap();
    let expected = control
        .iter()
        .flat_map(|op| op.encode().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(encode(&code).unwrap(), expected);
    for op in [
        Lui(0, 1 << 20),
        Addi(5, 0, 2048),
        Addi(5, 0, -2049),
        Slli(0, 1, 64),
        Add(32, 0, 1),
        Sub(1, 32, 1),
        And(0, 1, 32),
        Beq(1, 2, 2),
        Bne(0, 0, 4096),
        Bltu(0, 0, -4100),
        Jal(1048576),
        Jal(-1048580),
    ] {
        assert!(encode(&[op]).is_err())
    }
    for (ops, reason) in [
        (vec![Jal(-4)], "destination"),
        (vec![Jal(8)], "destination"),
        (vec![Add(5, 4, 0)], "undefined"),
        (vec![Addi(1, 0, 0)], "clobber"),
        (
            vec![Beq(10, 0, 8), Addi(11, 0, 0), Addi(12, 0, 0)],
            "undefined",
        ),
    ] {
        assert_eq!(seal(&ops, 0, &[]).unwrap_err().code, reason);
    }
    assert!(decode(&[0; 3]).is_err());
    assert_eq!(
        decode(&bytes("6f0080003386a202")).unwrap_err().code,
        "encoding"
    );
}
#[test]
fn checked_base_post_relocation_pins_and_equal_moves() {
    let code = streams()[0].clone();
    assert_eq!(seal(&code, 2, &[]).unwrap_err().code, "base.alignment");
    assert_eq!(
        seal(&code, u64::MAX - 3, &[]).unwrap_err().code,
        "base.overflow"
    );
    let bytes = encode(&code).unwrap();
    for (offset, n) in [(0, 0), (1, 4), (0, 3), (40, 4), (usize::MAX, 4)] {
        assert!(
            check_pins(
                &bytes,
                &[Pin {
                    offset,
                    bytes: vec![0; n]
                }]
            )
            .is_err()
        )
    }
    let same = Pin {
        offset: 0,
        bytes: bytes[..8].to_vec(),
    };
    assert!(check_pins(&bytes, &[same.clone(), same]).is_err());
    let mut alt = code;
    alt[4] = Add(11, 10, 0);
    let p = Pin {
        offset: 12,
        bytes: bytes[12..20].to_vec(),
    };
    let err = seal(&alt, 0, &[p]).unwrap_err();
    assert_eq!(err.code, "pin.mismatch");
    assert!(err.detail.contains("byte 16"));
    seal(&alt, 0, &[])
        .unwrap()
        .check(&Program::from_source(SOURCE).unwrap())
        .unwrap();
    let p = source(vec![I::Br0(0, 2), I::Const(1, 2048), I::Ret(0, 0, 0)]);
    let s = emit(&p, 0, &[]).unwrap();
    let at = s.fixups().iter().find(|f| f.label == Some(2)).unwrap().at;
    let changed = source(vec![I::Br0(0, 2), I::Const(1, 2047), I::Ret(0, 0, 0)]);
    assert_eq!(
        emit(
            &changed,
            0,
            &[Pin {
                offset: at,
                bytes: s.image()[at..at + 4].to_vec()
            }]
        )
        .unwrap_err()
        .code,
        "pin.mismatch"
    );
}
#[test]
fn max_chain_and_forward_edges() {
    for far in [false, true] {
        let mut code = vec![I::Mulw(0, 0, 0); 63];
        if far {
            code[0] = I::Br0(0, 63)
        }
        code.push(I::Ret(0, 0, 0));
        let p = source(code);
        let s = compare(&p, 0xffff_ffff_fff0_0000);
        if far {
            assert!(
                s.fixups()
                    .iter()
                    .any(|f| f.label == Some(63) && f.displacement > 4096)
            )
        } else {
            assert_eq!(s.image().len(), 7069 * 4)
        }
        assert!(s.guest_ticks() < 2_000_000);
        if !cfg!(debug_assertions) {
            s.check(&p).unwrap().require_complete().unwrap()
        }
    }
}
#[test]
fn all_alias_partitions_and_lanes() {
    // Keep the number of machine startups low by combining independent writes.
    let ops: [fn(u8, u8, u8) -> I; 9] = [
        I::Addw,
        I::Subw,
        I::Ule,
        I::Eq,
        I::And,
        I::Xor,
        I::Or,
        I::Mulw,
        I::Ult,
    ];
    for op in ops {
        for pattern in 0..5 {
            let mut code = (1..16)
                .map(|r| I::Const(r, 4093 * u16::from(r)))
                .collect::<Vec<_>>();
            for d in 0..16 {
                let x = (d + 1) % 16;
                let y = (d + 2) % 16;
                let (a, b) = [(d, d), (x, d), (d, x), (x, x), (x, y)][pattern];
                code.push(op(d, a, b));
            }
            code.push(I::Ret(0, 7, 15));
            compare(&source(code), 0);
        }
    }
}
#[test]
fn witnessed_histories_are_not_recovered_from_results() {
    let original = source(vec![I::Br0(0, 2), I::Mov(1, 0), I::Ret(0, 0, 0)]);
    let post = source(vec![I::Ret(0, 0, 0)]);
    let e = emit(&post, 0, &[]).unwrap().check(&original).unwrap();
    e.require_complete().unwrap();
    assert_eq!(e.cuts.len(), 1);
    assert_eq!(e.original.len(), 2);
    assert_eq!((e.original[0].2.len(), e.original[1].2.len()), (2, 3));
    let wrong = source(vec![I::Ret(1, 1, 1)]);
    let err = emit(&wrong, 0, &[]).unwrap().check(&original).unwrap_err();
    assert_eq!(err.code, "post.result");
    assert!(err.detail.contains("input 1 "));
    let dead = source(vec![I::Br0(1, 2), I::Ret(0, 1, 2), I::Ret(0, 1, 2)]);
    let evidence = emit(&dead, 0, &[]).unwrap().check(&dead).unwrap();
    assert_eq!(
        evidence.require_complete().unwrap_err().status,
        "unresolved"
    );
    assert!(!evidence.missing_native_outcomes.is_empty());
}
