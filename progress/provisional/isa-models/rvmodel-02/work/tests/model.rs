use std::{fs, path::PathBuf};
use trame_isa_models::{
    rv::{self, Alu::*, Condition::*, Instruction::*},
    *,
};

fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn fixture() -> trame_checker_data::Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/lowering.trc");
    trame_checker_data::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn split_symbolic() -> Vec<rv::Instruction> {
    vec![
        Imm {
            op: Add,
            rd: 5,
            a: 0,
            imm: 1,
        },
        Imm {
            op: Sll,
            rd: 5,
            a: 5,
            imm: 11,
        },
        Branch {
            condition: Ltu,
            a: 5,
            b: 10,
            target: 28,
        },
        Reg {
            op: Sub,
            rd: 12,
            a: 5,
            b: 10,
        },
        Imm {
            op: Add,
            rd: 11,
            a: 10,
            imm: 0,
        },
        Imm {
            op: Add,
            rd: 10,
            a: 0,
            imm: 0,
        },
        Jump { target: 40 },
        Imm {
            op: Add,
            rd: 10,
            a: 0,
            imm: 1,
        },
        Imm {
            op: Add,
            rd: 11,
            a: 0,
            imm: 0,
        },
        Imm {
            op: Add,
            rd: 12,
            a: 0,
            imm: 0,
        },
    ]
}
fn mask_symbolic() -> Vec<rv::Instruction> {
    vec![
        Imm {
            op: Add,
            rd: 5,
            a: 0,
            imm: 1,
        },
        Imm {
            op: Sll,
            rd: 5,
            a: 5,
            imm: 11,
        },
        Reg {
            op: Sltu,
            rd: 6,
            a: 5,
            b: 10,
        },
        Imm {
            op: Add,
            rd: 7,
            a: 6,
            imm: -1,
        },
        Reg {
            op: And,
            rd: 11,
            a: 10,
            b: 7,
        },
        Reg {
            op: Sub,
            rd: 12,
            a: 5,
            b: 10,
        },
        Reg {
            op: And,
            rd: 12,
            a: 12,
            b: 7,
        },
        Imm {
            op: Add,
            rd: 10,
            a: 6,
            imm: 0,
        },
    ]
}
fn subject(mask: bool) -> Subject {
    let f = fixture();
    let region = &f["regions"][usize::from(mask)];
    let bytes = hex(region["image"].as_str().unwrap());
    let symbolic = if mask {
        mask_symbolic()
    } else {
        split_symbolic()
    };
    let rows = (0..2)
        .map(|n| {
            let native: Vec<NativeStep> = region["paths"][n]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| {
                    let offset = x.as_u64().unwrap() as usize;
                    let edge = if mask {
                        if offset == 28 { Edge::End } else { Edge::Next }
                    } else {
                        match offset {
                            8 => {
                                if n == 0 {
                                    Edge::Fallthrough
                                } else {
                                    Edge::Taken
                                }
                            }
                            24 => Edge::Jump,
                            36 => Edge::End,
                            _ => Edge::Next,
                        }
                    };
                    NativeStep { offset, edge }
                })
                .collect();
            Row {
                lo: f["logical"][n]["first"].as_u64().unwrap() as u16,
                hi: f["logical"][n]["last"].as_u64().unwrap() as u16,
                source: f["logical"][n]["steps"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| {
                        (
                            x[0].as_u64().unwrap() as usize,
                            x[1].as_u64().unwrap() as u8,
                        )
                    })
                    .collect(),
                symbolic: native.clone(),
                binary: native,
                outputs: [10, 11, 12],
            }
        })
        .collect();
    Subject {
        source: hex(
            "554d3136010008000101000805020001100206000403010002040000120604030105010012050606",
        ),
        symbolic,
        package: Package {
            profile: "rv64i/1".into(),
            model: MODEL.into(),
            asset: "code".into(),
            asset_count: 1,
            base: 0x1000,
            alignment: 4,
            entry: 0,
            end: bytes.len(),
            image: bytes.clone(),
            loaded: bytes,
            clobbers: if mask { vec![5, 6, 7] } else { vec![5] },
            pins: region["pins"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| Pin {
                    offset: x[0].as_u64().unwrap() as usize,
                    bytes: hex(x[1].as_str().unwrap()),
                })
                .collect(),
        },
        rows,
        max_ticks: 16,
    }
}
fn assert_code(s: &Subject, code: &str) {
    let err = check(s).unwrap_err();
    assert_eq!(err.code, code, "{err:?}");
}
fn patch(s: &mut Subject, offset: usize, bytes: &[u8]) {
    s.package.image[offset..offset + bytes.len()].copy_from_slice(bytes);
    s.package.loaded = s.package.image.clone();
}

#[test]
fn complete_symbolic_and_binary_domains_and_split_contract() {
    for mask in [false, true] {
        let s = subject(mask);
        let report = check(&s).unwrap();
        assert_eq!(report.inputs, 65536);
        report.revalidate(&s).unwrap();
        assert_eq!(report.source_witnesses[&(2, 2)], 0);
        assert_eq!(report.source_witnesses[&(2, 1)], 2049);
        assert_eq!(report.source_witnesses.len(), 9);
        let decoded = rv::decode(&s.package.image).unwrap();
        assert_eq!(decoded, s.symbolic);
        for k in 0..=u16::MAX {
            let actual = rv::evaluate(&decoded, &s.package.clobbers, k).unwrap();
            let k = u64::from(k);
            let expected = if k <= 2048 {
                [0, k, 2048 - k]
            } else {
                [1, 0, 0]
            };
            assert_eq!(actual.outputs, expected);
        }
    }
}
#[test]
fn all_rv_fixture_mutants_rejected() {
    for mutant in fixture()["mutants"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["region"].as_str().unwrap().starts_with("rv-"))
    {
        let mut s = subject(mutant["region"].as_str() == Some("rv-mask"));
        let id = mutant["id"].as_str().unwrap();
        if id == "source-ticks" {
            s.rows[1].source.push((7, 4));
        } else {
            let offset = mutant["patch"][0].as_u64().unwrap() as usize;
            patch(&mut s, offset, &hex(mutant["patch"][1].as_str().unwrap()));
        }
        let err = check(&s).unwrap_err();
        let expected = match id {
            "source-ticks" => "logical-history",
            "rv-clobber" => "clobber",
            "rv-order" => "result",
            "rv-jump" => "target-path",
            "rv-no-multiply" => "encoding",
            _ => panic!("new fixture mutant"),
        };
        assert_eq!(err.code, expected, "{id}: {err:?}");
        if id == "source-ticks" {
            assert_eq!(err.input, Some(2049));
        }
        if id == "rv-order" {
            assert_eq!(err.input, Some(1));
        }
    }
}
#[test]
fn abi_loader_pins_and_decision_invalidation() {
    let s = subject(false);
    let report = check(&s).unwrap();
    let mut m = s.clone();
    m.package.loaded[0] ^= 1;
    assert_code(&m, "loader-image");
    let mut m = s.clone();
    m.package.pins[0].bytes[1] ^= 1;
    let err = check(&m).unwrap_err();
    assert_eq!(err.code, "pin");
    assert_eq!(err.offset, Some(9));
    assert!(err.detail.contains("required"));
    let mut m = s.clone();
    m.package.clobbers.push(6);
    assert_eq!(report.revalidate(&m).unwrap_err().code, "stale-subject");
    let mut m = s.clone();
    m.package.image[0] ^= 1;
    assert_eq!(report.revalidate(&m).unwrap_err().code, "stale-subject");
    let mut m = s.clone();
    m.package.pins.push(m.package.pins[0].clone());
    assert_code(&m, "pin-overlap");
    for pin in [
        Pin {
            offset: 9,
            bytes: vec![0; 4],
        },
        Pin {
            offset: 40,
            bytes: vec![0; 4],
        },
        Pin {
            offset: 8,
            bytes: vec![],
        },
        Pin {
            offset: 8,
            bytes: vec![0; 2],
        },
        Pin {
            offset: usize::MAX - 3,
            bytes: vec![0; 8],
        },
    ] {
        let mut m = s.clone();
        m.package.pins = vec![pin];
        assert_code(&m, "pin-range");
    }
    let mut m = s.clone();
    m.package.asset_count = 2;
    assert_code(&m, "asset");
    let mut m = s.clone();
    m.package.base = u64::MAX - 3;
    assert_code(&m, "address");
    let mut m = s.clone();
    m.package.base += 2;
    assert_code(&m, "address");
    let mut m = s.clone();
    m.package.entry = 4;
    assert_code(&m, "region");
    let mut m = s.clone();
    m.package.end -= 4;
    assert_code(&m, "region");
    let mut m = s.clone();
    m.package.model = "unapproved".into();
    assert_code(&m, "model");
    let mut m = s.clone();
    m.package.clobbers.push(4);
    assert_code(&m, "clobber");
    let mut m = s.clone();
    m.package.clobbers.push(5);
    assert_code(&m, "clobber");
    let mut m = s.clone();
    m.package.clobbers.clear();
    assert_code(&m, "clobber");
}
#[test]
fn unknown_scratch_at_join_and_unused_instruction_rejected() {
    let mut s = subject(false);
    s.symbolic[0] = Imm {
        op: Add,
        rd: 5,
        a: 6,
        imm: 1,
    };
    assert_code(&s, "undefined-read");
    let mut s = subject(false);
    s.symbolic[0] = Reg {
        op: Xor,
        rd: 5,
        a: 6,
        b: 6,
    };
    assert_code(&s, "undefined-read");
    // At the join one predecessor initialized x11, the other did not.
    let mut code = vec![
        Branch {
            condition: Eq,
            a: 0,
            b: 10,
            target: 8,
        },
        Imm {
            op: Add,
            rd: 11,
            a: 0,
            imm: 1,
        },
        Imm {
            op: Add,
            rd: 12,
            a: 11,
            imm: 0,
        },
    ];
    assert_eq!(rv::validate(&code, &[]).unwrap_err().code, "undefined-read");
    code[0] = Jump { target: 8 };
    assert_eq!(
        rv::validate(&code, &[]).unwrap_err().code,
        "target-unreachable"
    );
    let code = vec![
        Branch {
            condition: Eq,
            a: 10,
            b: 0,
            target: 4,
        },
        Imm {
            op: Add,
            rd: 11,
            a: 0,
            imm: 0,
        },
        Imm {
            op: Add,
            rd: 12,
            a: 0,
            imm: 0,
        },
    ];
    rv::validate(&code, &[]).unwrap(); // Same destination retains both outcome labels.
}
#[test]
fn exact_boundaries_and_forbidden_encodings() {
    for bytes in [
        vec![],
        vec![0; 3],
        hex("67800000"),
        hex("73000000"),
        hex("03250000"),
        hex("2330a000"),
        hex("ef000000"),
        hex("3386a202"),
        hex("ffffffff"),
    ] {
        assert!(rv::decode(&bytes).is_err());
    }
    for target in [0, 2, 6, 44, usize::MAX] {
        let mut s = subject(false);
        s.symbolic[2] = Branch {
            condition: Ltu,
            a: 5,
            b: 10,
            target,
        };
        assert_code(&s, "destination");
    }
    let mut s = subject(false);
    s.symbolic[1] = Imm {
        op: Sll,
        rd: 5,
        a: 5,
        imm: 64,
    };
    assert_code(&s, "symbolic-encoding");
    let mut s = subject(false);
    s.symbolic[0] = Imm {
        op: Add,
        rd: 32,
        a: 0,
        imm: 1,
    };
    assert_code(&s, "register");
    let mut s = subject(false);
    s.package.image.extend([0; 4]);
    s.package.loaded = s.package.image.clone();
    s.package.end += 4;
    assert_code(&s, "encoding");
}
#[test]
fn partitions_high_bits_and_coverage() {
    let mut s = subject(true);
    s.rows[1].lo += 1;
    assert_code(&s, "partition");
    let mut s = subject(true);
    s.rows[1].lo -= 1;
    assert_code(&s, "partition");
    let mut s = subject(true);
    s.rows[1].hi -= 1;
    assert_code(&s, "partition");
    let mut s = subject(true);
    s.rows[0].outputs = [11, 10, 12];
    assert_code(&s, "partition");
    let mut s = subject(true);
    s.symbolic[7] = Imm {
        op: Add,
        rd: 10,
        a: 6,
        imm: 1,
    };
    assert_code(&s, "result");
    let mut s = subject(false);
    s.max_ticks = 5;
    assert_code(&s, "tick-bound");
    // A wide value must fail even when the low 16 result bits agree.
    let mut s = subject(false);
    s.symbolic[5] = Lui {
        rd: 10,
        value: 65536,
    };
    assert_code(&s, "result");
}
#[test]
fn physical_difference_preserved_and_logical_event_reordering_rejected() {
    let logical = LogicalObservation {
        outputs: [1, 0, 0],
        ticks: 5,
        events: vec!["A".into(), "B".into()],
        termination: "return".into(),
    };
    let physical = PhysicalReport {
        provenance: "synthetic test input; not measured".into(),
        cycles: Some(999),
        energy_nj: Some(500),
        exceeded_estimate: true,
    };
    assert_eq!(
        compare_observations(&logical, &logical, physical.clone()).unwrap(),
        physical
    );
    let mut reordered = logical.clone();
    reordered.events.reverse();
    let err = compare_observations(&logical, &reordered, physical.clone()).unwrap_err();
    assert_eq!(err.code, "logical-event");
    assert_eq!(err.offset, Some(0));
    let mut changed = logical.clone();
    changed.ticks += 1;
    assert_eq!(
        compare_observations(&logical, &changed, physical)
            .unwrap_err()
            .code,
        "logical-observation"
    );
}
#[test]
fn tempfile_synthetic_effective_image() {
    let mut s = subject(false);
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("synthetic-region.bin");
    fs::write(&path, &s.package.image).unwrap();
    s.package.loaded = fs::read(path).unwrap();
    assert_eq!(check(&s).unwrap().inputs, 65536);
}

#[test]
fn independent_um16_normative_instruction_vectors() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../../implementation/wire/vectors/isa.trc");
    let f: trame_checker_data::Value =
        trame_checker_data::from_slice(&fs::read(path).unwrap()).unwrap();
    let mut valid = 0;
    let mut invalid = 0;
    for vector in f["vectors"].as_array().unwrap() {
        let bytes = hex(vector["hex"].as_str().unwrap());
        let decoded = source::Program::decode(&bytes);
        if vector.get("invalid").is_some() {
            assert!(decoded.is_err(), "{}", vector["id"]);
            invalid += 1;
        } else {
            let actual = decoded.unwrap().run(vector["k"].as_u64().unwrap() as u16);
            let expected: Vec<u16> = vector["expected"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u16)
                .collect();
            assert_eq!(actual.outputs.as_slice(), expected, "{}", vector["id"]);
            assert_eq!(
                actual.steps.len(),
                vector["ticks"].as_u64().unwrap() as usize,
                "{}",
                vector["id"]
            );
            valid += 1;
        }
    }
    assert_eq!((valid, invalid), (16, 33));
}

#[test]
fn independent_rv_encodings_and_integer_width_vectors() {
    // Raw instruction words are independent manually specified ISA vectors.
    for (word, op) in [
        (0x00550533, Add),
        (0x40550533, Sub),
        (0x00551533, Sll),
        (0x00552533, Slt),
        (0x00553533, Sltu),
        (0x00554533, Xor),
        (0x00555533, Srl),
        (0x40555533, Sra),
        (0x00556533, Or),
        (0x00557533, And),
    ] {
        assert_eq!(
            rv::decode(&u32::to_le_bytes(word)).unwrap(),
            vec![Reg {
                op,
                rd: 10,
                a: 10,
                b: 5
            }]
        );
    }
    for (word, op, imm) in [
        (0xfff50513, Add, -1),
        (0xfff52513, Slt, -1),
        (0xfff53513, Sltu, -1),
        (0xfff54513, Xor, -1),
        (0xfff56513, Or, -1),
        (0xfff57513, And, -1),
        (0x03f51513, Sll, 63),
        (0x03f55513, Srl, 63),
        (0x43f55513, Sra, 63),
    ] {
        assert_eq!(
            rv::decode(&u32::to_le_bytes(word)).unwrap(),
            vec![Imm {
                op,
                rd: 10,
                a: 10,
                imm
            }]
        );
    }
    assert_eq!(
        rv::decode(&0x80000537u32.to_le_bytes()).unwrap(),
        vec![Lui {
            rd: 10,
            value: -2147483648
        }]
    );
    assert_eq!(
        rv::decode(&0x00000537u32.to_le_bytes()).unwrap(),
        vec![Lui { rd: 10, value: 0 }]
    );
    for (op, a, b, expected) in [
        (Add, -1, 1, 0),
        (Sub, 0, 1, u64::MAX),
        (And, -1, 8, 8),
        (Or, 1, 2, 3),
        (Xor, 7, 3, 4),
        (Slt, -1, 0, 1),
        (Sltu, -1, 0, 0),
        (Sll, 1, 63, 1u64 << 63),
        (Sll, 1, 64, 1),
        (Srl, -1, 63, 1),
        (Sra, -2, 1, u64::MAX),
    ] {
        let code = vec![
            Imm {
                op: Add,
                rd: 10,
                a: 0,
                imm: a,
            },
            Imm {
                op: Add,
                rd: 5,
                a: 0,
                imm: b,
            },
            Reg {
                op,
                rd: 10,
                a: 10,
                b: 5,
            },
            Imm {
                op: Add,
                rd: 11,
                a: 0,
                imm: 0,
            },
            Imm {
                op: Add,
                rd: 12,
                a: 0,
                imm: 0,
            },
        ];
        assert_eq!(
            rv::evaluate(&code, &[5], 0).unwrap().outputs,
            [expected, 0, 0]
        );
    }
    let code = vec![
        Lui {
            rd: 10,
            value: -2147483648,
        },
        Imm {
            op: Add,
            rd: 11,
            a: 10,
            imm: -1,
        },
        Imm {
            op: Sra,
            rd: 12,
            a: 10,
            imm: 63,
        },
    ];
    assert_eq!(
        rv::evaluate(&code, &[], 0).unwrap().outputs,
        [0xffffffff80000000, 0xffffffff7fffffff, u64::MAX]
    );
    // Projection retains exactly 16 low bits without an implicit output cast.
    let code = vec![
        Imm {
            op: Add,
            rd: 10,
            a: 0,
            imm: -1,
        },
        Imm {
            op: Sll,
            rd: 10,
            a: 10,
            imm: 48,
        },
        Imm {
            op: Srl,
            rd: 10,
            a: 10,
            imm: 48,
        },
        Imm {
            op: Add,
            rd: 11,
            a: 0,
            imm: 0,
        },
        Imm {
            op: Add,
            rd: 12,
            a: 0,
            imm: 0,
        },
    ];
    assert_eq!(rv::evaluate(&code, &[], 0).unwrap().outputs, [65535, 0, 0]);
}

#[test]
fn all_branch_conditions_and_relative_decode() {
    for (word, condition) in [
        (0x00550463, Eq),
        (0x00551463, Ne),
        (0x00554463, Lt),
        (0x00555463, Ge),
        (0x00556463, Ltu),
        (0x00557463, Geu),
    ] {
        assert_eq!(
            rv::decode(&u32::to_le_bytes(word)).unwrap(),
            vec![Branch {
                condition,
                a: 10,
                b: 5,
                target: 8
            }]
        );
    }
    assert_eq!(
        rv::decode(&hex("6f008000")).unwrap(),
        vec![Jump { target: 8 }]
    );
    assert!(rv::decode(&0xfe000ee3u32.to_le_bytes()).is_err()); // PC-relative negative target underflows at entry.
    for (condition, a, b, taken) in [
        (Eq, 1, 1, true),
        (Eq, 1, 0, false),
        (Ne, 1, 0, true),
        (Ne, 1, 1, false),
        (Lt, -1, 0, true),
        (Lt, 0, -1, false),
        (Ge, 0, -1, true),
        (Ge, -1, 0, false),
        (Ltu, 0, -1, true),
        (Ltu, -1, 0, false),
        (Geu, -1, 0, true),
        (Geu, 0, -1, false),
    ] {
        let code = vec![
            Imm {
                op: Add,
                rd: 5,
                a: 0,
                imm: a,
            },
            Imm {
                op: Add,
                rd: 6,
                a: 0,
                imm: b,
            },
            Imm {
                op: Add,
                rd: 11,
                a: 0,
                imm: 0,
            },
            Imm {
                op: Add,
                rd: 12,
                a: 0,
                imm: 0,
            },
            Branch {
                condition,
                a: 5,
                b: 6,
                target: 24,
            },
            Imm {
                op: Add,
                rd: 10,
                a: 0,
                imm: 2,
            },
            Imm {
                op: Add,
                rd: 10,
                a: 10,
                imm: 1,
            },
        ];
        let result = rv::evaluate(&code, &[5, 6], 0).unwrap();
        assert_eq!(result.outputs[0], if taken { 1 } else { 3 });
        assert_eq!(
            result.steps[4].edge,
            if taken {
                Edge::Taken
            } else {
                Edge::Fallthrough
            }
        );
    }
}

#[test]
fn same_destination_decision_labels_do_not_exempt_unreachable_edge() {
    let mut s = subject(true);
    s.symbolic.insert(
        0,
        Branch {
            condition: Eq,
            a: 0,
            b: 0,
            target: 4,
        },
    );
    for row in &mut s.rows {
        for step in &mut row.symbolic {
            step.offset += 4;
        }
        row.symbolic.insert(
            0,
            NativeStep {
                offset: 0,
                edge: Edge::Taken,
            },
        );
    }
    let err = check(&s).unwrap_err();
    assert_eq!(err.code, "target-unreachable");
    assert_eq!(err.offset, Some(0));
    assert!(err.detail.contains("Fallthrough"));
}

#[test]
fn equivalent_encoding_is_rejected_only_under_original_exact_pin() {
    let mut s = subject(false);
    s.package.pins.push(Pin {
        offset: 0,
        bytes: s.package.image[..4].to_vec(),
    });
    let proof = check(&s).unwrap();
    // ORI x5,x0,1 has the same result as ADDI x5,x0,1 on every input.
    patch(&mut s, 0, &0x00106293u32.to_le_bytes());
    let err = check(&s).unwrap_err();
    assert_eq!(err.code, "pin");
    assert_eq!(err.offset, Some(1));
    assert_eq!(proof.revalidate(&s).unwrap_err().code, "stale-subject");
    s.package.pins.retain(|p| p.offset != 0);
    assert_eq!(check(&s).unwrap().inputs, 65536);
    let mut s = subject(false);
    patch(&mut s, 0, &0x00130293u32.to_le_bytes());
    assert_code(&s, "undefined-read");
}
