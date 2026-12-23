//! Register-resident straight-line UM16. Every participating value denotes
//! its low 16 bits. Normalize only where high bits could affect an observation.
use crate::{
    isa::{Inst::*, Stream},
    replay::Row,
};
use std::collections::BTreeMap;

pub(super) fn select(rows: &[Row]) -> Option<Stream> {
    let (&[18, a, b, c], body) = rows.split_last()? else {
        return None;
    };
    // A pure single block only. Keep original PCs for the generated map.
    let mut after = vec![0u16; body.len()];
    let mut live = (1 << a) | (1 << b) | (1 << c);
    for (pc, &[op, d, x, y]) in body.iter().enumerate().rev() {
        let inputs = match op {
            1 => 0,
            2 | 10 | 11 => 1 << x,
            3..=9 | 12 | 13 => (1 << x) | (1 << y),
            _ => return None,
        };
        after[pc] = live;
        if live & (1 << d) != 0 {
            live = (live & !(1 << d)) | inputs;
        }
    }

    // RDI and, if needed, ESI are immutable. Never allocate into the three
    // output registers, so arbitrary return permutations need no cycle repair.
    let mut regs = [6u8; 16];
    regs[0] = 7;
    let mut wide = [false; 16];
    let mut ops = Vec::new();
    if live & !1 != 0 {
        ops.push(Mov(6, 0));
    }
    let mut owners = vec![64; ops.len()];
    let mut labels = BTreeMap::new();
    for (pc, &[op, dst, b, c]) in body.iter().enumerate() {
        if after[pc] & (1 << dst) == 0 {
            continue;
        }
        let dst = dst as usize;
        if op == 2 || matches!(op, 10 | 11) && c == 0 {
            regs[dst] = regs[b as usize];
            continue;
        }
        // Literal and shift fields are not cell indices.
        let x = if op == 1 { 0 } else { regs[b as usize] };
        let y = if matches!(op, 1 | 10 | 11) {
            0
        } else {
            regs[c as usize]
        };
        let retained = after[pc] & !(1 << dst);
        let free = |r: &u8| {
            (8..=11).contains(r)
                && !regs
                    .iter()
                    .enumerate()
                    .any(|(i, v)| retained & (1 << i) != 0 && v == r)
        };
        // Reuse a dying LHS. A distinct RHS must survive the initial copy
        // except for comparisons, which consume both operands before writing.
        let compare = matches!(op, 5 | 6 | 13);
        let d = if free(&x) {
            x
        } else {
            (8..=11).find(|r| (compare || *r != y) && free(r))?
        };
        labels.insert(pc, ops.len());
        let dirty = if op == 1 {
            ops.push(Mov(d, u16::from_le_bytes([b, c]).into()));
            false
        } else if compare {
            for r in [x, y] {
                if wide[r as usize] {
                    ops.push(Word(r, r));
                    wide[r as usize] = false;
                }
            }
            let cc = match op {
                5 => 6,
                6 => 4,
                _ => 2,
            };
            ops.extend([Rr("cmp", 32, x, y), Set(cc, d), Zx(d, d)]);
            false
        } else {
            if op == 10 && wide[x as usize] {
                ops.push(Word(d, x));
            } else if d != x {
                ops.push(Rr("mov", 32, d, x));
            }
            match op {
                10 | 11 => ops.push(Shift(op == 11, 32, d, c)),
                _ => {
                    let name = match op {
                        3 => "add",
                        4 => "sub",
                        7 => "and",
                        8 => "xor",
                        9 => "or",
                        12 => "imul",
                        _ => return None,
                    };
                    ops.push(Rr(name, 32, d, y));
                }
            }
            // Arithmetic modulo 2^32 is congruent modulo 2^16. Bitwise
            // operations and left shift also preserve the low-word invariant.
            match op {
                10 => false,
                7 => wide[x as usize] && wide[y as usize],
                8 | 9 => wide[x as usize] || wide[y as usize],
                _ => true,
            }
        };
        wide[d as usize] = dirty;
        regs[dst] = d;
        owners.resize(ops.len(), pc as u8);
    }

    labels.insert(body.len(), ops.len());
    for (d, cell) in [(0, a), (2, b), (1, c)] {
        let r = regs[cell as usize];
        ops.push(if wide[r as usize] {
            Word(d, r)
        } else {
            Rr("mov", 32, d, r)
        });
    }
    owners.resize(ops.len(), body.len() as u8);
    labels.insert(64, ops.len());
    Some(Stream {
        ops,
        owners,
        labels,
    })
}
