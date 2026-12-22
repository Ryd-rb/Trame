//! Fixed-width UM-S values. The type byte is separate from the payload.
//! Pointer coordinates are never convertible to an integer value.
use super::Fault;
type Result<T> = std::result::Result<T, Fault>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Slot {
    pub(crate) ty: u8,
    pub(crate) bits: u128,
}

fn width(ty: u8) -> Result<u32> {
    match ty {
        1 => Ok(1),
        3 | 8 => Ok(8),
        4 | 9 => Ok(16),
        5 | 10 => Ok(32),
        6 | 11 => Ok(64),
        7 | 12 => Ok(128),
        _ => Err(Fault::Type),
    }
}
pub(crate) fn bytes(ty: u8) -> Result<usize> {
    Ok(width(ty)?.div_ceil(8) as usize)
}
fn mask(ty: u8) -> Result<u128> {
    Ok(u128::MAX >> (128 - width(ty)?))
}
fn signed(ty: u8) -> bool {
    matches!(ty, 8..=12)
}
impl Slot {
    pub(crate) fn number(ty: u8, bits: u128) -> Result<Self> {
        if ty == 1 && bits > 1 {
            return Err(Fault::Boolean);
        }
        Ok(Self {
            ty,
            bits: bits & mask(ty)?,
        })
    }
    pub(crate) fn flag(v: bool) -> Self {
        Self {
            ty: 1,
            bits: u128::from(v),
        }
    }
    pub(crate) fn word(v: u64) -> Self {
        Self {
            ty: 6,
            bits: u128::from(v),
        }
    }
    pub(crate) fn pointer(region: usize, offset: u64) -> Self {
        Self {
            ty: 2,
            bits: ((region as u128) << 64) | u128::from(offset),
        }
    }
    pub(crate) fn location(self) -> Result<(usize, u64)> {
        if self.ty != 2 {
            return Err(Fault::Type);
        }
        Ok(((self.bits >> 64) as usize, self.bits as u64))
    }
    pub(crate) fn truth(self) -> Result<bool> {
        if self.ty != 1 {
            return Err(Fault::Type);
        }
        Ok(self.bits == 1)
    }
    pub(crate) fn as_signed(self) -> Result<i128> {
        if !signed(self.ty) {
            return Err(Fault::Type);
        }
        let shift = 128 - width(self.ty)?;
        Ok(((self.bits << shift) as i128) >> shift)
    }
    fn checked_signed(ty: u8, n: i128) -> Result<Self> {
        let v = Self::number(ty, n as u128)?;
        if v.as_signed()? != n {
            return Err(Fault::Integer);
        }
        Ok(v)
    }
    fn checked_unsigned(ty: u8, n: u128) -> Result<Self> {
        if n > mask(ty)? {
            return Err(Fault::Integer);
        }
        Ok(Self { ty, bits: n })
    }
    fn convert(self, target: u8) -> Result<Self> {
        if !matches!(self.ty, 3..=12) || !matches!(target, 3..=12) {
            return Err(Fault::Type);
        }
        match (signed(self.ty), signed(target)) {
            (true, true) => Self::checked_signed(target, self.as_signed()?),
            (false, false) => Self::checked_unsigned(target, self.bits),
            (true, false) => Self::checked_unsigned(
                target,
                u128::try_from(self.as_signed()?).map_err(|_| Fault::Integer)?,
            ),
            (false, true) => Self::checked_signed(
                target,
                i128::try_from(self.bits).map_err(|_| Fault::Integer)?,
            ),
        }
    }
}

fn arithmetic(op: u8, a: Slot, b: Slot) -> Result<Slot> {
    if signed(a.ty) {
        let (x, y) = (a.as_signed()?, b.as_signed()?);
        let n = match op {
            8 => x.checked_add(y),
            9 => x.checked_sub(y),
            10 => x.checked_mul(y),
            11 => x.checked_div(y),
            12 => {
                // UM-S requires the quotient to fit even for remainder.
                Slot::checked_signed(a.ty, x.checked_div(y).ok_or(Fault::Integer)?)?;
                x.checked_rem(y)
            }
            _ => return Err(Fault::Type),
        }
        .ok_or(Fault::Integer)?;
        return Slot::checked_signed(a.ty, n);
    }
    let (x, y) = (a.bits, b.bits);
    let n = match op {
        8 => x.checked_add(y),
        9 => x.checked_sub(y),
        10 => x.checked_mul(y),
        11 => x.checked_div(y),
        12 => x.checked_rem(y),
        _ => return Err(Fault::Type),
    }
    .ok_or(Fault::Integer)?;
    Slot::checked_unsigned(a.ty, n)
}

pub(crate) fn scalar(op: u8, target: u8, args: &[Slot]) -> Result<Slot> {
    let a = *args.first().ok_or(Fault::Type)?;
    if op == 20 && args.len() == 1 {
        return Slot::number(a.ty, (!a.bits) & mask(a.ty)?);
    }
    if op == 26 && args.len() == 3 && args[1].ty == args[2].ty {
        return Ok(if a.truth()? { args[1] } else { args[2] });
    }
    if op == 29 && args.len() == 1 {
        return a.convert(target);
    }
    if op == 30 && args.len() == 1 && width(a.ty)? == width(target)? {
        return Slot::number(target, a.bits);
    }
    let [_, b] = args else {
        return Err(Fault::Type);
    };
    let b = *b;
    if matches!(op, 16..=18) {
        if b.ty != 3 {
            return Err(Fault::Type);
        }
        let count = b.bits as u32;
        if count >= width(a.ty)? {
            return Err(Fault::Shift);
        }
        let result = match op {
            16 => a.bits << count,
            17 => a.bits >> count,
            _ => (a.as_signed()? >> count) as u128,
        };
        return Slot::number(a.ty, result);
    }
    if a.ty != b.ty {
        return Err(Fault::Type);
    }
    let (x, y) = (a.bits, b.bits);
    let bits = match op {
        8..=12 => return arithmetic(op, a, b),
        13 => x.wrapping_add(y),
        14 => x.wrapping_sub(y),
        15 => x.wrapping_mul(y),
        19 => x & y,
        21 => x ^ y,
        22 => x | y,
        23 | 25 => {
            let less = if signed(a.ty) {
                a.as_signed()? < b.as_signed()?
            } else {
                x < y
            };
            return Ok(Slot::flag(less || (op == 25 && x == y)));
        }
        24 => return Ok(Slot::flag(x == y)),
        _ => return Err(Fault::Type),
    };
    Slot::number(a.ty, bits)
}
