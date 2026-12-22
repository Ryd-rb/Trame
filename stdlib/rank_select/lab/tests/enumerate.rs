//! Cross-check all ordinals independently of the timed Rust directory.
use trame_native_bootstrap::{Machine, Region, rank_select as rs};
#[path = "../../checks/tests/support/mod.rs"]
mod support;
use support::Example;

fn verify(bits: &[bool]) {
    let x = Example::new(bits);
    let n = x.n;
    let c = x.directory.len() as u64;
    let mut p: Vec<u8> = x.words.iter().flat_map(|x| x.to_le_bytes()).collect();
    if p.is_empty() {
        p.resize(8, 0xff);
    }
    let mut q = vec![0x75; x.directory.len() * 8 + 16];
    let mut marks = vec![true; q.len()];
    let len = q.len() - 16;
    {
        let mut r = [
            Region::input(&p, 8)
                .unwrap()
                .restrict(0..x.words.len() * 8, 0..0)
                .unwrap(),
            Region::uninitialized(&mut q, &mut marks, 8)
                .unwrap()
                .restrict(0..0, 0..len)
                .unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut r, 100_000).unwrap();
        let (a, b) = (m.base(0).unwrap(), m.base(1).unwrap());
        assert_eq!(
            rs::v_build(&mut m, a, b, n, c).unwrap(),
            (0, x.positions[1].len() as u64)
        );
    }
    assert!(marks[..len].iter().all(|v| *v));
    assert!(marks[len..].iter().all(|v| !*v));
    assert_eq!(&q[len..], &[0x75; 16]);
    for (slot, expected) in q[..len].as_chunks::<8>().0.iter().zip(&x.directory) {
        assert_eq!(slot, &expected.to_le_bytes());
    }
    let mut regions = [
        Region::input(&p, 8)
            .unwrap()
            .restrict(0..x.words.len() * 8, 0..0)
            .unwrap(),
        Region::input(&q[..len], 8).unwrap(),
    ];
    let mut m = Machine::<false>::new(&mut regions, 20_000_000).unwrap();
    let (a, b) = (m.base(0).unwrap(), m.base(1).unwrap());
    let mut count = 0;
    for pos in 0..=n {
        let r1 = rs::v_rank1(&mut m, a, b, n, c, pos).unwrap();
        let r0 = rs::v_rank0(&mut m, a, b, n, c, pos).unwrap();
        assert_eq!((r1, r0), ((0, count), (0, pos - count)));
        assert_eq!(r1.1 + r0.1, pos);
        if pos < n {
            count += u64::from(bits[pos as usize]);
        }
    }
    for (symbol, positions) in x.positions.iter().enumerate() {
        for k in 0..=positions.len() as u64 {
            let hit = if symbol == 1 {
                rs::v_select1(&mut m, a, b, n, c, k)
            } else {
                rs::v_select0(&mut m, a, b, n, c, k)
            }
            .unwrap();
            let Some(&pos) = positions.get(k as usize) else {
                assert_eq!(hit, (1, 0));
                continue;
            };
            assert_eq!(hit, (0, pos));
            let inverse = if symbol == 1 {
                rs::v_rank1(&mut m, a, b, n, c, hit.1)
            } else {
                rs::v_rank0(&mut m, a, b, n, c, hit.1)
            }
            .unwrap();
            assert_eq!(inverse, (0, k));
        }
    }
}

#[test]
fn every_short_pattern_and_ordinal() {
    for n in 0..=10 {
        for mask in 0..1 << n {
            verify(&(0..n).map(|i| mask & (1 << i) != 0).collect::<Vec<_>>());
        }
    }
}

#[test]
fn boundaries_padding_and_repeated_prefixes() {
    let mut state = 0x9e3779b97f4a7c15u64;
    for n in [0, 1, 63, 64, 65, 127, 448, 511, 512, 513, 1024, 1025, 4099] {
        for v in [false, true] {
            let mut bits = vec![v; n];
            verify(&bits);
            for i in 0..n {
                let stride = if n > 1025 { 512 } else { 64 };
                if i % stride == 0 || i % stride == stride - 1 || i + 1 == n {
                    bits[i] = !v;
                    verify(&bits);
                    bits[i] = v;
                }
            }
        }
        for kind in 0..4 {
            let data: Vec<_> = (0..n)
                .map(|i| match kind {
                    0 => i % 2 == 0,
                    1 => i / 64 % 2 == 1,
                    2 => (1024..3072).contains(&i),
                    _ => {
                        state ^= state << 13;
                        state ^= state >> 7;
                        state ^= state << 17;
                        state & 1 == 1
                    }
                })
                .collect();
            verify(&data);
        }
    }
}
