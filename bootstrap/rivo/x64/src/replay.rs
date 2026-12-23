//! Finite development replay. No native execution, process loader or proof authority.
use crate::isa::Inst::{self, *};
use trame_compact::{Value, value};

pub(crate) type Row = [u8; 4];
type Witness = Vec<[Option<u16>; 2]>;
type Triple = [u64; 3];
#[derive(Clone, Debug)]
pub(crate) struct Cut {
    pub lo: u16,
    pub hi: u16,
    pub ticks: u8,
    pub steps: usize,
}
#[derive(Debug)]
pub(crate) struct Runs {
    pub cuts: Vec<Cut>,
    pub first: [Witness; 5],
}

#[derive(Default)]
struct Path {
    bits: u64,
    n: usize,
}
fn mark(hits: &mut [[Option<u16>; 2]], pc: usize, edge: usize, k: u16) {
    hits[pc][edge].get_or_insert(k);
}
fn portable(
    rows: &[Row],
    k: u16,
    hits: &mut [[Option<u16>; 2]],
    mut visit: impl FnMut(usize, u8),
) -> (Triple, Path) {
    let mut regs = [0u16; 16];
    regs[0] = k;
    let mut pc = 0;
    let mut path = Path::default();
    loop {
        let [op, a, b, c] = rows[pc];
        let dest = a as usize;
        let literal = u16::from_le_bytes([b, c]);
        let x = regs[(b & 15) as usize];
        let y = regs[(c & 15) as usize];
        let mut next = pc + 1;
        let mut tag = 0;
        path.n += 1;
        match op {
            16 => {
                if regs[dest] == 0 {
                    tag = 1;
                    next = literal as usize;
                    path.bits |= 1 << pc
                } else {
                    tag = 2
                }
            }
            17 => {
                tag = 3;
                next = literal as usize
            }
            18 => tag = 4,
            _ => {
                regs[dest] = match op {
                    1 => literal,
                    2 => x,
                    3 => x.wrapping_add(y),
                    4 => x.wrapping_sub(y),
                    5 => (x <= y) as u16,
                    6 => (x == y) as u16,
                    7 => x & y,
                    8 => x ^ y,
                    9 => x | y,
                    10 => x >> c,
                    11 => x << c,
                    12 => x.wrapping_mul(y),
                    13 => (x < y) as u16,
                    _ => unreachable!("validated UM16"),
                }
            }
        }
        mark(hits, pc, usize::from(tag == 1), k);
        visit(pc, tag);
        if tag == 4 {
            return ([regs[dest].into(), x.into(), y.into()], path);
        }
        pc = next;
    }
}

fn native(
    ops: &[Inst],
    k: u16,
    hits: &mut [[Option<u16>; 2]],
    mut visit: impl FnMut(usize, &str),
) -> Result<(Triple, Path), String> {
    let initial =
        std::array::from_fn::<_, 16, _>(|i| 0xa5a5_5555_dead_beef_u64.rotate_right(i as u32));
    let mut r = initial;
    r[7] = k.into();
    let mut pc = 0;
    let mut path = Path::default();
    let mut decision = 0;
    let mut flags = (false, false);
    while pc < ops.len() {
        let mut next = pc + 1;
        let mut edge = "next";
        let condition = |c| match c {
            2 => flags.0,
            4 => flags.1,
            6 => flags.0 || flags.1,
            7 => !flags.0 && !flags.1,
            _ => unreachable!(),
        };
        let narrow = |v: u64, w| if w == 32 { v as u32 as u64 } else { v };
        match ops[pc] {
            Mov(d, v) => r[d as usize] = v.into(),
            ReverseMov(d, s) => r[d as usize] = narrow(r[s as usize], 32),
            Rr(op, w, d, s) => {
                let x = narrow(r[d as usize], w);
                let y = narrow(r[s as usize], w);
                match op {
                    "cmp" => flags = (x < y, x == y),
                    "test" => flags = (false, x & y == 0),
                    _ => {
                        r[d as usize] = narrow(
                            match op {
                                "mov" => y,
                                "add" => x.wrapping_add(y),
                                "sub" => x.wrapping_sub(y),
                                "imul" => x.wrapping_mul(y),
                                "and" => x & y,
                                "or" => x | y,
                                "xor" => x ^ y,
                                _ => unreachable!(),
                            },
                            w,
                        )
                    }
                }
            }
            Imm("cmp", d, v) => {
                let x = r[d as usize] as u32;
                flags = (x < v, x == v)
            }
            Imm("and", d, v) => r[d as usize] &= v as u64,
            Imm(..) => unreachable!(),
            Shift(left, w, d, n) => {
                let x = narrow(r[d as usize], w);
                r[d as usize] = narrow(if left { x << n } else { x >> n }, w);
            }
            Set(c, d) => r[d as usize] = (r[d as usize] & !255) | u64::from(condition(c)),
            Zx(d, s) => r[d as usize] = r[s as usize] & 255,
            Word(d, s) => r[d as usize] = r[s as usize] & 65535,
            Jump(None, t, _) => {
                next = t;
                edge = "jump"
            }
            Jump(Some(c), t, _) => {
                if condition(c) {
                    next = t;
                    edge = "taken";
                    path.bits |= 1 << decision
                } else {
                    edge = "fallthrough"
                }
                decision += 1;
            }
        }
        if next == ops.len() && edge == "next" {
            edge = "end"
        }
        mark(hits, pc, usize::from(edge == "taken"), k);
        visit(pc, edge);
        path.n += 1;
        pc = next;
    }
    for i in [3, 4, 5, 12, 13, 14, 15] {
        if initial[i] != r[i] {
            return Err(format!("clobber {i} input {k}"));
        }
    }
    Ok(([r[0], r[2], r[1]], path))
}

fn empty(n: usize) -> Witness {
    vec![[None; 2]; n]
}
pub(crate) fn compare(
    src: &[Row],
    post: &[Row],
    typed: &[Inst],
    loaded: &[Inst],
) -> Result<Runs, String> {
    let mut cuts: Vec<Cut> = vec![];
    let mut previous = None;
    let mut first = [
        empty(src.len()),
        empty(src.len()),
        empty(post.len()),
        empty(typed.len()),
        empty(loaded.len()),
    ];
    let [a, b, c, d, e] = &mut first;
    for k in 0..=u16::MAX {
        let (expected, source) = portable(src, k, a, |_, _| {});
        let (pre, prepath) = portable(src, k, b, |_, _| {});
        let (optimized, postpath) = portable(post, k, c, |_, _| {});
        let (target, t) = native(typed, k, d, |_, _| {})?;
        let (image, u) = native(loaded, k, e, |_, _| {})?;
        for (stage, got) in [
            ("preopt", pre),
            ("postopt", optimized),
            ("target", target),
            ("binary", image),
        ] {
            if got != expected {
                return Err(format!(
                    "result {k} {stage} return at tick {} exit expected {expected:?} got {got:?}",
                    source.n
                ));
            }
        }
        if source.n != prepath.n || source.bits != prepath.bits || t.n != u.n || t.bits != u.bits {
            return Err(format!("path {k}"));
        }
        // In a fixed acyclic graph the ordered decision bits uniquely determine
        // the complete path, including deterministic jumps and the exit.
        let key = (source.bits, postpath.bits, t.bits);
        if previous == Some(key) {
            cuts.last_mut().unwrap().hi = k
        } else {
            cuts.push(Cut {
                lo: k,
                hi: k,
                ticks: source.n as u8,
                steps: t.n,
            });
            previous = Some(key);
        }
    }
    for (stage, hits) in first.iter().enumerate() {
        for (i, pair) in hits.iter().enumerate() {
            let branch = match stage {
                0 | 1 => src[i][0] == 16,
                2 => post[i][0] == 16,
                3 => matches!(typed[i], Jump(Some(_), ..)),
                _ => matches!(loaded[i], Jump(Some(_), ..)),
            };
            if pair[0].is_none() || (branch && pair[1].is_none()) {
                let stage = ["source", "preopt", "postopt", "target", "binary"][stage];
                return Err(format!(
                    "coverage {stage} pc {i} missing {}",
                    if !branch {
                        "site"
                    } else if pair[0].is_none() {
                        "nonzero/fallthrough"
                    } else {
                        "zero/taken"
                    }
                ));
            }
        }
    }
    Ok(Runs { cuts, first })
}

pub(crate) fn history(rows: &[Row], k: u16) -> Value {
    let mut v = vec![];
    portable(rows, k, &mut empty(rows.len()), |i, tag| {
        v.push(value!([i, tag]))
    });
    Value::Array(v)
}
pub(crate) fn steps(ops: &[Inst], offsets: Option<&[usize]>, k: u16) -> Result<Value, String> {
    let mut v = vec![];
    native(ops, k, &mut empty(ops.len()), |i, edge| {
        let site = offsets.map_or(i, |o| o[i]);
        v.push(value!(["code", site, edge]));
    })?;
    Ok(Value::Array(v))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entire_outputs_are_significant() {
        let ops = [Mov(0, 0x80000000), Mov(2, u32::MAX), Mov(1, 0)];
        let (triple, _) = native(&ops, 0, &mut empty(3), |_, _| {}).unwrap();
        assert_eq!(triple, [0x80000000, 0xffffffff, 0]);
        let src = [[18, 1, 1, 1]];
        let bad = [Mov(0, 1), Shift(true, 64, 0, 48), Mov(2, 0), Mov(1, 0)];
        let err = compare(&src, &src, &bad, &bad).unwrap_err();
        assert!(err.starts_with("result 0 target"));
    }
}
