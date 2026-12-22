//! Compare every folded classifier with the generated scalar graph. Check
//! that a type-correct change to a prerequisite disables the optimization.
#![forbid(unsafe_code)]
use trame_bootstrap::{Bootstrap, record_frontend};
use trame_native_bootstrap::{Fault, Machine, Region, encoder, scan_record};
use trame_systems_ir_provisional::{
    Module,
    ir::{Contracts, Decl, Function, Op, Term, Value},
};

#[path = "../lower.rs"]
mod lower;

type Skip = (Result<(u64,), Fault>, u64);

fn skip<const TRACE: bool>(
    source: Region<'_>,
    base: i128,
    len: u64,
    index: u64,
    limit: u64,
    foreign: bool,
) -> Skip {
    let mut regions = [source];
    let mut vm = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let pointer = if foreign {
        let mut other = [Region::input(b"x", 1).unwrap()];
        Machine::<false>::new(&mut other, 10)
            .unwrap()
            .base(0)
            .unwrap()
    } else {
        vm.off(vm.base(0).unwrap(), base).unwrap()
    };
    let result = encoder::v_skip_horizontal(&mut vm, pointer, len, index);
    if TRACE {
        assert_eq!(vm.trace().len() as u64, vm.ticks());
    } else {
        assert!(vm.trace().is_empty());
    }
    (result, vm.ticks())
}

#[test]
fn all_bytes_and_every_horizontal_budget() {
    for byte in 0..=u8::MAX {
        let data = [b'!', b'!', b' ', b'\t', byte, b' ', b'!'];
        let source = || Region::input(&data, 1).unwrap();
        let end = if matches!(byte, b' ' | b'\t') { 5 } else { 3 };
        // Taken iterations cost fourteen steps. A nonmatching byte followed
        // by the terminal return costs thirteen.
        let ticks = 14 * (end - 1) + 13;
        assert_eq!(
            skip::<true>(source(), 1, 6, 1, u64::MAX, false),
            (Ok((end,)), ticks)
        );
        for limit in 0..=ticks + 1 {
            assert_eq!(
                skip::<false>(source(), 1, 6, 1, limit, false),
                skip::<true>(source(), 1, 6, 1, limit, false),
                "byte {byte} budget {limit}"
            );
        }
    }
}

#[test]
fn skip_stops_before_the_first_disallowed_byte() {
    for (rights, n, i, foreign, answer) in [
        (3..6, 4, 1, false, Ok((4,))), // exact EOF, no sentinel read
        (3..6, 5, 1, false, Err(Fault::Access)),
        (4..7, 5, 1, false, Err(Fault::Access)),
        (3..7, 5, 1, false, Ok((4,))),
        (3..7, u64::MAX, u64::MAX - 1, false, Err(Fault::Position)),
        (0..7, 5, 1, true, Err(Fault::Identity)),
        (0..0, 1, 1, true, Ok((1,))),
    ] {
        let source = || {
            Region::input(b"!!! \t !", 1)
                .unwrap()
                .restrict(rights.clone(), 0..0)
                .unwrap()
        };
        let (expected, ticks) = skip::<true>(source(), 2, n, i, u64::MAX, foreign);
        assert_eq!(expected, answer);
        for limit in 0..=ticks + 1 {
            assert_eq!(
                skip::<false>(source(), 2, n, i, limit, foreign),
                skip::<true>(source(), 2, n, i, limit, foreign),
                "read {rights:?} length {n} start {i} budget {limit}"
            );
        }
    }
    fn uninitialized<const TRACE: bool>(limit: u64) -> Skip {
        let mut bytes = *b" \t!";
        let mut marks = [0];
        let source = Region::uninitialized_packed(&mut bytes, &mut marks, 1).unwrap();
        skip::<TRACE>(source, 0, 3, 0, limit, false)
    }
    for limit in 0..=50 {
        let checked = uninitialized::<true>(limit);
        let direct = uninitialized::<false>(limit);
        assert_eq!(direct, checked);
        if limit == 50 {
            assert_eq!(direct.0, Err(Fault::Uninitialized));
        }
    }
}

type Report = (Result<(u8, u64, u64), Fault>, Vec<u8>);

fn record<const TRACE: bool>(bytes: &[u8], room: usize, fuel: u64) -> Report {
    let mut scratch = vec![0xa5; room];
    let result = scan_record::<TRACE>(bytes, &mut scratch, fuel).map(|scan| {
        assert_eq!(scan.trace.is_empty(), !TRACE);
        (scan.status, scan.value, scan.ticks)
    });
    assert!(scratch[room / 8 * 8..].iter().all(|&b| b == 0xa5));
    (result, scratch)
}

fn room(len: usize) -> usize {
    8 * (129 + 2 * len) + 7
}

#[test]
fn bare_and_space_classifiers_cover_the_full_byte_domain() {
    for byte in 0..=u8::MAX {
        for mut input in [b"!s1 [ x".to_vec(), b"!s1 [ \r\n\t".to_vec()] {
            input.extend_from_slice(&[byte, b'y', b']']);
            let size = room(input.len());
            let expected = record::<true>(&input, size, 100_000);
            let (_, _, ticks) = expected.0.unwrap();
            assert_eq!(record::<false>(&input, size, ticks), expected, "{input:?}");
        }
    }
}

#[test]
fn long_runs_end_of_input_and_failed_scans_preserve_scratch() {
    let long = format!(
        "!s1 ({}word {}12+/A)",
        " \t\r\n".repeat(256),
        "a".repeat(1024)
    );
    for bytes in [
        &b""[..],
        b"!s1 ",
        b"!s1       ",
        b"!s1 bare",
        b"!s1 [bare",
        b"!s1 (word 1 word 2)",
        long.as_bytes(),
    ] {
        for size in [0, 7, room(bytes.len())] {
            let expected = record::<true>(bytes, size, 1_000_000);
            let (status, _, ticks) = expected.0.unwrap();
            if bytes == long.as_bytes() && size >= 8 {
                assert_eq!(status, 0);
            }
            assert_eq!(record::<false>(bytes, size, ticks), expected);
            for cut in [0, 1, 20, 41, ticks / 2, ticks - 1] {
                assert_eq!(
                    record::<false>(bytes, size, cut),
                    record::<true>(bytes, size, cut),
                    "length {} scratch {size} fuel {cut}",
                    bytes.len()
                );
            }
        }
    }
}

fn function<'a>(module: &'a mut Module, name: &str) -> &'a mut Function {
    module
        .decls
        .iter_mut()
        .find_map(|d| match d {
            Decl::Function(f) if f.name == name => Some(f),
            _ => None,
        })
        .unwrap()
}

fn costs(m: &Module, contracts: &Contracts) -> Vec<u64> {
    m.validate(contracts).unwrap();
    let mut code = String::new();
    lower::module(&mut code, "test", m, contracts);
    let mut found: Vec<_> = code
        .split("ctx.scan_prefix::<")
        .skip(1)
        .map(|s| s.split_once('>').unwrap().0.parse().unwrap())
        .collect();
    found.sort_unstable();
    let mut slice: Vec<u64> = code
        .split("bytes::skip_prefix::<")
        .skip(1)
        .map(|s| s.split_once('>').unwrap().0.parse().unwrap())
        .collect();
    slice.sort_unstable();
    assert_eq!(found, slice, "speculative and scalar classifiers differ");
    found
}

#[test]
fn folding_requires_exact_reader_carries_and_total_predicates() {
    let encoder = Bootstrap::installed().unwrap();
    let (original, contracts) = encoder.linked();
    assert_eq!(costs(original, contracts), [14]);
    let mut changed = original.clone();
    function(&mut changed, "byte_at").blocks[0].steps[0].op = Op::Simple("le".into());
    assert!(costs(&changed, contracts).is_empty());

    let mut changed = original.clone();
    let advance = &mut function(&mut changed, "skip_horizontal").blocks[1];
    let Term::Go(edge) = &mut advance.term else {
        unreachable!()
    };
    edge.args[2] = Value::Local(advance.params[2].0.clone());
    assert!(costs(&changed, contracts).is_empty());

    let mut changed = original.clone();
    let scan = &mut function(&mut changed, "skip_horizontal").blocks[0];
    // Same typed comparison, but now depends on runtime length and cursor.
    scan.steps[1].args = scan.params[1..]
        .iter()
        .map(|(n, _)| Value::Local(n.clone()))
        .collect();
    assert!(costs(&changed, contracts).is_empty());

    let (mut grammar, signatures) = record_frontend().unwrap();
    assert_eq!(costs(&grammar, &signatures), [20, 41]);
    // Checked subtraction may trap. Whitespace remains independently valid.
    function(&mut grammar, "lex_continue").blocks[0].steps[1].op = Op::Simple("sub".into());
    assert_eq!(costs(&grammar, &signatures), [20]);
}
