use crate::{Result, fail};
use num_bigint::BigInt;
use num_traits::{One, ToPrimitive, Zero};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Int {
    pub signed: bool,
    pub width: u16,
}
impl Int {
    pub fn parse(s: &str) -> Option<Self> {
        let signed = match s.as_bytes().first()? {
            b'i' => true,
            b'u' => false,
            _ => return None,
        };
        let width = s[1..].parse().ok()?;
        ([8, 16, 32, 64, 128].contains(&width) && s[1..] == width.to_string())
            .then_some(Self { signed, width })
    }
    pub fn min(self) -> BigInt {
        if self.signed {
            -(BigInt::one() << (self.width - 1))
        } else {
            BigInt::zero()
        }
    }
    pub fn max(self) -> BigInt {
        (BigInt::one() << (self.width - u16::from(self.signed))) - 1
    }
    pub fn check(self, n: BigInt) -> Result<BigInt> {
        if n < self.min() || n > self.max() {
            fail("integer.range")
        } else {
            Ok(n)
        }
    }
    pub fn wrap(self, n: BigInt) -> BigInt {
        let modulus = BigInt::one() << self.width;
        let mut r = ((n % &modulus) + &modulus) % &modulus;
        if self.signed && r > self.max() {
            r -= modulus;
        }
        r
    }
    pub fn decimal(self, s: &str) -> Result<BigInt> {
        let digits = s.strip_prefix('-').unwrap_or(s);
        if digits.is_empty()
            || !digits.bytes().all(|c| c.is_ascii_digit())
            || (digits.len() > 1 && digits.starts_with('0'))
            || s == "-0"
        {
            return fail("integer.decimal");
        }
        self.check(
            s.parse()
                .map_err(|_| crate::Error("integer.decimal".into()))?,
        )
    }
}
pub fn binary(op: &str, t: Int, a: &BigInt, b: &BigInt) -> Result<BigInt> {
    t.check(a.clone())?;
    t.check(b.clone())?;
    let n = match op {
        "add" | "addw" => a + b,
        "sub" | "subw" => a - b,
        "mul" | "mulw" => a * b,
        "div" | "rem" => {
            if b.is_zero() {
                return fail("arithmetic.zero-divisor");
            }
            t.check(a / b)?;
            if op == "div" { a / b } else { a % b }
        }
        "and" => a & b,
        "or" => a | b,
        "xor" => a ^ b,
        _ => return fail("arithmetic.opcode"),
    };
    if op.ends_with('w') {
        Ok(t.wrap(n))
    } else {
        t.check(n)
    }
}
pub fn shift(op: &str, t: Int, a: &BigInt, b: &BigInt) -> Result<BigInt> {
    t.check(a.clone())?;
    let count = b
        .to_u16()
        .filter(|x| *x < t.width)
        .ok_or_else(|| crate::Error("arithmetic.shift-count".into()))?;
    Ok(match op {
        "shl" => t.wrap(a << count),
        "asr" if t.signed => a >> count,
        "lsr" => {
            let unsigned = if a < &BigInt::zero() {
                a + (BigInt::one() << t.width)
            } else {
                a.clone()
            };
            t.wrap(unsigned >> count)
        }
        _ => return fail("arithmetic.shift-opcode"),
    })
}
