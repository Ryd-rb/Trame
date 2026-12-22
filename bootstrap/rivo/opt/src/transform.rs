//! All rows originate in a validated VM image. Control operands are absolute PCs.
use crate::{Fault, Result, machine::Rules};
use trame_vm::Program;

pub type Row = [u8; 4];
pub type Code = Vec<Row>;

pub fn image(rows: &[Row]) -> Result<Program> {
    if !(1..=64).contains(&rows.len()) {
        return Err(Fault::bad("rows", "need 1..64"));
    }
    let mut b = b"UM16\x01\0".to_vec();
    b.extend_from_slice(&(rows.len() as u16).to_le_bytes());
    b.extend_from_slice(rows.as_flattened());
    Ok(Program::from_image(&b)?)
}

pub fn text(rows: &[Row]) -> Result<Vec<u8>> {
    let code = image(rows)?.instructions().to_vec();
    Ok(trame_wire::compact::to_vec(&trame_wire::Program {
        format: "um.program/1".into(),
        profile: "UM16".into(),
        code,
    })?)
}

pub fn rows(image: &[u8]) -> Code {
    image[8..].as_chunks::<4>().0.to_vec()
}

fn inputs(op: u8) -> std::ops::Range<usize> {
    match op {
        1 | 17 => 0..0,
        2 | 10 | 11 => 2..3,
        16 => 1..2,
        18 => 1..4,
        _ => 2..4,
    }
}
fn rw(row: Row) -> (u16, u16) {
    let reads = inputs(row[0]).fold(0, |mask, i| mask | (1 << row[i]));
    let writes = if row[0] < 16 { 1 << row[1] } else { 0 };
    (reads, writes)
}
fn successors(pc: usize, [op, _, b, _]: Row) -> [Option<usize>; 2] {
    [
        (!matches!(op, 17 | 18)).then_some(pc + 1),
        matches!(op, 16 | 17).then_some(b as usize),
    ]
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fact {
    Const(u16),
    Def(usize),
    Join(usize, usize),
}
impl Fact {
    fn number(self) -> Option<u16> {
        if let Self::Const(n) = self {
            Some(n)
        } else {
            None
        }
    }
}
type Env = [Fact; 16];
fn literal(d: u8, n: u16) -> Row {
    let [lo, hi] = n.to_le_bytes();
    [1, d, lo, hi]
}

/// One pass in topological order. A value number survives a join only if
/// every predecessor agrees. A source may be overwritten after all its reads.
fn propagate(code: &[Row], rules: &mut Rules) -> Result<Code> {
    let mut incoming: Vec<Option<Env>> = vec![None; code.len()];
    let mut initial = [Fact::Const(0); 16];
    initial[0] = Fact::Def(0);
    incoming[0] = Some(initial);
    let mut out = code.to_vec();
    for (pc, row) in out.iter_mut().enumerate() {
        let Some(mut env) = incoming[pc] else {
            continue;
        };
        let [op, d, _, _] = *row;
        for i in inputs(op) {
            let val = env[row[i] as usize];
            row[i] = env.iter().position(|v| *v == val).expect("current operand") as u8;
        }
        let [_, _, b, c] = *row;
        if op < 16 {
            if op >= 3 {
                let x = env[b as usize];
                let shift = matches!(op, 10 | 11);
                let y = if shift {
                    Fact::Const(c.into())
                } else {
                    env[c as usize]
                };
                let (kind, n) = rules.reduce(op, x.number(), y.number(), !shift && x == y)?;
                *row = match kind {
                    0 => *row,
                    1 => literal(d, n),
                    2 => [2, d, b, 0],
                    3 if !shift => [2, d, c, 0],
                    4 => [11, d, b, 1],
                    _ => return Err(Fault::unknown("ums.rule", pc.to_string())),
                };
            }
            let [tag, _, a, z] = *row;
            let value = match tag {
                1 => Fact::Const(u16::from_le_bytes([a, z])),
                2 => env[a as usize],
                _ => Fact::Def(pc + 1),
            };
            if let Some(reg) = env.iter().position(|v| *v == value) {
                *row = [2, d, reg as u8, 0];
            }
            env[d as usize] = value;
        }
        for next in successors(pc, *row).into_iter().flatten() {
            if let Some(prev) = &mut incoming[next] {
                for i in 0..16 {
                    if prev[i] != env[i] {
                        prev[i] = Fact::Join(next, i)
                    }
                }
            } else {
                incoming[next] = Some(env)
            }
        }
    }
    Ok(out)
}

pub struct Analysis {
    pub before: Vec<u16>,
    pub writes: u16,
    pub swaps: Vec<usize>,
    keep: Vec<bool>,
}

pub fn analyze(code: &[Row], rules: &mut Rules) -> Result<Analysis> {
    let mut before = vec![0; code.len()];
    let mut keep = vec![true; code.len()];
    let mut writes = 0;
    let mut swaps = Vec::new();
    let mut target = vec![false; code.len()];
    for &[op, _, b, _] in code {
        if matches!(op, 16 | 17) {
            target[b as usize] = true
        }
    }
    for pc in (0..code.len()).rev() {
        let row = code[pc];
        let out = successors(pc, row)
            .into_iter()
            .flatten()
            .fold(0, |set, n| set | before[n]);
        let (r, w) = rw(row);
        writes |= w;
        let (nr, nw) = code.get(pc + 1).copied().map(rw).unwrap_or_default();
        let (live, dead, independent) = rules.flow([out, r, w, nr, nw])?;
        before[pc] = live;
        keep[pc] = !(dead || row[0] == 2 && row[1] == row[2]);
        if independent && target.get(pc + 1) == Some(&false) {
            swaps.push(pc)
        }
    }
    swaps.reverse();
    Ok(Analysis {
        before,
        writes,
        swaps,
        keep,
    })
}

pub fn simplify(code: &[Row], rules: &mut Rules) -> Result<Code> {
    let next = propagate(code, rules)?;
    let a = analyze(&next, rules)?;
    let mut map = Vec::new();
    let mut short = Vec::new();
    for (row, keep) in next.into_iter().zip(a.keep) {
        map.push(short.len() as u8);
        if keep {
            short.push(row)
        }
    }
    for row in &mut short {
        if matches!(row[0], 16 | 17) {
            row[2] = map[row[2] as usize]
        }
    }
    image(&short)?;
    Ok(short)
}

/// Pure fork with two terminal straight-line arms. Split definitions by
/// arm, then form b XOR ((a XOR b) AND (is_zero(predicate) - 1)).
pub fn mask(code: &[Row]) -> std::result::Result<Code, &'static str> {
    let pc = code.iter().position(|r| r[0] >= 16).ok_or("no-exit")?;
    let [16, p, t, _] = code[pc] else {
        return Err("no-fork");
    };
    let t = t as usize;
    let used = code.iter().fold(1, |u, &row| {
        let (r, w) = rw(row);
        u | r | w
    });
    let mut pool = (1..16u8).filter(|i| used & (1u16 << i) == 0);
    let mut fresh = || pool.next().ok_or("register-pressure");
    let mut out = code[..pc].to_vec();
    let m = fresh()?;
    let z = fresh()?;
    out.extend([[6, m, p, z], [1, z, 1, 0], [4, m, m, z]]);
    let mut arm = |slice: &[Row]| {
        let Some((&[18, a, b, c], body)) = slice.split_last() else {
            return Err("nonterminal-arm");
        };
        let mut names: [u8; 16] = std::array::from_fn(|i| i as u8);
        for &row in body {
            if row[0] >= 16 {
                return Err("nested-control");
            }
            let mut r = row;
            for i in inputs(row[0]) {
                r[i] = names[r[i] as usize]
            }
            let d = &mut names[row[1] as usize];
            if *d == row[1] {
                *d = fresh()?
            }
            r[1] = *d;
            out.push(r)
        }
        Ok([a, b, c].map(|n| names[n as usize]))
    };
    let yes = arm(&code[pc + 1..t])?;
    let no = arm(&code[t..])?;
    let mut ret = [18, 0, 0, 0];
    for (i, (a, b)) in yes.into_iter().zip(no).enumerate() {
        if a == b {
            ret[i + 1] = a;
            continue;
        }
        let d = fresh()?;
        out.extend([[8, d, a, b], [7, d, d, m], [8, d, d, b]]);
        ret[i + 1] = d;
    }
    out.push(ret);
    if out.len() > 64 {
        return Err("row-limit");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn five_alias_partitions_and_every_destination() {
        let mut rules = Rules::load().unwrap();
        for op in [3, 4, 5, 6, 7, 8, 9, 12, 13] {
            for [d, b, c] in [[0, 0, 0], [0, 0, 1], [1, 0, 1], [1, 0, 0], [2, 0, 1]] {
                let code = [[1, 1, 255, 255], [op, d, b, c], [18, d, 0, 1]];
                let a = image(&code).unwrap();
                let b = image(&simplify(&code, &mut rules).unwrap()).unwrap();
                crate::replay::screen(&a, &b).unwrap();
            }
        }
        for d in 0..16 {
            let code = [[10, d, 0, 15], [11, d, d, 15], [18, d, d, d]];
            let a = image(&code).unwrap();
            let b = image(&simplify(&code, &mut rules).unwrap()).unwrap();
            crate::replay::screen(&a, &b).unwrap();
        }
    }

    #[test]
    fn join_forgets_arm_local_constants() {
        let code = [
            [16, 0, 3, 0],
            [1, 1, 7, 0],
            [17, 0, 4, 0],
            [1, 1, 9, 0],
            [3, 2, 1, 0],
            [18, 2, 1, 0],
        ];
        let p = image(&code).unwrap();
        let q = image(&simplify(&code, &mut Rules::load().unwrap()).unwrap()).unwrap();
        crate::replay::screen(&p, &q).unwrap();
        assert_eq!(q.run(0).result, [9, 9, 0]);
        assert_eq!(q.run(1).result, [8, 7, 1]);
    }
    #[test]
    fn swapping_respects_edges_and_all_three_hazards() {
        let mut rules = Rules::load().unwrap();
        for row in [[2, 4, 1, 0], [1, 2, 1, 0], [1, 1, 0, 0]] {
            assert!(
                analyze(&[[2, 1, 2, 0], row, [18, 1, 2, 4]], &mut rules)
                    .unwrap()
                    .swaps
                    .is_empty()
            );
        }
        assert!(
            analyze(
                &[[16, 0, 2, 0], [1, 1, 0, 0], [1, 2, 1, 0], [18, 1, 2, 3]],
                &mut rules
            )
            .unwrap()
            .swaps
            .is_empty()
        );
    }
    #[test]
    fn no_spill_when_all_cells_are_used() {
        let mut code = vec![[16, 0, 17, 0]];
        for r in 1..16 {
            code.push([1, r, r, 0])
        }
        code.extend([[18, 1, 2, 3], [18, 4, 5, 6]]);
        assert_eq!(mask(&code), Err("register-pressure"));
    }
}
