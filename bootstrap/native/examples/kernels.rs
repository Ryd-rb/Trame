//! Same file on base and candidate. All checks precede recording a row.
#![forbid(unsafe_code)]
use std::{hint::black_box, time::Instant};
use trame_native_bootstrap::{Machine, Region, bitset, scan_headers, scan_record};

fn batch(mut f: impl FnMut() -> u64, reps: u64) -> (u128, u64) {
    let start = Instant::now();
    let mut total = 0u64;
    for _ in 0..reps {
        total = total.wrapping_add(black_box(f()));
    }
    (start.elapsed().as_nanos(), total)
}

fn count(n: usize) {
    let words: Vec<u64> = (0..n as u64)
        .map(|i| i.wrapping_mul(0x9e3779b97f4a7c15))
        .collect();
    let data: Vec<_> = words.iter().flat_map(|x| x.to_le_bytes()).collect();
    let mut grants = [Region::input(&data, 8).unwrap()];
    let mut vm = Machine::<false>::new(&mut grants, u64::MAX).unwrap();
    let p = vm.base(0).unwrap();
    let mut guest = || {
        let (status, n) = bitset::v_count(black_box(&mut vm), p, black_box(n as u64)).unwrap();
        assert_eq!(status, 0);
        n
    };
    let rust = || {
        black_box(&words[..])
            .iter()
            .map(|x| u64::from(x.count_ones()))
            .sum::<u64>()
    };
    let expected = rust();
    let reps = (2_097_152 / n) as u64;
    let ticks = 9 + 15 * n as u64 + 6 * expected;
    for pair in 0..14 {
        let (a, b) = if pair % 2 == 0 {
            (batch(&mut guest, reps), batch(rust, reps))
        } else {
            let b = batch(rust, reps);
            (batch(&mut guest, reps), b)
        };
        assert_eq!(a.1, expected * reps);
        assert_eq!(a.1, b.1);
        if pair != 0 {
            println!("count,{n},{pair},{reps},{expected},{ticks},{},{}", a.0, b.0);
        }
    }
    assert_eq!(vm.ticks(), ticks * reps * 14);
}

fn scan(headers: bool) {
    let src = include_bytes!("../../../stdlib/collections/bitset.trame");
    let f = if headers {
        scan_headers::<false>
    } else {
        scan_record::<false>
    };
    let case = if headers { "headers" } else { "record" };
    let sizing = f(src, &mut [], u64::MAX).unwrap();
    assert_eq!(sizing.status, 15);
    let mut work = vec![0; usize::try_from(sizing.value).unwrap() * 8];
    let answer = f(src, &mut work, u64::MAX).unwrap();
    assert_eq!(answer.status, 0);
    let reference = work.clone();
    let mut run = || {
        let result = f(black_box(src), black_box(&mut work), u64::MAX).unwrap();
        assert_eq!((result.status, result.ticks), (0, answer.ticks));
        result.value
    };
    let reps = 8;
    for pair in 0..14 {
        let (ns, total) = batch(&mut run, reps);
        assert_eq!(total, answer.value * reps);
        if pair != 0 {
            println!(
                "{case},{},{pair},{reps},{},{},{ns},",
                src.len(),
                answer.value,
                answer.ticks
            );
        }
    }
    assert_eq!(reference, work);
}

fn main() {
    println!("case,size,sample,rounds,value,ticks,trame_ns,rust_ns");
    count(64);
    count(4096);
    scan(false);
    scan(true);
}
