//! Producer diagnostics for the selected subset. Not an independent verifier.
use crate::isa::{
    Inst::{self, *},
    Layout,
};
use std::collections::BTreeSet;

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl Cursor<'_> {
    fn take(&mut self) -> Result<u8, String> {
        let b = *self.bytes.get(self.pos).ok_or("encoding")?;
        self.pos += 1;
        Ok(b)
    }
    fn word(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes([
            self.take()?,
            self.take()?,
            self.take()?,
            self.take()?,
        ]))
    }
    fn regs(&mut self, rex: u8) -> Result<(u8, u8), String> {
        let v = self.take()?;
        if v < 192 {
            return Err("encoding".into());
        }
        Ok((
            ((v >> 3) & 7) | ((rex & 4) << 1),
            (v & 7) | ((rex & 1) << 3),
        ))
    }
    fn jump(&mut self, cc: Option<u8>, short: bool) -> Result<Inst, String> {
        let d = if short {
            self.take()? as i8 as i32
        } else {
            self.word()? as i32
        };
        let end = self
            .pos
            .checked_add_signed(d as isize)
            .ok_or("destination")?;
        if end < self.pos {
            return Err("destination".into());
        }
        Ok(Jump(cc, end, short))
    }
    fn one(&mut self) -> Result<Inst, String> {
        let first = self.take()?;
        let (rex, op) = if (0x40..=0x4f).contains(&first) {
            (first, self.take()?)
        } else {
            (0, first)
        };
        if rex & 2 != 0 {
            return Err("encoding".into());
        }
        let width = if rex & 8 == 0 { 32 } else { 64 };
        match op {
            0xe9 | 0xeb if rex == 0 => self.jump(None, op == 0xeb),
            0x74 | 0x77 if rex == 0 => self.jump(Some(op & 15), true),
            0xb8..=0xbf if rex & 12 == 0 => Ok(Mov((op & 7) | ((rex & 1) << 3), self.word()?)),
            0x0f => {
                let code = self.take()?;
                if matches!(code, 0x84 | 0x87) && rex == 0 {
                    return self.jump(Some(code & 15), false);
                }
                let (g, m) = self.regs(rex)?;
                if code == 0xb7 && width == 32 {
                    return Ok(Word(g, m));
                }
                if code != 0xaf && (width == 64 || (rex == 0 && m >= 4)) {
                    return Err("byte register".into());
                }
                match code {
                    0xaf => Ok(Rr("imul", width, g, m)),
                    0xb6 => Ok(Zx(g, m)),
                    0x92 | 0x94 | 0x96 if g == 0 => Ok(Set(code & 15, m)),
                    _ => Err("encoding".into()),
                }
            }
            0x81 if width == 32 => {
                let (g, m) = self.regs(rex)?;
                Ok(Imm(
                    match g {
                        4 => "and",
                        7 => "cmp",
                        _ => return Err("encoding".into()),
                    },
                    m,
                    self.word()?,
                ))
            }
            0xc1 => {
                let (g, m) = self.regs(rex)?;
                let n = self.take()?;
                if !matches!(g, 4 | 5) || n >= width {
                    return Err("shift".into());
                }
                Ok(Shift(g == 4, width, m, n))
            }
            0x8b if width == 32 => {
                let (g, m) = self.regs(rex)?;
                Ok(ReverseMov(g, m))
            }
            0x89 | 1 | 0x29 | 0x21 | 9 | 0x31 | 0x39 | 0x85 => {
                let (g, m) = self.regs(rex)?;
                let name = match op {
                    0x89 => "mov",
                    1 => "add",
                    0x29 => "sub",
                    0x21 => "and",
                    9 => "or",
                    0x31 => "xor",
                    0x39 => "cmp",
                    _ => "test",
                };
                Ok(Rr(name, width, m, g))
            }
            _ => Err("encoding".into()),
        }
    }
}
pub(crate) fn decode(layout: &Layout) -> Result<Vec<Inst>, String> {
    let mut r = Cursor {
        bytes: &layout.bytes,
        pos: 0,
    };
    let mut starts = vec![0];
    let mut ops = vec![];
    while r.pos < r.bytes.len() {
        ops.push(r.one()?);
        starts.push(r.pos)
    }
    for op in &mut ops {
        if let Jump(_, t, _) = op {
            *t = starts.binary_search(t).map_err(|_| "destination")?
        }
    }
    if starts != layout.offsets {
        return Err("boundaries".into());
    }
    Ok(ops)
}

#[derive(Clone, Copy, Default)]
struct Known {
    full: u16,
    byte: u16,
    flags: u8,
}
impl Known {
    fn merge(self, other: Self) -> Self {
        Self {
            full: self.full & other.full,
            byte: self.byte & other.byte,
            flags: if self.flags == other.flags {
                self.flags
            } else {
                0
            },
        }
    }
    fn read(self, r: u8, low: bool) -> Result<(), String> {
        if r >= 16 || (if low { self.byte } else { self.full }) & (1 << r) == 0 {
            return Err("undefined read".into());
        }
        Ok(())
    }
}
/// Restrict flag use to the producer's adjacent def/use pairs at every join.
pub(crate) fn check(ops: &[Inst]) -> Result<BTreeSet<u8>, String> {
    let mut states = vec![None; ops.len() + 1];
    let mut clobbers = BTreeSet::new();
    states[0] = Some(Known {
        full: 1 << 7,
        byte: 1 << 7,
        flags: 0,
    });
    for (i, &op) in ops.iter().enumerate() {
        let mut state = states[i].ok_or("dead instruction")?;
        let flags = state.flags;
        state.flags = 0;
        let mut succ = [Some(i + 1), None];
        let dest = match op {
            Mov(d, _) => Some(d),
            ReverseMov(d, s) | Rr("mov", _, d, s) | Word(d, s) => {
                state.read(s, false)?;
                Some(d)
            }
            Rr(name, _, d, s) => {
                state.read(d, false)?;
                state.read(s, false)?;
                match name {
                    "test" => {
                        state.flags = 1;
                        None
                    }
                    "cmp" => {
                        state.flags = 2;
                        None
                    }
                    _ => Some(d),
                }
            }
            Imm("cmp", d, _) => {
                state.read(d, false)?;
                state.flags = 2;
                None
            }
            Imm(_, d, _) | Shift(_, _, d, _) => {
                state.read(d, false)?;
                Some(d)
            }
            Set(_, d) => {
                if flags != 2 {
                    return Err("stale flags".into());
                }
                Some(d)
            }
            Zx(d, s) => {
                state.read(s, true)?;
                Some(d)
            }
            Jump(cc, t, _) => {
                if t <= i || t > ops.len() {
                    return Err("destination".into());
                }
                match cc {
                    None => succ[0] = None,
                    Some(4) if flags == 1 => {}
                    Some(7) if flags == 2 => {}
                    _ => return Err("stale flags".into()),
                }
                succ[1] = Some(t);
                None
            }
        };
        if let Some(d) = dest {
            if !matches!(d,0..=2|6..=11) {
                return Err("clobber".into());
            }
            clobbers.insert(d);
            state.byte |= 1 << d;
            if !matches!(op, Set(..)) {
                state.full |= 1 << d
            }
        }
        for j in succ.into_iter().flatten() {
            states[j] = Some(states[j].map_or(state, |old| old.merge(state)));
        }
    }
    let end = states[ops.len()].ok_or("missing exit")?;
    for r in 0..=2 {
        end.read(r, false)?
    }
    Ok(clobbers)
}
