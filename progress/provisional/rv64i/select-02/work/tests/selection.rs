use trame_rv64i::{Inst::*, *};
use trame_wire::{Instruction::*, Program as WireProgram};

fn program(code: Vec<trame_wire::Instruction>) -> trame_vm::Program {
    trame_vm::Program::new(&WireProgram {
        format: "um.program/1".into(),
        profile: "UM16".into(),
        code,
    })
    .unwrap()
}
fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|p| u8::from_str_radix(&s[p..p + 2], 16).unwrap())
        .collect()
}
fn fixture() -> trame_wire::compact::Value {
    trame_wire::compact::from_str(include_str!(
        "../../../../isa-models/rvmodel-02/work/tests/lowering.trc"
    ))
    .unwrap()
}
fn split() -> trame_vm::Program {
    trame_vm::Program::from_source(include_bytes!(
        "../../../../../../implementation/wire/vectors/split.trame"
    ))
    .unwrap()
}
fn compare(source: &trame_vm::Program, inputs: &[u16]) {
    let sealed = emit(source, 0x10000, &[]).unwrap();
    for &k in inputs {
        assert_eq!(
            replay_image(sealed.image(), k).unwrap().result,
            source.run(k).result.map(u64::from),
            "input {k}"
        );
    }
}

#[test]
fn exact_public_worked_region_and_pins() {
    let instructions = vec![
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
    ];
    let fixture = fixture();
    let expected = hex(fixture["regions"][0]["image"].as_str().unwrap());
    let pin = Pin {
        offset: 8,
        bytes: hex("63eaa200"),
    };
    let sealed = seal(instructions, 0x10000, std::slice::from_ref(&pin)).unwrap();
    assert_eq!(sealed.image(), expected);
    let checked = sealed.check(&split()).unwrap();
    assert_eq!(checked.cuts.len(), 2);
    assert_eq!((checked.cuts[0].0, checked.cuts[0].1), (0, 2048));
    assert_eq!((checked.cuts[1].0, checked.cuts[1].1), (2049, 65535));
    assert_eq!(checked.cuts[0].2.len(), 6);
    assert_eq!(checked.cuts[1].2.len(), 5);
    checked.verify_cuts(&checked.cuts).unwrap();
    let mut wrong_ticks = checked.cuts.clone();
    wrong_ticks[1].2.push((7, 4));
    assert!(
        checked
            .verify_cuts(&wrong_ticks)
            .unwrap_err()
            .0
            .contains("2049")
    );
    let mut gap = checked.cuts.clone();
    gap[1].0 = 2050;
    assert!(checked.verify_cuts(&gap).is_err());
    let mut wrong_path = checked.cuts.clone();
    wrong_path[0].3[0].1 = 4;
    assert!(checked.verify_cuts(&wrong_path).is_err());
    assert!(checked.missing_native_outcomes.is_empty());
    let mut changed = expected;
    changed[8] ^= 0x80;
    assert!(
        check_pins(&changed, &[pin])
            .unwrap_err()
            .0
            .contains("byte 8")
    );
}

#[test]
fn public_mask_retains_input_selected_logical_ticks() {
    let fixture = fixture();
    let image = hex(fixture["regions"][1]["image"].as_str().unwrap());
    let source = split();
    // Seal the independently selected masked instruction stream against the frozen bytes.
    let selected = vec![
        Addi(5, 0, 1),
        Slli(5, 5, 11),
        Sltu(6, 5, 10),
        Addi(7, 6, -1),
        Inst::And(11, 10, 7),
        Sub(12, 5, 10),
        Inst::And(12, 12, 7),
        Addi(10, 6, 0),
    ];
    let sealed = seal(selected, 0, &[]).unwrap();
    assert_eq!(sealed.image(), image);
    let checked = sealed.check(&source).unwrap();
    assert_eq!(checked.cuts.len(), 2);
    assert_eq!(checked.cuts[0].3, checked.cuts[1].3);
    assert_eq!(checked.cuts[0].2.len(), 6);
    assert_eq!(checked.cuts[1].2.len(), 5);
}

#[test]
fn arbitrary_split_lowering_complete_maps_and_ticks() {
    let source = split();
    let sealed = emit(&source, 0x10000, &[]).unwrap();
    let checked = sealed.check(&source).unwrap();
    assert_eq!(checked.inputs, 65536);
    assert_eq!(checked.cuts.len(), 2);
    assert!(checked.missing_native_outcomes.is_empty());
    assert!(checked.missing_source_outcomes.is_empty());
    assert_eq!(sealed.manifest().spans.len(), 8);
    assert_eq!(sealed.manifest().cells.len(), 16);
    for (i, cell) in sealed.manifest().cells.iter().enumerate() {
        assert_eq!(cell.source as usize, i);
        assert_eq!(cell.register, 13 + (i / 4) as u8);
        assert_eq!(cell.shift, (i % 4 * 16) as u8);
    }
    for row in checked.cuts {
        assert_eq!(row.2.len(), source.run(row.0).ticks as usize);
        assert_eq!(row.3.first().unwrap().1, 0);
    }
}

#[test]
fn binary_operations_cover_every_alias_partition_and_packed_lane() {
    let factories: [fn(u8, u8, u8) -> trame_wire::Instruction; 9] = [
        Addw,
        Subw,
        Ule,
        Eq,
        trame_wire::Instruction::And,
        trame_wire::Instruction::Xor,
        trame_wire::Instruction::Or,
        Mulw,
        Ult,
    ];
    let inputs = [0, 1, 2, 127, 2048, 32767, 32768, 65534, 65535];
    for f in factories {
        for rotation in 0..16 {
            for [d, a, b] in [[0, 0, 0], [0, 0, 1], [0, 1, 0], [0, 1, 1], [0, 1, 2]] {
                let d = (d + rotation) % 16;
                let a = (a + rotation) % 16;
                let b = (b + rotation) % 16;
                let source = program(vec![
                    Const(15, 65535),
                    Mov(a, 0),
                    Const(b, 0x8001),
                    f(d, a, b),
                    Ret(d, a, b),
                ]);
                compare(&source, &inputs);
            }
        }
    }
}

#[test]
fn shifts_copies_constants_and_initial_zero_cells() {
    for d in 0..16 {
        for a in 0..16 {
            for n in [0, 1, 7, 15] {
                compare(
                    &program(vec![
                        Const(a, 0xffff),
                        trame_wire::Instruction::Shl(d, a, n),
                        Ret(d, a, 0),
                    ]),
                    &[0, 65535],
                );
                compare(
                    &program(vec![
                        Mov(a, 0),
                        trame_wire::Instruction::Shr(d, a, n),
                        Ret(d, a, 15),
                    ]),
                    &[0, 1, 32768, 65535],
                );
            }
        }
    }
    for n in [
        0, 1, 2047, 2048, 4095, 4096, 32767, 32768, 63487, 63488, 65535,
    ] {
        for d in 0..16 {
            compare(&program(vec![Const(d, n), Ret(d, 0, 15)]), &[0, 65535]);
        }
    }
    for a in 0..16 {
        for b in 0..16 {
            compare(&program(vec![Ret(a, b, a)]), &[0, 1, 65535]);
        }
    }
}

#[test]
fn multiply_full_input_domain_and_register_pressure() {
    let mut code = Vec::new();
    for r in 1..16 {
        code.push(Const(r, u16::from(r) * 4093));
    }
    code.extend([
        Mulw(0, 0, 15),
        Addw(14, 14, 0),
        trame_wire::Instruction::Xor(13, 13, 14),
        Ret(0, 13, 15),
    ]);
    let source = program(code);
    let sealed = emit(&source, 0, &[]).unwrap();
    let checked = sealed.check(&source).unwrap();
    assert_eq!(checked.inputs, 65536);
    assert_eq!(checked.cuts.len(), 1);
    assert!(checked.missing_native_outcomes.is_empty());
    assert!(
        sealed
            .manifest()
            .instructions
            .iter()
            .all(|i| !matches!(i,Lui(_,n) if *n>0xfffff))
    );
}

#[test]
fn branches_jumps_early_returns_and_identical_successor_outcomes() {
    let source = program(vec![
        Br0(0, 1),
        Br0(0, 4),
        Const(15, 9),
        Ret(15, 0, 15),
        Jmp(5),
        Ret(0, 0, 0),
    ]);
    let sealed = emit(&source, 0, &[]).unwrap();
    let checked = sealed.check(&source).unwrap();
    assert_eq!(checked.cuts.len(), 2);
    assert!(checked.missing_source_outcomes.is_empty());
    assert!(checked.missing_native_outcomes.is_empty());
    assert!(
        checked
            .cuts
            .iter()
            .all(|c| c.3.iter().any(|s| s.2 == "jump"))
    );
}

#[test]
fn byte_decoder_rejects_forbidden_clobbers_extensions_and_bad_destinations() {
    let f = fixture();
    let original = hex(f["regions"][0]["image"].as_str().unwrap());
    for (offset, patch) in [
        (0, "13020000"),
        (8, "63e1a200"),
        (24, "6f000000"),
        (12, "3386a202"),
        (0, "73000000"),
        (0, "03050000"),
    ] {
        let mut bytes = original.clone();
        let patch = hex(patch);
        bytes[offset..offset + patch.len()].copy_from_slice(&patch);
        assert!(validate_image(&bytes).is_err(), "offset {offset}");
    }
    assert!(validate_image(&original[..39]).is_err());
    let undefined = vec![Addi(10, 31, 0), Addi(11, 0, 0), Addi(12, 0, 0)];
    assert!(seal(undefined, 0, &[]).unwrap_err().0.contains("undefined"));
    let joins = vec![
        Beq(10, 0, 8),
        Addi(5, 0, 1),
        Addi(10, 5, 0),
        Addi(11, 0, 0),
        Addi(12, 0, 0),
    ];
    assert!(seal(joins, 0, &[]).unwrap_err().0.contains("undefined"));
}

#[test]
fn encoding_bounds_fixed_layout_and_pin_validation() {
    for invalid in [
        Addi(32, 0, 0),
        Addi(5, 0, 2048),
        Addi(5, 0, -2049),
        Slli(5, 0, 64),
        Lui(5, 0x100000),
        Beq(0, 0, 2),
        Beq(0, 0, 4096),
        Jal(1 << 20),
    ] {
        assert!(invalid.encode().is_err());
    }
    let code = vec![Addi(10, 0, 0), Addi(11, 0, 0), Addi(12, 0, 0)];
    assert!(seal(code.clone(), 2, &[]).is_err());
    assert!(seal(code.clone(), u64::MAX - 3, &[]).is_err());
    assert!(
        seal(
            code.clone(),
            0,
            &[Pin {
                offset: 0,
                bytes: vec![]
            }]
        )
        .is_err()
    );
    assert!(
        seal(
            code.clone(),
            0,
            &[Pin {
                offset: 2,
                bytes: vec![0; 4]
            }]
        )
        .is_err()
    );
    let bytes = code[0].encode().unwrap().to_vec();
    assert!(
        seal(
            code,
            0,
            &[
                Pin {
                    offset: 0,
                    bytes: bytes.clone()
                },
                Pin { offset: 0, bytes }
            ]
        )
        .is_err()
    );
}

#[test]
fn byte_changes_and_source_changes_invalidate_candidate() {
    let source = split();
    let sealed = emit(&source, 0, &[]).unwrap();
    let another = program(vec![Ret(0, 0, 0)]);
    assert!(sealed.check(&another).unwrap_err().0.contains("identity"));
    let mut bytes = sealed.image().to_vec();
    bytes[0..4].copy_from_slice(&Addi(13, 0, 0).encode().unwrap());
    assert_ne!(
        replay_image(&bytes, 1).unwrap().result,
        source.run(1).result.map(u64::from)
    );
}

#[test]
fn equivalent_encoding_is_rejected_by_exact_pin() {
    let original = vec![Addi(11, 10, 0), Addi(12, 0, 0)];
    let pin = Pin {
        offset: 0,
        bytes: original[0].encode().unwrap().to_vec(),
    };
    let alternative = vec![Add(11, 10, 0), Addi(12, 0, 0)];
    let unpinned = seal(alternative.clone(), 0, &[]).unwrap();
    for k in [0, 1, 2048, 65535] {
        assert_eq!(
            replay_image(unpinned.image(), k).unwrap().result,
            [u64::from(k), u64::from(k), 0]
        );
    }
    assert!(
        seal(alternative, 0, &[pin])
            .unwrap_err()
            .0
            .contains("pin mismatch at byte 0")
    );
    assert!(seal(original, 0, &[]).is_ok());
}

#[test]
fn uncovered_source_and_native_outcomes_remain_explicit() {
    let source = program(vec![Br0(15, 2), Const(1, 7), Ret(0, 0, 0)]);
    let sealed = emit(&source, 0, &[]).unwrap();
    let checked = sealed.check(&source).unwrap();
    assert!(checked.unexecuted_source.contains(&1));
    assert!(checked.missing_source_outcomes.contains(&(0, 2)));
    assert!(!checked.unexecuted_native.is_empty());
    assert!(!checked.missing_native_outcomes.is_empty());
}

#[test]
fn maximum_source_and_long_native_branches_fit_without_extensions() {
    let mut code = vec![Br0(0, 63)];
    for _ in 1..63 {
        code.push(Mulw(0, 0, 0));
    }
    code.push(Ret(0, 0, 0));
    let source = program(code);
    let sealed = emit(&source, 0xffff_ffff_fff0_0000, &[]).unwrap();
    assert!(sealed.image().len() > 4096);
    assert!(sealed.image().len() <= 16384 * 4);
    for k in [0, 1, 2, 65535] {
        assert_eq!(
            replay_image(sealed.image(), k).unwrap().result,
            source.run(k).result.map(u64::from)
        );
    }
    assert!(
        sealed
            .manifest()
            .instructions
            .iter()
            .any(|op| matches!(op,Jal(delta) if *delta>4096))
    );
}

#[test]
fn evidence_budget_exhaustion_is_unresolved_and_does_not_change_translation() {
    let source = program(vec![Ret(0, 0, 0)]);
    let sealed = emit(&source, 0, &[]).unwrap();
    let before = sealed.image().to_vec();
    assert!(
        sealed
            .check_with_cut_budget(&source, 0)
            .unwrap_err()
            .0
            .starts_with("unresolved:")
    );
    assert_eq!(before, sealed.image());
    assert!(sealed.check(&source).is_ok());
}

#[test]
fn compact_signed_patterns_preserve_bits_and_original_encoding_limits() {
    use trame_wire::compact;
    for inst in [
        Addi(5, 0, -2048),
        Xori(5, 5, -1),
        Andi(5, 5, -1),
        Sltiu(5, 5, -1),
        Beq(0, 0, -4096),
        Bne(0, 0, 4092),
        Bltu(0, 0, -4),
        Jal(-1048576),
    ] {
        let raw = compact::to_vec(&inst).unwrap();
        assert!(raw.starts_with(b"!1 "));
        let restored: Inst = compact::from_slice(&raw).unwrap();
        assert_eq!(restored, inst);
        assert_eq!(restored.encode().unwrap(), inst.encode().unwrap());
    }
    assert_eq!(
        compact::to_string(&Addi(5, 0, -1)).unwrap(),
        "!1 (Addi [5 0 4294967295])"
    );
    for raw in [
        "!1 (Addi [5 0 4294967296])",
        "!1 (Addi [5 0 -1])",
        "!1 (Addi [5 0 '4294967295'])",
        "{\"Addi\":[5,0,-1]}",
        "!1 (Addi [5 0 0]) ()",
        "!1 (Addi [5 0 0] Addi [5 0 0])",
    ] {
        assert!(compact::from_str::<Inst>(raw).is_err(), "{raw}");
    }
    for raw in [
        "!1 (Addi [5 0 2048])",
        "!1 (Addi [5 0 4294965247])",
        "!1 (Beq [0 0 4096])",
        "!1 (Jal 1048576)",
    ] {
        assert!(compact::from_str::<Inst>(raw).is_err());
    }
    let source = split();
    let sealed = emit(&source, 0, &[]).unwrap();
    let record = compact::parse(&compact::to_vec(sealed.manifest()).unwrap()).unwrap();
    assert_eq!(record["format"], "trame.rv64i-selection/1");
    assert_eq!(record["source_instructions"][0][0], "const");
    assert!(
        trame_vm::Program::from_source(b"!1 (code [[ret 0 0 0]] format um.program/1 profile UM16)")
            .is_err()
    );
    assert!(
        trame_vm::Program::from_source(
            b"{\"format\":\"um.program/1\",\"profile\":\"UM16\",\"code\":[[\"ret\",0,0,0]]}"
        )
        .is_err()
    );
}

#[test]
fn public_compact_isa_vectors_cover_all_original_admissions() {
    let rows = trame_wire::compact::parse(include_bytes!(
        "../../../../../../implementation/wire/vectors/isa.trc"
    ))
    .unwrap();
    let mut valid = 0;
    let mut invalid = 0;
    for row in rows["vectors"].as_array().unwrap() {
        let raw = hex(row["hex"].as_str().unwrap());
        let source = trame_vm::Program::from_image(&raw);
        if row.get("invalid").is_some() {
            assert!(source.is_err(), "{:?}", row["id"]);
            invalid += 1;
        } else {
            let source = source.unwrap();
            let sealed = emit(&source, 0, &[]).unwrap();
            let k = row["k"].as_u64().unwrap() as u16;
            let got = replay_image(sealed.image(), k).unwrap();
            for i in 0..3 {
                assert_eq!(got.result[i], row["expected"][i].as_u64().unwrap());
            }
            assert_eq!(
                u64::from(source.run(k).ticks),
                row["ticks"].as_u64().unwrap()
            );
            valid += 1;
        }
    }
    assert_eq!((valid, invalid), (16, 33));
}
