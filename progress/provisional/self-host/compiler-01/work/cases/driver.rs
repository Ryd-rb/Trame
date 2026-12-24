//! Development controls against the installed compiler. No emitted code runs here.
use super::*;
use std::sync::OnceLock;

fn driver() -> &'static Driver<'static> {
    static INSTALLED: OnceLock<Driver<'static>> = OnceLock::new();
    INSTALLED.get_or_init(|| Driver::checked(WORDS, SITES).unwrap())
}

fn lengths(parts: &[&[u8]]) -> Vec<u8> {
    parts
        .iter()
        .flat_map(|p| (p.len() as u64).to_le_bytes())
        .collect()
}

const LIB: &[u8] = include_bytes!("native/halve.trame");
const MAIN: &[u8] = include_bytes!("native/choose.trame");
const SMALL: [usize; 8] = [131072, 4096, 4096, 4096, 4096, 8192, 131072, 56];

#[test]
fn same_destination_distinct_arms_and_exact_grants() {
    let source = [LIB, MAIN].concat();
    let sizes = lengths(&[LIB, MAIN]);
    let build = |caps, fuel| driver().build(&source, &sizes, caps, fuel, |_| {});
    let (run, files) = build(SMALL, LIMIT).unwrap();
    assert_eq!((run.status, run.part), (0, Some(2)), "{run:?}");
    assert_eq!(files.len(), FILES.len());
    assert_eq!(files[5].len() as u64, run.value);
    let mut exact = SMALL;
    for (out, file) in exact.iter_mut().skip(1).zip(&files) {
        *out = file.len();
    }
    let (replay, repeat) = build(exact, LIMIT).unwrap();
    assert_eq!(replay.status, 0);
    assert_eq!(files, repeat);
    let stop = build(exact, replay.ticks - 1).unwrap_err();
    assert_eq!(stop.fault, Fault::Limit);
    assert_eq!(stop.completed, replay.ticks - 1);
    let (run, final_files) = build(exact, replay.ticks).unwrap();
    assert_eq!(run, replay);
    assert_eq!(final_files, files);
    for i in 1..8 {
        let mut short = exact;
        short[i] -= if i == 2 { 8 } else { 1 };
        let (r, denied) = build(short, LIMIT).unwrap();
        assert_ne!(r.status, 0, "accepted one short at {i}");
        assert!(denied.is_empty());
    }
    let mut low = SMALL;
    low[0] = 0;
    let (r, denied) = build(low, LIMIT).unwrap();
    assert_ne!(r.status, 0);
    assert!(denied.is_empty());
}

#[test]
fn full_input_and_contract_checks() {
    let wrong = String::from_utf8(MAIN.to_vec())
        .unwrap()
        .replace("floor_half", "ceil_half");
    let cold = String::from_utf8(MAIN.to_vec())
        .unwrap()
        .replace("u32 '0'", "u64 '0'");
    let extra = [MAIN, b" +"].concat();
    let empty: &[u8] = &[];
    for parts in [
        vec![MAIN],
        vec![MAIN, LIB],
        vec![LIB, LIB, MAIN],
        vec![LIB, wrong.as_bytes()],
        vec![LIB, cold.as_bytes()],
        vec![LIB, &extra],
        vec![LIB, empty, MAIN],
    ] {
        let (r, denied) = driver()
            .build(&parts.concat(), &lengths(&parts), SMALL, LIMIT, |_| {})
            .unwrap();
        assert_ne!(r.status, 0, "accepted {parts:?}");
        assert!(denied.is_empty());
    }
    let (r, denied) = driver()
        .build(LIB, &lengths(&[MAIN]), SMALL, LIMIT, |_| {})
        .unwrap();
    assert_ne!(r.status, 0);
    assert!(denied.is_empty());
}

#[test]
fn reject_tampered_installations() {
    for original in [WORDS, SITES] {
        let mut changed = original.to_vec();
        for index in [0, original.len() / 2, original.len() - 1] {
            changed[index] ^= 1;
            let candidate = if std::ptr::eq(original, WORDS) {
                Driver::checked(&changed, SITES)
            } else {
                Driver::checked(WORDS, &changed)
            };
            assert!(candidate.is_err());
            changed[index] ^= 1;
        }
    }
}

#[test]
fn decimal_rational_rounds_once_to_binary32() {
    for text in [
        "-0",
        "0.",
        "+.5",
        "1",
        "3.141592653589793",
        "16777217",
        "16777219",
        "1.000000059604644775390625",
        "1.000000178813934326171875",
        "1.00000005960464477539062500000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001",
        "1e-46",
        "-1e-45",
        "7.006492321624085354618647916449581e-46",
        "1.17549435e-38",
        "3.40282346638528859811704183484516925440e38",
        "3.4028236e38",
        "0e+999999999",
        "-1e999999999999999",
        "6e-99999999999",
        ".",
        "+",
        "1..0",
        ".e1",
        "2e",
        "1e--1",
        "1_2",
        "1.2.3",
    ] {
        let (mut frames, mut registers, mut transfer) = stack();
        let mut bytes = [0; 384];
        let mut flags = [0; 48];
        let (_, n) = driver()
            .program()
            .run(
                "binary32",
                &[base(0), natural(0), natural(text.len()), base(1)],
                &mut [
                    Region::input(text.as_bytes(), 1),
                    work(&mut bytes, &mut flags, 8).unwrap(),
                ],
                Workspace {
                    frames: &mut frames,
                    registers: &mut registers,
                    transfer: &mut transfer,
                },
                5_000_000,
                |_| {},
            )
            .unwrap();
        let value = text.parse::<f32>();
        assert_eq!(
            &transfer[..n],
            &[
                Slot::flag(value.is_ok()),
                Slot::word(value.map_or(0, |f| u64::from(f.to_bits())))
            ],
            "{text}"
        );
    }
}

fn source_target(source: &[u8], graphics: bool) -> (Run, Vec<Vec<u8>>) {
    let (mut frames, mut registers, mut transfer) = stack();
    let mut ws = Workspace {
        frames: &mut frames,
        registers: &mut registers,
        transfer: &mut transfer,
    };
    let mut args = vec![base(0), natural(source.len())];
    let mut data = CAPACITIES.map(|n| vec![0; n]);
    let mut marks = CAPACITIES.map(|n| vec![0; n.div_ceil(8)]);
    let mut file = vec![0; 64 * MIB];
    let mut flags = vec![0; file.len() / 8];
    let mut mem = vec![Region::input(source, 1)];
    for (i, (buf, ready)) in data.iter_mut().zip(&mut marks).enumerate() {
        args.push(base(i + 1));
        mem.push(work(buf, ready, ALIGN[i]).unwrap());
    }
    mem.push(work(&mut file, &mut flags, 8).unwrap());
    args.push(base(9));
    let entry = if graphics {
        "build_graphics"
    } else {
        args.push(natural(7));
        "build_kernel"
    };
    let (ticks, n) = driver()
        .program()
        .run(entry, &args, &mut mem, ws.loan(), LIMIT, |_| {})
        .unwrap();
    let run = ws.result(ticks, n, true).unwrap();
    if run.status != 0 {
        return (run, vec![]);
    }
    mem[8].initialized(56).unwrap();
    drop(mem);
    let mut lengths = [0usize; 7];
    for (length, word) in lengths.iter_mut().zip(data[7][..56].as_chunks::<8>().0) {
        *length = usize::try_from(u64::from_le_bytes(*word)).unwrap();
    }
    assert_eq!(lengths[6], if graphics { 9 } else { 7 });
    let mut files = vec![];
    for (i, (mut buf, bits)) in data.into_iter().zip(marks).enumerate().skip(1).take(6) {
        let n = lengths[i - 1] * if !graphics && i == 2 { 8 } else { 1 };
        assert!(n <= buf.len());
        assert!((0..n).all(|j| bits[j / 8] & (1 << (j % 8)) != 0));
        buf.truncate(n);
        files.push(buf);
    }
    (run, files)
}

#[test]
fn kernel_and_shader_contracts() {
    const HELPER: &str = include_str!("../../../../../../bootstrap/surface/compute/helper.trame");
    const GRAPH: &str = include_str!("../../../../../../bootstrap/surface/compute/graph.trame");
    for (source, graphics, changes) in [
        (
            HELPER,
            false,
            [
                ("entry triangular", "entry nope"),
                ("fn triangular i", "fn triangular b"),
                ("return */ n add n 1 2", "return triangular n"),
                ("fn triangular i n", "fn triangular i n n"),
            ],
        ),
        (
            GRAPH,
            true,
            [
                ("words output 64", "words output 0"),
                ("uv.x", "uv.z"),
                ("fn plot f4", "fn plot f3"),
                ("vertex 'triangle'", "fragment 'triangle'"),
            ],
        ),
    ] {
        let (run, files) = source_target(source.as_bytes(), graphics);
        assert_eq!(run.status, 0, "{run:?}");
        if graphics {
            assert_eq!(files[4].len(), 6 * 16);
            assert_eq!(files[5].len() % 4, 0);
            assert_eq!(&files[5][..4], &0x07230203u32.to_le_bytes());
        } else {
            assert!(files[0].starts_with(b"!s1 "));
            assert!(files[1].starts_with(b"TCODE01\0"));
        }
        for (from, to) in changes {
            assert!(source.contains(from));
            let (r, denied) = source_target(source.replace(from, to).as_bytes(), graphics);
            assert!(r.status != 0 && denied.is_empty(), "accepted {to}");
        }
    }
}
