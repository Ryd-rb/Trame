//! Independent, effect-free UM16 replay inside the evaluator boundary.
//! No builder, encoder, VM or checker code is linked into this implementation.
use super::{INPUTS, MAX_TICKS, Refusal, read_word};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EdgeCount {
    pub pc: u8,
    pub tag: u8,
    pub to: u8,
    pub count: u32,
    pub first: u16,
}

/// The protected host obtains these values from each eligible checker ledger.
/// A complete run has a first witness for every nonterminal edge.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ledger {
    pub paths: u32,
    pub max_ticks: u8,
    pub edges: Vec<EdgeCount>,
}

fn program(bytes: &[u8], n: u8) -> Result<&[[u8; 4]], Refusal> {
    let n = usize::from(n);
    if !(1..=MAX_TICKS).contains(&n)
        || bytes.len() != 8 + 4 * n
        || &bytes[..6] != b"UM16\x01\x00"
        || usize::from(read_word(bytes, 6)) != n
    {
        return Err(Refusal::Binary);
    }
    let code = bytes[8..].as_chunks::<4>().0;
    for (pc, &[op, a, b, c]) in code.iter().enumerate() {
        let next = pc + 1 < n;
        let target = usize::from(u16::from_le_bytes([b, c]));
        let forward = pc < target && target < n;
        let valid = match op {
            0x01 => next,
            0x02 => next && b < 16 && c == 0,
            0x03..=0x0d => next && b < 16 && c < 16,
            0x10 => next && forward,
            0x11 => a == 0 && forward,
            0x12 => b < 16 && c < 16,
            _ => false,
        };
        if a >= 16 || !valid {
            return Err(Refusal::Binary);
        }
    }
    Ok(code)
}

struct Counts {
    edges: [[Option<EdgeCount>; 4]; MAX_TICKS],
    paths: Vec<u64>,
    max_ticks: u8,
}

impl Counts {
    fn observe(
        &mut self,
        code: &[[u8; 4]],
        input: u16,
        header: &[u8],
        steps: &[[u8; 2]],
    ) -> Result<(), Refusal> {
        let mut regs = [0u16; 16];
        regs[0] = input;
        let mut pc = 0u8;
        let mut path = 0u64;
        for (i, &[reported, label]) in steps.iter().enumerate() {
            if reported != pc {
                return Err(Refusal::Transition);
            }
            // All register numbers, shifts, successors and immediates were
            // checked over the complete file, including words after a return.
            let [op, a, b, c] = code[usize::from(pc)];
            let w = u16::from_le_bytes([b, c]);
            let (tag, to) = match op {
                0x12 => {
                    if label != 4
                        || i + 1 != steps.len()
                        || [a, b, c].map(|r| regs[usize::from(r)])
                            != [
                                read_word(header, 2),
                                read_word(header, 4),
                                read_word(header, 6),
                            ]
                    {
                        return Err(Refusal::Transition);
                    }
                    self.max_ticks = self.max_ticks.max(header[8]);
                    self.paths.push(path);
                    return Ok(());
                }
                0x10 if regs[usize::from(a)] == 0 => {
                    // Identical prefixes arrive at the same PC. The first
                    // differing tag must be a conditional, and its bit can
                    // never be revisited on a forward-only path. This key is
                    // injective even for a branch to its fallthrough.
                    path |= 1u64 << pc;
                    (1, b)
                }
                0x10 => (2, pc + 1),
                0x11 => (3, b),
                _ => {
                    let value = if op == 1 {
                        w
                    } else {
                        let x = regs[usize::from(b)];
                        let y = regs[usize::from(c)];
                        match op {
                            0x02 => x,
                            0x03 => x.wrapping_add(y),
                            0x04 => x.wrapping_sub(y),
                            0x05 => u16::from(x <= y),
                            0x06 => u16::from(x == y),
                            0x07 => x & y,
                            0x08 => x ^ y,
                            0x09 => x | y,
                            0x0a => x >> c,
                            0x0b => x << c,
                            0x0c => x.wrapping_mul(y),
                            0x0d => u16::from(x < y),
                            _ => return Err(Refusal::Binary),
                        }
                    };
                    regs[usize::from(a)] = value;
                    (0, pc + 1)
                }
            };
            if label != tag {
                return Err(Refusal::Transition);
            }
            let edge = self.edges[usize::from(pc)][usize::from(tag)].get_or_insert(EdgeCount {
                pc,
                tag,
                to,
                count: 0,
                first: input,
            });
            edge.count += 1;
            pc = to;
        }
        Err(Refusal::Transition)
    }
}

/// Called after observations has checked the complete ordered domain, all
/// role grants, every PC and both branch outcomes, and byte equality of the
/// five streams. One transition pass then checks all five identity stages.
pub(super) fn check(
    binary: &[u8],
    n: u8,
    mut stream: &[u8],
    ledgers: [&Ledger; 5],
) -> Result<(), Refusal> {
    let code = program(binary, n)?;
    let mut counts = Counts {
        edges: [[None; 4]; MAX_TICKS],
        paths: Vec::new(),
        max_ticks: 0,
    };
    counts
        .paths
        .try_reserve_exact(INPUTS)
        .map_err(|_| Refusal::Resource)?;
    for input in 0..=u16::MAX {
        let (header, tail) = stream.split_at_checked(9).ok_or(Refusal::Domain)?;
        let (steps, remaining) = tail
            .split_at_checked(usize::from(header[8]) * 2)
            .ok_or(Refusal::Domain)?;
        counts.observe(code, input, header, steps.as_chunks::<2>().0)?;
        stream = remaining;
    }
    counts.paths.sort_unstable();
    counts.paths.dedup();
    for ledger in ledgers {
        if ledger.max_ticks != counts.max_ticks
            || ledger.paths as usize != counts.paths.len()
            || !counts.edges.iter().flatten().flatten().eq(&ledger.edges)
        {
            return Err(Refusal::Ledger);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(ops: &[[u8; 4]]) -> Vec<u8> {
        let mut bytes = b"UM16\x01\x00".to_vec();
        bytes.extend((ops.len() as u16).to_le_bytes());
        bytes.extend(ops.as_flattened());
        bytes
    }

    fn counts() -> Counts {
        Counts {
            edges: [[None; 4]; MAX_TICKS],
            paths: Vec::new(),
            max_ticks: 0,
        }
    }

    #[test]
    fn reject_invalid_fields_in_every_word_even_beyond_a_return() {
        let ret = [0x12, 0, 1, 2];
        for bad in [
            [0, 0, 0, 0],
            [14, 0, 0, 0],
            [15, 0, 0, 0],
            [0xff, 0, 0, 0],
            [1, 16, 0, 0],
            [2, 1, 16, 0],
            [2, 0, 0, 1],
            [9, 0, 0, 16],
            [10, 0, 0, 16],
            [11, 0, 16, 0],
            [0x10, 0, 1, 0],
            [0x10, 0, 3, 0],
            [0x11, 1, 2, 0],
            [0x11, 0, 0, 1],
            [0x12, 1, 0, 16],
        ] {
            assert_eq!(
                program(&encode(&[ret, bad, ret]), 3),
                Err(Refusal::Binary),
                "{bad:?}"
            );
        }
        let bytes = encode(&[ret]);
        for i in 0..bytes.len() {
            assert!(program(&bytes[..i], 1).is_err());
        }
        assert!(program(&encode(&[ret; 65]), 65).is_err());
        assert!(program(&encode(&[]), 0).is_err());
        assert!(program(&encode(&[[1, 0, 0, 0]]), 1).is_err());
    }

    #[test]
    fn every_arithmetic_word_reads_the_old_destination_before_assignment() {
        for op in 1..=13 {
            let ins = match op {
                1 => [1, 0, 0xcd, 0xab],
                2 => [2, 0, 1, 0],
                _ => [op, 0, 0, 1],
            };
            let bytes = encode(&[[1, 1, 0xfe, 0xff], ins, [0x11, 0, 3, 0], [0x12, 0, 1, 2]]);
            let code = program(&bytes, 4).unwrap();
            let mut observed = counts();
            for n in 0..=u16::MAX {
                let (x, y) = (u32::from(n), 65534u32);
                let answer = match op {
                    1 => 0xabcd,
                    2 => y,
                    3 => x + y,
                    4 => 65536 + x - y,
                    5 => u32::from(x <= y),
                    6 => u32::from(x == y),
                    7 => x & y,
                    8 => x ^ y,
                    9 => x | y,
                    10 => x / 2,
                    11 => x * 2,
                    12 => x * y,
                    13 => u32::from(x < y),
                    _ => unreachable!(),
                } as u16;
                let [lo, hi] = answer.to_le_bytes();
                let header = [0, 0, lo, hi, 0xfe, 0xff, 0, 0, 4];
                observed
                    .observe(code, n, &header, &[[0, 0], [1, 0], [2, 3], [3, 4]])
                    .unwrap();
            }
            assert_eq!(observed.max_ticks, 4);
            assert_eq!(
                observed.edges[2][3],
                Some(EdgeCount {
                    pc: 2,
                    tag: 3,
                    to: 3,
                    count: 65536,
                    first: 0
                })
            );
        }
    }

    #[test]
    fn last_possible_branch_to_fallthrough_still_distinguishes_paths() {
        let mut ops = [[2, 15, 15, 0]; 64];
        ops[62] = [0x10, 0, 63, 0];
        ops[63] = [0x12, 0, 1, 2];
        let bytes = encode(&ops);
        let code = program(&bytes, 64).unwrap();
        let mut steps = std::array::from_fn::<_, 64, _>(|pc| [pc as u8, 0]);
        steps[63][1] = 4;
        let mut obs = counts();
        for n in 0..=1 {
            steps[62][1] = n + 1;
            let header = [n, 0, n, 0, 0, 0, 0, 0, 64];
            obs.observe(code, u16::from(n), &header, &steps).unwrap();
        }
        assert_eq!(obs.paths, [1 << 62, 0]);
        assert_eq!(obs.max_ticks, 64);
    }
}
