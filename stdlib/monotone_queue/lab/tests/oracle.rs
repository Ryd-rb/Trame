#![forbid(unsafe_code)]
use std::collections::VecDeque;
use trame_native_bootstrap::{Machine, Region, monotone_queue as mq};

fn check(c: usize, w: usize, stream: &[u64]) {
    let end = 8 + 16 * c;
    let mut bytes = vec![0xb9; end + 8];
    let mut marks = vec![false; bytes.len()];
    let r = Region::uninitialized(&mut bytes, &mut marks, 8)
        .unwrap()
        .restrict(8..end, 8..end)
        .unwrap();
    let mut regions = [r];
    let mut vm = Machine::<false>::new(&mut regions, 1_000_000).unwrap();
    let p = vm.off(vm.base(0).unwrap(), 8).unwrap();
    let (cap, width) = (c as u64, w as u64);
    let (s, mut h, mut n, mut next) = mq::v_reset(&mut vm, cap, width).unwrap();
    assert_eq!((s, h, n, next), (0, 0, 0, 0));
    let mut raw = VecDeque::with_capacity(w);
    let mut touched = vec![false; end + 8];
    let mut candidates = Vec::with_capacity(w);
    for (i, &x) in stream.iter().enumerate() {
        if raw.len() == w {
            raw.pop_front();
        }
        raw.push_back((i as u64, x));
        let &(index, min) = raw.iter().min_by_key(|&&(t, v)| (v, t)).unwrap();
        let out = mq::v_push(&mut vm, p, cap, width, h, n, next, x).unwrap();
        (h, n, next) = (out.1, out.2, out.3);
        assert_eq!(
            (out.0, next, out.4, out.5),
            (0, i as u64 + 1, index, min),
            "c={c} w={w} i={i}"
        );
        assert_eq!(
            mq::v_peek(&mut vm, p, cap, width, h, n, next).unwrap(),
            (0, index, min)
        );
        assert!(h < cap && n > 0 && n <= width && n <= next);
        // Independently enumerate weak suffix minima, scanning from newest.
        candidates.clear();
        let mut least = u64::MAX;
        for &(j, v) in raw.iter().rev() {
            if v <= least {
                candidates.push((j, v));
                least = v;
            }
        }
        assert_eq!(n as usize, candidates.len());
        let storage = vm.bytes(0).unwrap();
        for (k, &pair) in candidates.iter().rev().enumerate() {
            let at = 8 + 16 * ((h as usize + k) % c);
            let word = |a: usize| u64::from_le_bytes(storage[a..a + 8].try_into().unwrap());
            assert_eq!((word(at), word(at + 8)), pair);
            if k + 1 == n as usize {
                touched[at..at + 16].fill(true);
            }
        }
    }
    assert_eq!(marks, touched);
    assert_eq!(&bytes[..8], &[0xb9; 8]);
    assert_eq!(&bytes[end..], &[0xb9; 8]);
}

#[test]
fn every_ternary_stream_through_length_six() {
    for c in 1..=5 {
        for w in 1..=c {
            for mut code in 0..3_usize.pow(6) {
                let stream: [u64; 6] = std::array::from_fn(|_| {
                    let v = [0, 7, u64::MAX][code % 3];
                    code /= 3;
                    v
                });
                check(c, w, &stream);
            }
        }
    }
}

#[test]
fn wraps_plateaus_expiration_and_mass_removal() {
    for (c, w) in [(1, 1), (3, 3), (8, 3), (17, 16), (64, 64), (69, 64)] {
        check(c, w, &[u64::MAX; 1025]);
        check(c, w, &(1..=512).chain([0]).collect::<Vec<_>>());
        check(c, w, &(0..512).rev().collect::<Vec<_>>());
        check(c, w, &[0, u64::MAX].repeat(300));
        check(c, w, &[0, 1, 1, 2, 1, 0, 7, 7, 4, 0]);
    }
}
