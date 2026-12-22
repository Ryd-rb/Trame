use crate::{CLOBBERS, MAX, Result, bad};
use serde::{Deserialize, Serialize};

// Decision 0006. Signed fields travel as their unsigned 32-bit patterns.
mod pattern {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(n: &i32, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_u32(*n as u32)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<i32, D::Error> {
        Ok(u32::deserialize(d)? as i32)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Inst {
    Lui(u8, u32),
    Addi(u8, u8, #[serde(with = "pattern")] i32),
    Xori(u8, u8, #[serde(with = "pattern")] i32),
    Andi(u8, u8, #[serde(with = "pattern")] i32),
    Sltiu(u8, u8, #[serde(with = "pattern")] i32),
    Slli(u8, u8, u8),
    Srli(u8, u8, u8),
    Add(u8, u8, u8),
    Sub(u8, u8, u8),
    And(u8, u8, u8),
    Or(u8, u8, u8),
    Xor(u8, u8, u8),
    Sltu(u8, u8, u8),
    Beq(u8, u8, #[serde(with = "pattern")] i32),
    Bne(u8, u8, #[serde(with = "pattern")] i32),
    Bltu(u8, u8, #[serde(with = "pattern")] i32),
    Jal(#[serde(with = "pattern")] i32),
}
use Inst::*;
impl Inst {
    pub fn mnemonic(self) -> &'static str {
        match self {
            Lui(..) => "lui",
            Addi(..) => "addi",
            Xori(..) => "xori",
            Andi(..) => "andi",
            Sltiu(..) => "sltiu",
            Slli(..) => "slli",
            Srli(..) => "srli",
            Add(..) => "add",
            Sub(..) => "sub",
            And(..) => "and",
            Or(..) => "or",
            Xor(..) => "xor",
            Sltu(..) => "sltu",
            Beq(..) => "beq",
            Bne(..) => "bne",
            Bltu(..) => "bltu",
            Jal(..) => "jal",
        }
    }
    pub(crate) fn fields(self) -> (u8, u8, u8, u32) {
        match self {
            Lui(x, z) => (1, x, 0, z),
            Addi(x, y, z) => (2, x, y, z as u32),
            Xori(x, y, z) => (3, x, y, z as u32),
            Andi(x, y, z) => (4, x, y, z as u32),
            Sltiu(x, y, z) => (5, x, y, z as u32),
            Slli(x, y, z) => (6, x, y, u32::from(z)),
            Srli(x, y, z) => (7, x, y, u32::from(z)),
            Add(x, y, z) => (8, x, y, u32::from(z)),
            Sub(x, y, z) => (9, x, y, u32::from(z)),
            And(x, y, z) => (10, x, y, u32::from(z)),
            Or(x, y, z) => (11, x, y, u32::from(z)),
            Xor(x, y, z) => (12, x, y, u32::from(z)),
            Sltu(x, y, z) => (13, x, y, u32::from(z)),
            Beq(x, y, z) => (14, x, y, z as u32),
            Bne(x, y, z) => (15, x, y, z as u32),
            Bltu(x, y, z) => (16, x, y, z as u32),
            Jal(z) => (17, 0, 0, z as u32),
        }
    }
    pub(crate) fn checked(kind: u8, x: u8, y: u8, z: u32) -> Result<Self> {
        let n = z as i32;
        if x >= 32 || y >= 32 {
            return Err(bad("register", "register exceeds x31"));
        }
        match kind {
            1 if z > 0xfffff || y != 0 => return Err(bad("upper", "LUI immediate")),
            2..=5 if !(-2048..=2047).contains(&n) => return Err(bad("immediate", n)),
            6 | 7 if z > 63 => return Err(bad("shift", z)),
            8..=13 if z > 31 => return Err(bad("register", z)),
            14..=16 if n % 4 != 0 || !(-4096..4096).contains(&n) => return Err(bad("branch", n)),
            17 if n % 4 != 0 || !(-1048576..1048576).contains(&n) || x != 0 || y != 0 => {
                return Err(bad("jump", n));
            }
            _ => {}
        }
        Ok(match kind {
            1 => Lui(x, z),
            2 => Addi(x, y, n),
            3 => Xori(x, y, n),
            4 => Andi(x, y, n),
            5 => Sltiu(x, y, n),
            6 => Slli(x, y, z as u8),
            7 => Srli(x, y, z as u8),
            8 => Add(x, y, z as u8),
            9 => Sub(x, y, z as u8),
            10 => And(x, y, z as u8),
            11 => Or(x, y, z as u8),
            12 => Xor(x, y, z as u8),
            13 => Sltu(x, y, z as u8),
            14 => Beq(x, y, n),
            15 => Bne(x, y, n),
            16 => Bltu(x, y, n),
            17 => Jal(n),
            _ => return Err(bad("encoding", "unknown symbolic operation")),
        })
    }
    pub(crate) fn edge(self) -> Option<i32> {
        match self {
            Beq(_, _, n) | Bne(_, _, n) | Bltu(_, _, n) | Jal(n) => Some(n),
            _ => None,
        }
    }
    pub(crate) fn destination(self) -> Option<u8> {
        let (k, d, _, _) = self.fields();
        (k < 14 && d != 0).then_some(d)
    }
    fn reads(self) -> [u8; 2] {
        let (k, x, y, z) = self.fields();
        match k {
            1 | 17 => [0, 0],
            2..=7 => [y, 0],
            8..=13 => [y, z as u8],
            _ => [x, y],
        }
    }
}

/// Inverse field extraction is a producer check only. No code bytes are built here.
pub fn decode(bytes: &[u8]) -> Result<Vec<Inst>> {
    let (words, extra) = bytes.as_chunks::<4>();
    if !extra.is_empty() || !(1..=MAX).contains(&words.len()) {
        return Err(bad("layout", "require 1..16384 words"));
    }
    let mut code = Vec::with_capacity(words.len());
    for (i, word) in words.iter().enumerate() {
        let w = u32::from_le_bytes(*word);
        let d = ((w >> 7) & 31) as u8;
        let a = ((w >> 15) & 31) as u8;
        let b = ((w >> 20) & 31) as u8;
        let f = (w >> 12) & 7;
        let n = (w as i32) >> 20;
        let sign = |v: u32, width: u32| ((v << (32 - width)) as i32) >> (32 - width);
        let invalid = || bad("encoding", format!("{w:08x} at byte {}", 4 * i));
        let op = match w & 127 {
            55 => Lui(d, w >> 12),
            19 => match f {
                0 => Addi(d, a, n),
                3 => Sltiu(d, a, n),
                4 => Xori(d, a, n),
                7 => Andi(d, a, n),
                1 if w >> 26 == 0 => Slli(d, a, n as u8),
                5 if w >> 26 == 0 => Srli(d, a, n as u8),
                _ => return Err(invalid()),
            },
            51 => match (w >> 25, f) {
                (0, 0) => Add(d, a, b),
                (32, 0) => Sub(d, a, b),
                (0, 7) => And(d, a, b),
                (0, 6) => Or(d, a, b),
                (0, 4) => Xor(d, a, b),
                (0, 3) => Sltu(d, a, b),
                _ => return Err(invalid()),
            },
            99 => {
                let off = sign(
                    (w >> 31) << 12
                        | ((w >> 7) & 1) << 11
                        | ((w >> 25) & 63) << 5
                        | ((w >> 8) & 15) << 1,
                    13,
                );
                match f {
                    0 => Beq(a, b, off),
                    1 => Bne(a, b, off),
                    6 => Bltu(a, b, off),
                    _ => return Err(invalid()),
                }
            }
            111 if d == 0 => Jal(sign(
                (w >> 31) << 20 | (w & 0xff000) | ((w >> 20) & 1) << 11 | ((w >> 21) & 1023) << 1,
                21,
            )),
            _ => return Err(invalid()),
        };
        code.push(op);
    }
    validate(&code)?;
    Ok(code)
}

fn validate(code: &[Inst]) -> Result<()> {
    // Forward edges make index order a topological ordering.
    let mut known = vec![None; code.len() + 1];
    known[0] = Some(1u32 | 1 << 10);
    for (i, &op) in code.iter().enumerate() {
        let pc = i * 4;
        if let Some(d) = op.destination()
            && !CLOBBERS.contains(&d)
        {
            return Err(bad("clobber", format!("x{d} at byte {pc}")));
        }
        let target = if let Some(delta) = op.edge() {
            if delta <= 0 || delta % 4 != 0 || pc + delta as usize > code.len() * 4 {
                return Err(bad("destination", format!("byte {pc} delta {delta}")));
            }
            Some(i + delta as usize / 4)
        } else {
            None
        };
        if let Some(mut bits) = known[i] {
            for r in op.reads() {
                if bits & (1 << r) == 0 {
                    return Err(bad("undefined", format!("x{r} read at byte {pc}")));
                }
            }
            if let Some(d) = op.destination() {
                bits |= 1 << d;
            }
            let mut join = |to: usize| known[to] = Some(known[to].map_or(bits, |prev| prev & bits));
            if !matches!(op, Jal(_)) {
                join(i + 1)
            }
            if let Some(dest) = target {
                join(dest)
            }
        }
    }
    if known[code.len()].unwrap_or(0) & 0x1c00 != 0x1c00 {
        return Err(bad("undefined", "uninitialized result at end"));
    }
    Ok(())
}
