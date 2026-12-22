//! Little-endian, base integer register encodings only. All PCs are byte offsets here.
use super::*;
use Arg::{Imm as I, Reg as R};
use Cond::*;
use Kind::*;
mod arm;
mod x86;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Profile {
    Rv,
    X86,
    Arm,
}
impl Profile {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "rv64i/1" => Ok(Self::Rv),
            "x86-64/1" => Ok(Self::X86),
            "aarch64/1" => Ok(Self::Arm),
            _ => Err(Issue::pending("unsupported profile")),
        }
    }
    pub fn model(self) -> &'static str {
        match self {
            Self::Rv => "rivo.rv64i-v20260120/1",
            Self::X86 => "rivo.x64-sdm093/1",
            Self::Arm => "rivo.a64-base/1",
        }
    }
    pub fn input(self) -> u8 {
        match self {
            Self::Rv => 10,
            Self::X86 => 7,
            Self::Arm => 0,
        }
    }
    pub fn outputs(self) -> [u8; 3] {
        match self {
            Self::Rv => [10, 11, 12],
            Self::X86 => [0, 2, 1],
            Self::Arm => [0, 1, 2],
        }
    }
    pub fn labels(self) -> [&'static str; 3] {
        match self {
            Self::Rv => ["x10", "x11", "x12"],
            Self::X86 => ["RAX", "RDX", "RCX"],
            Self::Arm => ["X0", "X1", "X2"],
        }
    }
    pub fn scratch(self, d: u8) -> bool {
        match self {
            Self::Rv => matches!(d,5..=7|13..=17|28..=31),
            Self::X86 => matches!(d, 6..=11),
            Self::Arm => (3..=15).contains(&d),
        }
    }
    pub fn align(self) -> u64 {
        if self == Self::X86 { 1 } else { 4 }
    }
    pub(crate) fn zero(self) -> Option<u8> {
        match self {
            Self::Rv => Some(0),
            Self::Arm => Some(31),
            Self::X86 => None,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    Mov,
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
    Lt,
    Shl,
    Shr,
    Movzx8,
    Movzx16,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Cond {
    Eq,
    Ne,
    Below,
    Above,
    AtMost,
    AtLeast,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Arg {
    Reg(u8),
    Imm(u64),
    Left(u8, u8),
    Right(u8, u8),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Op {
    Alu(Kind, u8, Arg, Arg),
    // Extract len bits at src, move to dst, merge with prior destination if keep.
    Field(u8, Arg, u8, u8, u8, bool),
    Compare(Arg, Arg, bool),
    Set(u8, Cond),
    Branch(Cond, Arg, Arg, usize),
    Flags(Cond, usize),
    Jump(usize),
}
impl Op {
    pub(crate) fn dest(self) -> Option<u8> {
        match self {
            Self::Alu(_, d, ..) | Self::Set(d, _) | Self::Field(d, ..) => Some(d),
            _ => None,
        }
    }
    pub(crate) fn target(self) -> Option<usize> {
        match self {
            Self::Branch(_, _, _, t) | Self::Flags(_, t) | Self::Jump(t) => Some(t),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Instruction {
    pub pc: usize,
    pub size: usize,
    pub mnemonic: String,
    pub width: u8,
    pub op: Op,
}
type Form = (&'static str, u8, Op);
fn bad() -> Issue {
    Issue::reject("encoding", "outside the register model")
}
fn rel(pc: usize, d: i64) -> Result<usize> {
    usize::try_from(pc as i128 + i128::from(d))
        .map_err(|_| Issue::reject("destination", "outside address range"))
}
fn sx(v: u32, bits: u32) -> i64 {
    i64::from(((v << (32 - bits)) as i32) >> (32 - bits))
}
pub(crate) fn mask(w: u8) -> u64 {
    u64::MAX >> (64 - w)
}
pub(crate) fn one(p: Profile, pc: usize, bytes: &[u8]) -> Result<Instruction> {
    let ((name, width, op), size) = if p == Profile::X86 {
        x86::decode(pc, bytes)?
    } else {
        let w = u32::from_le_bytes(bytes.get(..4).ok_or_else(bad)?.try_into().unwrap());
        (
            if p == Profile::Rv {
                rv(pc, w)?
            } else {
                arm::decode(pc, w)?
            },
            4,
        )
    };
    Ok(Instruction {
        pc,
        size,
        mnemonic: name.to_owned(),
        width,
        op,
    })
}
pub fn disassemble(p: Profile, bytes: &[u8]) -> Result<Vec<Instruction>> {
    need(!bytes.is_empty(), "encoding", "empty region")?;
    let mut pc = 0;
    let mut v = vec![];
    while pc < bytes.len() {
        if v.len() >= 16384 {
            return Err(Issue::pending(
                "native inventory exceeds 16384 instructions",
            ));
        }
        let i = one(p, pc, &bytes[pc..]).map_err(|e| e.at(pc))?;
        pc += i.size;
        v.push(i);
    }
    Ok(v)
}
fn rv(pc: usize, w: u32) -> Result<Form> {
    let f = (w >> 12) & 7;
    let d = ((w >> 7) & 31) as u8;
    let a = R(((w >> 15) & 31) as u8);
    let b = R(((w >> 20) & 31) as u8);
    let alu = |name, kind, y| (name, 64, Op::Alu(kind, d, a, y));
    Ok(match w & 127 {
        0x37 => (
            "lui",
            64,
            Op::Alu(Mov, d, I(sx(w & 0xfffff000, 32) as u64), I(0)),
        ),
        0x33 => {
            let (n, k) = match (w >> 25, f) {
                (0, 0) => ("add", Add),
                (32, 0) => ("sub", Sub),
                (0, 1) => ("sll", Shl),
                (0, 3) => ("sltu", Lt),
                (0, 4) => ("xor", Xor),
                (0, 5) => ("srl", Shr),
                (0, 6) => ("or", Or),
                (0, 7) => ("and", And),
                _ => return Err(bad()),
            };
            alu(n, k, b)
        }
        0x13 => {
            let (n, k) = match f {
                0 => ("addi", Add),
                1 if w >> 26 == 0 => ("slli", Shl),
                3 => ("sltiu", Lt),
                4 => ("xori", Xor),
                5 if w >> 26 == 0 => ("srli", Shr),
                6 => ("ori", Or),
                7 => ("andi", And),
                _ => return Err(bad()),
            };
            alu(
                n,
                k,
                I(if matches!(k, Shl | Shr) {
                    u64::from((w >> 20) & 63)
                } else {
                    sx(w >> 20, 12) as u64
                }),
            )
        }
        0x63 => {
            let (n, c) = match f {
                0 => ("beq", Eq),
                1 => ("bne", Ne),
                6 => ("bltu", Below),
                7 => ("bgeu", AtLeast),
                _ => return Err(bad()),
            };
            let off = ((w >> 19) & 4096) | ((w << 4) & 2048) | ((w >> 20) & 2016) | ((w >> 7) & 30);
            (n, 64, Op::Branch(c, a, b, rel(pc, sx(off, 13))?))
        }
        0x6f if d == 0 => {
            let off =
                ((w >> 11) & 0x100000) | (w & 0xff000) | ((w >> 9) & 2048) | ((w >> 20) & 2046);
            ("jal", 64, Op::Jump(rel(pc, sx(off, 21))?))
        }
        _ => return Err(bad()),
    })
}
