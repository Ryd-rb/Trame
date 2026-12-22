//! Private reference evaluator; open contracts/proofs never confer release authority.
use crate::{
    Error, Result,
    arithmetic::{Int, binary, shift},
    fail,
    ir::*,
};
use num_bigint::BigInt;
use num_traits::{One, ToPrimitive, Zero};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pointer {
    pub allocation: u64,
    pub offset: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Data {
    Int(Int, BigInt),
    Bool(bool),
    Ptr(Pointer),
    Task(u64, Vec<Type>),
}
impl Data {
    pub fn integer(t: &str, n: impl Into<BigInt>) -> Result<Self> {
        let t = Int::parse(t).ok_or_else(|| Error("value.type".into()))?;
        Ok(Self::Int(t, t.check(n.into())?))
    }
    pub fn ty(&self) -> Type {
        match self {
            Self::Int(t, _) => Type::Int(*t),
            Self::Bool(_) => Type::Bool,
            Self::Ptr(_) => Type::Ptr,
            Self::Task(_, t) => Type::Task(t.clone()),
        }
    }
    fn integer_value(&self) -> Result<(&Int, &BigInt)> {
        if let Self::Int(t, n) = self {
            Ok((t, n))
        } else {
            fail("value.integer")
        }
    }
    fn ptr(&self) -> Result<&Pointer> {
        if let Self::Ptr(p) = self {
            Ok(p)
        } else {
            fail("value.pointer")
        }
    }
}
/// Reduced exact dyadic fraction. Public construction checks canonical form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Share {
    numerator: BigInt,
    exponent: u32,
}
impl Share {
    pub fn new(n: BigInt, e: u32) -> Result<Self> {
        if e > 4096 {
            return fail("unsupported.share-exponent");
        }
        if n < BigInt::zero()
            || n > (BigInt::one() << e)
            || (n.is_zero() && e != 0)
            || (e > 0 && (&n % 2u8).is_zero())
        {
            return fail("permission.share-canonical");
        }
        Ok(Self {
            numerator: n,
            exponent: e,
        })
    }
    pub fn full() -> Self {
        Self {
            numerator: BigInt::one(),
            exponent: 0,
        }
    }
    pub fn positive(&self) -> bool {
        !self.numerator.is_zero()
    }
    pub fn is_full(&self) -> bool {
        self.exponent == 0 && self.numerator == BigInt::one()
    }
}
#[derive(Clone, Debug)]
pub struct Allocation {
    bytes: Vec<u8>,
    initialized: Vec<bool>,
    alignment: u64,
    live: bool,
    shares: Vec<BTreeMap<u64, Share>>,
}
impl Allocation {
    pub fn owned(bytes: Vec<u8>, initialized: bool, alignment: u64, owner: u64) -> Result<Self> {
        if bytes.is_empty() || !alignment.is_power_of_two() {
            return fail("allocation.shape");
        }
        let n = bytes.len();
        Ok(Self {
            bytes,
            initialized: vec![initialized; n],
            alignment,
            live: true,
            shares: vec![BTreeMap::from([(owner, Share::full())]); n],
        })
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    Branch(bool),
    Load(Pointer, Vec<u8>),
    Store(Pointer, Vec<u8>),
    Call(String),
    Spawn(u64),
    Join(u64),
    Return(Vec<Data>),
    Exit(Vec<Data>),
    Io(String, Vec<u8>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub tick: u64,
    pub actor: u64,
    pub function: String,
    pub site: String,
    pub effect: Effect,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub index: usize,
    pub expected: Option<Event>,
    pub observed: Option<Event>,
}
pub fn first_difference(a: &[Event], b: &[Event]) -> Option<Difference> {
    (0..a.len().max(b.len())).find_map(|i| {
        (a.get(i) != b.get(i)).then(|| Difference {
            index: i,
            expected: a.get(i).cloned(),
            observed: b.get(i).cloned(),
        })
    })
}
#[derive(Clone, Debug)]
pub struct Range {
    pub allocation: u64,
    pub start: u64,
    pub end: u64,
}
impl Range {
    fn allows(&self, p: &Pointer, n: u64) -> bool {
        self.allocation == p.allocation
            && p.offset >= self.start
            && p.offset.checked_add(n).is_some_and(|end| end <= self.end)
    }
}
#[derive(Clone, Debug, Default)]
pub struct Effects {
    pub reads: Vec<Range>,
    pub writes: Vec<Range>,
}
#[derive(Clone, Debug)]
struct Frame {
    function: String,
    block: usize,
    step: usize,
    locals: BTreeMap<String, Data>,
    return_to: Vec<Binding>,
}
#[derive(Clone, Debug)]
struct Task {
    frames: Vec<Frame>,
    result: Option<Vec<Data>>,
    effects: Effects,
}
pub struct Machine {
    module: Module,
    tasks: BTreeMap<u64, Task>,
    allocations: BTreeMap<u64, Allocation>,
    tick: u64,
    trace: Vec<Event>,
    next_task: u64,
    max_frames: usize,
}
impl Machine {
    pub fn new(
        module: Module,
        contracts: &Contracts,
        args: Vec<Data>,
        allocations: BTreeMap<u64, Allocation>,
        effects: Effects,
    ) -> Result<Self> {
        module.validate(contracts)?;
        let f = module.function(&module.entry)?;
        for arg in &args {
            match arg {
                Data::Int(t, n) => {
                    if ![8, 16, 32, 64, 128].contains(&t.width) {
                        return fail("entry.integer-width");
                    }
                    t.check(n.clone())?;
                }
                Data::Ptr(p) => {
                    if !allocations
                        .get(&p.allocation)
                        .is_some_and(|a| a.live && p.offset <= a.bytes.len() as u64)
                    {
                        return fail("entry.pointer");
                    }
                }
                Data::Task(..) => return fail("unsupported.initial-group-handle"),
                Data::Bool(_) => (),
            }
        }
        let frame = Self::frame(f, args, vec![])?;
        for a in allocations.values() {
            if a.shares
                .iter()
                .any(|s| s.len() != 1 || !s.contains_key(&0) || !s[&0].is_full())
            {
                return fail("permission.initial-conservation");
            }
        }
        Ok(Self {
            module,
            tasks: BTreeMap::from([(
                0,
                Task {
                    frames: vec![frame],
                    result: None,
                    effects,
                },
            )]),
            allocations,
            tick: 0,
            trace: vec![],
            next_task: 1,
            max_frames: 256,
        })
    }
    fn frame(f: &Function, args: Vec<Data>, return_to: Vec<Binding>) -> Result<Frame> {
        if args.iter().map(Data::ty).collect::<Vec<_>>() != f.inputs {
            return fail("entry.types");
        }
        Ok(Frame {
            function: f.name.clone(),
            block: 0,
            step: 0,
            locals: f.blocks[0]
                .params
                .iter()
                .map(|b| b.0.clone())
                .zip(args)
                .collect(),
            return_to,
        })
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn trace(&self) -> &[Event] {
        &self.trace
    }
    pub fn allocation(&self, id: u64) -> Option<&Allocation> {
        self.allocations.get(&id)
    }
    pub fn result(&self, actor: u64) -> Option<&[Data]> {
        self.tasks.get(&actor)?.result.as_deref()
    }
    fn pointer(&self, p: &Pointer) -> Result<&Allocation> {
        let a = self
            .allocations
            .get(&p.allocation)
            .filter(|a| a.live)
            .ok_or_else(|| Error("memory.stale-identity".into()))?;
        if p.offset > a.bytes.len() as u64 {
            return fail("memory.position");
        }
        Ok(a)
    }
    pub fn split_position(&self, p: &Pointer, k: &BigInt) -> Result<u64> {
        let a = self.pointer(p)?;
        if k < &BigInt::zero() || k > &BigInt::from(a.bytes.len()) {
            return fail("InvalidSplit");
        }
        k.to_u64().ok_or_else(|| Error("InvalidSplit".into()))
    }
    fn access(
        &self,
        actor: u64,
        p: &Pointer,
        t: &Type,
        write: bool,
    ) -> Result<std::ops::Range<usize>> {
        let a = self.pointer(p)?;
        let abi = Layout::Scalar(t.clone()).abi()?;
        let end = p
            .offset
            .checked_add(abi.size)
            .ok_or_else(|| Error("memory.bounds".into()))?;
        if end > a.bytes.len() as u64 {
            return fail("memory.bounds");
        }
        if !p.offset.is_multiple_of(abi.align) || a.alignment < abi.align {
            return fail("memory.alignment");
        }
        let range = p.offset as usize..end as usize;
        for i in range.clone() {
            let sh = a.shares[i].get(&actor);
            if !sh.is_some_and(|s| if write { s.is_full() } else { s.positive() }) {
                return fail("memory.permission");
            }
            if !write && !a.initialized[i] {
                return fail("memory.uninitialized");
            }
        }
        let effects = &self.tasks[&actor].effects;
        let permitted = if write {
            &effects.writes
        } else {
            &effects.reads
        };
        if !permitted.iter().any(|r| r.allows(p, abi.size)) {
            return fail("contract.effect");
        }
        Ok(range)
    }
    /// Ordered ownership handoff used only by an explicitly supplied development protocol.
    pub fn transfer(&mut self, from: u64, to: u64, p: &Pointer, n: u64) -> Result<()> {
        if !self.tasks.contains_key(&from) || !self.tasks.contains_key(&to) {
            return fail("permission.actor");
        }
        let a = self.pointer(p)?;
        let end = p
            .offset
            .checked_add(n)
            .filter(|end| *end <= a.bytes.len() as u64)
            .ok_or_else(|| Error("memory.bounds".into()))?;
        let range = p.offset as usize..end as usize;
        for i in range.clone() {
            if !a.shares[i].get(&from).is_some_and(Share::is_full) {
                return fail("permission.transfer");
            }
        }
        // This API is deliberately refused: no contract-bound channel/device publication is implemented.
        fail("unsupported.permission-transfer-protocol")
    }
    pub fn enabled(&self, actor: u64) -> Result<bool> {
        let task = self
            .tasks
            .get(&actor)
            .ok_or_else(|| Error("schedule.actor".into()))?;
        if task.result.is_some() {
            return Ok(false);
        }
        let fr = task.frames.last().unwrap();
        let b = &self.module.function(&fr.function)?.blocks[fr.block];
        if let Some(s) = b.steps.get(fr.step)
            && matches!(&s.op,Op::Simple(n)if n=="join")
        {
            let d = eval(&s.args[0], &fr.locals)?;
            if let Data::Task(id, _) = d {
                return Ok(self.tasks.get(&id).is_some_and(|t| t.result.is_some()));
            }
        }
        Ok(true)
    }
    pub fn step(&mut self, actor: u64) -> Result<()> {
        if !self.enabled(actor)? {
            return fail("schedule.disabled");
        }
        // Prepare from a snapshot. Failure leaves tick, frames, trace and memory unchanged.
        let task = &self.tasks[&actor];
        let frame = task.frames.last().unwrap().clone();
        let f = self.module.function(&frame.function)?.clone();
        let block = f.blocks[frame.block].clone();
        let site;
        let effect;
        if let Some(s) = block.steps.get(frame.step) {
            site = s.site.clone();
            let args = s
                .args
                .iter()
                .map(|v| eval(v, &frame.locals))
                .collect::<Result<Vec<_>>>()?;
            match &s.op {
                Op::Call(name) => {
                    if task.frames.len() >= self.max_frames {
                        return fail("unresolved.stack-bound");
                    }
                    let callee = self.module.function(name)?;
                    let new = Self::frame(callee, args, s.out.clone())?;
                    let t = self.tasks.get_mut(&actor).unwrap();
                    t.frames.last_mut().unwrap().step += 1;
                    t.frames.push(new);
                    effect = Effect::Call(name.clone());
                }
                Op::Spawn(name) => {
                    if self.tasks.len() >= 1024 {
                        return fail("unresolved.task-bound");
                    }
                    let callee = self.module.function(name)?;
                    let outputs = callee.outputs.clone();
                    let new = Self::frame(callee, args, vec![])?;
                    let id = self.next_task;
                    self.next_task = self
                        .next_task
                        .checked_add(1)
                        .ok_or_else(|| Error("unresolved.identities".into()))?;
                    self.tasks.insert(
                        id,
                        Task {
                            frames: vec![new],
                            result: None,
                            effects: Effects::default(),
                        },
                    );
                    self.bind_step(actor, &s.out, vec![Data::Task(id, outputs)])?;
                    effect = Effect::Spawn(id);
                }
                Op::Simple(op) if op == "join" => {
                    let Data::Task(id, _) = args[0] else {
                        return fail("runtime.task");
                    };
                    let result = self.tasks[&id]
                        .result
                        .clone()
                        .ok_or_else(|| Error("schedule.disabled".into()))?;
                    self.bind_step(actor, &s.out, result)?;
                    effect = Effect::Join(id);
                }
                Op::Store(t) => {
                    let p = args[0].ptr()?.clone();
                    let range = self.access(actor, &p, t, true)?;
                    let bytes = encode(&args[1])?;
                    let a = self.allocations.get_mut(&p.allocation).unwrap();
                    a.bytes[range.clone()].copy_from_slice(&bytes);
                    a.initialized[range].fill(true);
                    self.bind_step(actor, &s.out, vec![])?;
                    effect = Effect::Store(p, bytes);
                }
                Op::Load(t) => {
                    let p = args[0].ptr()?.clone();
                    let range = self.access(actor, &p, t, false)?;
                    let bytes = self.allocations[&p.allocation].bytes[range].to_vec();
                    let value = decode(t, &bytes)?;
                    self.bind_step(actor, &s.out, vec![value])?;
                    effect = Effect::Load(p, bytes);
                }
                _ => {
                    let out = self.compute(&s.op, &args)?;
                    self.bind_step(actor, &s.out, out)?;
                    effect = Effect::None;
                }
            }
        } else {
            site = block.site.clone();
            match &block.term {
                Term::Go(e) => {
                    self.edge(actor, &f, e, &frame.locals)?;
                    effect = Effect::None;
                }
                Term::If(v, a, b) => {
                    let Data::Bool(yes) = eval(v, &frame.locals)? else {
                        return fail("runtime.condition");
                    };
                    self.edge(actor, &f, if yes { a } else { b }, &frame.locals)?;
                    effect = Effect::Branch(yes);
                }
                Term::Ret(v) => {
                    let values = v
                        .iter()
                        .map(|v| eval(v, &frame.locals))
                        .collect::<Result<Vec<_>>>()?;
                    let t = self.tasks.get_mut(&actor).unwrap();
                    let old = t.frames.pop().unwrap();
                    if let Some(caller) = t.frames.last_mut() {
                        for ((n, _), v) in old.return_to.into_iter().zip(values.iter().cloned()) {
                            caller.locals.insert(n, v);
                        }
                        effect = Effect::Return(values);
                    } else {
                        t.result = Some(values.clone());
                        effect = Effect::Exit(values);
                    }
                }
                Term::TryAlloc(..) => return fail("unsupported.pool-model"),
            }
        }
        self.tick = self
            .tick
            .checked_add(1)
            .ok_or_else(|| Error("unresolved.tick-bound".into()))?;
        self.trace.push(Event {
            tick: self.tick,
            actor,
            function: frame.function,
            site,
            effect,
        });
        Ok(())
    }
    fn bind_step(&mut self, actor: u64, out: &[Binding], values: Vec<Data>) -> Result<()> {
        if out.iter().map(|b| b.1.clone()).collect::<Vec<_>>()
            != values.iter().map(Data::ty).collect::<Vec<_>>()
        {
            return fail("runtime.result-types");
        }
        let fr = self
            .tasks
            .get_mut(&actor)
            .unwrap()
            .frames
            .last_mut()
            .unwrap();
        for ((n, _), v) in out.iter().zip(values) {
            fr.locals.insert(n.clone(), v);
        }
        fr.step += 1;
        Ok(())
    }
    fn edge(
        &mut self,
        actor: u64,
        f: &Function,
        e: &Edge,
        env: &BTreeMap<String, Data>,
    ) -> Result<()> {
        let index = f
            .blocks
            .iter()
            .position(|b| b.name == e.target)
            .ok_or_else(|| Error("runtime.edge".into()))?;
        let values = e
            .args
            .iter()
            .map(|v| eval(v, env))
            .collect::<Result<Vec<_>>>()?;
        let locals = f.blocks[index]
            .params
            .iter()
            .map(|b| b.0.clone())
            .zip(values)
            .collect();
        let fr = self
            .tasks
            .get_mut(&actor)
            .unwrap()
            .frames
            .last_mut()
            .unwrap();
        fr.block = index;
        fr.step = 0;
        fr.locals = locals;
        Ok(())
    }
    fn compute(&self, op: &Op, args: &[Data]) -> Result<Vec<Data>> {
        let value = match op {
            Op::Cast(t) => Data::Int(*t, t.check(args[0].integer_value()?.1.clone())?),
            Op::Bits(t) => Data::Int(*t, t.wrap(args[0].integer_value()?.1.clone())),
            Op::Simple(s) => match s.as_str() {
                "eq" => Data::Bool(args[0] == args[1]),
                "lt" | "le" => {
                    let a = args[0].integer_value()?.1;
                    let b = args[1].integer_value()?.1;
                    Data::Bool(if s == "lt" { a < b } else { a <= b })
                }
                "select" => {
                    let Data::Bool(b) = args[0] else {
                        return fail("runtime.bool");
                    };
                    args[if b { 1 } else { 2 }].clone()
                }
                "off" => {
                    let p = args[0].ptr()?;
                    let a = self.pointer(p)?;
                    let n = BigInt::from(p.offset) + args[1].integer_value()?.1;
                    if n < BigInt::zero() || n > BigInt::from(a.bytes.len()) {
                        return fail("memory.position");
                    }
                    Data::Ptr(Pointer {
                        allocation: p.allocation,
                        offset: n.to_u64().unwrap(),
                    })
                }
                "pos" => {
                    let p = args[0].ptr()?;
                    self.pointer(p)?;
                    Data::integer("u64", p.offset)?
                }
                "inv" => match &args[0] {
                    Data::Bool(x) => Data::Bool(!x),
                    Data::Int(t, n) => Data::Int(*t, t.wrap(!n)),
                    _ => return fail("runtime.inv"),
                },
                "and" | "or" | "xor" if matches!(args[0], Data::Bool(_)) => {
                    let (Data::Bool(a), Data::Bool(b)) = (&args[0], &args[1]) else {
                        return fail("runtime.bool");
                    };
                    Data::Bool(match s.as_str() {
                        "and" => *a && *b,
                        "or" => *a || *b,
                        _ => *a ^ *b,
                    })
                }
                "add" | "sub" | "mul" | "addw" | "subw" | "mulw" | "div" | "rem" | "and" | "or"
                | "xor" => {
                    let (t, a) = args[0].integer_value()?;
                    Data::Int(*t, binary(s, *t, a, args[1].integer_value()?.1)?)
                }
                "shl" | "lsr" | "asr" => {
                    let (t, a) = args[0].integer_value()?;
                    Data::Int(*t, shift(s, *t, a, args[1].integer_value()?.1)?)
                }
                _ => return fail(format!("unsupported.runtime-op:{s}")),
            },
            _ => return fail("unsupported.runtime-service-or-resource-model"),
        };
        Ok(vec![value])
    }
    pub fn run_isolated(&mut self, budget: u64) -> Result<()> {
        for _ in 0..budget {
            if self.tasks[&0].result.is_some() {
                return Ok(());
            }
            let enabled = self
                .tasks
                .keys()
                .copied()
                .filter(|id| self.enabled(*id).unwrap_or(false))
                .collect::<Vec<_>>();
            if enabled.is_empty() {
                return fail("runtime.deadlock");
            }
            if enabled.len() != 1 {
                return fail("unresolved.schedule-required");
            }
            self.step(enabled[0])?;
        }
        if self.tasks[&0].result.is_some() {
            Ok(())
        } else {
            fail("unresolved.step-budget")
        }
    }
}
fn eval(v: &Value, e: &BTreeMap<String, Data>) -> Result<Data> {
    match v {
        Value::Local(n) => e
            .get(n)
            .cloned()
            .ok_or_else(|| Error("runtime.local".into())),
        Value::Int(t, n) => Ok(Data::Int(*t, n.clone())),
        Value::Bool(b) => Ok(Data::Bool(*b)),
    }
}
fn encode(v: &Data) -> Result<Vec<u8>> {
    match v {
        Data::Bool(b) => Ok(vec![u8::from(*b)]),
        Data::Int(t, n) => {
            let n = if n < &BigInt::zero() {
                n + (BigInt::one() << t.width)
            } else {
                n.clone()
            };
            let (_, mut bytes) = n.to_bytes_le();
            bytes.resize(t.width as usize / 8, 0);
            Ok(bytes)
        }
        _ => fail("runtime.encode"),
    }
}
fn decode(t: &Type, b: &[u8]) -> Result<Data> {
    match t {
        Type::Bool => match b[0] {
            0 => Ok(Data::Bool(false)),
            1 => Ok(Data::Bool(true)),
            _ => fail("memory.bool-encoding"),
        },
        Type::Int(t) => Ok(Data::Int(
            *t,
            t.wrap(BigInt::from_bytes_le(num_bigint::Sign::Plus, b)),
        )),
        _ => fail("runtime.decode"),
    }
}
