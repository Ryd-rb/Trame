//! Decode the already checked compiler. Public entry requires byte equality
//! to the exact seed. No guessed or user-supplied code is executable.
use super::{Fault, Slot};
type Result<T> = std::result::Result<T, Fault>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Difference {
    pub byte: usize,
    pub expected: Option<u8>,
    pub actual: Option<u8>,
}
pub fn difference(expected: &[u8], actual: &[u8]) -> Option<Difference> {
    if expected == actual {
        return None;
    }
    let byte = expected
        .iter()
        .zip(actual)
        .position(|(a, b)| a != b)
        .unwrap_or(expected.len().min(actual.len()));
    Some(Difference {
        byte,
        expected: expected.get(byte).copied(),
        actual: actual.get(byte).copied(),
    })
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Span {
    pub start: usize,
    pub len: usize,
}
impl Span {
    pub fn window<T>(self, items: &[T]) -> &[T] {
        &items[self.start..self.start + self.len]
    }
}
pub(crate) struct Function<'a> {
    pub name: &'a str,
    pub first: usize,
    pub inputs: Span,
    pub results: Span,
}
pub(crate) struct Block<'a> {
    pub name: &'a str,
    pub owner: usize,
    pub first: usize,
    pub params: Span,
}
#[derive(Clone, Copy)]
pub(crate) enum Operand {
    Local(usize),
    Constant(Slot),
}
#[derive(Clone, Copy, Default)]
pub(crate) struct Edge {
    pub target: usize,
    pub args: Span,
}

pub(crate) struct Instruction<'a> {
    pub site: &'a str,
    pub word: usize,
    pub op: u8,
    pub qualifier: usize,
    pub outputs: Span,
    pub args: Span,
    pub yes: Edge,
    pub no: Edge,
}
pub struct Program<'a> {
    pub(crate) entry: usize,
    pub(crate) functions: Vec<Function<'a>>,
    pub(crate) blocks: Vec<Block<'a>>,
    pub(crate) steps: Vec<Instruction<'a>>,
    pub(crate) operands: Vec<Operand>,
    pub(crate) types: Vec<u8>,
}
impl Program<'static> {
    pub fn installed() -> Result<Self> {
        Self::checked(super::WORDS)
    }

    /// The public admission gate precedes decoding. Equality authorizes
    /// only this public development program on its explicit caller loans.
    pub fn checked(raw: &[u8]) -> Result<Self> {
        Self::checked_with_sites(raw, super::SITES.as_bytes())
    }
}
impl<'a> Program<'a> {
    /// The compiler must match both pinned products, including names.
    pub fn checked_with_sites(raw: &[u8], sites: &'a [u8]) -> Result<Self> {
        Self::admit(
            raw,
            sites,
            super::WORDS,
            super::SITES.as_bytes(),
            "emit_core",
        )
    }
    pub(crate) fn admit(
        raw: &[u8],
        sites: &'a [u8],
        words: &[u8],
        labels: &[u8],
        entry: &str,
    ) -> Result<Self> {
        if raw != words || sites != labels {
            return Err(Fault::Image);
        }
        let p = Self::decode(raw, std::str::from_utf8(sites).map_err(|_| Fault::Image)?)?;
        if p.entry() != entry {
            return Err(Fault::Image);
        }
        Ok(p)
    }
    pub fn function_count(&self) -> usize {
        self.functions.len()
    }
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }
    pub fn instruction_count(&self) -> usize {
        self.steps.len()
    }
    pub fn entry(&self) -> &str {
        self.functions[self.entry].name
    }
    pub(crate) fn decode(raw: &[u8], symbols: &'a str) -> Result<Self> {
        if !raw.len().is_multiple_of(8) || raw.len() > 4 * 1024 * 1024 {
            return Err(Fault::Image);
        }
        let mut d = Decoder {
            raw,
            i: 0,
            symbols: symbols.lines(),
            types: vec![],
            args: vec![],
        };
        d.expect(u64::from_le_bytes(*b"TCODE01\0"))?;
        let entry = d.index()?;
        let mut functions = vec![];
        let mut blocks = vec![];
        let mut steps = vec![];
        while d.peek()? != 0 {
            let ordinal = functions.len();
            d.expect(1 | ((ordinal as u64) << 8))?;
            let name = d.label("F\t")?;
            let inputs = d.types()?;
            let results = d.types()?;
            let first = blocks.len();
            functions.push(Function {
                name,
                first,
                inputs,
                results,
            });
            while d.peek()? as u8 == 2 {
                d.expect(2 | ((blocks.len() as u64) << 8))?;
                let name = d.label("B\t")?;
                let params = d.types()?;
                blocks.push(Block {
                    name,
                    owner: ordinal,
                    first: steps.len(),
                    params,
                });
                loop {
                    let instruction = d.instruction()?;
                    let term = (3..=5).contains(&instruction.op);
                    steps.push(instruction);
                    if term {
                        break;
                    }
                }
            }
            if blocks.len() == first {
                return Err(Fault::Image);
            }
        }
        d.expect(0)?;
        if entry >= functions.len() || d.i != raw.len() || d.symbols.next().is_some() {
            return Err(Fault::Image);
        }
        Ok(Self {
            entry,
            functions,
            blocks,
            steps,
            operands: d.args,
            types: d.types,
        })
    }
}

struct Decoder<'w, 'a> {
    raw: &'w [u8],
    i: usize,
    symbols: std::str::Lines<'a>,
    types: Vec<u8>,
    args: Vec<Operand>,
}
impl<'a> Decoder<'_, 'a> {
    fn peek(&self) -> Result<u64> {
        let b = self.raw.get(self.i..self.i + 8).ok_or(Fault::Image)?;
        Ok(u64::from_le_bytes(b.try_into().unwrap()))
    }
    fn word(&mut self) -> Result<u64> {
        let w = self.peek()?;
        self.i += 8;
        Ok(w)
    }
    fn expect(&mut self, n: u64) -> Result<()> {
        if self.word()? != n {
            return Err(Fault::Image);
        }
        Ok(())
    }
    fn index(&mut self) -> Result<usize> {
        usize::try_from(self.word()?).map_err(|_| Fault::Image)
    }
    fn label(&mut self, prefix: &str) -> Result<&'a str> {
        self.symbols
            .next()
            .and_then(|s| s.strip_prefix(prefix))
            .filter(|n| !n.is_empty())
            .ok_or(Fault::Image)
    }
    fn types(&mut self) -> Result<Span> {
        let start = self.types.len();
        loop {
            match self.word()? {
                0 => {
                    return Ok(Span {
                        start,
                        len: self.types.len() - start,
                    });
                }
                ty @ 1..=12 => self.types.push(ty as u8),
                _ => return Err(Fault::Image),
            }
        }
    }
    fn operand(&mut self) -> Result<()> {
        let operand = match self.index()? {
            reg @ 16.. => Operand::Local(reg - 16),
            ty @ (1 | 3..=12) => {
                let mut bits = u128::from(self.word()?);
                if matches!(ty, 7 | 12) {
                    bits |= u128::from(self.word()?) << 64
                }
                Operand::Constant(Slot::number(ty as u8, bits)?)
            }
            _ => return Err(Fault::Image),
        };
        self.args.push(operand);
        Ok(())
    }
    fn values(&mut self) -> Result<Span> {
        let start = self.args.len();
        while self.peek()? != 0 {
            self.operand()?
        }
        self.expect(0)?;
        Ok(Span {
            start,
            len: self.args.len() - start,
        })
    }
    fn edge(&mut self) -> Result<Edge> {
        Ok(Edge {
            target: self.index()?,
            args: self.values()?,
        })
    }
    fn instruction(&mut self) -> Result<Instruction<'a>> {
        let word = self.i / 8;
        let (position, site) = self.label("S\t")?.split_once('\t').ok_or(Fault::Image)?;
        if position.parse::<usize>() != Ok(word) || site.is_empty() {
            return Err(Fault::Image);
        }
        let raw = self.word()?;
        let op = raw as u8;
        let qualifier = usize::try_from(raw >> 8).map_err(|_| Fault::Image)?;
        let mut step = Instruction {
            site,
            word,
            op,
            qualifier,
            outputs: Span::default(),
            args: Span::default(),
            yes: Edge::default(),
            no: Edge::default(),
        };
        match op {
            3 if qualifier == 0 => step.args = self.values()?,
            4 if qualifier == 0 => step.yes = self.edge()?,
            5 if qualifier == 0 => {
                step.args = Span {
                    start: self.args.len(),
                    len: 1,
                };
                self.operand()?;
                step.yes = self.edge()?;
                step.no = self.edge()?;
            }
            8..=33 => {
                if op < 29 && qualifier != 0 {
                    return Err(Fault::Image);
                }
                step.outputs = self.types()?;
                step.args = self.values()?;
            }
            _ => return Err(Fault::Image),
        }
        Ok(step)
    }
}
