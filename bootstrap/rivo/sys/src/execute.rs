//! Run decoded, bounded x64 monitor transitions. The working bank is
//! disjoint from caller arguments and guest objects. A transfer stages
//! all operands from its old bank before the new bank becomes visible.
use super::{
    Image, Result,
    decode::{Action, Decoded, Source},
    invariant,
    job::{Fault, Job, Step},
    service::{Effect, evaluate},
};

#[derive(Debug)]
pub struct Run {
    pub result: Vec<u8>,
    pub events: Vec<Event>,
    pub fault: Option<(usize, Fault)>,
}
#[derive(Debug)]
pub struct Event {
    /// Index into Image::sites, including its initial wrapper at zero.
    pub site: usize,
    pub effect: Effect,
}

struct Frame {
    bank: Vec<u128>,
    continuation: usize,
    count: usize,
}
struct State {
    pc: usize,
    bank: Vec<u128>,
    calls: Vec<Frame>,
    events: Vec<Event>,
}
// One scratch bank per run. Its borrow ends before staging a branch arm.
// Decode caps all source lists at ARITY, including both arms of Choose.
fn stage<'a>(
    src: &[Source],
    bank: &[u128],
    scratch: &'a mut [u128; super::lower::ARITY],
) -> Step<&'a [u128]> {
    let args = scratch.get_mut(..src.len()).ok_or(Fault::Profile)?;
    for (out, source) in args.iter_mut().zip(src) {
        *out = match source {
            Source::Slot(i) => *bank.get(*i).ok_or(Fault::Profile)?,
            Source::Literal(value) => *value,
        };
    }
    Ok(args)
}
fn inline(op: u8, args: &[u128]) -> Step<u128> {
    let [a, b] = args else {
        return Err(Fault::Profile);
    };
    let x = *a as u64;
    let y = *b as u64;
    Ok(match op {
        0x23 => u128::from(x & y),
        0x0b => u128::from(x | y),
        0x33 => u128::from(x ^ y),
        0x94 => u128::from(x == y),
        0x92 => u128::from(x < y),
        0x96 => u128::from(x <= y),
        _ => return Err(Fault::Profile),
    })
}
impl State {
    fn run(&mut self, code: &Decoded, job: &mut Job) -> Step<Vec<u128>> {
        let mut scratch = [0u128; super::lower::ARITY];
        loop {
            if self.events.len() as u64 == job.fuel {
                return Err(Fault::Fuel);
            }
            let site = self.pc + 1;
            let line = code.lines.get(self.pc).ok_or(Fault::Profile)?;
            let args = stage(&line.args, &self.bank, &mut scratch)?;
            let mut next = site;
            let effect = match &line.action {
                Action::Scalar {
                    op,
                    input,
                    result,
                    dst,
                } => {
                    if *dst != self.bank.len() {
                        return Err(Fault::Profile);
                    }
                    let (value, effect) = evaluate(job, *op, input, result, args)?;
                    self.bank.extend(value);
                    effect
                }
                Action::Inline { op, dst } => {
                    if *dst != self.bank.len() {
                        return Err(Fault::Profile);
                    }
                    let x = inline(*op, args)?;
                    self.bank.push(x);
                    Effect::Value(x)
                }
                Action::Go(block) => {
                    self.bank.clear();
                    self.bank.extend_from_slice(args);
                    next = *block;
                    Effect::Jump
                }
                Action::Choose(yes, no) => {
                    let which = match args {
                        [0] => false,
                        [1] => true,
                        _ => return Err(Fault::Profile),
                    };
                    let arm = if which { yes } else { no };
                    let taken = stage(&arm.args, &self.bank, &mut scratch)?;
                    self.bank.clear();
                    self.bank.extend_from_slice(taken);
                    next = arm.target;
                    Effect::Branch(which)
                }
                Action::Call { entry, count, dst } => {
                    if *dst != self.bank.len() || *dst + count > 240 {
                        return Err(Fault::Profile);
                    }
                    if self.calls.len() >= 128 {
                        return Err(Fault::Depth);
                    }
                    self.calls.push(Frame {
                        bank: std::mem::replace(&mut self.bank, args.to_vec()),
                        continuation: next,
                        count: *count,
                    });
                    next = *entry;
                    Effect::Call(next + 1)
                }
                Action::Return => {
                    let Some(mut f) = self.calls.pop() else {
                        self.events.push(Event {
                            site,
                            effect: Effect::Return,
                        });
                        return Ok(args.to_vec());
                    };
                    if f.count != args.len() {
                        return Err(Fault::Profile);
                    }
                    f.bank.extend_from_slice(args);
                    self.bank = f.bank;
                    next = f.continuation;
                    Effect::Return
                }
            };
            self.events.push(Event { site, effect });
            self.pc = next;
        }
    }
}

impl Image {
    /// Decode the complete executable, including unvisited bytes.
    pub fn inspect(&self) -> Result<()> {
        Decoded::read(self).map(|_| ())
    }
    pub fn run(&self, job: &[u8]) -> Result<Run> {
        let decoded = Decoded::read(self)?;
        let mut job = Job::parse(self, job)?;
        let mut state = State {
            pc: decoded.entry,
            bank: std::mem::take(&mut job.args),
            calls: vec![],
            events: vec![],
        };
        let outcome = state.run(&decoded, &mut job);
        let fault = outcome.as_ref().err().map(|&f| (state.pc + 1, f));
        if state.events.len() as u64 > job.fuel {
            return Err(invariant());
        }
        let trace = state.events.iter().map(|e| e.site).collect::<Vec<_>>();
        let result = job.finish(self, &trace, outcome)?;
        Ok(Run {
            result,
            events: state.events,
            fault,
        })
    }
}

#[test]
fn staging_is_simultaneous_and_bounded() {
    let mut tmp = [0; super::lower::ARITY];
    let bank = [u128::MAX, 17];
    let mut inputs: Vec<_> = (0..tmp.len()).map(|i| Source::Slot(i % 2)).collect();
    let got = stage(&inputs, &bank, &mut tmp).unwrap();
    assert_eq!(got, bank.repeat(super::lower::ARITY / 2).as_slice());
    inputs.push(Source::Literal(3));
    assert_eq!(stage(&inputs, &bank, &mut tmp), Err(Fault::Profile));
    assert_eq!(
        stage(&[Source::Slot(2)], &bank, &mut tmp),
        Err(Fault::Profile)
    );
    assert!(stage(&[], &bank, &mut tmp).unwrap().is_empty());
    let swap = [Source::Slot(1), Source::Slot(0), Source::Literal(12)];
    assert_eq!(stage(&swap, &bank, &mut tmp).unwrap(), &[17, u128::MAX, 12]);
}
