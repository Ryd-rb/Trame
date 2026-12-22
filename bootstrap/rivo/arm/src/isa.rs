//! Typed M2 subset. The byte reader is a local producer diagnostic only.
use super::*;
use Op::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[repr(u8)]
pub(crate) enum Op {
    Movz = 1,
    Orr,
    Add,
    Sub,
    Subs,
    Csinc,
    And,
    Eor,
    Madd,
    UbfmW,
    UbfmX,
    BfmX,
    AndImm,
    Cbz = 16,
    B,
    BCond,
}
impl Op {
    fn from_tag(tag: u8) -> Result<Self> {
        [
            Movz, Orr, Add, Sub, Subs, Csinc, And, Eor, Madd, UbfmW, UbfmX, BfmX, AndImm, Cbz, B,
            BCond,
        ]
        .into_iter()
        .find(|x| *x as u8 == tag)
        .ok_or_else(|| reject("selection.tag", tag))
    }
    pub fn name(self) -> &'static str {
        match self {
            Movz => "movz",
            Orr => "orr",
            Add => "add",
            Sub => "sub",
            Subs => "subs",
            Csinc => "csinc",
            And | AndImm => "and",
            Eor => "eor",
            Madd => "madd",
            UbfmW | UbfmX => "ubfm",
            BfmX => "bfm",
            Cbz => "cbz",
            B => "b",
            BCond => "b.cond",
        }
    }
    pub fn branch(self) -> bool {
        matches!(self, Cbz | B | BCond)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Inst {
    pub op: Op,
    pub d: u8,
    pub n: u8,
    pub m: u8,
    pub imm: u16,
}
impl Inst {
    pub fn new(op: Op, d: u8, n: u8, m: u8, imm: u16) -> Self {
        Self { op, d, n, m, imm }
    }
    pub fn unpack(b: &[u8]) -> Result<Self> {
        Ok(Self::new(
            Op::from_tag(b[0])?,
            b[1],
            b[2],
            b[3],
            u16::from_le_bytes([b[4], b[5]]),
        ))
    }
    pub fn pack(self) -> [u8; 8] {
        let [a, b] = self.imm.to_le_bytes();
        [self.op as u8, self.d, self.n, self.m, a, b, 0, 0]
    }
    fn check(self) -> Result<()> {
        let Self { op, d, n, m, imm } = self;
        let reg = |x| x <= 15 || x == 31;
        let valid = match op {
            Movz => d <= 15 && n == 0 && m == 0,
            Orr | Add | Sub | And | Eor | Madd => d <= 15 && reg(n) && reg(m) && imm == 0,
            Subs => d == 31 && reg(n) && reg(m) && imm == 0,
            Csinc => d <= 15 && n == 31 && m == 31 && matches!(imm, 1 | 2 | 8),
            UbfmW => d <= 15 && n <= 15 && m < 32 && imm < 32,
            UbfmX => d <= 15 && n <= 15 && m < 64 && imm < 64,
            BfmX => d <= 15 && n <= 15 && m == 15 && matches!(imm, 0 | 16 | 32 | 48),
            AndImm => d <= 15 && n <= 15 && m == 15 && imm == 0,
            Cbz => d <= 15 && n == 0 && m == 0,
            B => d == 0 && n == 0 && m == 0,
            BCond => matches!(d, 1 | 2 | 8) && n == 0 && m == 0,
        };
        if !valid {
            return Err(reject("encoding", format!("{self:?}")));
        }
        Ok(())
    }
}
/// Validate scaled signed field before narrowing. Branch PC, never PC+4.
pub(crate) fn displacement(pc: u64, target: u64, bits: u32) -> Result<u32> {
    ensure(
        matches!(bits, 19 | 26) && pc.is_multiple_of(4) && target.is_multiple_of(4),
        "branch.alignment",
    )?;
    let delta = (i128::from(target) - i128::from(pc)) / 4;
    let limit = 1i128 << (bits - 1);
    ensure((-limit..limit).contains(&delta), "branch.range")?;
    Ok((delta & (2 * limit - 1)) as u32)
}
fn destination(pc: usize, field: u32, width: u32) -> Result<u16> {
    let delta = ((field << (32 - width)) as i32) >> (32 - width);
    let at = pc as i64 + 4 * i64::from(delta);
    ensure(at > pc as i64, "destination")?;
    u16::try_from(at).map_err(|_| reject("destination", at))
}
pub(crate) fn decode(code: &[u8]) -> Result<Vec<Inst>> {
    ensure(
        !code.is_empty() && code.len().is_multiple_of(4) && code.len() <= 1296,
        "encoding",
    )?;
    code.as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let w = u32::from_le_bytes(*b);
            let d = (w & 31) as u8;
            let n = ((w >> 5) & 31) as u8;
            let m = ((w >> 16) & 31) as u8;
            let low = ((w >> 10) & 63) as u8;
            let high = ((w >> 16) & 63) as u16;
            let rel19 = || destination(i * 4, (w >> 5) & 0x7ffff, 19);
            let x = match w {
                _ if w >> 21 == 0x294 => Inst::new(Movz, d, 0, 0, ((w >> 5) & 65535) as u16),
                _ if w >> 26 == 5 => Inst::new(B, 0, 0, 0, destination(i * 4, w & 0x3ffffff, 26)?),
                _ if w >> 24 == 0x34 => Inst::new(Cbz, d, 0, 0, rel19()?),
                _ if w & 0xff000010 == 0x54000000 => Inst::new(BCond, d, 0, 0, rel19()?),
                _ if w & 0xffe00c00 == 0x1a800400 => {
                    Inst::new(Csinc, d, n, m, ((w >> 12) & 15) as u16)
                }
                _ if w >> 22 == 0x14c => Inst::new(UbfmW, d, n, low, high),
                _ if w >> 22 == 0x34d => Inst::new(UbfmX, d, n, low, high),
                _ if w >> 22 == 0x2cd => Inst::new(BfmX, d, n, low, high),
                _ if w >> 22 == 0x48 => Inst::new(AndImm, d, n, low, high),
                _ => {
                    let op = match w & 0xffe0fc00 {
                        0x2a000000 => Orr,
                        0x0b000000 => Add,
                        0x4b000000 => Sub,
                        0x6b000000 => Subs,
                        0x0a000000 => And,
                        0x4a000000 => Eor,
                        0x1b007c00 => Madd,
                        _ => return Err(reject("encoding", format!("{} {w:08x}", i * 4))),
                    };
                    Inst::new(op, d, n, m, 0)
                }
            };
            x.check()?;
            Ok(x)
        })
        .collect()
}
/// Intersect incoming full-register definitions at every join. Bit 16 is NZCV.
/// Bit 31 represents a read of ZR, only in classes already checked above.
pub(crate) fn flow(a: &[Inst]) -> Result<u32> {
    let mut at = vec![None; a.len() + 1];
    at[0] = Some(1u32 << 31 | 1);
    let mut writes = 0;
    for (i, &x) in a.iter().enumerate() {
        x.check()?;
        let Inst { op, d, n, m, imm } = x;
        let bit = |r: u8| 1u32 << r;
        let read = match op {
            Movz | B => 0,
            BCond | Csinc => bit(16),
            Cbz => bit(d),
            UbfmW | UbfmX | AndImm => bit(n),
            BfmX => bit(n) | bit(d),
            _ => bit(n) | bit(m),
        };
        let write = match op {
            Subs => bit(16),
            B | BCond | Cbz => 0,
            _ => bit(d),
        };
        writes |= write;
        let have = at[i].ok_or_else(|| reject("coverage.site", format!("native {}", 4 * i)))?;
        if read & !have != 0 {
            return Err(reject(
                "undefined.read",
                format!("undefined read at {} mask {:x}", 4 * i, read & !have),
            ));
        }
        let mut join = |j: usize| {
            at[j] = Some(at[j].unwrap_or(u32::MAX) & (have | write));
        };
        if op.branch() {
            let dest = usize::from(imm);
            ensure(
                dest.is_multiple_of(4) && dest > i * 4 && dest <= a.len() * 4,
                "destination",
            )?;
            join(dest / 4);
        }
        if op != B {
            join(i + 1)
        }
    }
    ensure(at[a.len()].is_some_and(|mask| mask & 7 == 7), "abi.outputs")?;
    Ok(writes)
}
