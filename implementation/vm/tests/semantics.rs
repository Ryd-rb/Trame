use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use trame_vm::{Instruction::*, *};
use trame_wire::Program as WireProgram;
use trame_wire::compact::Value;

fn source(code: Vec<Instruction>) -> WireProgram {
    WireProgram {
        format: "um.program/1".into(),
        profile: "UM16".into(),
        code,
    }
}
fn program(code: Vec<Instruction>) -> Program {
    Program::new(&source(code)).unwrap()
}
fn split() -> Program {
    Program::from_source(include_bytes!("../../wire/vectors/split.trame")).unwrap()
}
fn hex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn isa_corpus() {
    let fixture: Value =
        trame_wire::compact::from_slice(include_bytes!("../../wire/vectors/isa.trc")).unwrap();
    let mut positive = 0;
    let mut negative = 0;
    for v in fixture["vectors"].as_array().unwrap() {
        let subject = Program::from_image(&hex(v["hex"].as_str().unwrap()));
        if v.get("invalid").is_some() {
            assert!(subject.is_err(), "{}", v["id"]);
            negative += 1;
        } else {
            let t = subject.unwrap().run(v["k"].as_u64().unwrap() as u16);
            assert_eq!(
                trame_wire::compact::value!(t.result),
                v["expected"],
                "{}",
                v["id"]
            );
            assert_eq!(
                u64::from(t.ticks),
                v["ticks"].as_u64().unwrap(),
                "{}",
                v["id"]
            );
            assert_eq!(t.steps.len(), usize::from(t.ticks));
            assert_eq!(t.steps.last().unwrap().outcome, Outcome::Return);
            positive += 1;
        }
    }
    assert_eq!((positive, negative), (16, 33));
}

#[test]
fn split_replay() {
    let expected: Value =
        trame_wire::compact::from_slice(include_bytes!("../../wire/vectors/expected.trc")).unwrap();
    let summaries: Value =
        trame_wire::compact::from_slice(include_bytes!("../../wire/vectors/replay.trc")).unwrap();
    for stage in summaries["stages"].as_array().unwrap() {
        let p = if stage["stage"] == "binary" {
            Program::from_image(&hex(expected["binaryHex"].as_str().unwrap())).unwrap()
        } else {
            split()
        };
        let mut paths = BTreeMap::new();
        let mut edges = BTreeMap::<(u8, Outcome), (u32, u16)>::new();
        let mut sites = BTreeSet::new();
        let mut max_ticks = 0;
        for k in 0..=u16::MAX {
            let t = p.run(k);
            let result = if k <= 2048 {
                [0, k, 2048 - k]
            } else {
                [1, 0, 0]
            };
            assert_eq!(t.result, result);
            assert_eq!(t.ticks, if k <= 2048 { 6 } else { 5 });
            *paths.entry(t.steps.clone()).or_insert(0_u32) += 1;
            max_ticks = max_ticks.max(t.ticks);
            for step in &t.steps {
                sites.insert(step.pc);
                if step.outcome != Outcome::Return {
                    let entry = edges.entry((step.pc, step.outcome)).or_insert((0, k));
                    entry.0 += 1;
                }
            }
        }
        assert_eq!(sites.len(), 8);
        assert_eq!(paths.len(), 2);
        assert_eq!(
            paths.values().copied().collect::<BTreeSet<_>>(),
            BTreeSet::from([2049, 63487])
        );
        assert_eq!(max_ticks, 6);
        assert_eq!(edges.len(), stage["edges"].as_array().unwrap().len());
        for edge in stage["edges"].as_array().unwrap() {
            let pc = edge["pc"].as_u64().unwrap() as u8;
            let tag = match edge["kind"].as_str().unwrap() {
                "next" => Outcome::Next,
                "zero" => Outcome::Zero,
                "nonzero" => Outcome::Nonzero,
                _ => panic!("fixture tag"),
            };
            let (count, first) = edges[&(pc, tag)];
            assert_eq!(u64::from(count), edge["count"].as_u64().unwrap());
            assert_eq!(u64::from(first), edge["first"].as_u64().unwrap());
        }
        let mut stream = Vec::new();
        p.write_replay(&mut stream).unwrap();
        assert_eq!(stream.len(), 1_249_282);
        assert_eq!(
            format!("{:x}", Sha256::digest(&stream)),
            stage["replay"]["sha256"].as_str().unwrap()
        );
        p.verify_replay(&stream).unwrap();
    }
}

#[test]
fn split_boundary_rows() {
    for (k, expected) in [
        (2048, "000800000008000006000001000202030004000504"),
        (2049, "01080100000000000500000100020106000704"),
    ] {
        let mut row = Vec::new();
        split().run(k).write_row(k, &mut row).unwrap();
        assert_eq!(row, hex(expected));
    }
    for k in [0, 1, 2047, 2048, 2049, 32767, 32768, 65534, 65535] {
        let t = split().run(k);
        assert_eq!(
            t.result,
            if k <= 2048 {
                [0, k, 2048 - k]
            } else {
                [1, 0, 0]
            }
        );
    }
}

type Binary = fn(u8, u8, u8) -> Instruction;
type Expected = fn(u16, u16) -> u16;
fn operations() -> [(Binary, Expected); 9] {
    [
        (Addw, |x, y| ((u32::from(x) + u32::from(y)) % 65536) as u16),
        (Subw, |x, y| {
            ((65536 + u32::from(x) - u32::from(y)) % 65536) as u16
        }),
        (Mulw, |x, y| ((u64::from(x) * u64::from(y)) % 65536) as u16),
        (Ule, |x, y| u16::from(x <= y)),
        (Ult, |x, y| u16::from(x < y)),
        (Eq, |x, y| u16::from(x == y)),
        (And, |x, y| x & y),
        (Xor, |x, y| x ^ y),
        (Or, |x, y| x | y),
    ]
}

#[test]
fn binary_aliases_and_boundaries() {
    for (op, expected) in operations() {
        for a in [0, 1, 15] {
            for b in [0, 1, 15] {
                for c in [0, 1, 15] {
                    for x in [0, 1, 32767, 32768, 65534, 65535] {
                        for y in [0, 1, 32767, 32768, 65534, 65535] {
                            let p =
                                program(vec![Const(b, x), Const(c, y), op(a, b, c), Ret(a, b, c)]);
                            let mut s = State::new(0x5678);
                            p.step(&mut s).unwrap();
                            p.step(&mut s).unwrap();
                            let incoming = *s.registers();
                            let transition = p.step(&mut s).unwrap();
                            let mut want = incoming;
                            want[usize::from(a)] =
                                expected(incoming[usize::from(b)], incoming[usize::from(c)]);
                            assert_eq!(s.registers(), &want);
                            assert_eq!((s.pc(), s.ticks()), (3, 3));
                            assert_eq!(transition.next_pc, Some(3));
                            assert_eq!(
                                transition.step,
                                TraceStep {
                                    pc: 2,
                                    outcome: Outcome::Next
                                }
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn exhaustive_modular_and_comparison_domain() {
    for (op, expected) in operations() {
        for (a, b, c) in [(0, 0, 1), (1, 0, 1), (15, 0, 1), (0, 1, 0), (0, 0, 0)] {
            let p = program(vec![Const(1, 65535), op(a, b, c), Ret(a, 0, 1)]);
            for k in 0..=u16::MAX {
                let input = |r| if r == 0 { k } else { 65535 };
                let t = p.run(k);
                assert_eq!(t.result[0], expected(input(b), input(c)));
                assert_eq!(t.ticks, 3);
            }
        }
    }
}

#[test]
fn shifts_immediates_and_aliases() {
    for shift in 0..=15 {
        for (a, b) in [(0, 0), (1, 0), (15, 0), (15, 15)] {
            for (op, left) in [(Shr as Binary, false), (Shl as Binary, true)] {
                let p = program(vec![Mov(b, 0), op(a, b, shift), Ret(a, b, 0)]);
                for k in 0..=u16::MAX {
                    let expected = if left {
                        ((u32::from(k) << shift) & 0xffff) as u16
                    } else {
                        k >> shift
                    };
                    assert_eq!(p.run(k).result[0], expected);
                }
            }
        }
    }
}

#[test]
fn initial_state_moves_and_return_aliases() {
    for k in [0, 1, 32768, 65535] {
        let initial = State::new(k);
        assert_eq!(
            (initial.pc(), initial.ticks(), initial.result()),
            (0, 0, None)
        );
        assert_eq!(initial.registers()[0], k);
        assert!(initial.registers()[1..].iter().all(|r| *r == 0));
        for a in 0..16 {
            for b in 0..16 {
                let p = program(vec![Const(a, 65535), Mov(b, a), Ret(b, b, b)]);
                assert_eq!(p.run(k).result, [65535; 3]);
            }
        }
    }
    let p = program(vec![Ret(0, 0, 0)]);
    let mut s = State::new(42);
    let ret = step(&p, &mut s).unwrap();
    assert_eq!(ret.result, Some([42; 3]));
    assert_eq!(ret.next_pc, None);
    assert_eq!(ret.ticks, 1);
    let snapshot = s.clone();
    assert_eq!(p.step(&mut s).unwrap_err().code, "vm.halted");
    assert_eq!(s, snapshot);
}

#[test]
fn branch_labels_same_destination_and_jumps() {
    let p = program(vec![Br0(0, 1), Jmp(3), Ret(0, 0, 0), Ret(0, 0, 0)]);
    let zero = p.run(0);
    let nonzero = p.run(1);
    assert_eq!(zero.steps[0].outcome, Outcome::Zero);
    assert_eq!(nonzero.steps[0].outcome, Outcome::Nonzero);
    assert_eq!(
        zero.steps.iter().map(|s| s.pc).collect::<Vec<_>>(),
        vec![0, 1, 3]
    );
    assert_eq!(zero.steps[1].outcome, Outcome::Jump);
    assert_eq!(nonzero.ticks, 3);
    assert_eq!(first_difference(&zero, &nonzero).unwrap().pc, 0);
}

#[test]
fn validates_unreachable_words_and_every_operand() {
    for op in [
        Const(16, 0),
        Mov(0, 16),
        Addw(0, 0, 16),
        Subw(16, 0, 0),
        Ule(0, 16, 0),
        Eq(0, 0, 16),
        And(0, 16, 0),
        Xor(16, 0, 0),
        Or(0, 0, 16),
        Shr(0, 0, 16),
        Shl(0, 16, 0),
        Mulw(0, 0, 16),
        Ult(0, 16, 0),
        Br0(16, 2),
        Br0(0, 1),
        Jmp(0),
        Jmp(3),
        Ret(0, 0, 16),
    ] {
        assert!(Program::new(&source(vec![Ret(0, 0, 0), op, Ret(0, 0, 0)])).is_err());
    }
    for bytes in [
        hex("554d3136010002001200000000000000"),
        hex("554d3136010002001200000002000001"),
    ] {
        assert!(Program::from_image(&bytes).is_err());
    }
    assert!(Program::new(&source(vec![])).is_err());
    assert!(Program::new(&source(vec![Ret(0, 0, 0); 65])).is_err());
    assert!(Program::new(&source(vec![Const(0, 1)])).is_err());
    assert!(Program::new(&source(vec![Ret(0, 0, 0), Br0(0, 1)])).is_err());
    let mut wrong = source(vec![Ret(0, 0, 0)]);
    wrong.profile = "UM-S".into();
    assert!(Program::new(&wrong).is_err());
    wrong.profile = "UM16".into();
    wrong.format = "um.program/2".into();
    assert!(Program::new(&wrong).is_err());
    for bytes in [
        include_bytes!("../../../design/examples/split/split.trame").as_slice(),
        b"!u1\nret 0 1 16\n",
        b"!u1\nret 0 1 2\n!u1\nret 0 0 0",
        b"!u1\nret 1 02 3",
        b"!1 (format um.program/1 profile UM16 code [[ret 0 0 0]])",
        b"{}".as_slice(),
        b"{\"format\":\"um.program/1\",\"format\":\"um.program/1\"}".as_slice(),
    ] {
        assert!(Program::from_source(bytes).is_err());
    }
    for length in 0..8 {
        assert!(Program::from_image(&[0; 8][..length]).is_err());
    }
}

#[test]
fn validated_program_owns_snapshot_and_handles_foreign_state() {
    let mut original = source(vec![Const(0, 9), Ret(0, 0, 0)]);
    let p = Program::new(&original).unwrap();
    original.code[0] = Const(16, 0);
    assert_eq!(p.run(0).result, [9; 3]);
    let long = program(vec![Mov(0, 0), Mov(0, 0), Ret(0, 0, 0)]);
    let short = program(vec![Ret(0, 0, 0)]);
    let mut s = State::new(0);
    long.step(&mut s).unwrap();
    let saved = s.clone();
    assert_eq!(short.step(&mut s).unwrap_err().code, "vm.pc");
    assert_eq!(s, saved);
}

#[test]
fn mutants() {
    let base = split();
    let fixture: Value =
        trame_wire::compact::from_slice(include_bytes!("../../wire/vectors/mutations.trc"))
            .unwrap();
    for mutant in fixture["mutations"].as_array().unwrap() {
        let mut code = base.instructions().to_vec();
        code[mutant["index"].as_u64().unwrap() as usize] =
            trame_wire::compact::from_value(mutant["replace"].clone()).unwrap();
        let p = program(code);
        let first = (0..=u16::MAX)
            .find(|k| p.run(*k).result != base.run(*k).result)
            .unwrap();
        assert_eq!(
            u64::from(first),
            mutant["first"].as_u64().unwrap(),
            "{}",
            mutant["id"]
        );
    }
    let mut code = base.instructions().to_vec();
    for edit in fixture["reachability"]["edits"].as_array().unwrap() {
        code[edit["index"].as_u64().unwrap() as usize] =
            trame_wire::compact::from_value(edit["replace"].clone()).unwrap();
    }
    let p = program(code);
    let mut zero = 0;
    let mut nonzero = 0;
    for k in 0..=u16::MAX {
        let t = p.run(k);
        let expected = base.run(k);
        assert_eq!((t.result, t.ticks), (expected.result, expected.ticks));
        for step in t.steps {
            if step.pc == 4 {
                match step.outcome {
                    Outcome::Zero => zero += 1,
                    Outcome::Nonzero => nonzero += 1,
                    _ => panic!("branch"),
                }
            }
        }
    }
    assert_eq!((zero, nonzero), (2049, 0));
}

#[test]
fn replay_tamper_and_first_differing_pc() {
    let p = split();
    let mut stream = Vec::new();
    p.write_replay(&mut stream).unwrap();
    for (offset, code, pc) in [
        (0, "replay.input", 0),
        (2, "replay.result", 5),
        (8, "replay.ticks", 5),
        (9, "replay.step", 0),
        (14, "replay.step", 2),
        (43029, "replay.input", 0),
    ] {
        let mut bad = stream.clone();
        bad[offset] ^= 1;
        let d = p.verify_replay(&bad).unwrap_err();
        assert_eq!(d.code, code);
        assert_eq!(d.path, format!("/code/{pc}"));
        assert_eq!(d.input, Some(if offset >= 43029 { 2049 } else { 0 }));
    }
    let mut duplicate = stream.clone();
    duplicate[21..23].copy_from_slice(&0_u16.to_le_bytes());
    assert_eq!(p.verify_replay(&duplicate).unwrap_err().input, Some(1));
    for end in [0, 8, 9, 10, stream.len() - 1] {
        assert_eq!(
            p.verify_replay(&stream[..end]).unwrap_err().code,
            "replay.truncated"
        );
    }
    stream.push(0);
    assert_eq!(
        p.verify_replay(&stream).unwrap_err().code,
        "replay.trailing"
    );
    let expected = p.run(0);
    assert_eq!(first_difference(&expected, &expected), None);
    let mut bad = expected.clone();
    bad.steps[2].outcome = Outcome::Zero;
    assert_eq!(first_difference(&expected, &bad).unwrap().pc, 2);
    let mut bad = expected.clone();
    bad.result[0] = 1;
    assert_eq!(first_difference(&expected, &bad).unwrap().pc, 5);
    let mut bad = expected.clone();
    bad.steps.pop();
    assert_eq!(first_difference(&expected, &bad).unwrap().pc, 5);
    let mut bad = expected.clone();
    bad.ticks -= 1;
    assert_eq!(first_difference(&expected, &bad).unwrap().pc, 5);
}

#[test]
fn replay_alternates_short_and_maximum_paths() {
    let mut code = vec![Const(1, 1), And(2, 0, 1), Br0(2, 63)];
    code.resize(63, Mov(3, 0));
    code.push(Ret(0, 3, 2));
    let p = program(code);
    let mut stream = Vec::new();
    p.write_replay(&mut stream).unwrap();
    p.verify_replay(&stream).unwrap();

    // Independent row construction: even inputs take PCs 0,1,2,63, odd
    // inputs 0..=63. Branch labels are 1 and 2, the return label is 4.
    assert_eq!(stream.len(), 5_046_272);
    assert_eq!(
        format!("{:x}", Sha256::digest(&stream)),
        "6a6af248cea7693a28003020498a6d77a6847f98791d06988fc30861ec6f9861"
    );

    // Compare every recycled path with a fresh, independently owned trace.
    // Odd inputs also write register 3. Even inputs must see it reset to zero.
    let mut offset = 0;
    let mut row = Vec::new();
    for k in 0..=u16::MAX {
        let trace = p.run(k);
        if k & 1 == 0 {
            assert_eq!((trace.result, trace.ticks), ([k, 0, 0], 4));
        } else {
            assert_eq!((trace.result, trace.ticks), ([k, k, 1], 64));
        }
        row.clear();
        trace.write_row(k, &mut row).unwrap();
        assert_eq!(&stream[offset..offset + row.len()], row, "input {k}");
        offset += row.len();
    }
    assert_eq!(offset, stream.len());

    // Last label in the first full-length path, then the short path after it.
    for (pos, k) in [(17 + 137 - 1, 1), (17 + 137 + 17 - 1, 2)] {
        stream[pos] ^= 1;
        let d = p.verify_replay(&stream).unwrap_err();
        assert_eq!(d.code, "replay.step");
        assert_eq!(d.input, Some(k));
        assert_eq!(d.path, "/code/63");
        stream[pos] ^= 1;
    }
}

#[test]
fn io_errors_propagate() {
    struct Reject;
    impl std::io::Write for Reject {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("synthetic storage failure"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    assert!(split().write_replay(&mut Reject).is_err());
}
