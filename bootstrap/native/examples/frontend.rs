//! Developer microbenchmark. Run the same release binary once per paired sample.
//! The optional argument is the target milliseconds per case (default 40).
//! Capacity queries, fixture generation, reference checks and SHA-256 are untimed.
//! Scratch is reused. Each UM16 call starts with freshly cleared byte markers.
#![forbid(unsafe_code)]
use std::{
    fmt::Write,
    hint::black_box,
    time::{Duration, Instant},
};
use trame_bootstrap::IMAGE_CAPACITY;
use trame_native_bootstrap::{Machine, Region, encoder, scan_record};
use trame_wire::{Artifact, Kind, Record, compact, parse_record};

const LIMIT: u64 = 100_000_000;

fn digest(bytes: &[u8]) -> String {
    Artifact::from_bytes("sample", bytes).unwrap().sha256
}

fn count(v: &compact::Value) -> u64 {
    1 + match v {
        compact::Value::Object(map) => map.values().map(count).sum::<u64>(),
        compact::Value::Array(items) => items.iter().map(count).sum(),
        _ => 0,
    }
}

fn invoke(src: &[u8], scratch: &mut [u8], marks: &mut [bool]) -> (u8, u64, u64) {
    if marks.is_empty() {
        let r = scan_record::<false>(src, scratch, LIMIT).unwrap();
        return (r.status, r.value, r.ticks);
    }
    let cap = scratch.len();
    let mut regions = [
        Region::input(src, 1).unwrap(),
        Region::uninitialized(scratch, marks, 8)
            .unwrap()
            .restrict(8..cap, 0..cap)
            .unwrap(),
    ];
    let mut m = Machine::<false>::new(&mut regions, LIMIT).unwrap();
    let (a, b) = (m.base(0).unwrap(), m.base(1).unwrap());
    let (status, size) = encoder::v_compile(&mut m, a, src.len() as u64, b, cap as u64).unwrap();
    (status, size, m.ticks())
}

fn measure(name: &str, src: &[u8], target: Duration) {
    let (size, mark_len, value, image) = if src.starts_with(b"!u1") {
        let input = parse_record(Kind::Program, src).unwrap();
        let Record::Program(program) = input.record() else {
            unreachable!()
        };
        let expected = trame_encode::emit(program).unwrap();
        (
            IMAGE_CAPACITY,
            IMAGE_CAPACITY,
            expected.len() as u64,
            expected,
        )
    } else {
        // The !s1 parser adds two implied root fields to the value tree.
        let count = count(&compact::parse(src).unwrap()) - 2;
        let query = scan_record::<false>(src, &mut [], LIMIT).unwrap();
        assert_eq!((query.status, query.value), (15, 129 + 2 * count));
        (query.value as usize * 8, 0, count, Vec::new())
    };
    let mut scratch = vec![0xa5; size];
    let mut marks = vec![true; mark_len];
    let expected = invoke(src, &mut scratch, &mut marks);
    assert_eq!((expected.0, expected.1), (0, value), "{name}");
    let verify = |scratch: &[u8], marks: &[bool]| {
        assert_eq!(&scratch[..image.len()], image);
        for (i, &set) in marks.iter().enumerate() {
            assert_eq!(set, i < image.len());
        }
        digest(scratch)
    };
    let output = verify(&scratch, &marks);
    let mut step = || {
        let result = invoke(
            black_box(src),
            black_box(&mut scratch),
            black_box(&mut marks),
        );
        assert_eq!(black_box(result), expected, "{name}");
    };
    // Calibrate batches to about 0.5 ms, so the clock stays out of short calls.
    let warmup = Instant::now();
    for _ in 0..4 {
        step();
    }
    let batch = (2_000_000 / warmup.elapsed().as_nanos().max(1)).clamp(1, 4096) as u64;
    let mut iterations = 0u64;
    let start = Instant::now();
    let elapsed = loop {
        for _ in 0..batch {
            step();
        }
        iterations += batch;
        let elapsed = start.elapsed();
        if elapsed >= target {
            break elapsed;
        }
    };
    assert_eq!(verify(&scratch, &marks), output);
    scratch.fill(0xa5);
    marks.fill(true);
    assert_eq!(invoke(src, &mut scratch, &mut marks), expected);
    assert_eq!(verify(&scratch, &marks), output);
    println!(
        "{name}\t{}\t{size}\t{mark_len}\t{}\t{value}\t{}\t{iterations}\t{:.3}\t{}\t{output}",
        src.len(),
        expected.0,
        expected.2,
        elapsed.as_nanos() as f64 / iterations as f64,
        digest(src)
    );
}

fn main() {
    let ms = std::env::args()
        .nth(1)
        .map_or(40, |s| s.parse().expect("expected milliseconds"));
    assert!((1..=10_000).contains(&ms));
    let target = Duration::from_millis(ms);
    let mut long = String::from("!u1\n");
    for i in 0..63 {
        writeln!(long, "const {} {}", i % 16, i * 997).unwrap();
    }
    long.push_str("ret 0 1 2\n");
    let mut keys = String::from("!s1 (");
    for i in 0..1024 {
        write!(keys, "'field\\u{{5f}}{i}' {i} ").unwrap();
    }
    keys.push(')');
    let horizontal = format!("!u1\nret{}0 1 2\n", " \t".repeat(8192));
    let bare = format!("!s1 (name {})", "alpha_01".repeat(2048));
    let space = format!("!s1 (name{}end)", " \t\r\n".repeat(4096));
    println!(
        "case\tinput_bytes\tscratch_bytes\tmark_bytes\tstatus\tvalue\tticks\titerations\tns_per_op\tinput_sha256\tscratch_sha256"
    );
    for (name, src) in [
        ("um16_short", b"!u1\nret 0 1 2\n".as_slice()),
        (
            "um16_split",
            include_bytes!("../../../examples/split.trame"),
        ),
        ("um16_64", long.as_bytes()),
        ("um16_horizontal", horizontal.as_bytes()),
        ("scan_short", b"!s1 (k [0 - ~ (k 'hello')])"),
        (
            "scan_module",
            include_bytes!("../../../stdlib/collections/vector.trame"),
        ),
        ("scan_keys", keys.as_bytes()),
        ("scan_bare", bare.as_bytes()),
        ("scan_space", space.as_bytes()),
    ] {
        measure(name, src, target);
    }
}
