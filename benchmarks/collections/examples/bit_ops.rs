//! Same caller, checked Trame public API and standard Rust integer methods.
//! Run as a collections example so both use its reference release profile.
#![forbid(unsafe_code)]
use std::{hint::black_box, time::Instant};
use trame_native_bootstrap::{Machine, bits};

fn batch(xs: &[u64], mut op: impl FnMut(u64) -> u64) -> (u128, u64) {
    let then = Instant::now();
    let mut total = 0u64;
    for _ in 0..32 {
        for &x in black_box(xs) {
            total = total.wrapping_add(black_box(op(black_box(x))));
        }
    }
    (then.elapsed().as_nanos(), total)
}

fn paired(
    name: &str,
    xs: &[u64],
    guest: impl Fn(&mut Machine<'_, '_, false>, u64) -> u64,
    host: impl Fn(u64) -> u64,
    cost: impl Fn(u64) -> u64,
) {
    let mut m = Machine::<false>::new(&mut [], u64::MAX).unwrap();
    for &x in xs {
        let start = m.ticks();
        assert_eq!(guest(&mut m, x), host(x));
        assert_eq!(m.ticks() - start, cost(x));
    }
    let ticks = 32 * m.ticks();
    for pair in 0..24 {
        let before = m.ticks();
        let mut trame = || batch(xs, |x| guest(&mut m, x));
        let rust = || batch(xs, &host);
        let (a, b) = if pair % 2 == 0 {
            (trame(), rust())
        } else {
            let b = rust();
            (trame(), b)
        };
        assert_eq!(a.1, b.1);
        assert_eq!(m.ticks() - before, ticks);
        if pair >= 4 {
            println!(
                "{name},{},{},{},{ticks},{},{}",
                pair - 4,
                xs.len() * 32,
                a.1,
                a.0,
                b.0
            );
        }
    }
}

fn main() {
    // Random-looking words interleaved with zero, single-bit and low masks.
    let xs: Vec<_> = (0..4096u64)
        .map(|i| match i % 8 {
            0 => 0,
            1 => 1 << (i / 8 % 64),
            2 => u64::MAX >> (i / 8 % 64),
            _ => i.wrapping_mul(0x9e3779b97f4a7c15).rotate_left(i as u32),
        })
        .collect();
    println!("case,pair,operations,checksum,ticks,trame_ns,rust_ns");
    paired(
        "popcount",
        &xs,
        |m, x| bits::v_popcount(m, x).unwrap().0.into(),
        |x| x.count_ones().into(),
        |x| 4 + 6 * u64::from(x.count_ones()),
    );
    paired(
        "trailing_zeros",
        &xs,
        |m, x| bits::v_trailing_zeros(m, x).unwrap().0.into(),
        |x| x.trailing_zeros().into(),
        |x| {
            if x == 0 {
                3
            } else {
                6 + 6 * u64::from(x.trailing_zeros())
            }
        },
    );
    paired(
        "bit_width",
        &xs,
        |m, x| bits::v_bit_width(m, x).unwrap().0.into(),
        |x| (64 - x.leading_zeros()).into(),
        |x| 4 + 5 * u64::from(64 - x.leading_zeros()),
    );
    paired(
        "reverse_bits",
        &xs,
        |m, x| bits::v_reverse_bits(m, x).unwrap().0,
        u64::reverse_bits,
        |_| 516,
    );
    paired(
        "swap_bytes",
        &xs,
        |m, x| bits::v_swap_bytes(m, x).unwrap().0,
        u64::swap_bytes,
        |_| 68,
    );
}
