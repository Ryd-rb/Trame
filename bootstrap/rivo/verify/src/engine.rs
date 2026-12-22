//! Decoded CFG and definite assignment. No machine bytes can be invoked.
use super::*;
use Kind::*;
use decode::mask;
use std::collections::BTreeSet;
mod loaded;
mod symbolic;

#[derive(Clone, Copy)]
struct Known {
    bits: [u64; 32],
    flags: bool,
}
impl Known {
    fn read(self, a: Arg, bits: u64) -> Result<()> {
        let (r, needed) = match a {
            Arg::Imm(_) => return Ok(()),
            Arg::Reg(r) => (r, bits),
            Arg::Left(r, s) => (r, bits >> s),
            Arg::Right(r, s) => (r, bits << s),
        };
        if self.bits[r as usize] & needed != needed {
            return Err(Issue::reject(
                "undefined",
                format!("read r{r} mask {needed:x}"),
            ));
        }
        Ok(())
    }
    fn merge(self, slot: &mut Option<Self>) {
        if let Some(other) = slot {
            for (o, b) in other.bits.iter_mut().zip(self.bits) {
                *o &= b
            }
            other.flags &= self.flags
        } else {
            *slot = Some(self)
        }
    }
    fn transfer(mut self, p: Profile, i: &Instruction) -> Result<Self> {
        let all = mask(i.width);
        match i.op {
            Op::Alu(k, _, x, y) => {
                // A register XORed with itself yields zero independently of its entry bits.
                if !(k == Xor && x == y) {
                    self.read(
                        x,
                        match k {
                            Movzx8 => 255,
                            Movzx16 => 65535,
                            _ => all,
                        },
                    )?;
                    self.read(y, all)?;
                }
                if p == Profile::X86 {
                    match k {
                        Mov | Movzx8 | Movzx16 => (),
                        Shl | Shr if y == Arg::Imm(0) => (),
                        Mul => self.flags = false, // ZF undefined. No claim for subsequent flag consumers.
                        _ => self.flags = true,
                    }
                }
            }
            Op::Field(d, a, src, dst, len, keep) => {
                self.read(a, mask(len) << src)?;
                if keep {
                    self.read(Arg::Reg(d), all & !(mask(len) << dst))?
                }
            }
            Op::Compare(a, b, _) | Op::Branch(_, a, b, _) => {
                self.read(a, all)?;
                self.read(b, all)?;
                if matches!(i.op, Op::Compare(..)) {
                    self.flags = true
                }
            }
            Op::Set(..) | Op::Flags(..) => need(self.flags, "undefined", "read of unknown flags")?,
            Op::Jump(_) => (),
        }
        if let Some(d) = i.op.dest() {
            self.bits[d as usize] |= if i.width == 8 { 255 } else { u64::MAX }
        }
        Ok(self)
    }
}
pub(crate) struct Program<'a> {
    pub ops: &'a [Instruction],
    pub p: Profile,
    pub jumps: Vec<usize>,
    pub clobbers: Vec<u8>,
    pub flags: bool,
}
impl<'a> Program<'a> {
    pub fn build(p: Profile, ops: &'a [Instruction], end: usize) -> Result<Self> {
        let n = ops.len();
        let mut jumps = vec![n; n];
        let mut entry = Known {
            bits: [0; 32],
            flags: false,
        };
        entry.bits[p.input() as usize] = u64::MAX;
        if let Some(r) = p.zero() {
            entry.bits[r as usize] = u64::MAX
        }
        let mut incoming = vec![None; n + 1];
        incoming[0] = Some(entry);
        let mut clobbers = BTreeSet::new();
        let mut flags = false;
        for (ix, i) in ops.iter().enumerate() {
            if let Some(d) = i.op.dest()
                && Some(d) != p.zero()
            {
                if !p.scratch(d) && !p.outputs().contains(&d) {
                    return Err(
                        Issue::reject("clobber", format!("protected register {d}")).at(i.pc)
                    );
                }
                clobbers.insert(d);
            }
            flags |= matches!(i.op, Op::Compare(..))
                || (p == Profile::X86
                    && matches!(
                        i.op,
                        Op::Alu(Add | Sub | And | Or | Xor | Mul | Shl | Shr, ..)
                    )
                    && !matches!(i.op, Op::Alu(Shl | Shr, _, _, Arg::Imm(0))));
            if let Some(t) = i.op.target() {
                if t <= i.pc {
                    return Err(Issue::reject("destination", "not strictly forward").at(i.pc));
                }
                jumps[ix] = if t == end {
                    n
                } else {
                    ops.binary_search_by_key(&t, |x| x.pc).map_err(|_| {
                        Issue::reject("destination", format!("not a boundary {t}")).at(i.pc)
                    })?
                };
            }
            if let Some(s) = incoming[ix] {
                let out = s.transfer(p, i).map_err(|e| e.at(i.pc))?;
                if i.op.target().is_some() {
                    out.merge(&mut incoming[jumps[ix]])
                }
                if !matches!(i.op, Op::Jump(_)) {
                    out.merge(&mut incoming[ix + 1])
                }
            }
        }
        let exit = incoming[n].ok_or_else(|| Issue::reject("termination", "no reachable end"))?;
        for r in p.outputs() {
            exit.read(Arg::Reg(r), u64::MAX).map_err(|e| e.at(end))?
        }
        Ok(Self {
            ops,
            p,
            jumps,
            clobbers: clobbers.into_iter().collect(),
            flags,
        })
    }
    pub fn symbolic(&self, k: u16, path: &mut Vec<(usize, Edge)>) -> [u64; 3] {
        symbolic::run(self, k, path)
    }
    pub fn loaded(&self, k: u16, path: &mut Vec<(usize, Edge)>) -> [u64; 3] {
        loaded::run(self, k, path)
    }
}
