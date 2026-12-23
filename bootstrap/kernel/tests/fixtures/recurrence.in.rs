#[derive(Debug, PartialEq)]
pub enum Fault {
    Limit,
    Integer,
    Position,
    Access,
    Shift,
}

fn main() {
    scan::check();
    nested::check();
    heavy::check();
    let seed = i32::MAX;
    for (a, b) in [(0, 1), (1, -3), (-1, i32::MIN), (1664525, 1013904223)] {
        for n in [-1i32, 0, 1, 15, 16, 17, 33, 128] {
            let count = n.max(0) as u64;
            let expected = (0..n).fold(seed, |x, _| x.wrapping_mul(a).wrapping_add(b));
            let cost = 4 + 6 * count;
            for fuel in 0..=cost + 1 {
                let mut left = fuel;
                let got = flat::v_advance(&mut left, seed, a, b, -5, n - 5);
                let want = if fuel < cost {
                    Err(Fault::Limit)
                } else {
                    Ok((expected,))
                };
                assert_eq!((got, left), (want, fuel.saturating_sub(cost)));
            }
            let mut left = 2 * (4 + 5 * count);
            assert_eq!(
                flat::v_bump(&mut left, seed, b, 0, n),
                Ok((seed.wrapping_add(b.wrapping_mul(n.max(0))),))
            );
            assert_eq!(
                flat::v_scale(&mut left, seed, a, 0, n),
                Ok((seed.wrapping_mul(a.wrapping_pow(count as u32)),))
            );
            assert_eq!(left, 0);
        }
    }
    // The full signed span has 2^32 - 1 iterations. Adding one wraps to -1.
    let mut left = 4 + 5 * u64::from(u32::MAX);
    assert_eq!(flat::v_bump(&mut left, 0, 1, i32::MIN, i32::MAX), Ok((-1,)));
    assert_eq!(left, 0);
    // Checked multiply must keep its original fault and successful prefix.
    let mut left = 100;
    assert_eq!(
        flat::v_ordinary(&mut left, seed, 2, 1, 0, 100),
        Err(Fault::Integer)
    );
    assert_eq!(left, 97);
}
