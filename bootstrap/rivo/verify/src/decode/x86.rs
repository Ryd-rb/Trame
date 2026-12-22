use super::*;
struct Cursor<'a>(&'a [u8], usize);
impl Cursor<'_> {
    fn take(&mut self, n: usize) -> Result<u64> {
        let mut data = [0u8; 8];
        data[..n].copy_from_slice(self.0.get(self.1..self.1 + n).ok_or_else(bad)?);
        self.1 += n;
        Ok(u64::from_le_bytes(data))
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)? as u8)
    }
    fn signed(&mut self, n: usize) -> Result<i64> {
        Ok(sx(self.take(n)? as u32, 8 * n as u32))
    }
}
fn cc(c: u8) -> Result<(&'static str, &'static str, Cond)> {
    Ok(match c & 15 {
        2 => ("jb", "setb", Below),
        3 => ("jae", "setae", AtLeast),
        4 => ("jz", "sete", Eq),
        5 => ("jnz", "setne", Ne),
        6 => ("jbe", "setbe", AtMost),
        7 => ("ja", "seta", Above),
        _ => return Err(bad()),
    })
}
pub(super) fn decode(pc: usize, bytes: &[u8]) -> Result<(Form, usize)> {
    let mut c = Cursor(bytes, 0);
    let mut o = c.byte()?;
    let rex = if (0x40..=0x4f).contains(&o) {
        let r = o;
        o = c.byte()?;
        r
    } else {
        0
    };
    // No legacy, repeated REX, REX.X, address, segment, vector or lock prefixes.
    if rex & 2 != 0 {
        return Err(bad());
    }
    let w = if rex & 8 != 0 { 64 } else { 32 };
    let b = (rex & 1) * 8;
    let ext = o == 15;
    if ext {
        o = c.byte()?
    }
    let form = if (!ext && matches!(o, 0x70..=0x7f | 0xeb | 0xe9))
        || (ext && (0x80..=0x8f).contains(&o))
    {
        if rex != 0 {
            return Err(bad());
        }
        let disp = c.signed(if ext || o == 0xe9 { 4 } else { 1 })?;
        let to = rel(pc + c.1, disp)?;
        if matches!(o, 0xeb | 0xe9) {
            ("jmp", 64, Op::Jump(to))
        } else {
            let (n, _, cond) = cc(o)?;
            (n, 64, Op::Flags(cond, to))
        }
    } else if !ext && (0xb8..=0xbf).contains(&o) && rex & 4 == 0 {
        (
            "mov",
            w,
            Op::Alu(Mov, b + (o & 7), I(c.take(usize::from(w / 8))?), I(0)),
        )
    } else if !ext && matches!(o, 0x05 | 0x0d | 0x25 | 0x2d | 0x35 | 0x3d | 0xa9) && rex & 7 == 0 {
        let imm = I(c.signed(4)? as u64);
        if o == 0xa9 {
            ("test", w, Op::Compare(R(0), imm, true))
        } else {
            group((o >> 3) & 7, w, 0, imm)?
        }
    } else {
        let m = c.byte()?;
        if m >> 6 != 3 {
            return Err(bad());
        }
        let g = (m >> 3) & 7;
        let reg = g + ((rex & 4) << 1);
        let rm = b + (m & 7);
        let byte_reg = || {
            need(
                rex != 0 || rm < 4,
                "encoding",
                "legacy high byte outside subset",
            )
        };
        if ext {
            match o {
                0x90..=0x9f if reg == 0 && w == 32 => {
                    byte_reg()?;
                    let (_, n, cond) = cc(o)?;
                    (n, 8, Op::Set(rm, cond))
                }
                0xb6 | 0xb7 => {
                    let k = if o == 0xb6 {
                        byte_reg()?;
                        Movzx8
                    } else {
                        Movzx16
                    };
                    ("movzx", w, Op::Alu(k, reg, R(rm), I(0)))
                }
                0xaf => ("imul", w, Op::Alu(Mul, reg, R(reg), R(rm))),
                _ => return Err(bad()),
            }
        } else {
            match o {
                0x89 | 0x8b => {
                    let (d, s) = if o == 0x89 { (rm, reg) } else { (reg, rm) };
                    ("mov", w, Op::Alu(Mov, d, R(s), I(0)))
                }
                0xc7 if reg == 0 => ("mov", w, Op::Alu(Mov, rm, I(c.signed(4)? as u64), I(0))),
                0x01 | 0x03 | 0x09 | 0x0b | 0x21 | 0x23 | 0x29 | 0x2b | 0x31 | 0x33 | 0x39
                | 0x3b => {
                    let (d, s) = if o & 2 == 0 { (rm, reg) } else { (reg, rm) };
                    group((o >> 3) & 7, w, d, R(s))?
                }
                0x81 | 0x83 if reg < 8 => group(
                    reg,
                    w,
                    rm,
                    I(c.signed(if o == 0x81 { 4 } else { 1 })? as u64),
                )?,
                0x85 => ("test", w, Op::Compare(R(rm), R(reg), true)),
                0xf7 if reg == 0 => ("test", w, Op::Compare(R(rm), I(c.signed(4)? as u64), true)),
                0xc1 | 0xd1 if reg == 4 || reg == 5 => {
                    let n = if o == 0xd1 { 1 } else { c.byte()? & (w - 1) };
                    let (name, k) = if reg == 4 { ("shl", Shl) } else { ("shr", Shr) };
                    (name, w, Op::Alu(k, rm, R(rm), I(n.into())))
                }
                _ => return Err(bad()),
            }
        }
    };
    Ok((form, c.1))
}
fn group(g: u8, w: u8, d: u8, y: Arg) -> Result<Form> {
    let (n, k) = match g {
        0 => ("add", Add),
        1 => ("or", Or),
        4 => ("and", And),
        5 => ("sub", Sub),
        6 => ("xor", Xor),
        7 => return Ok(("cmp", w, Op::Compare(R(d), y, false))),
        _ => return Err(bad()),
    };
    Ok((n, w, Op::Alu(k, d, R(d), y)))
}
