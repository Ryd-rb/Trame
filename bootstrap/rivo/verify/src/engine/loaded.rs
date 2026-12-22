//! Machine stepper. Fetch by decoded byte boundary and compute flags at the write.
use super::*;
fn flag(c: Cond, cf: bool, zf: bool) -> bool {
    match c {
        Cond::Eq => zf,
        Cond::Ne => !zf,
        Cond::Above => !cf && !zf,
        Cond::AtMost => cf || zf,
        Cond::Below => cf,
        Cond::AtLeast => !cf,
    }
}
pub(super) fn run(m: &Program, k: u16, path: &mut Vec<(usize, Edge)>) -> [u64; 3] {
    let mut regs = [0x9e37_79b9_7f4a_7c15u64; 32];
    regs[m.p.input() as usize] = u64::from(k);
    if let Some(r) = m.p.zero() {
        regs[r as usize] = 0
    }
    let (mut cf, mut zf) = (false, false);
    let mut index = 0;
    path.clear();
    while let Some(i) = m.ops.get(index) {
        let w = i.width;
        let bits = mask(w);
        let get = |a: Arg| match a {
            Arg::Imm(v) => v & bits,
            Arg::Reg(r) => regs[r as usize] & bits,
            Arg::Left(r, s) => (regs[r as usize] << s) & bits,
            Arg::Right(r, s) => (regs[r as usize] & bits) >> s,
        };
        let mut next = index + 1;
        let mut edge = if next == m.ops.len() {
            Edge::End
        } else {
            Edge::Next
        };
        let mut decision = None;
        let mut result = 0;
        match i.op {
            Op::Alu(kind, _, x, y) => {
                let a = get(x);
                let b = get(y);
                let shift = b & u64::from(w - 1);
                result = match kind {
                    Mov => a,
                    Movzx8 => a & 255,
                    Movzx16 => a & 65535,
                    Add => a.wrapping_add(b),
                    Sub => a.wrapping_sub(b),
                    Mul => a.wrapping_mul(b),
                    And => a & b,
                    Or => a | b,
                    Xor => a ^ b,
                    Lt => u64::from(a < b),
                    Shl => a << shift,
                    Shr => a >> shift,
                } & bits;
                if m.p == Profile::X86
                    && !matches!(kind, Mov | Movzx8 | Movzx16 | Mul)
                    && !(matches!(kind, Shl | Shr) && shift == 0)
                {
                    cf = match kind {
                        Add => result < a,
                        Sub => a < b,
                        Shl => (a >> (u64::from(w) - shift)) & 1 != 0,
                        Shr => (a >> (shift - 1)) & 1 != 0,
                        _ => false,
                    };
                    zf = result == 0
                }
            }
            Op::Set(d, c) => {
                result = u64::from(flag(c, cf, zf));
                if w == 8 {
                    result |= regs[d as usize] & !255
                }
            }
            Op::Field(d, a, src, dst, len, keep) => {
                result = ((get(a) >> src) & mask(len)) << dst;
                if keep {
                    result |= get(Arg::Reg(d)) & !(mask(len) << dst)
                }
            }
            Op::Compare(x, y, test) => {
                let a = get(x);
                let b = get(y);
                cf = !test && a < b;
                zf = if test { a & b == 0 } else { a == b };
            }
            Op::Flags(c, _) => decision = Some(flag(c, cf, zf)),
            Op::Branch(c, x, y, _) => decision = Some(flag(c, get(x) < get(y), get(x) == get(y))),
            Op::Jump(_) => {
                next = m.jumps[index];
                edge = Edge::Jump
            }
        }
        if let Some(d) = i.op.dest()
            && Some(d) != m.p.zero()
        {
            regs[d as usize] = result
        }
        if let Some(taken) = decision {
            edge = if taken {
                next = m.jumps[index];
                Edge::Taken
            } else {
                Edge::Fallthrough
            }
        }
        path.push((i.pc, edge));
        index = next
    }
    m.p.outputs().map(|r| regs[r as usize])
}
