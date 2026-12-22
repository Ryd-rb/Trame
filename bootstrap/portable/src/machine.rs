//! Single-task execution of the installed compiler. Resolve every argument
//! before replacing a target block's locals. A failed operation does not
//! consume a logical tick or emit an observation.
use super::{
    Fault, Slot,
    image::{Operand, Program, Span},
    memory::{self, Region},
    scalar,
};
type Result<T> = std::result::Result<T, Fault>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Observation {
    Step,
    Branch(bool),
    Load(usize, u64, usize, u128),
    Store(usize, u64, usize, u128),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event<'a> {
    pub tick: u64,
    pub word: usize,
    pub function: &'a str,
    pub block: &'a str,
    pub site: &'a str,
    pub observed: Observation,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stop {
    pub fault: Fault,
    pub completed: u64,
    pub word: Option<usize>,
}
impl From<Fault> for Stop {
    fn from(fault: Fault) -> Self {
        Self {
            fault,
            completed: 0,
            word: None,
        }
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct Frame {
    block: usize,
    pc: usize,
    base: usize,
    count: usize,
}
/// These three slices are caller-owned, disjoint and disposable. The
/// transfer buffer contains the result tuple only after a normal return.
pub struct Workspace<'a> {
    pub frames: &'a mut [Frame],
    pub registers: &'a mut [Slot],
    pub transfer: &'a mut [Slot],
}

fn fits(values: &[Slot], types: &[u8]) -> Result<()> {
    if values.len() != types.len() || values.iter().zip(types).any(|(v, t)| v.ty != *t) {
        return Err(Fault::Type);
    }
    Ok(())
}
fn copy_into(dst: &mut [Slot], at: usize, src: &[Slot]) -> Result<()> {
    let end = at.checked_add(src.len()).ok_or(Fault::Storage)?;
    dst.get_mut(at..end)
        .ok_or(Fault::Storage)?
        .copy_from_slice(src);
    Ok(())
}

impl Workspace<'_> {
    fn collect(&mut self, frame: Frame, values: &[Operand]) -> Result<()> {
        if values.len() > self.transfer.len() {
            return Err(Fault::Storage);
        }
        for (out, v) in self.transfer.iter_mut().zip(values) {
            *out = match *v {
                Operand::Local(i) if i < frame.count => self.registers[frame.base + i],
                Operand::Local(_) => return Err(Fault::Type),
                Operand::Constant(c) => c,
            }
        }
        Ok(())
    }
    fn enter(
        &mut self,
        program: &Program<'_>,
        depth: usize,
        block: usize,
        base: usize,
        len: usize,
    ) -> Result<()> {
        let b = program.blocks.get(block).ok_or(Fault::Image)?;
        let frame = self.frames.get_mut(depth).ok_or(Fault::Storage)?;
        fits(&self.transfer[..len], b.params.window(&program.types))?;
        copy_into(self.registers, base, &self.transfer[..len])?;
        *frame = Frame {
            block,
            pc: b.first,
            base,
            count: len,
        };
        Ok(())
    }
}

struct State<'a, 'b, 'r, 'm> {
    program: &'a Program<'b>,
    stack: Workspace<'r>,
    memory: &'a mut [Region<'m>],
    depth: usize,
}
impl State<'_, '_, '_, '_> {
    fn arguments(&mut self, frame: Frame, span: Span) -> Result<()> {
        self.stack
            .collect(frame, span.window(&self.program.operands))
    }

    fn instruction(&mut self, frame: Frame) -> Result<(Observation, Option<usize>)> {
        let p = self.program;
        let s = &p.steps[frame.pc];
        let f = p.blocks[frame.block].owner;
        let n = s.args.len;
        self.arguments(frame, s.args)?;
        let args = &self.stack.transfer[..n];
        let mut obs = Observation::Step;
        match s.op {
            3 => {
                fits(args, p.functions[f].results.window(&p.types))?;
                if self.depth == 0 {
                    return Ok((obs, Some(n)));
                }
                let caller = &mut self.stack.frames[self.depth - 1];
                let call = &p.steps[caller.pc - 1];
                fits(args, call.outputs.window(&p.types))?;
                copy_into(self.stack.registers, caller.base + caller.count, args)?;
                caller.count += n;
                self.depth -= 1;
            }
            4 | 5 => {
                let edge = if s.op == 4 {
                    s.yes
                } else {
                    let choice = args.first().ok_or(Fault::Type)?.truth()?;
                    obs = Observation::Branch(choice);
                    if choice { s.yes } else { s.no }
                };
                if p.blocks.get(edge.target).is_none_or(|b| b.owner != f) {
                    return Err(Fault::Image);
                }
                self.arguments(frame, edge.args)?;
                self.stack
                    .enter(p, self.depth, edge.target, frame.base, edge.args.len)?;
            }
            33 => {
                let target = p.functions.get(s.qualifier).ok_or(Fault::Image)?;
                fits(args, target.inputs.window(&p.types))?;
                if s.outputs.window(&p.types) != target.results.window(&p.types) {
                    return Err(Fault::Image);
                }
                let at = frame.base + frame.count;
                self.stack.enter(p, self.depth + 1, target.first, at, n)?;
                self.stack.frames[self.depth].pc += 1;
                self.depth += 1;
            }
            _ => {
                let at = frame.base + frame.count;
                if at + s.outputs.len > self.stack.registers.len() {
                    return Err(Fault::Storage);
                }
                let ty = u8::try_from(s.qualifier).map_err(|_| Fault::Type)?;
                let result = if matches!(s.op, 27 | 28 | 31 | 32) {
                    let (value, detail) = memory::operate(self.memory, s.op, ty, args)?;
                    obs = detail;
                    value
                } else {
                    Some(scalar::scalar(s.op, ty, args)?)
                };
                fits(result.as_slice(), s.outputs.window(&p.types))?;
                if let Some(v) = result {
                    self.stack.registers[at] = v
                }
                let top = &mut self.stack.frames[self.depth];
                top.count += s.outputs.len;
                top.pc += 1;
            }
        }
        Ok((obs, None))
    }
}
impl Program<'_> {
    pub(crate) fn run(
        &self,
        name: &str,
        inputs: &[Slot],
        memory: &mut [Region<'_>],
        mut stack: Workspace<'_>,
        limit: u64,
        mut observe: impl FnMut(Event<'_>),
    ) -> std::result::Result<(u64, usize), Stop> {
        let root = self
            .functions
            .iter()
            .find(|f| f.name == name)
            .ok_or(Fault::Image)?;
        fits(inputs, root.inputs.window(&self.types))?;
        copy_into(stack.transfer, 0, inputs)?;
        stack.enter(self, 0, root.first, 0, inputs.len())?;
        let mut state = State {
            program: self,
            stack,
            memory,
            depth: 0,
        };
        let mut completed = 0;
        loop {
            let frame = state.stack.frames[state.depth];
            let step = &self.steps[frame.pc];
            let block = &self.blocks[frame.block];
            let fail = |fault| Stop {
                fault,
                completed,
                word: Some(step.word),
            };
            if completed == limit {
                return Err(fail(Fault::Limit));
            }
            let (observed, done) = state.instruction(frame).map_err(fail)?;
            completed += 1;
            observe(Event {
                tick: completed,
                word: step.word,
                function: self.functions[block.owner].name,
                block: block.name,
                site: step.site,
                observed,
            });
            if let Some(n) = done {
                return Ok((completed, n));
            }
        }
    }
}
