//! Development regressions for the installed self-host guest, outside the source manifest.
use crate::{
    Frame, Observation, Region, Slot, Workspace, base,
    hosted::{Driver, SITES, WORDS},
    work,
};
use std::sync::OnceLock;

mod player;

fn w(v: u64) -> Slot {
    Slot::word(v)
}

fn words(values: &[u64]) -> Vec<u8> {
    values.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn call(name: &str, args: &[Slot], mem: &mut [Region<'_>], expected: &[Slot]) -> Vec<Observation> {
    static DRIVER: OnceLock<Driver<'static>> = OnceLock::new();
    let driver = DRIVER.get_or_init(|| Driver::checked(WORDS, SITES).unwrap());
    let mut result = [Slot::default(); 32];
    let stack = Workspace {
        frames: &mut [Frame::default(); 32],
        registers: &mut [Slot::default(); 512],
        transfer: &mut result,
    };
    let mut accesses = Vec::new();
    let (_, n) = driver
        .program()
        .run(name, args, mem, stack, 1_000_000, |e| {
            if matches!(e.observed, Observation::Load(..) | Observation::Store(..)) {
                accesses.push(e.observed);
            }
        })
        .unwrap_or_else(|stop| panic!("{name} {args:?}: {stop:?}"));
    assert_eq!(&result[..n], expected, "{name} {args:?}");
    accesses
}

fn put(mem: &mut [Region<'_>], region: usize, index: u64, value: u64) {
    call("set_word", &[base(region), w(index), w(value)], mem, &[]);
}

#[test]
fn natural_uses_lexer_endpoints() {
    for (text, ok, end, value) in [
        ("0", true, 1, 0),
        ("00042", false, 1, 0),
        (" 42]", true, 3, 42),
        ("18446744073709551615", true, 20, u64::MAX),
        ("18446744073709551616", false, 19, 0),
        ("12x", false, 2, 0),
        ("name", false, 4, 0),
        ("", false, 0, 0),
    ] {
        call(
            "wire_nat",
            &[base(0), w(text.len() as u64), w(0)],
            &mut [Region::input(text.as_bytes(), 1)],
            &[Slot::flag(ok), w(end), w(value)],
        );
    }
}

#[test]
fn field_capacity_and_zero_ranges() {
    let v = 0xff00_0123_4567_89abu64;
    for len in [0, 1, 3, 4, 8, 9, 16] {
        let end = 3 + len;
        for cap in [0, end - 1, end] {
            let mut out = [0xa5; 24];
            let mut marks = [0; 3];
            call(
                "xnum",
                &[base(0), w(cap), w(3), w(v), w(len)],
                &mut [work(&mut out, &mut marks, 1).unwrap()],
                &[w(end)],
            );
            let mut want = [0xa5; 24];
            if cap == end {
                want[3..end as usize].copy_from_slice(&u128::from(v).to_le_bytes()[..len as usize]);
            }
            assert_eq!(out, want);
        }
    }
    for (a, b, cap) in [
        (3, 20, 20),
        (7, 8, 8),
        (8, 24, 24),
        (3, 20, 19),
        (9, 9, 9),
        (9, 5, 5),
    ] {
        let mut out = [0xa5; 32];
        let mut marks = [0; 4];
        let trace = call(
            "xzero",
            &[base(0), w(cap), w(a), w(b)],
            &mut [work(&mut out, &mut marks, 8).unwrap()],
            &[],
        );
        let mut want = [0xa5; 32];
        if a < b && b <= cap {
            want[a as usize..b as usize].fill(0);
        }
        assert_eq!(out, want);
        if a == 3 && cap == 20 {
            assert_eq!(trace.len(), 10);
            assert_eq!(trace[5], Observation::Store(0, 8, 8, 0));
        }
    }
}

#[test]
fn operand_layout_and_emission() {
    // One local, signed i8 -1, then a two-limb u128. The second pair is RCX/R8.
    let code = words(&[17, 8, u64::MAX, 7, 5, 9, 0]);
    let mut expected = vec![0x49, 0x8b, 0x86, 16, 0, 0, 0, 0x49, 0x8b, 0x96, 24, 0, 0, 0];
    for (op, bits) in [
        ([0x48, 0xb9], 255u64),
        ([0x49, 0xb8], 0),
        ([0x49, 0xb9], 5),
        ([0x49, 0xba], 9),
    ] {
        expected.extend(op);
        expected.extend(bits.to_le_bytes());
    }
    for cap in [0, 104, 154] {
        let mut out = [0xa5; 160];
        let mut marks = [0; 20];
        let mut mem = [
            Region::input(&code, 8),
            work(&mut out, &mut marks, 1).unwrap(),
        ];
        for (reg, i, start, end) in [(0, 0, 100, 114), (1, 1, 114, 134), (2, 3, 134, 154)] {
            let trace = call(
                "xoperand",
                &[base(1), w(cap), w(start), base(0), w(i), w(reg)],
                &mut mem,
                &[w(end)],
            );
            if cap == 0 {
                assert_eq!(trace.len(), 1);
                assert!(matches!(trace[0], Observation::Load(0, at, 8, _) if at == 8 * i));
            }
        }
        if cap == 0 {
            call(
                "xstage",
                &[base(1), w(0), w(100), base(0), w(0)],
                &mut mem,
                &[w(196), w(3)],
            );
        }
        let written = match cap {
            0 => 0,
            104 => 3,
            _ => 54,
        };
        let mut want = [0xa5; 160];
        want[100..100 + written].copy_from_slice(&expected[..written]);
        assert_eq!(out, want);
    }
}

#[test]
fn decoder_records_only_operand_starts_before_count_rejection() {
    for (stream, end, saved) in [
        (vec![], 0, vec![]),
        (vec![7, 0], 0, vec![]),
        (vec![1, 2, 0], 0, vec![]),
        (vec![8, 255, 0], 0, vec![]),
        (vec![17, 0], 0, vec![]),
        (vec![16], 0, vec![(0, 6)]),
        (
            vec![16, 8, u64::MAX, 7, 2, 3, 0],
            7,
            vec![(0, 6), (1, 8), (3, 7)],
        ),
        (
            [vec![16; 256], vec![0]].concat(),
            257,
            (0..256).map(|i| (i, 6)).collect(),
        ),
        (
            [vec![16; 257], vec![0]].concat(),
            0,
            (0..257).map(|i| (i, 6)).collect(),
        ),
    ] {
        let code = words(&stream);
        let n = stream.len() as u64;
        let mut scratch = vec![0; 8 * (64 + 7 * 258)];
        let mut marks = vec![0; scratch.len() / 8];
        let mut mem = [
            Region::input(&code, 8),
            work(&mut scratch, &mut marks, 8).unwrap(),
        ];
        put(&mut mem, 1, 0, n);
        put(&mut mem, 1, 64 + 5 * n, 6);
        let args = [base(0), w(n), base(1), w(1), w(0)];
        let trace = call("nvalues", &args, &mut mem, &[w(end)]);
        let stores: Vec<_> = trace
            .iter()
            .filter(|x| matches!(x, Observation::Store(..)))
            .copied()
            .collect();
        let want: Vec<_> = saved
            .iter()
            .map(|&(i, ty)| Observation::Store(1, (64 + 6 * n + i) * 8, 8, ty))
            .collect();
        assert_eq!(stores, want);
        for (i, _) in saved {
            let reads = trace
                .iter()
                .filter(|x| matches!(x, Observation::Load(0, at, 8, _) if *at == i * 8))
                .count();
            assert_eq!(reads, 1);
        }
        if end == 7 {
            call(
                "nvalue",
                &[base(0), w(n), base(1), w(1), w(1)],
                &mut mem,
                &[w(3)],
            );
            call("nadvance", &[base(0), w(3)], &mut mem, &[w(6)]);
        }
    }
}

#[test]
fn edge_checks_owner_and_both_terminators() {
    // Target 1, local and wide literal, matching signature, short signature and empty list.
    let code = words(&[1, 16, 7, 5, 6, 0, 6, 7, 0, 6, 0]);
    let mut scratch = [0; 8 * 144];
    let mut marks = [0; 144];
    let mut mem = [
        Region::input(&code, 8),
        work(&mut scratch, &mut marks, 8).unwrap(),
    ];
    for (i, value) in [(0, 11), (2, 2), (64 + 22 + 1, 3)] {
        put(&mut mem, 1, i, value);
    }
    // A foreign edge must fail even before the parameter pointer is initialized.
    call(
        "edge_sig",
        &[base(0), base(1), w(2), w(0)],
        &mut mem,
        &[Slot::flag(false)],
    );
    put(&mut mem, 1, 64 + 11 + 1, 6);
    put(&mut mem, 1, 64 + 66 + 1, 6);
    let args = [base(0), base(1), w(9), w(1)];
    call("value_sig", &args, &mut mem, &[Slot::flag(false)]);
    put(&mut mem, 1, 64 + 66 + 2, 7);
    call(
        "edge_sig",
        &[base(0), base(1), w(3), w(0)],
        &mut mem,
        &[Slot::flag(true)],
    );
    for (sig, start, ok) in [(8, 5, true), (6, 5, false), (6, 2, false), (7, 2, true)] {
        call(
            "value_sig",
            &[base(0), base(1), w(sig), w(start)],
            &mut mem,
            &[Slot::flag(ok)],
        );
    }
    call(
        "arg_type",
        &[base(0), base(1), w(2)],
        &mut mem,
        &[w(7), w(5)],
    );
}

#[test]
fn queue_and_candidate_boundaries() {
    let mut queue = [0; 8192];
    let mut marks = [0; 1024];
    let mut mem = [work(&mut queue, &mut marks, 8).unwrap()];
    put(&mut mem, 0, 6, 64);
    put(&mut mem, 0, 7, 64);
    call("search_enqueue", &[base(0), w(0), w(0)], &mut mem, &[]);
    put(&mut mem, 0, 6, 63); // Pop the first task.
    call(
        "search_enqueue",
        &[base(0), w(1), w((1 << 63) | 5)],
        &mut mem,
        &[],
    );
    for (i, value) in [
        (6, 61),
        (7, 68),
        (61, 256),
        (62, 257),
        (63, 1),
        (64, 2),
        (65, 259),
        (66, 261),
        (67, 322),
    ] {
        call("get_word", &[base(0), w(i)], &mut mem, &[w(value)]);
    }
    for n in [1, 2, 63, 64] {
        let mut raw = vec![0x5a; 8 + n * 4];
        raw[6..8].copy_from_slice(&(n as u16).to_le_bytes());
        let mut table = vec![0u8; 8192];
        table.extend_from_slice(&raw);
        let args = [base(0), base(1), w(n as u64), w(1)];
        for index in [None, Some(0), Some(raw.len() - 1), Some(6)] {
            let mut other = table.clone();
            if let Some(i) = index {
                other[8192 + i] ^= 1;
            }
            call(
                "search_unique",
                &args,
                &mut [Region::input(&other, 8), Region::input(&raw, 8)],
                &[Slot::flag(index.is_some())],
            );
        }
    }
}

#[test]
fn fact_disagreement_is_absorbing() {
    let mut facts = [0; 8704];
    let mut marks = [0; 1088];
    let a = words(&[11; 16]);
    let mut b = a.clone();
    b[8] = 12;
    let mut mem = [
        work(&mut facts, &mut marks, 8).unwrap(),
        Region::input(&a, 8),
        Region::input(&b, 8),
    ];
    let row = 63 * 17;
    put(&mut mem, 0, row + 16, 0);
    for (env, stores) in [(1, 17), (1, 0), (2, 1), (1, 0)] {
        let trace = call("fact_merge", &[base(0), base(env), w(63)], &mut mem, &[]);
        assert_eq!(
            trace
                .iter()
                .filter(|x| matches!(x, Observation::Store(..)))
                .count(),
            stores
        );
    }
    for i in 0..17 {
        let value = match i {
            1 => 131072 + 63 * 16 + 1,
            16 => 1,
            _ => 11,
        };
        call("get_word", &[base(0), w(row + i)], &mut mem, &[w(value)]);
    }
}

#[test]
fn tuple_zero_and_full_table() {
    const TABLE: u64 = 10_518_528 / 8;
    let mut scratch = vec![0; 10_518_528 + 8 * 524_288];
    let mut marks = vec![0; scratch.len() / 8];
    let input = words(&[7, 8, 9]);
    let mut mem = [
        work(&mut scratch, &mut marks, 8).unwrap(),
        Region::input(&input, 8),
    ];
    // The empty record and one long, unequal-length record leave room for exactly two items.
    put(&mut mem, 0, 5, 524285);
    put(&mut mem, 0, TABLE, 0);
    put(&mut mem, 0, TABLE + 1, 524283);
    for (offset, n, expected) in [
        (0, 0, 0),
        (0, 2, 524285),
        (0, 2, 524285),
        (8, 2, 524288),
        (0, 0, 0),
    ] {
        call(
            "front_intern",
            &[base(0), Slot::pointer(1, offset), w(n)],
            &mut mem,
            &[w(expected)],
        );
    }
    for (i, value) in [
        (5, 524288),
        (TABLE + 524285, 2),
        (TABLE + 524286, 7),
        (TABLE + 524287, 8),
    ] {
        call("get_word", &[base(0), w(i)], &mut mem, &[w(value)]);
    }
}
