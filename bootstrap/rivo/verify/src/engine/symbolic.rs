//! Evaluate typed register expressions by IR index. Deferred comparisons retain
//! operands or a widened arithmetic result instead of an architectural flag pair.
use super::*;
#[derive(Clone, Copy)]
enum Predicate {
    Order(u128, u128),
    Arithmetic(u128, bool),
}
impl Predicate {
    fn test(self, c: Cond) -> bool {
        let (equal, below) = match self {
            Self::Order(a, b) => (a == b, a < b),
            Self::Arithmetic(v, carry) => (v == 0, carry),
        };
        match c {
            Cond::Eq => equal,
            Cond::Ne => !equal,
            Cond::Below => below,
            Cond::AtLeast => !below,
            Cond::Above => !(below || equal),
            Cond::AtMost => below || equal,
        }
    }
}
pub(super) fn run(m: &Program, k: u16, path: &mut Vec<(usize, Edge)>) -> [u64; 3] {
    let mut slots = [0u128; 32];
    slots[m.p.input() as usize] = k.into();
    let mut pending = Predicate::Order(0, 0);
    let mut ip = 0;
    path.clear();
    while ip < m.ops.len() {
        let ins = &m.ops[ip];
        let modulus = 1u128 << ins.width;
        let read = |r: u8| slots[r as usize] % modulus;
        let eval = |arg| match arg {
            Arg::Imm(v) => u128::from(v) % modulus,
            Arg::Reg(r) => read(r),
            Arg::Left(r, n) => (read(r) << n) % modulus,
            Arg::Right(r, n) => read(r) >> n,
        };
        let mut fork = None;
        match ins.op {
            Op::Compare(x, y, test) => {
                pending = if test {
                    Predicate::Order(eval(x) & eval(y), 0)
                } else {
                    Predicate::Order(eval(x), eval(y))
                }
            }
            Op::Flags(c, _) => fork = Some(pending.test(c)),
            Op::Branch(c, x, y, _) => fork = Some(Predicate::Order(eval(x), eval(y)).test(c)),
            Op::Jump(_) => (),
            Op::Field(d, x, src, dst, n, keep) => {
                let unit = 1u128 << n;
                let prior = if keep { read(d) } else { 0 };
                let lane = (eval(x) >> src) % unit;
                slots[d as usize] = prior - (((prior >> dst) % unit) << dst) + (lane << dst);
            }
            Op::Set(d, c) => {
                let cell = &mut slots[d as usize];
                *cell = if ins.width == 8 { *cell / 256 * 256 } else { 0 }
                    + u128::from(pending.test(c));
            }
            Op::Alu(kind, d, x, y) => {
                let a = eval(x);
                let b = eval(y);
                let n = b % u128::from(ins.width);
                let value = match kind {
                    Mov => a,
                    Movzx8 => a % 256,
                    Movzx16 => a % 65536,
                    Add => a + b,
                    Sub => a + modulus - b,
                    Mul => a * b,
                    And => a & b,
                    Or => a | b,
                    Xor => a ^ b,
                    Lt => u128::from(a < b),
                    Shl => a << n,
                    Shr => a >> n,
                };
                let reduced = value % modulus;
                if m.p == Profile::X86 {
                    pending = match kind {
                        Mov | Movzx8 | Movzx16 | Mul => pending,
                        Shl | Shr if n == 0 => pending,
                        Sub => Predicate::Order(a, b),
                        Add | Shl => Predicate::Arithmetic(reduced, (value / modulus) & 1 != 0),
                        Shr => Predicate::Arithmetic(reduced, (a >> (n - 1)) & 1 != 0),
                        _ => Predicate::Order(reduced, 0),
                    }
                }
                slots[d as usize] = reduced;
            }
        }
        if let Some(r) = m.p.zero() {
            slots[r as usize] = 0
        }
        let (next, label) = match (ins.op, fork) {
            (Op::Jump(_), _) => (m.jumps[ip], Edge::Jump),
            (_, Some(true)) => (m.jumps[ip], Edge::Taken),
            (_, Some(false)) => (ip + 1, Edge::Fallthrough),
            _ => (
                ip + 1,
                if ip + 1 == m.ops.len() {
                    Edge::End
                } else {
                    Edge::Next
                },
            ),
        };
        path.push((ip, label));
        ip = next
    }
    m.p.outputs().map(|r| slots[r as usize] as u64)
}
