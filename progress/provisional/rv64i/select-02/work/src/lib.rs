//! Private, register-only RV64I selection. Candidate evidence is not certification.
#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use trame_vm::Program;
use trame_wire::Instruction;
mod replay;
pub use replay::{
    Cut, NativeStep, Replay, SelfCheck, run as replay_image, validate as validate_image,
};

pub const PROFILE: &str = "rv64i/1";
pub const SEMANTICS: &str = "trame.rv64i-producer/1; RISC-V unprivileged 20260120, RV64I 2.1";
pub const CLOBBERS: [u8; 15] = [5, 6, 7, 10, 11, 12, 13, 14, 15, 16, 17, 28, 29, 30, 31];
pub const DEFAULT_CUT_STEP_BUDGET: usize = 1_048_576;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Error(pub String);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Error {}
fn err(message: impl Into<String>) -> Error {
    Error(message.into())
}

/// Signed immediates remain mathematical internally; transport uses unsigned i32 patterns.
mod signed_pattern {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(value: &i32, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(*value as u32)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i32, D::Error> {
        Ok(u32::deserialize(deserializer)? as i32)
    }
}
/// A checked instruction in the selected subset. All immediates are mathematical.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Inst {
    Lui(u8, u32),
    Addi(u8, u8, #[serde(with = "signed_pattern")] i32),
    Xori(u8, u8, #[serde(with = "signed_pattern")] i32),
    Andi(u8, u8, #[serde(with = "signed_pattern")] i32),
    Sltiu(u8, u8, #[serde(with = "signed_pattern")] i32),
    Slli(u8, u8, u8),
    Srli(u8, u8, u8),
    Add(u8, u8, u8),
    Sub(u8, u8, u8),
    And(u8, u8, u8),
    Or(u8, u8, u8),
    Xor(u8, u8, u8),
    Sltu(u8, u8, u8),
    Beq(u8, u8, #[serde(with = "signed_pattern")] i32),
    Bne(u8, u8, #[serde(with = "signed_pattern")] i32),
    Bltu(u8, u8, #[serde(with = "signed_pattern")] i32),
    Jal(#[serde(with = "signed_pattern")] i32),
}
#[derive(Deserialize)]
#[serde(remote = "Inst")]
enum InstWire {
    Lui(u8, u32),
    Addi(u8, u8, #[serde(with = "signed_pattern")] i32),
    Xori(u8, u8, #[serde(with = "signed_pattern")] i32),
    Andi(u8, u8, #[serde(with = "signed_pattern")] i32),
    Sltiu(u8, u8, #[serde(with = "signed_pattern")] i32),
    Slli(u8, u8, u8),
    Srli(u8, u8, u8),
    Add(u8, u8, u8),
    Sub(u8, u8, u8),
    And(u8, u8, u8),
    Or(u8, u8, u8),
    Xor(u8, u8, u8),
    Sltu(u8, u8, u8),
    Beq(u8, u8, #[serde(with = "signed_pattern")] i32),
    Bne(u8, u8, #[serde(with = "signed_pattern")] i32),
    Bltu(u8, u8, #[serde(with = "signed_pattern")] i32),
    Jal(#[serde(with = "signed_pattern")] i32),
}
impl<'de> Deserialize<'de> for Inst {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let instruction = InstWire::deserialize(deserializer)?;
        instruction.encode().map_err(serde::de::Error::custom)?;
        Ok(instruction)
    }
}

fn reg(r: u8) -> Result<u32, Error> {
    if r < 32 {
        Ok(u32::from(r))
    } else {
        Err(err("register exceeds x31"))
    }
}
fn displacement(n: i32, bits: u32) -> Result<u32, Error> {
    if n % 4 != 0 || n < -(1 << (bits - 1)) || n >= (1 << (bits - 1)) {
        return Err(err("unaligned or out-of-range displacement"));
    }
    Ok(n as u32)
}
impl Inst {
    pub fn encode(&self) -> Result<[u8; 4], Error> {
        use Inst::*;
        let word = match *self {
            Lui(d, h) => {
                if h > 0xfffff {
                    return Err(err("LUI immediate"));
                }
                h << 12 | reg(d)? << 7 | 0x37
            }
            Addi(d, a, n) | Xori(d, a, n) | Andi(d, a, n) | Sltiu(d, a, n) => {
                if !(-2048..=2047).contains(&n) {
                    return Err(err("signed immediate"));
                }
                let f = match self {
                    Addi(..) => 0,
                    Xori(..) => 4,
                    Andi(..) => 7,
                    _ => 3,
                };
                (n as u32 & 0xfff) << 20 | reg(a)? << 15 | f << 12 | reg(d)? << 7 | 0x13
            }
            Slli(d, a, n) | Srli(d, a, n) => {
                if n > 63 {
                    return Err(err("RV64 shift immediate"));
                }
                u32::from(n) << 20
                    | reg(a)? << 15
                    | if matches!(self, Slli(..)) {
                        1 << 12
                    } else {
                        5 << 12
                    }
                    | reg(d)? << 7
                    | 0x13
            }
            Add(d, a, b)
            | Sub(d, a, b)
            | And(d, a, b)
            | Or(d, a, b)
            | Xor(d, a, b)
            | Sltu(d, a, b) => {
                let (f, top) = match self {
                    Add(..) => (0, 0),
                    Sub(..) => (0, 0x20),
                    And(..) => (7, 0),
                    Or(..) => (6, 0),
                    Xor(..) => (4, 0),
                    _ => (3, 0),
                };
                top << 25 | reg(b)? << 20 | reg(a)? << 15 | f << 12 | reg(d)? << 7 | 0x33
            }
            Beq(a, b, n) | Bne(a, b, n) | Bltu(a, b, n) => {
                let n = displacement(n, 13)?;
                let f = match self {
                    Beq(..) => 0,
                    Bne(..) => 1,
                    _ => 6,
                };
                ((n >> 12) & 1) << 31
                    | ((n >> 5) & 63) << 25
                    | reg(b)? << 20
                    | reg(a)? << 15
                    | f << 12
                    | ((n >> 1) & 15) << 8
                    | ((n >> 11) & 1) << 7
                    | 0x63
            }
            Jal(n) => {
                let n = displacement(n, 21)?;
                ((n >> 20) & 1) << 31
                    | ((n >> 1) & 1023) << 21
                    | ((n >> 11) & 1) << 20
                    | ((n >> 12) & 255) << 12
                    | 0x6f
            }
        };
        Ok(word.to_le_bytes())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pin {
    pub offset: usize,
    pub bytes: Vec<u8>,
}
/// Each UM16 cell is a lane in x13..x16. Extract (reg >> shift) & 65535.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub source: u8,
    pub register: u8,
    pub shift: u8,
    pub bits: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub source_pc: usize,
    pub first: usize,
    pub end: usize,
}
#[derive(Clone, Debug, Serialize)]
pub struct Manifest {
    pub format: &'static str,
    pub profile: &'static str,
    pub semantics: &'static str,
    pub base: String,
    pub entry: usize,
    pub end: usize,
    pub sha256: String,
    pub clobbers: Vec<u8>,
    pub cells: Vec<Cell>,
    pub spans: Vec<Span>,
    pub instructions: Vec<Inst>,
    pub pins: Vec<Pin>,
    pub source_instructions: Option<Vec<trame_wire::compact::Value>>,
}
#[derive(Clone, Debug)]
pub struct Sealed {
    image: Vec<u8>,
    manifest: Manifest,
}
impl Sealed {
    pub fn image(&self) -> &[u8] {
        &self.image
    }
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
    pub fn check(&self, source: &Program) -> Result<SelfCheck, Error> {
        self.check_with_cut_budget(source, DEFAULT_CUT_STEP_BUDGET)
    }
    /// Bounds retained evidence, not the admitted UM16 domain or native instruction set.
    pub fn check_with_cut_budget(
        &self,
        source: &Program,
        max_retained_native_steps: usize,
    ) -> Result<SelfCheck, Error> {
        if self
            .manifest
            .source_instructions
            .as_ref()
            .is_some_and(|bound| {
                *bound
                    != source
                        .instructions()
                        .iter()
                        .map(Instruction::tuple)
                        .collect::<Vec<_>>()
            })
        {
            return Err(err(
                "source instruction identity differs from sealed selection",
            ));
        }
        replay::check(
            source,
            &self.image,
            &self.manifest.spans,
            max_retained_native_steps,
        )
    }
}
pub fn check_pins(image: &[u8], pins: &[Pin]) -> Result<(), Error> {
    let mut previous = 0;
    for (i, pin) in pins.iter().enumerate() {
        let end = pin
            .offset
            .checked_add(pin.bytes.len())
            .ok_or_else(|| err("pin overflow"))?;
        if pin.bytes.is_empty()
            || pin.offset % 4 != 0
            || end % 4 != 0
            || end > image.len()
            || (i > 0 && pin.offset < previous)
        {
            return Err(err(
                "pins require sorted, nonoverlapping, nonempty instruction-aligned final ranges",
            ));
        }
        if image[pin.offset..end] != pin.bytes {
            return Err(err(format!(
                "pin mismatch at byte {}: expected {:02x?}, actual {:02x?}",
                pin.offset,
                pin.bytes,
                &image[pin.offset..end]
            )));
        }
        previous = end;
    }
    Ok(())
}
/// Seal an already selected stream; never inserts fill or changes pinned bytes.
pub fn seal(instructions: Vec<Inst>, base: u64, pins: &[Pin]) -> Result<Sealed, Error> {
    let mut image = Vec::new();
    for instruction in &instructions {
        image.extend(instruction.encode()?);
    }
    if !base.is_multiple_of(4) || image.is_empty() || base.checked_add(image.len() as u64).is_none()
    {
        return Err(err("fixed layout alignment, size or address overflow"));
    }
    check_pins(&image, pins)?;
    replay::validate(&image)?;
    let manifest = Manifest {
        format: "trame.rv64i-selection/1",
        profile: PROFILE,
        semantics: SEMANTICS,
        base: format!("{base:016x}"),
        entry: 0,
        end: image.len(),
        sha256: format!("{:x}", Sha256::digest(&image)),
        clobbers: CLOBBERS.to_vec(),
        cells: Vec::new(),
        spans: Vec::new(),
        instructions,
        pins: pins.to_vec(),
        source_instructions: None,
    };
    Ok(Sealed { image, manifest })
}

#[derive(Default)]
struct Builder {
    code: Vec<Inst>,
    fixups: Vec<(usize, Option<usize>)>,
    spans: Vec<Span>,
}
impl Builder {
    fn put(&mut self, i: Inst) {
        self.code.push(i);
    }
    fn constant(&mut self, d: u8, n: u16) {
        let n = i32::from(n);
        if n < 2048 {
            self.put(Inst::Addi(d, 0, n));
        } else {
            self.put(Inst::Lui(d, ((n + 2048) >> 12) as u32));
            self.put(Inst::Addi(
                d,
                d,
                (n & 4095) - if n & 2048 != 0 { 4096 } else { 0 },
            ));
        }
    }
    fn extract(&mut self, d: u8, s: u8) {
        let packed = 13 + s / 4;
        let shift = (s % 4) * 16;
        self.put(Inst::Srli(d, packed, shift));
        self.put(Inst::Slli(d, d, 48));
        self.put(Inst::Srli(d, d, 48));
    }
    fn store(&mut self, d: u8) {
        let packed = 13 + d / 4;
        let shift = (d % 4) * 16;
        self.put(Inst::Slli(7, 7, 48));
        self.put(Inst::Srli(7, 7, 48));
        self.constant(28, 65535);
        self.put(Inst::Slli(28, 28, shift));
        self.put(Inst::Xori(28, 28, -1));
        self.put(Inst::And(packed, packed, 28));
        self.put(Inst::Slli(7, 7, shift));
        self.put(Inst::Or(packed, packed, 7));
    }
    fn jump(&mut self, target: Option<usize>) {
        self.fixups.push((self.code.len(), target));
        self.put(Inst::Jal(0));
    }
}
/// Total selection for all validated UM16 instructions; no spills, M extension or helpers.
pub fn emit(source: &Program, base: u64, pins: &[Pin]) -> Result<Sealed, Error> {
    let mut b = Builder::default();
    b.put(Inst::Addi(13, 10, 0));
    for r in 14..=16 {
        b.put(Inst::Addi(r, 0, 0));
    }
    for (pc, op) in source.instructions().iter().enumerate() {
        let first = b.code.len() * 4;
        use Instruction::*;
        match *op {
            Const(d, n) => {
                b.constant(7, n);
                b.store(d);
            }
            Mov(d, a) => {
                b.extract(7, a);
                b.store(d);
            }
            Shr(d, a, n) | Shl(d, a, n) => {
                b.extract(5, a);
                b.put(if matches!(op, Shr(..)) {
                    Inst::Srli(7, 5, n)
                } else {
                    Inst::Slli(7, 5, n)
                });
                b.store(d);
            }
            Br0(a, t) => {
                b.extract(5, a);
                b.put(Inst::Bne(5, 0, 8));
                b.jump(Some(usize::from(t)));
            }
            Jmp(t) => b.jump(Some(usize::from(t))),
            Ret(a, c, d) => {
                b.extract(10, a);
                b.extract(11, c);
                b.extract(12, d);
                if pc + 1 != source.instructions().len() {
                    b.jump(None);
                }
            }
            Addw(d, a, c)
            | Subw(d, a, c)
            | And(d, a, c)
            | Or(d, a, c)
            | Xor(d, a, c)
            | Ult(d, a, c)
            | Ule(d, a, c)
            | Eq(d, a, c)
            | Mulw(d, a, c) => {
                b.extract(5, a);
                b.extract(6, c);
                match op {
                    Addw(..) => b.put(Inst::Add(7, 5, 6)),
                    Subw(..) => b.put(Inst::Sub(7, 5, 6)),
                    And(..) => b.put(Inst::And(7, 5, 6)),
                    Or(..) => b.put(Inst::Or(7, 5, 6)),
                    Xor(..) => b.put(Inst::Xor(7, 5, 6)),
                    Ult(..) => b.put(Inst::Sltu(7, 5, 6)),
                    Ule(..) => {
                        b.put(Inst::Sltu(7, 6, 5));
                        b.put(Inst::Xori(7, 7, 1));
                    }
                    Eq(..) => {
                        b.put(Inst::Xor(7, 5, 6));
                        b.put(Inst::Sltiu(7, 7, 1));
                    }
                    Mulw(..) => {
                        b.put(Inst::Addi(7, 0, 0));
                        for bit in 0..16 {
                            b.put(Inst::Srli(17, 6, bit));
                            b.put(Inst::Andi(17, 17, 1));
                            b.put(Inst::Sub(17, 0, 17));
                            b.put(Inst::Slli(29, 5, bit));
                            b.put(Inst::And(17, 17, 29));
                            b.put(Inst::Add(7, 7, 17));
                        }
                    }
                    _ => unreachable!(),
                }
                b.store(d);
            }
        }
        b.spans.push(Span {
            source_pc: pc,
            first,
            end: b.code.len() * 4,
        });
    }
    for (at, target) in &b.fixups {
        let dest = target.map_or(b.code.len() * 4, |p| b.spans[p].first);
        let delta = i32::try_from(dest).map_err(|_| err("image too large"))?
            - i32::try_from(at * 4).map_err(|_| err("image too large"))?;
        b.code[*at] = Inst::Jal(delta);
    }
    let mut sealed = seal(b.code, base, pins)?;
    sealed.manifest.spans = b.spans;
    sealed.manifest.source_instructions = Some(
        source
            .instructions()
            .iter()
            .map(Instruction::tuple)
            .collect(),
    );
    sealed.manifest.cells = (0..16)
        .map(|s| Cell {
            source: s,
            register: 13 + s / 4,
            shift: (s % 4) * 16,
            bits: 16,
        })
        .collect();
    Ok(sealed)
}
