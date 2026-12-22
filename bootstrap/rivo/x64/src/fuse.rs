//! Symbolic straight-line arms of a single unsigned guard. The fallback covers
//! all other graphs. No program identities or output byte strings are inputs.
use crate::{
    isa::{
        Inst::{self, *},
        Stream,
    },
    replay::Row,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
enum Expr {
    K,
    Num(u16),
    Le(u16),
    Minus(u16),
}
use Expr::*;
type State = [Expr; 16];
fn assign(r: &mut State, [op, a, b, c]: Row) -> Option<()> {
    r[a as usize] = match op {
        1 => Num(u16::from_le_bytes([b, c])),
        2 => r[b as usize],
        5 => match (r[b as usize], r[c as usize]) {
            (K, Num(n)) => Le(n),
            _ => return None,
        },
        4 => match (r[b as usize], r[c as usize]) {
            (Num(n), K) => Minus(n),
            _ => return None,
        },
        _ => return None,
    };
    Some(())
}
fn arm(mut r: State, rows: &[Row], upper: u16, reverse: bool) -> Option<Vec<Inst>> {
    let (&[18, a, b, c], body) = rows.split_last()? else {
        return None;
    };
    for &row in body {
        assign(&mut r, row)?
    }
    let mut ops = vec![];
    let outputs = [(0, a), (2, b), (1, c)];
    // Schedule arithmetic first, then copies, then constants. All reads
    // are from the immutable input or literals, so no return cycle exists.
    for priority in 0..3 {
        for (d, s) in outputs {
            match r[s as usize] {
                Minus(n) if n < upper => return None,
                Minus(n) if priority == 0 => ops.extend([Mov(d, n.into()), Rr("sub", 32, d, 7)]),
                K if priority == 1 => ops.push(if reverse {
                    ReverseMov(d, 7)
                } else {
                    Rr("mov", 32, d, 7)
                }),
                Num(n) if priority == 2 => ops.push(Mov(d, n.into())),
                Le(_) => return None,
                _ => {}
            }
        }
    }
    Some(ops)
}
pub(super) fn guard(rows: &[Row], reverse: bool) -> Option<Stream> {
    let mut r = [Num(0); 16];
    r[0] = K;
    let branch = rows.iter().position(|row| row[0] == 16)?;
    for &row in &rows[..branch] {
        assign(&mut r, row)?
    }
    let [_, cell, fail, _] = rows[branch];
    let Le(bound) = r[cell as usize] else {
        return None;
    };
    let other = fail as usize;
    let yes = arm(r, &rows[branch + 1..other], bound, reverse)?;
    let no = arm(r, &rows[other..], u16::MAX, reverse)?;
    let split = 3 + yes.len();
    let end = split + no.len();
    let mut ops = vec![Imm("cmp", 7, bound.into()), Jump(Some(7), split, true)];
    ops.extend(yes);
    ops.push(Jump(None, end, true));
    ops.extend(no);
    let mut owners = vec![branch as u8; 2];
    owners.resize(split, (other - 1) as u8);
    owners.resize(end, (rows.len() - 1) as u8);
    let labels = BTreeMap::from([
        (branch, 0),
        (other - 1, 2),
        (rows.len() - 1, split),
        (64, end),
    ]);
    Some(Stream {
        ops,
        owners,
        labels,
    })
}
