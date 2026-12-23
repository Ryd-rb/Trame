//! Pure host services of the closed monitor. Slots carry unsigned low
//! bits irrespective of the arithmetic sign. No host address is a pointer.
use super::{
    Int, Type,
    job::{Fault, Job, Step, bits, integer, pointer, raw_pointer},
    lower::OPS,
};
use num_traits::Zero;
use trame_systems_ir_provisional::arithmetic::{binary, shift};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Effect {
    Value(u128),
    Jump,
    Branch(bool),
    Call(usize),
    Return,
    Load {
        allocation: usize,
        offset: u64,
        bytes: Vec<u8>,
    },
    Store {
        allocation: usize,
        offset: u64,
        bytes: Vec<u8>,
    },
}
fn valid(t: &Type, x: u128) -> Step<()> {
    match t {
        Type::Bool if x <= 1 => Ok(()),
        Type::Ptr => Ok(()),
        Type::Int(t) if t.width == 128 || x >> t.width == 0 => Ok(()),
        _ => Err(Fault::Profile),
    }
}
fn access(
    job: &mut Job,
    t: &Type,
    addr: u128,
    store: Option<u128>,
) -> Step<(Option<u128>, Effect)> {
    let (allocation, offset) = raw_pointer(addr);
    let b = job.buffers.get_mut(allocation).ok_or(Fault::Identity)?;
    let n = match t {
        Type::Int(t) => usize::from(t.width) / 8,
        Type::Bool => 1,
        _ => return Err(Fault::Profile),
    };
    let start = usize::try_from(offset).map_err(|_| Fault::Bounds)?;
    let end = start
        .checked_add(n)
        .filter(|&e| e <= b.bytes.len())
        .ok_or(Fault::Bounds)?;
    if !start.is_multiple_of(n) {
        return Err(Fault::Alignment);
    }
    if end > if store.is_some() { b.write } else { b.read } {
        return Err(Fault::Grant);
    }
    let range = start..end;
    if let Some(word) = store {
        valid(t, word)?;
        let bytes = word.to_le_bytes()[..n].to_vec();
        b.bytes[range.clone()].copy_from_slice(&bytes);
        b.ready[range].fill(true);
        Ok((
            None,
            Effect::Store {
                allocation,
                offset,
                bytes,
            },
        ))
    } else {
        if b.ready[range.clone()].contains(&false) {
            return Err(Fault::Uninitialized);
        }
        let bytes = b.bytes[range].to_vec();
        if *t == Type::Bool && bytes[0] > 1 {
            return Err(Fault::Boolean);
        }
        let mut buf = [0; 16];
        buf[..n].copy_from_slice(&bytes);
        Ok((
            Some(u128::from_le_bytes(buf)),
            Effect::Load {
                allocation,
                offset,
                bytes,
            },
        ))
    }
}

// The decoder admits widths 8, 16, 32, 64 and 128. Slots store the low
// bits even for signed integers. A shift count is a separate raw operand.
fn math(op: usize, t: Int, a: u128, b: u128, out: &Type) -> Step<u128> {
    let shift = 128 - u32::from(t.width);
    let mask = u128::MAX >> shift;
    let signed = |v: u128| ((v << shift) as i128) >> shift;
    let x = a & mask;
    let y = b & mask;
    let z = match op {
        1..=3 if t.signed => {
            let (l, r) = (signed(x), signed(y));
            let v = match op {
                1 => l.checked_add(r),
                2 => l.checked_sub(r),
                _ => l.checked_mul(r),
            }
            .ok_or(Fault::Overflow)?;
            if signed(v as u128) != v {
                return Err(Fault::Overflow);
            }
            v as u128
        }
        1..=3 => match op {
            1 => x.checked_add(y),
            2 => x.checked_sub(y),
            _ => x.checked_mul(y),
        }
        .filter(|&v| v <= mask)
        .ok_or(Fault::Overflow)?,
        4 => x.wrapping_add(y),
        5 => x.wrapping_sub(y),
        6 => x.wrapping_mul(y),
        9 => x & y,
        10 => x | y,
        11 => x ^ y,
        12 => !x,
        13 | 14 | 18 if b >= u128::from(t.width) => return Err(Fault::Shift),
        13 => x << b,
        14 => x >> b,
        16 if t.signed => u128::from(signed(x) < signed(y)),
        17 if t.signed => u128::from(signed(x) <= signed(y)),
        16 => u128::from(x < y),
        17 => u128::from(x <= y),
        18 if t.signed => (signed(x) >> b) as u128,
        18 => return Err(Fault::Shift),
        _ => return exact_math(op, t, a, b, out),
    };
    Ok(z & mask)
}

// Preserve the original specification path for division, remainder,
// conversions and profile rejections. Exercise it as an oracle in tests.
fn exact_math(op: usize, t: Int, a: u128, b: u128, out: &Type) -> Step<u128> {
    let x = integer(t, a);
    let y = integer(t, b);
    let z = match op {
        1..=11 => {
            if matches!(op, 7 | 8) && y.is_zero() {
                return Err(Fault::DivisionByZero);
            }
            binary(OPS[op - 1], t, &x, &y).map_err(|_| Fault::Overflow)?
        }
        12 => t.wrap(!x),
        13 | 14 | 18 => shift(OPS[op - 1], t, &x, &b.into()).map_err(|_| Fault::Shift)?,
        16 => return Ok(u128::from(x < y)),
        17 => return Ok(u128::from(x <= y)),
        19 | 20 => {
            let Type::Int(dst) = out else {
                return Err(Fault::Profile);
            };
            if op == 19 {
                dst.check(x.clone()).map_err(|_| Fault::Cast)?;
            }
            return bits(*dst, x);
        }
        _ => return Err(Fault::Profile),
    };
    bits(t, z)
}

pub fn evaluate(
    job: &mut Job,
    op: usize,
    ty: &Type,
    result: &Type,
    args: &[u128],
) -> Step<(Option<u128>, Effect)> {
    let x = *args.first().ok_or(Fault::Profile)?;
    let y = args.get(1).copied().unwrap_or_default();
    valid(ty, x)?;
    let n = match op {
        24 => return access(job, result, x, None),
        25 => return access(job, result, x, Some(y)),
        15 => u128::from(x == y),
        21 => *args.get(if x == 1 { 1 } else { 2 }).ok_or(Fault::Profile)?,
        22 | 23 => {
            let (id, offset) = raw_pointer(x);
            let b = job.buffers.get(id).ok_or(Fault::Identity)?;
            if offset > b.bytes.len() as u64 {
                return Err(Fault::Bounds);
            }
            if op == 23 {
                u128::from(offset)
            } else {
                let pos = i128::from(offset)
                    .checked_add(y as i128)
                    .and_then(|v| u64::try_from(v).ok())
                    .filter(|&k| k <= b.bytes.len() as u64)
                    .ok_or(Fault::Bounds)?;
                pointer(id as u64, pos)
            }
        }
        12 if *ty == Type::Bool => x ^ 1,
        _ => {
            let Type::Int(t) = ty else {
                return Err(Fault::Profile);
            };
            math(op, *t, x, y, result)?
        }
    };
    valid(result, n)?;
    Ok((Some(n), Effect::Value(n)))
}

#[test]
fn word_ops_match_bigint_on_width_sign_and_count_boundaries() {
    for width in [8u16, 16, 32, 64, 128] {
        let hi = 1u128 << (width - 1);
        let max = hi | (hi - 1);
        let w = u128::from(width);
        let words = [
            0,
            1,
            2,
            w - 1,
            w,
            w + 1,
            hi - 1,
            hi,
            hi + 1,
            max - 1,
            max,
            u128::MAX,
        ];
        for signed in [false, true] {
            let t = Int { width, signed };
            for op in [1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14, 16, 17, 18] {
                let out = if matches!(op, 16 | 17) {
                    Type::Bool
                } else {
                    Type::Int(t)
                };
                for a in words {
                    for b in words {
                        assert_eq!(
                            math(op, t, a, b, &out),
                            exact_math(op, t, a, b, &out),
                            "{op} {t:?} {a} {b}"
                        );
                    }
                }
            }
        }
    }
}
