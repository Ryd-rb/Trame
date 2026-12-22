//! Optional RV64I selection for two complementary return paths.
//! Recognition proposes only. Every final subject needs separate checking.
#![forbid(unsafe_code)]
use trame_rv64i::{Inst, Pin, Sealed};
use trame_vm::{Instruction, Program};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Form {
    Input,
    Constant(u16),
    Inclusive(u16),
    Difference(u16),
}
type State = [Form; 16];

// Interpret a straight-line prefix or arm using only exact facts. A branch
// ends the prefix. Each arm must be straight-line, and return a known tuple.
// No bypass of complete source decoding or of the subsequent coverage test.
enum Exit {
    Branch { bound: u16, yes: usize, no: usize },
    Return([Form; 3]),
}
fn straight(code: &[Instruction], start: usize, mut state: State) -> Option<(State, Exit)> {
    use Form::*;
    use Instruction::*;
    for (pc, ins) in code.iter().enumerate().skip(start) {
        let get = |i: u8| state[usize::from(i)];
        let (r, x) = match *ins {
            Const(r, n) => (r, Constant(n)),
            Mov(r, a) => (r, get(a)),
            Ule(r, a, b) | Ult(r, a, b) => {
                let (Input, Constant(n)) = (get(a), get(b)) else {
                    return None;
                };
                let bound = if matches!(ins, Ult(..)) {
                    n.checked_sub(1)?
                } else {
                    n
                };
                (r, Inclusive(bound))
            }
            Subw(r, a, b) => {
                let (Constant(n), Input) = (get(a), get(b)) else {
                    return None;
                };
                (r, Difference(n))
            }
            Br0(r, target) => {
                let Inclusive(bound) = get(r) else {
                    return None;
                };
                if bound == u16::MAX {
                    return None;
                }
                return Some((
                    state,
                    Exit::Branch {
                        bound,
                        yes: pc + 1,
                        no: usize::from(target),
                    },
                ));
            }
            Ret(a, b, c) => return Some((state, Exit::Return([get(a), get(b), get(c)]))),
            _ => return None,
        };
        state[usize::from(r)] = x;
    }
    None
}

pub fn threshold(p: &Program) -> Option<u16> {
    use Form::*;
    let code = p.instructions();
    let mut initial = [Constant(0); 16];
    initial[0] = Input;
    let (state, Exit::Branch { bound, yes, no }) = straight(code, 0, initial)? else {
        return None;
    };
    let (_, Exit::Return(low)) = straight(code, yes, state)? else {
        return None;
    };
    let (_, Exit::Return(high)) = straight(code, no, state)? else {
        return None;
    };
    (low == [Constant(0), Input, Difference(bound)]
        && high == [Constant(1), Constant(0), Constant(0)])
    .then_some(bound)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Choice {
    Generic,
    Branch,
    Mask,
    ShortBranch,
    ShortMask,
}

impl Choice {
    pub const ALL: [Self; 5] = [
        Self::Generic,
        Self::Branch,
        Self::Mask,
        Self::ShortBranch,
        Self::ShortMask,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Generic => "generic",
            Self::Branch => "reference",
            Self::Mask => "mask",
            Self::ShortBranch => "short-branch",
            Self::ShortMask => "short-mask",
        }
    }

    /// The input register is zero extended from u16. In particular b-k
    /// fits i64 and bit 63 is the exact unsigned violation predicate.
    /// No source bytes or names are matched here.
    fn rewrite(self, bound: u16) -> Option<Vec<Inst>> {
        use Inst::*;
        let n = i32::from(bound);
        let mut v = vec![];
        match self {
            Self::Generic => return None,
            Self::Branch | Self::Mask => {
                if n < 2048 {
                    v.push(Addi(5, 0, n))
                } else if bound.is_power_of_two() {
                    v.extend([Addi(5, 0, 1), Slli(5, 5, bound.trailing_zeros() as u8)])
                } else {
                    let hi = (n + 2048) >> 12;
                    v.push(Lui(5, hi as u32));
                    if n != hi << 12 {
                        v.push(Addi(5, 5, n - (hi << 12)))
                    }
                }
                if self == Self::Branch {
                    v.extend([
                        Bltu(5, 10, 20),
                        Sub(12, 5, 10),
                        Addi(11, 10, 0),
                        Addi(10, 0, 0),
                        Jal(16),
                        Addi(10, 0, 1),
                        Addi(11, 0, 0),
                        Addi(12, 0, 0),
                    ]);
                } else {
                    v.extend([
                        Sltu(6, 5, 10),
                        Addi(7, 6, -1),
                        And(11, 10, 7),
                        Sub(12, 5, 10),
                        And(12, 12, 7),
                        Addi(10, 6, 0),
                    ]);
                }
            }
            Self::ShortBranch | Self::ShortMask => {
                if n > 2048 {
                    return None;
                }
                v.push(Addi(5, 10, -n));
                if self == Self::ShortBranch {
                    v.extend([
                        Addi(11, 10, 0),
                        Sub(12, 0, 5),
                        Srli(10, 12, 63),
                        Beq(10, 0, 12),
                        Addi(11, 0, 0),
                        Addi(12, 0, 0),
                    ]);
                } else {
                    v.extend([
                        Sub(5, 0, 5),
                        Srli(6, 5, 63),
                        Addi(7, 6, -1),
                        And(11, 10, 7),
                        And(12, 5, 7),
                        Addi(10, 6, 0),
                    ]);
                }
            }
        }
        Some(v)
    }
    /// None means this optional rule has no match. A failed pin is always
    /// a failed candidate, even for the generic selector.
    pub fn propose(
        self,
        source: &Program,
        base: u64,
        pins: &[Pin],
    ) -> Result<Option<Sealed>, trame_rv64i::Error> {
        if self == Self::Generic {
            return trame_rv64i::emit(source, base, pins).map(Some);
        }
        threshold(source)
            .and_then(|b| self.rewrite(b))
            .map(|ops| trame_rv64i::seal(ops, base, pins))
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SPLIT: &[u8] = include_bytes!("../../../examples/split.trame");
    fn prog(n: u16) -> Program {
        Program::from_source(format!("!u1\nmov 9 0\nconst 0 {n}\nule 5 9 0\nbr0 5 6\nsubw 0 0 9\nret 6 9 0\nconst 15 1\nret 15 6 6\n").as_bytes()).unwrap()
    }
    #[test]
    fn exact_facts_and_register_overwrites() {
        let text = std::str::from_utf8(SPLIT).unwrap();
        let recognize = |from: &str, to: &str| {
            threshold(&Program::from_source(text.replace(from, to).as_bytes()).unwrap())
        };
        // Changing just the comparison leaves the difference based on the old bound.
        assert_eq!(recognize("ule", "ult"), None);
        assert_eq!(
            recognize("ule 2 0 1\nbr0 2 6", "const 7 2049\nult 2 0 7\nbr0 2 7"),
            Some(2048)
        );
        assert_eq!(recognize("2048", "65535"), None);
        for (old, new) in [
            ("ret 6 4 3", "ret 6 4 1"),
            ("mov 4 0", "mov 4 1"),
            ("subw 3 1 0", "subw 3 0 1"),
            ("ret 5 6 6", "ret 5 6 2"),
            ("br0 2 6", "br0 6 6"),
            ("const 1 2048", "const 0 2048"),
        ] {
            assert_eq!(recognize(old, new), None);
        }
    }
    #[test]
    fn constants_around_signed_immediate_edges() {
        for n in [
            0, 1, 13, 2047, 2048, 2049, 4095, 4096, 32767, 32768, 63487, 63488, 65534,
        ] {
            let p = prog(n);
            assert_eq!(threshold(&p), Some(n));
            for choice in &Choice::ALL[1..] {
                let Some(s) = choice.propose(&p, 65536, &[]).unwrap() else {
                    assert!(n > 2048 && matches!(choice, Choice::ShortBranch | Choice::ShortMask));
                    continue;
                };
                for k in [0, n.saturating_sub(1), n, n + 1, 65535] {
                    let expected = if k <= n {
                        [0, k.into(), (n - k).into()]
                    } else {
                        [1, 0, 0]
                    };
                    assert_eq!(
                        trame_rv64i::replay_image(s.image(), k).unwrap().result,
                        expected
                    );
                }
            }
        }
    }
    #[test]
    fn byte_pins_and_fixed_layout_are_never_silently_removed() {
        let p = prog(1500);
        for choice in Choice::ALL {
            let s = choice.propose(&p, 65536, &[]).unwrap().unwrap();
            let mut pin = Pin {
                offset: 4,
                bytes: s.image()[4..12].to_owned(),
            };
            assert!(
                choice
                    .propose(&p, 65536, std::slice::from_ref(&pin))
                    .unwrap()
                    .is_some()
            );
            pin.bytes[1] ^= 1;
            assert!(choice.propose(&p, 65536, &[pin]).is_err());
            assert!(choice.propose(&p, 65537, &[]).is_err());
        }
    }
}
