use crate::{Result, fail};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Next {
    Pc(usize),
    Return([usize; 3]),
}

pub struct Program {
    words: Vec<[u8; 4]>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub outputs: [u16; 3],
    pub steps: Vec<(usize, u8)>,
}
impl Program {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 8 || bytes[..6] != [0x55, 0x4d, 0x31, 0x36, 1, 0] {
            return fail("source-encoding", 0, "invalid UM16 header");
        }
        let n = usize::from(u16::from_le_bytes([bytes[6], bytes[7]]));
        if !(1..=64).contains(&n) || bytes.len() != 8 + n * 4 {
            return fail("source-encoding", 0, "invalid UM16 length");
        }
        let words: Vec<[u8; 4]> = bytes[8..].as_chunks::<4>().0.to_vec();
        for (pc, &[op, a, b, c]) in words.iter().enumerate() {
            let target = usize::from(u16::from_le_bytes([b, c]));
            let valid = match op {
                1 => a < 16,
                2 => a < 16 && b < 16 && c == 0,
                3..=9 | 12 | 13 | 18 => a < 16 && b < 16 && c < 16,
                10 | 11 => a < 16 && b < 16 && c < 16,
                16 => a < 16 && target > pc && target < n,
                17 => a == 0 && target > pc && target < n,
                _ => false,
            };
            if !valid || (!matches!(op, 17 | 18) && pc + 1 == n) {
                return fail(
                    "source-encoding",
                    pc,
                    "invalid instruction, field or successor",
                );
            }
        }
        Ok(Self { words })
    }
    // Each decoded instruction has exactly one logical tick. Preserve the
    // decision label even when both successors are the same instruction.
    fn tick(&self, pc: usize, r: &mut [u16; 16]) -> (u8, Next) {
        let [op, a, b, c] = self.words[pc];
        let a = usize::from(a);
        let b = usize::from(b);
        let c = usize::from(c);
        let mut next = pc + 1;
        let mut tag = 0;
        match op {
            1 => r[a] = (b + 256 * c) as u16,
            2 => r[a] = r[b],
            3 => r[a] = r[b].wrapping_add(r[c]),
            4 => r[a] = r[b].wrapping_sub(r[c]),
            5 => r[a] = u16::from(r[b] <= r[c]),
            6 => r[a] = u16::from(r[b] == r[c]),
            7 => r[a] = r[b] & r[c],
            8 => r[a] = r[b] ^ r[c],
            9 => r[a] = r[b] | r[c],
            10 => r[a] = r[b] >> c,
            11 => r[a] = r[b] << c,
            12 => r[a] = r[b].wrapping_mul(r[c]),
            13 => r[a] = u16::from(r[b] < r[c]),
            16 => {
                if r[a] == 0 {
                    next = b + 256 * c;
                    tag = 1;
                } else {
                    tag = 2;
                }
            }
            17 => {
                next = b + 256 * c;
                tag = 3;
            }
            18 => return (4, Next::Return([a, b, c])),
            _ => unreachable!("checked opcode"),
        }
        (tag, Next::Pc(next))
    }
    pub fn run(&self, input: u16) -> Run {
        let mut r = [0u16; 16];
        r[0] = input;
        let mut pc = 0;
        let mut steps = Vec::new();
        loop {
            let (tag, next) = self.tick(pc, &mut r);
            steps.push((pc, tag));
            match next {
                Next::Pc(i) => pc = i,
                Next::Return(regs) => {
                    return Run {
                        outputs: regs.map(|i| r[i]),
                        steps,
                    };
                }
            }
        }
    }

    /// Check one pure UM16 input at every instruction boundary. This is
    /// a stronger relation than final-result equivalence. The caller must
    /// check full coverage, contract, budget and each submitted history.
    pub fn lockstep(&self, other: &Self, input: u16) -> Result<Run> {
        let mut left = [0u16; 16];
        left[0] = input;
        let mut right = left;
        let mut pc = 0;
        let mut steps = Vec::new();
        loop {
            // The common PC is valid by decoding and equality of all prior
            // successors. No post-state is transferred between machines.
            let (a, first) = self.tick(pc, &mut left);
            let (b, second) = other.tick(pc, &mut right);
            let mismatch = |code, detail| crate::Diagnostic {
                code,
                input: Some(input),
                offset: Some(pc),
                detail,
            };
            if a != b || first != second {
                return Err(mismatch(
                    "source-control",
                    format!(
                        "tick {} expected tag {a} {first:?}, found tag {b} {second:?}",
                        steps.len() + 1
                    ),
                ));
            }
            if let Some(i) = left.iter().zip(right).position(|(&x, y)| x != y) {
                return Err(mismatch(
                    "source-state",
                    format!(
                        "tick {} r{i} expected {}, found {}",
                        steps.len() + 1,
                        left[i],
                        right[i]
                    ),
                ));
            }
            steps.push((pc, a));
            match first {
                Next::Pc(i) => pc = i,
                Next::Return(regs) => {
                    return Ok(Run {
                        outputs: regs.map(|i| left[i]),
                        steps,
                    });
                }
            }
        }
    }
    pub(crate) fn inventory(&self) -> Vec<(usize, u8)> {
        self.words
            .iter()
            .enumerate()
            .flat_map(|(pc, w)| match w[0] {
                16 => vec![(pc, 1), (pc, 2)],
                17 => vec![(pc, 3)],
                18 => vec![(pc, 4)],
                _ => vec![(pc, 0)],
            })
            .collect()
    }
}
