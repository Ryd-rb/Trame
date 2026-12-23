use super::*;
#[derive(Clone, Copy)]
pub(super) struct Variable {
    pub value: Term,
    mutable: bool,
}
pub(super) type Env = Map<String, Variable>;

impl Builder<'_> {
    fn declare(&mut self, env: &mut Env, n: &str, mut value: Term, mutable: bool) -> Result<()> {
        if env.len() >= 128
            || self.program.constants.contains_key(n)
            || env.contains_key(n)
            || value.ty == Ty::Unit
            || (self.is_entry && self.names.contains_key(n))
        {
            return Err(format!("invalid or shadowed local {n}"));
        }
        if value.ty.scalar() {
            value.id = self.variable(value.ty.id(), value.id)
        }
        env.insert(n.into(), Variable { value, mutable });
        Ok(())
    }
    pub fn function(
        &mut self,
        index: usize,
        f: &Function,
        slots: &[u32],
        id: u32,
        entry: bool,
    ) -> Result<()> {
        self.current = index;
        self.is_entry = entry;
        self.returned = false;
        let types = f
            .params
            .iter()
            .map(|p| p.1)
            .filter(|t| t.scalar())
            .collect::<Vec<_>>();
        let mut values = self.start(id, f.result, &types)?.into_iter();
        if entry {
            // Charge the full bound before any lane can spend dynamic fuel.
            // A fault in a lane's own loops must never skip a collective.
            let mut available = self.entry.iterations;
            for row in &f.body {
                let args = list(row)?;
                if args.first().and_then(Value::as_str) == Some("syncFor") {
                    let [_, _, limit, _, _] = args else {
                        return Err("invalid syncFor statement".into());
                    };
                    let n = positive(limit)?;
                    if n == 0 || n > available {
                        return Err("syncFor exceeds entry loop budget or is empty".into());
                    }
                    available -= n;
                }
            }
            let count = self.bin.int(available);
            self.store(self.fuel, count);
            if self.entry.shared_words != 0 {
                self.clear_shared()
            }
        }
        let mut slots = slots.iter().copied();
        let mut env = Env::new();
        for (n, &ty) in f.params.iter().map(|(n, t)| (n, t)) {
            let source = if ty.scalar() {
                values.next()
            } else {
                slots.next()
            }
            .ok_or("specialization parameter")?;
            self.declare(&mut env, n, Term { ty, id: source }, ty.scalar())?;
        }
        if self.block(&mut env, &f.body, 0, true)? {
            return Err("missing return".into());
        }
        self.end();
        if self.bin.functions.len() > 4_194_304 {
            return Err("compute expansion limit".into());
        }
        Ok(())
    }
    fn sync(&mut self) {
        let group = self.bin.int(2);
        // AcquireRelease | WorkgroupMemory | UniformMemory.
        let mask = self.bin.int(0x148);
        self.code.put(Op::ControlBarrier, &[group, group, mask]);
    }
    fn clear_shared(&mut self) {
        let size = self.entry.local;
        let x = self.builtin(BuiltIn::LocalInvocationId, 0);
        let y = self.builtin(BuiltIn::LocalInvocationId, 1);
        let z = self.builtin(BuiltIn::LocalInvocationId, 2);
        let dx = self.bin.int(size[0]);
        let dy = self.bin.int(size[1]);
        let base = self.op(Op::IMul, I32, &[z, dy]);
        let row = self.op(Op::IAdd, I32, &[base, y]);
        let ix = self.op(Op::IMul, I32, &[row, dx]);
        let lane = self.op(Op::IAdd, I32, &[ix, x]);
        let threads = self.bin.int(size.iter().product());
        let index = self.variable(I32, lane);
        let zero = self.bin.int(0);
        let count = self.bin.int(self.entry.shared_words);
        let head = self.bin.id();
        let body = self.bin.id();
        let next = self.bin.id();
        let end = self.bin.id();
        self.jump(head);
        self.label(head);
        let i = self.load(I32, index);
        let inside = self.op(Op::ULessThan, BOOL, &[i, count]);
        self.code.put(Op::LoopMerge, &[end, next, 0]);
        self.branch(inside, body, end);
        self.label(body);
        let safe = self.op(Op::Select, I32, &[inside, i, zero]);
        let p = self.address(SHARED, safe);
        self.store(p, zero);
        self.jump(next);
        self.label(next);
        let n = self.op(Op::IAdd, I32, &[i, threads]);
        self.store(index, n);
        self.jump(head);
        self.label(end);
        self.sync()
    }
    // Only the entry's outer sequence and the direct body of a uniform
    // workgroup loop may synchronize. Branches never inherit permission.
    fn block(&mut self, env: &mut Env, body: &[Value], depth: u32, uniform: bool) -> Result<bool> {
        let mut live = true;
        for (i, s) in body.iter().enumerate() {
            if !live {
                return Err(format!("unreachable statement {}", i + 1));
            }
            if self.code.len() > 262144 {
                return Err("compute function size".into());
            }
            live = self
                .statement(env, s, depth, uniform)
                .map_err(|e| format!("{}: {e}", i + 1))?;
        }
        Ok(live)
    }
    fn statement(&mut self, env: &mut Env, s: &Value, depth: u32, uniform: bool) -> Result<bool> {
        let (op, args) = list(s)?.split_first().ok_or("empty statement")?;
        let f = &self.program.functions[self.current];
        match (name(op)?, args) {
            ("let", [n, expr]) => {
                let t = self.expr(env, expr)?;
                if !t.ty.scalar() {
                    return Err("expected scalar local".into());
                }
                self.declare(env, name(n)?, t, true)?;
            }
            ("set", [n, expr]) => {
                let var = env.get(name(n)?).ok_or("unknown local")?;
                if !var.mutable {
                    return Err("immutable binding".into());
                }
                let value = self.expr(env, expr)?.expect(var.value.ty)?;
                self.store(var.value.id, value);
            }
            ("ret", []) if f.result == Ty::Unit => {
                self.code.put(Op::Return, &[]);
                self.returned = true;
                return Ok(false);
            }
            ("ret", [expr]) if f.result.scalar() => {
                let t = self.expr(env, expr)?.expect(f.result)?;
                self.code.put(Op::ReturnValue, &[t]);
                self.returned = true;
                return Ok(false);
            }
            ("if", [test, yes]) | ("if", [test, yes, _]) => {
                let condition = self.expr(env, test)?.expect(Ty::Flag)?;
                let a = self.bin.id();
                let b = self.bin.id();
                let end = self.bin.id();
                self.arms(condition, a, b, end);
                self.label(a);
                let live_a = self.block(&mut env.clone(), list(yes)?, depth + 1, false)?;
                if live_a {
                    self.jump(end)
                }
                self.label(b);
                let live_b = if let Some(no) = args.get(2) {
                    self.block(&mut env.clone(), list(no)?, depth + 1, false)?
                } else {
                    true
                };
                if live_b {
                    self.jump(end)
                }
                self.label(end);
                if !live_a && !live_b {
                    self.code.put(Op::Unreachable, &[]);
                    return Ok(false);
                }
            }
            ("while", [_, inner]) | ("for", [_, _, _, inner]) => {
                let mut nested = env.clone();
                let range = if let [n, first, limit, _] = args {
                    let n = name(n)?;
                    let first = self.expr(env, first)?.expect(Ty::Word)?;
                    let limit = self.expr(env, limit)?.expect(Ty::Word)?;
                    self.declare(&mut nested, n, word(first), false)?;
                    Some((nested[n].value.id, limit))
                } else {
                    None
                };
                let head = self.bin.id();
                let check = self.bin.id();
                let body = self.bin.id();
                let next = self.bin.id();
                let end = self.bin.id();
                self.jump(head);
                self.label(head);
                self.code.put(Op::LoopMerge, &[end, next, 0]);
                self.jump(check);
                self.label(check);
                let test = if let Some((p, limit)) = range {
                    let n = self.load(I32, p);
                    self.op(Op::SLessThan, BOOL, &[n, limit])
                } else {
                    self.expr(env, &args[0])?.expect(Ty::Flag)?
                };
                let fuel = self.load(I32, self.fuel);
                let zero = self.bin.int(0);
                let one = self.bin.int(1);
                let remains = self.op(Op::INotEqual, BOOL, &[fuel, zero]);
                let done = self.op(Op::LogicalNot, BOOL, &[test]);
                let ok = self.op(Op::LogicalOr, BOOL, &[done, remains]);
                self.fault(ok, 4);
                let execute = self.op(Op::LogicalAnd, BOOL, &[test, remains]);
                self.branch(execute, body, end);
                self.label(body);
                let left = self.op(Op::ISub, I32, &[fuel, one]);
                self.store(self.fuel, left);
                if self.block(&mut nested, list(inner)?, depth + 1, false)? {
                    self.jump(next)
                }
                self.label(next);
                if let Some((p, _)) = range {
                    let n = self.load(I32, p);
                    let inc = self.op(Op::IAdd, I32, &[n, one]);
                    self.store(p, inc)
                }
                self.jump(head);
                self.label(end);
            }
            ("syncFor", [var, limit, flag, inner]) => {
                if !f.compute || !self.is_entry || depth != 0 || self.returned {
                    return Err("syncFor must be unconditional in an entry".into());
                }
                let slot = positive(flag)?;
                if slot >= self.entry.shared_words {
                    return Err("invalid syncFor shared index".into());
                }
                let mut nested = env.clone();
                let var = name(var)?;
                let zero = self.bin.int(0);
                let one = self.bin.int(1);
                let bound = self.bin.int(positive(limit)?);
                let at = self.bin.int(slot);
                // Keep the same independently auditable storage guard as
                // clear_shared even though both operands are literals here.
                let count = self.bin.int(self.entry.shared_words);
                let inside = self.op(Op::ULessThan, BOOL, &[at, count]);
                let safe = self.op(Op::Select, I32, &[inside, at, zero]);
                let active = self.address(SHARED, safe);
                self.declare(&mut nested, var, word(zero), false)?;
                let index = nested[var].value.id;
                let head = self.bin.id();
                let body = self.bin.id();
                let next = self.bin.id();
                let end = self.bin.id();
                self.jump(head);
                self.label(head);
                // All lanes publish their writes, then take the same snapshot.
                // No lane can change this slot until every lane has read it.
                self.sync();
                let value = self.load(I32, active);
                let enabled = self.op(Op::INotEqual, BOOL, &[value, zero]);
                let i = self.load(I32, index);
                let within = self.op(Op::ULessThan, BOOL, &[i, bound]);
                let run = self.op(Op::LogicalAnd, BOOL, &[within, enabled]);
                self.sync();
                self.code.put(Op::LoopMerge, &[end, next, 0]);
                self.branch(run, body, end);
                self.label(body);
                if !self.block(&mut nested, list(inner)?, depth + 1, true)? || self.returned {
                    return Err("no return allowed in syncFor".into());
                }
                self.jump(next);
                self.label(next);
                let inc = self.op(Op::IAdd, I32, &[i, one]);
                self.store(index, inc);
                self.jump(head);
                self.label(end);
            }
            ("barrier", []) => {
                if !self.is_entry || !uniform || self.returned {
                    return Err("barrier may diverge".into());
                }
                self.sync()
            }
            ("launch", [n, x, y, z]) => {
                if !f.compute || !self.entry.single || !self.is_entry || depth != 0 || self.returned
                {
                    return Err("indirect producer must unconditionally run once".into());
                }
                let n = name(n)?;
                let (i, launch) = self
                    .layout
                    .launches
                    .iter()
                    .enumerate()
                    .find(|(_, l)| l.name == n)
                    .ok_or("unknown indirect slot")?;
                let mut args = [0; 3];
                for (d, v) in [x, y, z].into_iter().enumerate() {
                    let a = self.expr(env, v)?.expect(Ty::Word)?;
                    args[d] = self.bound(a, launch.max[d], 8);
                }
                self.args(i as u32 * 3, &args);
                if !self.producers.insert(n.into()) {
                    return Err(format!("duplicate indirect producer for {n}"));
                }
            }
            _ => {
                self.expr(env, s)?.expect(Ty::Unit)?;
            }
        }
        Ok(true)
    }
}
