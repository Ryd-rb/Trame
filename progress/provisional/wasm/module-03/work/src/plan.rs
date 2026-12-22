//! Analysis of a structurally validated, forward-only UM16 program.
//! No predicate is assumed true, even for an apparently constant register.
use trame_wire::{Instruction, Program};

pub(super) struct Plan {
    // Includes explicit transfers to the next PC and unreachable transfers.
    labels: u64,
    // At entry to PC p the path has at most p <= 63 prior instructions.
    // Bit t means some syntactic path has exactly t prior instructions.
    incoming: [u64; 64],
}

impl Plan {
    pub fn new(program: &Program) -> Self {
        let mut labels = 0;
        let mut incoming = [0u64; 64];
        incoming[0] = 1;
        for (pc, ins) in program.code.iter().enumerate() {
            // The final word must be a return. A transfer source is at
            // most PC 62, so no forwarded bit is ever lost.
            if matches!(ins, Instruction::Ret(..)) {
                continue;
            }
            let after = incoming[pc] << 1;
            if let Instruction::Br0(_, q) | Instruction::Jmp(q) = *ins {
                labels |= 1u64 << q;
                incoming[usize::from(q)] |= after;
            }
            if !matches!(ins, Instruction::Jmp(_)) {
                incoming[pc + 1] |= after;
            }
        }
        Self { labels, incoming }
    }

    pub fn blocks(&self) -> usize {
        self.labels.count_ones() as usize
    }
    pub fn closes(&self, pc: usize) -> bool {
        self.labels & (1u64 << pc) != 0
    }

    /// The innermost open block is the first target strictly after pc.
    /// A branch to q skips exactly the targets strictly between pc and q.
    pub fn depth(&self, pc: usize, q: u16) -> u8 {
        let before_target = (1u64 << q) - 1;
        let through_source = (1u64 << (pc + 1)) - 1;
        (self.labels & before_target & !through_source).count_ones() as u8
    }

    /// Every source instruction including a transfer or return costs one.
    /// At unequal joins or with no incoming proof, keep the dynamic debit.
    pub fn after(&self, pc: usize) -> Option<u32> {
        let paths = self.incoming[pc];
        paths.is_power_of_two().then(|| paths.trailing_zeros() + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Instruction::*;
    use std::collections::BTreeSet;

    // Enumerate concrete syntactic paths without the producer's union or
    // rank calculations. Both arms are considered, even for the same PC.
    fn paths(code: &[Instruction], pc: usize, time: u32, seen: &mut [BTreeSet<u32>]) {
        seen[pc].insert(time);
        let mut step = |q| paths(code, q, time + 1, seen);
        match code[pc] {
            Ret(..) => {}
            Jmp(q) => step(q.into()),
            Br0(_, q) => {
                step(q.into());
                step(pc + 1)
            }
            _ => step(pc + 1),
        }
    }

    fn check(code: &[Instruction]) {
        let mut arrivals = vec![BTreeSet::new(); code.len()];
        paths(code, 0, 0, &mut arrivals);
        let p = Plan::new(&Program {
            format: "um.program/1".into(),
            profile: "UM16".into(),
            code: code.into(),
        });
        let targets: BTreeSet<_> = code
            .iter()
            .filter_map(|op| match op {
                Br0(_, q) | Jmp(q) => Some(usize::from(*q)),
                _ => None,
            })
            .collect();
        assert_eq!(p.blocks(), targets.len());
        let mut stack: Vec<_> = targets.iter().rev().copied().collect();
        for (pc, ins) in code.iter().enumerate() {
            let times = &arrivals[pc];
            assert_eq!(
                p.after(pc),
                (times.len() == 1).then(|| *times.first().unwrap() + 1)
            );
            assert_eq!(p.closes(pc), stack.last() == Some(&pc));
            if p.closes(pc) {
                stack.pop();
            }
            if let Br0(_, q) | Jmp(q) = *ins {
                let d = usize::from(p.depth(pc, q));
                assert_eq!(stack[stack.len() - 1 - d], usize::from(q));
            }
        }
        assert!(stack.is_empty());
    }
    fn enumerate(code: &mut [Instruction], pc: usize) -> usize {
        if pc + 1 == code.len() {
            check(code);
            return 1;
        }
        let mut count = 0;
        let transfers = (pc + 1..code.len()).flat_map(|q| [Br0(0, q as u16), Jmp(q as u16)]);
        for ins in [Mov(0, 0), Ret(0, 0, 0)].into_iter().chain(transfers) {
            code[pc] = ins;
            count += enumerate(code, pc + 1);
        }
        count
    }

    #[test]
    fn all_six_word_control_shapes() {
        assert_eq!(enumerate(&mut [const { Ret(0, 0, 0) }; 6], 0), 23_040);
    }
    #[test]
    fn last_bit_and_ambiguous_path_lengths() {
        let mut code = vec![Mov(1, 0); 64];
        code[63] = Ret(1, 1, 1);
        check(&code);
        code[62] = Br0(0, 63);
        check(&code);
        code[0] = Br0(0, 63);
        check(&code);
        // All counts from 32 to 63 at the last return, without
        // trying to enumerate an exponential set of paths.
        for (pc, word) in code.iter_mut().enumerate().take(62) {
            *word = Br0(0, (pc + 2) as u16);
        }
        let p = Plan::new(&Program {
            format: "um.program/1".into(),
            profile: "UM16".into(),
            code,
        });
        assert_eq!(p.incoming[63], u64::MAX << 32);
        assert_eq!(p.after(63), None);
    }
}
