//! Source transitions use mathematical integers. No target execution calls these rules.
use super::*;
use num_bigint::BigInt;
use num_traits::{ToPrimitive, Zero};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buffer {
    pub bytes: Vec<u8>,
    pub init: Vec<bool>,
    pub read: usize,
    pub write: usize,
}
#[derive(Clone, Debug)]
pub struct Job {
    pub args: Vec<u128>,
    pub buffers: Vec<Buffer>,
    pub fuel: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Event {
    pub write: bool,
    pub ptr: u128,
    pub bytes: Vec<u8>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Step {
    pub pc: usize,
    pub branch: Option<bool>,
    pub values: Vec<u128>,
    pub memory: Option<Event>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Run {
    pub steps: Vec<Step>,
    pub status: &'static str,
    pub fault_pc: Option<usize>,
    pub returns: Vec<u128>,
    pub buffers: Vec<Buffer>,
    pub remaining: u64,
}
impl Run {
    pub fn start(j: &Job) -> Self {
        Self {
            steps: vec![],
            status: "ok",
            fault_pc: None,
            returns: vec![],
            buffers: j.buffers.clone(),
            remaining: j.fuel,
        }
    }
    pub fn stop(mut self, pc: usize, fault: &'static str) -> Self {
        self.fault_pc = Some(pc);
        self.status = fault;
        self
    }
}
pub type Transition = std::result::Result<(Vec<u128>, Option<Event>), &'static str>;
fn eval(tag: &str, n: &Node, v: &[u128], mem: &mut [Buffer]) -> Transition {
    let t = n.args[0].ty();
    let x = v[0];
    let y = v.get(1).copied().unwrap_or_default();
    let a = t.math(x);
    let b = t.math(y);
    let out = n.out.first().copied().unwrap_or(Ty::Bool);
    let bits = |z: BigInt| (z & BigInt::from(t.mask())).to_u128().unwrap();
    let r = match tag {
        "add" => t.fit(&(a + b)).ok_or("overflow")?,
        "sub" => t.fit(&(a - b)).ok_or("overflow")?,
        "mul" => t.fit(&(a * b)).ok_or("overflow")?,
        "addw" => bits(a + b),
        "subw" => bits(a - b),
        "mulw" => bits(a * b),
        "div" | "rem" => {
            if b.is_zero() {
                return Err("division-by-zero");
            }
            let q = &a / &b;
            let d = t.fit(&q).ok_or("overflow")?;
            if tag == "div" { d } else { bits(a - q * b) }
        }
        "and" => x & y,
        "or" => x | y,
        "xor" => x ^ y,
        "inv" => x ^ t.mask(),
        "shl" | "asr" | "lsr" => {
            if y >= u128::from(t.width()) {
                return Err("shift");
            }
            let k = y as usize;
            match tag {
                "shl" => bits(a << k),
                "asr" => bits(a >> k),
                _ => x >> k,
            }
        }
        "eq" => u128::from(x == y),
        "lt" => u128::from(a < b),
        "le" => u128::from(a <= b),
        "select" => {
            if x != 0 {
                y
            } else {
                v[2]
            }
        }
        "cast" => out.fit(&a).ok_or("cast")?,
        "bits" => x,
        "pos" | "off" | "load" | "store" => {
            let i = x as u64 as usize;
            let at = (x >> 64) as usize;
            let buf = mem.get_mut(i).ok_or("identity")?;
            if at > buf.bytes.len() {
                return Err("bounds");
            }
            if tag == "pos" {
                x >> 64
            } else if tag == "off" {
                let next = (BigInt::from(at) + Ty::I(128).math(y))
                    .to_usize()
                    .filter(|&p| p <= buf.bytes.len())
                    .ok_or("bounds")?;
                (next as u128) << 64 | i as u128
            } else {
                let write = tag == "store";
                let ty = if write { n.args[1].ty() } else { out };
                let width = ty.width().div_ceil(8) as usize;
                let end = at + width;
                if end > buf.bytes.len() {
                    return Err("bounds");
                }
                if !at.is_multiple_of(width) {
                    return Err("alignment");
                }
                if end > if write { buf.write } else { buf.read } {
                    return Err("grant");
                }
                let mut val = vec![];
                if write {
                    buf.bytes[at..end].copy_from_slice(&y.to_le_bytes()[..width]);
                    buf.init[at..end].fill(true);
                } else {
                    if buf.init[at..end].contains(&false) {
                        return Err("uninitialized");
                    }
                    let mut data = [0; 16];
                    data[..width].copy_from_slice(&buf.bytes[at..end]);
                    let word = u128::from_le_bytes(data);
                    if word > ty.mask() {
                        return Err("boolean");
                    }
                    val.push(word);
                }
                return Ok((
                    val,
                    Some(Event {
                        write,
                        ptr: x,
                        bytes: buf.bytes[at..end].to_vec(),
                    }),
                ));
            }
        }
        _ => unreachable!("checked opcode"),
    };
    Ok((vec![r], None))
}
fn values(args: &[Arg], env: &[u128]) -> Vec<u128> {
    args.iter()
        .map(|arg| match arg {
            Arg::Slot(i, _) => env[*i],
            Arg::Const(x, _) => *x,
        })
        .collect()
}
pub fn run(program: &Program, job: &Job) -> Result<Run> {
    let mut env = job.args.clone();
    let mut pc = program.entry;
    let mut stack: Vec<(usize, Vec<u128>)> = vec![];
    let mut r = Run::start(job);
    loop {
        if r.remaining == 0 {
            return Ok(r.stop(pc, "fuel"));
        }
        let n = &program.code[pc];
        let args = values(&n.args, &env);
        let mut s = Step {
            pc,
            branch: None,
            values: vec![],
            memory: None,
        };
        let mut done = false;
        match &n.op {
            Op::Core(op) => match eval(op, n, &args, &mut r.buffers) {
                Ok((out, memory)) => {
                    s.memory = memory;
                    env.extend_from_slice(&out);
                    s.values = out;
                    pc += 1
                }
                Err(f) => return Ok(r.stop(pc, f)),
            },
            Op::Call(to) => {
                limit(stack.len() < 128)?;
                s.values = args.clone();
                stack.push((pc + 1, env));
                env = args;
                pc = *to
            }
            Op::If(_, _) | Op::Go(_) => {
                let e = match &n.op {
                    Op::If(a, b) => {
                        let take = args[0] != 0;
                        s.branch = Some(take);
                        if take { a } else { b }
                    }
                    Op::Go(e) => e,
                    _ => unreachable!(),
                };
                env = values(&e.args, &env);
                s.values = env.clone();
                pc = e.pc;
            }
            Op::Ret => {
                s.values = args.clone();
                if let Some((resume, mut old)) = stack.pop() {
                    old.extend(args);
                    env = old;
                    pc = resume
                } else {
                    r.returns = args;
                    done = true
                }
            }
        }
        r.remaining -= 1;
        r.steps.push(s);
        if done {
            return Ok(r);
        }
    }
}
