//! Decode the bounded instruction language from the actual bytes, without
//! consulting the source graph. The public source-backed entry additionally
//! regenerates the entire object before calling this runner.
use super::{
    Image, Result, Type,
    lower::{ARITY, LOCAL, STAGE, WIDTH},
    reject, scalar,
};
use std::collections::BTreeMap;

pub enum Source {
    Slot(usize),
    Literal(u128),
}
pub struct Arm {
    pub args: Vec<Source>,
    pub target: usize,
}
pub enum Action {
    Scalar {
        op: usize,
        input: Type,
        result: Type,
        dst: usize,
    },
    Inline {
        op: u8,
        dst: usize,
    },
    Call {
        entry: usize,
        count: usize,
        dst: usize,
    },
    Return,
    Go(usize),
    Choose(Arm, Arm),
}
pub struct Line {
    pub args: Vec<Source>,
    pub action: Action,
}
pub struct Decoded {
    pub entry: usize,
    pub lines: Vec<Line>,
}
const CLOCK: &[u8] = &[0x48, 0xff, 0x4f, 16, 0x48, 0xff, 0x47, 32];
const TEST: &[u8] = &[0x80, 0xbf, 0, 16, 0, 0, 0];
const READ: &[u8] = &[0x48, 0x8b, 0x87];
const WRITE: &[u8] = &[0x48, 0x89, 0x87];
const EQ: &[u8] = &[0x0f, 0x84];

fn bad() -> super::Error {
    reject("sys.image", "unexpected monitor encoding")
}
struct Reader<'a> {
    raw: &'a [u8],
    cursor: usize,
    base: usize,
    targets: &'a BTreeMap<usize, usize>,
}
impl Reader<'_> {
    fn pc(&self) -> usize {
        self.base + self.cursor
    }
    fn consume(&mut self, pattern: &[u8]) -> bool {
        if self.raw[self.cursor..].starts_with(pattern) {
            self.cursor += pattern.len();
            true
        } else {
            false
        }
    }
    fn need(&mut self, pattern: &[u8]) -> Result<()> {
        if !self.consume(pattern) {
            return Err(bad());
        }
        Ok(())
    }
    fn take<const N: usize>(&mut self) -> Result<[u8; N]> {
        let w = self.raw[self.cursor..].first_chunk::<N>().ok_or_else(bad)?;
        self.cursor += N;
        Ok(*w)
    }
    fn u32(&mut self) -> Result<usize> {
        Ok(u32::from_le_bytes(self.take()?) as usize)
    }
    fn rel(&mut self, prefix: &[u8]) -> Result<usize> {
        self.need(prefix)?;
        let d = i32::from_le_bytes(self.take()?);
        self.pc().checked_add_signed(d as isize).ok_or_else(bad)
    }
    fn target(&mut self, prefix: &[u8]) -> Result<usize> {
        let pc = self.rel(prefix)?;
        self.targets.get(&pc).copied().ok_or_else(bad)
    }
    fn next(&mut self) -> Result<()> {
        if self.rel(&[0xe9])? != self.pc() || !self.targets.contains_key(&self.pc()) {
            return Err(bad());
        }
        Ok(())
    }
    fn end(&self) -> Result<()> {
        if self.cursor == self.raw.len() {
            Ok(())
        } else {
            Err(bad())
        }
    }
    fn offset(&mut self, prefix: &[u8], expected: usize) -> Result<()> {
        self.need(prefix)?;
        if self.u32()? != expected {
            return Err(bad());
        }
        Ok(())
    }
    fn stage(&mut self) -> Result<Vec<Source>> {
        let mut args = Vec::new();
        loop {
            let dst = STAGE + WIDTH * args.len();
            let at = self.cursor;
            if self.consume(READ) {
                let src = self.u32()?;
                if src == STAGE {
                    self.cursor = at;
                    break;
                }
                let slot = local(src)?;
                if slot >= 240 {
                    return Err(bad());
                }
                self.offset(WRITE, dst)?;
                self.offset(READ, src + 8)?;
                self.offset(WRITE, dst + 8)?;
                args.push(Source::Slot(slot))
            } else if self.consume(&[0x48, 0xb8]) {
                let lo = u64::from_le_bytes(self.take()?);
                self.offset(WRITE, dst)?;
                self.need(&[0x48, 0xb8])?;
                let hi = u64::from_le_bytes(self.take()?);
                self.offset(WRITE, dst + 8)?;
                args.push(Source::Literal(u128::from(lo) | (u128::from(hi) << 64)))
            } else {
                break;
            }
            if args.len() > ARITY {
                return Err(bad());
            }
        }
        Ok(args)
    }
    fn service(&mut self) -> Result<(usize, usize)> {
        self.need(&[0xb8])?;
        let id = self.u32()?;
        self.need(&[0xba])?;
        let field = self.u32()?;
        self.need(&[0x0f, 0x0b])?;
        Ok((id, field))
    }
    fn arm(&mut self) -> Result<Arm> {
        let args = self.stage()?;
        self.need(CLOCK)?;
        if self.service()? != (128, args.len()) {
            return Err(bad());
        }
        Ok(Arm {
            args,
            target: self.target(&[0xe9])?,
        })
    }
    fn transfer(&mut self, n: usize) -> Result<Action> {
        let (tag, k) = self.service()?;
        match tag {
            128 if n == k => Ok(Action::Go(self.target(&[0xe9])?)),
            130 if n == k => {
                self.need(&[0xc3])?;
                Ok(Action::Return)
            }
            _ if tag & 255 == 129 && (tag >> 8) & 255 == n && tag >> 16 <= ARITY => {
                let entry = self.target(&[0xe8])?;
                self.next()?;
                Ok(Action::Call {
                    entry,
                    count: tag >> 16,
                    dst: local(k)?,
                })
            }
            _ => Err(bad()),
        }
    }
    fn inline(&mut self, n: usize) -> Result<Action> {
        if n != 2 {
            return Err(bad());
        }
        self.offset(READ, STAGE)?;
        let [0x48, op, 0x87] = self.take()? else {
            return Err(bad());
        };
        if self.u32()? != STAGE + WIDTH {
            return Err(bad());
        }
        let op = match op {
            0x23 | 0x0b | 0x33 => op,
            0x3b => {
                let [0x0f, cc, 0xc0, 0x0f, 0xb6, 0xc0] = self.take()? else {
                    return Err(bad());
                };
                if !matches!(cc, 0x94 | 0x92 | 0x96) {
                    return Err(bad());
                }
                cc
            }
            _ => return Err(bad()),
        };
        self.need(WRITE)?;
        Ok(Action::Inline {
            op,
            dst: local(self.u32()?)?,
        })
    }
    fn scalar(&mut self, n: usize) -> Result<Action> {
        let (tag, k) = self.service()?;
        let op = tag & 255;
        let a = (tag >> 8) & 255;
        let b = tag >> 16;
        let expected = match op {
            12 | 19 | 20 | 23 | 24 => 1,
            21 => 3,
            1..=25 => 2,
            _ => return Err(bad()),
        };
        if n != expected || a > 11 || b > 11 || (matches!(op,9..=11|15..=17) && a <= 5 && a != 1) {
            return Err(bad());
        }
        let input = scalar(a as u8)?;
        let result = scalar(b as u8)?;
        let int = matches!(input, Type::Int(_));
        let supported = match op {
            1..=11 | 13 | 14 => int && a == b,
            12 => a != 1 && a == b,
            15 => b == 0,
            16 | 17 => int && b == 0,
            18 => a >= 7 && a == b,
            19 => int && b >= 2,
            20 => int && b >= 2 && (a - 2) % 5 == (b - 2) % 5,
            21 => a == 0,
            22 => a == 1 && b == 1,
            23 => a == 1 && b == 5,
            24 | 25 => a == 1 && b != 1,
            _ => false,
        };
        if !supported {
            return Err(bad());
        }
        Ok(Action::Scalar {
            op,
            input,
            result,
            dst: local(k)?,
        })
    }
    fn line(&mut self, fuel: usize) -> Result<Line> {
        self.need(&[0x48, 0x83, 0x7f, 16, 0])?;
        if self.rel(EQ)? != fuel {
            return Err(bad());
        }
        let args = self.stage()?;
        let action = if self.consume(TEST) {
            if args.len() != 1 {
                return Err(bad());
            }
            let no = self.rel(EQ)?;
            let yes = self.arm()?;
            if self.pc() != no {
                return Err(bad());
            }
            Action::Choose(yes, self.arm()?)
        } else if self.consume(CLOCK) {
            self.transfer(args.len())?
        } else {
            let action = if self.raw[self.cursor..].starts_with(READ) {
                self.inline(args.len())?
            } else {
                self.scalar(args.len())?
            };
            self.need(CLOCK)?;
            self.next()?;
            action
        };
        self.end()?;
        Ok(Line { args, action })
    }
}

fn local(offset: usize) -> Result<usize> {
    let d = offset.checked_sub(LOCAL).ok_or_else(bad)?;
    if !d.is_multiple_of(WIDTH) || d / WIDTH > 240 {
        return Err(bad());
    }
    Ok(d / WIDTH)
}

impl Decoded {
    pub fn read(image: &Image) -> Result<Self> {
        let [first, body @ .., last] = image.sites.as_slice() else {
            return Err(bad());
        };
        if first.start != 0
            || last.end != image.code.len()
            || first.name != ["host", "host", "entry"]
            || last.name != ["host", "host", "fuel"]
            || image
                .sites
                .windows(2)
                .any(|p| p[0].start >= p[0].end || p[0].end != p[1].start)
            || image.code.get(last.start..) != Some(&[0x48, 0xc7, 7, 1, 0, 0, 0][..])
        {
            return Err(bad());
        }
        let targets = body
            .iter()
            .enumerate()
            .map(|(i, s)| (s.start, i))
            .collect::<BTreeMap<_, _>>();
        let mut header = Reader {
            raw: image.code.get(..first.end).ok_or_else(bad)?,
            cursor: 0,
            base: 0,
            targets: &targets,
        };
        header.need(&[0x48, 0xc7, 7, 0, 0, 0, 0])?;
        let entry = header.target(&[0xe8])?;
        if header.rel(&[0xe9])? != last.end {
            return Err(bad());
        }
        header.end()?;
        let mut lines = Vec::with_capacity(body.len());
        for s in body {
            if super::lower::wrapper(&s.name) {
                return Err(bad());
            }
            let mut reader = Reader {
                raw: image.code.get(s.start..s.end).ok_or_else(bad)?,
                cursor: 0,
                base: s.start,
                targets: &targets,
            };
            let line = reader.line(last.start).map_err(|_| {
                reject(
                    "sys.image",
                    format!("unexpected encoding at byte {}", reader.pc()),
                )
            })?;
            lines.push(line)
        }
        Ok(Self { entry, lines })
    }
}
