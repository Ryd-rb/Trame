use super::*;
// Normalize Arm's no-borrow carry into the unsigned ordering used by Cond.
fn condition(c: u32) -> Result<Cond> {
    Ok(match c {
        0 => Eq,
        1 => Ne,
        2 => AtLeast,
        3 => Below,
        8 => Above,
        9 => AtMost,
        _ => return Err(bad()),
    })
}
fn logical(n: u8, r: u8, s: u8, w: u8) -> Result<u64> {
    let selector = (n << 6) | (!s & 63);
    if selector < 2 || (w == 32 && n != 0) {
        return Err(bad());
    }
    let width = 1u8 << selector.ilog2();
    let ones = 1 + (s & (width - 1));
    if ones == width {
        return Err(bad());
    }
    let shift = r & (width - 1);
    let mut out = 0;
    for i in 0..w {
        if (i + shift) % width < ones {
            out |= 1u64 << i
        }
    }
    Ok(out)
}
pub(super) fn decode(pc: usize, v: u32) -> Result<Form> {
    let sf = (v >> 31) as u8;
    let w = 32 << sf;
    let op = v & 0x7fff_ffff;
    let d = (v & 31) as u8;
    let a = ((v >> 5) & 31) as u8;
    let b = ((v >> 16) & 31) as u8;
    let r = ((v >> 16) & 63) as u8;
    let s = ((v >> 10) & 63) as u8;
    let n = ((v >> 22) & 1) as u8;
    let alu = |name, kind, x, y| (name, w, Op::Alu(kind, d, x, y));
    let branch = |bits: u32| rel(pc, sx(v >> 5, bits) * 4);
    if v >> 26 == 5 {
        return Ok(("b", 64, Op::Jump(rel(pc, sx(v, 26) * 4)?)));
    }
    if v & 0xff000010 == 0x54000000 {
        return Ok(("b.cond", 64, Op::Flags(condition(v & 15)?, branch(19)?)));
    }
    if op >> 25 == 0x1a {
        let (name, c) = if op & (1 << 24) == 0 {
            ("cbz", Eq)
        } else {
            ("cbnz", Ne)
        };
        return Ok((name, w, Op::Branch(c, R(d), I(0), branch(19)?)));
    }
    if op & 0x7fe0_0c00 == 0x1a80_0400 && a == 31 && b == 31 {
        return Ok(("csinc", w, Op::Set(d, condition(((v >> 12) & 15) ^ 1)?)));
    }
    if op & 0x7fe0_fc00 == 0x1b00_7c00 {
        return Ok(alu("madd", Mul, R(a), R(b)));
    }
    let key = op >> 23;
    if matches!(key, 0xa5 | 0xe5 | 0x25) {
        let shift = ((v >> 21) & 3) as u8 * 16;
        if shift >= w {
            return Err(bad());
        }
        let imm = u64::from((v >> 5) & 65535);
        return Ok(match key {
            0xe5 => ("movk", w, Op::Field(d, I(imm), 0, shift, 16, true)),
            0x25 => alu("movn", Mov, I(!(imm << shift)), I(0)),
            _ => alu("movz", Mov, I(imm << shift), I(0)),
        });
    }
    if matches!(key, 0xa6 | 0x66) && n == sf && r < w && s < w {
        let (src, dst, len) = if s >= r {
            (r, 0, s - r + 1)
        } else {
            (0, w - r, s + 1)
        };
        let keep = key == 0x66;
        return Ok((
            if keep { "bfm" } else { "ubfm" },
            w,
            Op::Field(d, R(a), src, dst, len, keep),
        ));
    }
    if matches!(key, 0x24 | 0x64 | 0xa4) && d != 31 {
        let (name, k) = match key {
            0x24 => ("and", And),
            0x64 => ("orr", Or),
            _ => ("eor", Xor),
        };
        return Ok(alu(name, k, R(a), I(logical(n, r, s, w)?)));
    }
    if matches!(key, 0x22 | 0xa2 | 0xe2) && a != 31 {
        let y = I(u64::from((v >> 10) & 4095) << (n * 12));
        return match key {
            0x22 if d != 31 => Ok(alu("add", Add, R(a), y)),
            0xa2 if d != 31 => Ok(alu("sub", Sub, R(a), y)),
            0xe2 if d == 31 => Ok(("subs", w, Op::Compare(R(a), y, false))),
            _ => Err(bad()),
        };
    }
    if s >= w {
        return Err(bad());
    }
    let y = match (v >> 22) & 3 {
        0 if s == 0 => R(b),
        0 => Arg::Left(b, s),
        1 => Arg::Right(b, s),
        _ => return Err(bad()),
    };
    Ok(match op & 0x7f20_0000 {
        0x0b00_0000 => alu("add", Add, R(a), y),
        0x4b00_0000 => alu("sub", Sub, R(a), y),
        0x6b00_0000 if d == 31 => ("subs", w, Op::Compare(R(a), y, false)),
        0x0a00_0000 => alu("and", And, R(a), y),
        0x2a00_0000 => alu("orr", Or, R(a), y),
        0x4a00_0000 => alu("eor", Xor, R(a), y),
        _ => return Err(bad()),
    })
}
