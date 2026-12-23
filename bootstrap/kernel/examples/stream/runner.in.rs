// Standalone executable appended to the generated kernel. No target features
// or unchecked access. The Rust controls omit Trame's logical clock.
use std::hint::black_box;
use std::time::Instant;

type Word = [u8; 4];
type Entry = fn(&mut u64, &mut [Word], i32, i32) -> Result<(i32,), Fault>;

fn paint(_: &mut u64, a: &mut [Word], lo: i32, hi: i32) -> Result<(i32,), Fault> {
    for slot in &mut a[lo as usize..hi as usize] {
        let x = i32::from_le_bytes(*slot);
        let y = x ^ ((x as u32 >> 13) as i32);
        *slot = y
            .wrapping_mul(1664525)
            .wrapping_add(1013904223)
            .to_le_bytes();
    }
    Ok((hi,))
}

fn reduce(_: &mut u64, a: &mut [Word], lo: i32, hi: i32) -> Result<(i32,), Fault> {
    let sum = a[lo as usize..hi as usize]
        .iter()
        .fold(0i32, |s, &x| s.wrapping_add(i32::from_le_bytes(x)));
    Ok((sum,))
}

fn prefix(_: &mut u64, a: &mut [Word], lo: i32, hi: i32) -> Result<(i32,), Fault> {
    let mut sum = 0i32;
    for slot in &mut a[lo as usize..hi as usize] {
        sum = sum.wrapping_add(i32::from_le_bytes(*slot));
        *slot = sum.to_le_bytes();
    }
    Ok((sum,))
}

const KERNELS: [(&str, Entry, Entry, u64); 3] = [
    ("paint", flat::v_paint, paint, 18),
    ("reduce", flat::v_reduce, reduce, 9),
    ("prefix", flat::v_prefix, prefix, 13),
];

fn check() {
    for row in REPLAY.lines() {
        let mut fields = row.split_whitespace();
        let k = fields.next().unwrap().parse::<usize>().unwrap();
        let lo = fields.next().unwrap().parse().unwrap();
        let hi = fields.next().unwrap().parse().unwrap();
        let mut left = fields.next().unwrap().parse().unwrap();
        let expected = fields.next().unwrap();
        let mut a = INITIAL.map(i32::to_le_bytes);
        let result = KERNELS[k].1(&mut left, &mut a, lo, hi);
        let actual = match result {
            Ok((v,)) => v.to_string(),
            Err(e) => format!("{e:?}"),
        };
        assert_eq!(actual, expected, "{row}");
        assert_eq!(
            left,
            fields.next().unwrap().parse::<u64>().unwrap(),
            "{row}"
        );
        for word in a {
            assert_eq!(
                i32::from_le_bytes(word),
                fields.next().unwrap().parse::<i32>().unwrap(),
                "{row}"
            );
        }
        assert!(fields.next().is_none());
    }
    eprintln!("{} UM-S replays passed", REPLAY.lines().count());
}

#[inline(never)]
fn timed(f: Entry, a: &mut [Word], rounds: u64) -> (u128, i32, u64) {
    let n = a.len() as i32;
    let mut left = u64::MAX;
    let mut digest = 0i32;
    let t = Instant::now();
    for _ in 0..rounds {
        let (v,) = f(
            black_box(&mut left),
            black_box(&mut *a),
            black_box(0),
            black_box(n),
        )
        .unwrap();
        digest = digest.wrapping_add(black_box(v));
    }
    (t.elapsed().as_nanos(), digest, u64::MAX - left)
}

fn sample() {
    println!("kernel,words,pair,trame_first,rounds,trame_ns,rust_ns,logical_ticks,digest");
    for (name, trame, rust, ticks) in KERNELS {
        for n in [8, 1024, 65536] {
            let rounds = (8_388_608 / n).min(131072);
            for pair in 0..24 {
                let mut a: Vec<_> = (0..n)
                    .map(|i| {
                        (i as i32)
                            .wrapping_mul(1103515245)
                            .wrapping_add(12345 + pair)
                            .to_le_bytes()
                    })
                    .collect();
                let mut b = a.clone();
                let first = pair % 2 == 0;
                let (t, r) = if first {
                    (timed(trame, &mut a, rounds), timed(rust, &mut b, rounds))
                } else {
                    let r = timed(rust, &mut b, rounds);
                    (timed(trame, &mut a, rounds), r)
                };
                assert_eq!(t.1, r.1);
                assert_eq!(a, b);
                assert_eq!(t.2, (4 + n * ticks) * rounds);
                if pair >= 4 {
                    println!(
                        "{name},{n},{},{first},{rounds},{},{},{},{}",
                        pair - 4,
                        t.0,
                        r.0,
                        t.2,
                        t.1
                    );
                }
            }
        }
    }
}

fn main() {
    check();
    match std::env::args().nth(1).as_deref() {
        Some("--check") => (),
        Some("--sample") => sample(),
        _ => panic!("expected --check or --sample"),
    }
}
