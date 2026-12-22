use super::*;

// Source work units bound this development run, independently of UM-S
// ticks. Each expression token and each repeated loop decision is charged.
struct Run<'a> {
    stack: Vec<i32>,
    left: u64,
    hits: &'a mut [u8],
    memory: &'a mut Memory,
}
type Eval<T> = std::result::Result<T, &'static str>;

fn apply(op: Op, a: &[i32], m: &mut Memory) -> Eval<i32> {
    use Op::*;
    let x = a[0];
    let overflow = "source integer fault";
    let shift = "source shift fault";
    let storage = "source array fault";
    Ok(match op {
        Add => x.checked_add(a[1]).ok_or(overflow)?,
        Sub => x.checked_sub(a[1]).ok_or(overflow)?,
        Mul => x.checked_mul(a[1]).ok_or(overflow)?,
        Div => x.checked_div(a[1]).ok_or(overflow)?,
        Rem => x.checked_rem(a[1]).ok_or(overflow)?,
        Abs => x.checked_abs().ok_or(overflow)?,
        Neg => x.checked_neg().ok_or(overflow)?,
        ProductDiv => {
            let p = i64::from(x) * i64::from(a[1]);
            let q = p.checked_div(i64::from(a[2])).ok_or(overflow)?;
            i32::try_from(q).map_err(|_| overflow)?
        }
        Min => x.min(a[1]),
        Max => x.max(a[1]),
        AddMod => x.wrapping_add(a[1]),
        SubMod => x.wrapping_sub(a[1]),
        MulMod => x.wrapping_mul(a[1]),
        Eq => i32::from(x == a[1]),
        Ne => i32::from(x != a[1]),
        Lt => i32::from(x < a[1]),
        Le => i32::from(x <= a[1]),
        Gt => i32::from(x > a[1]),
        Ge => i32::from(x >= a[1]),
        Not => i32::from(x == 0),
        Complement => !x,
        And => x & a[1],
        Or => x | a[1],
        Xor => x ^ a[1],
        Left => x.checked_shl(a[1] as u32).ok_or(shift)?,
        Right => (x as u32).checked_shr(a[1] as u32).ok_or(shift)? as i32,
        SignedRight => x.checked_shr(a[1] as u32).ok_or(shift)?,
        Mask => {
            let mut r = 0;
            for &bit in a {
                r |= 1i32.checked_shl(bit as u32).ok_or(shift)?
            }
            r
        }
        Pick => {
            if x != 0 {
                a[1]
            } else {
                a[2]
            }
        }
        Get | Put => {
            let p = m
                .get_mut(x as usize)
                .and_then(|b| b.get_mut(a[1] as usize))
                .ok_or(storage)?;
            if op == Put {
                *p = a[2].to_le_bytes();
                0
            } else {
                i32::from_le_bytes(*p)
            }
        }
    })
}
impl Run<'_> {
    fn spend(&mut self, n: u64) -> Eval<()> {
        self.left = self.left.checked_sub(n).ok_or("source evaluation limit")?;
        Ok(())
    }
    fn hit(&mut self, site: usize, b: bool) -> Eval<bool> {
        self.spend(1)?;
        self.hits[site] |= if b { 2 } else { 1 };
        Ok(b)
    }
    fn value(&mut self, code: &Source, frame: usize, expr: &Expression) -> Eval<i32> {
        self.spend(expr.len() as u64)?;
        let start = self.stack.len();
        for &token in expr {
            match token {
                Token::Read(i) => self.stack.push(self.stack[frame + i]),
                Token::Push(x, _) => self.stack.push(x),
                Token::Apply(op, arity) => {
                    let base = self.stack.len() - arity;
                    let result = apply(op, &self.stack[base..], self.memory)?;
                    self.stack.truncate(base);
                    self.stack.push(result);
                }
                Token::Invoke(index) => {
                    let result = self.invoke(code, index)?;
                    self.stack.push(result);
                }
            }
        }
        if self.stack.len() != start + 1 {
            return Err("source expression stack");
        }
        self.stack.pop().ok_or("source result")
    }
    fn invoke(&mut self, code: &Source, index: usize) -> Eval<i32> {
        let f = &code.functions[index];
        let frame = self
            .stack
            .len()
            .checked_sub(f.args.len())
            .ok_or("source arguments")?;
        let result = self
            .block(code, frame, &f.body)?
            .ok_or("source missing return")?;
        self.stack.truncate(frame);
        Ok(result)
    }
    fn block(&mut self, code: &Source, frame: usize, items: &Body) -> Eval<Option<i32>> {
        let base = self.stack.len();
        for statement in items {
            use Statement::*;
            match statement {
                Let(_, expr) => {
                    let x = self.value(code, frame, expr)?;
                    self.stack.push(x);
                }
                Set(i, expr) => {
                    let x = self.value(code, frame, expr)?;
                    self.stack[frame + i] = x;
                }
                Eval(expr) => {
                    self.value(code, frame, expr)?;
                }
                Return(expr) => return Ok(Some(self.value(code, frame, expr)?)),
                If(site, test, yes, no, _) => {
                    let take = self.value(code, frame, test)? != 0;
                    let side = if self.hit(*site, take)? { yes } else { no };
                    if let Some(result) = self.block(code, frame, side)? {
                        return Ok(Some(result));
                    }
                }
                While(site, test, body) => loop {
                    let take = self.value(code, frame, test)? != 0;
                    if !self.hit(*site, take)? {
                        break;
                    }
                    if let Some(result) = self.block(code, frame, body)? {
                        return Ok(Some(result));
                    }
                },
                For(site, _, lo, hi, body) => {
                    let mut i = self.value(code, frame, lo)?;
                    let end = self.value(code, frame, hi)?;
                    while self.hit(*site, i < end)? {
                        self.stack.push(i);
                        if let Some(result) = self.block(code, frame, body)? {
                            return Ok(Some(result));
                        }
                        self.stack.pop();
                        i += 1;
                    }
                }
            }
        }
        self.stack.truncate(base);
        Ok(None)
    }
}
impl Source {
    pub fn execute(
        &self,
        which: &str,
        memory: &mut Memory,
        budget: u64,
        log: &mut Observations,
    ) -> Result<Action> {
        if self.blocks.len() != memory.len()
            || self
                .blocks
                .iter()
                .zip(memory.iter())
                .any(|((_, n), b)| *n != b.len())
        {
            return Err("wrong source memory extents".into());
        }
        if log.outcomes.len() != self.sites.len() {
            return Err("wrong source observation size".into());
        }
        let mut r = Run {
            stack: Vec::with_capacity(256),
            left: budget,
            hits: &mut log.outcomes,
            memory,
        };
        let mut result = Action::Present;
        for cmd in self.actions.get(which).ok_or("unknown action")? {
            match cmd {
                Command::Call(i, args) => {
                    r.stack.extend(args);
                    let value = r.invoke(self, *i)?;
                    if which != "loop" {
                        result = Action::Done(value)
                    }
                }
                Command::Test(site, slot, index, a) => {
                    let taken = i32::from_le_bytes(r.memory[*slot][*index]) != 0;
                    if r.hit(*site, taken)? {
                        result = *a;
                        break;
                    }
                }
            }
        }
        log.steps = log
            .steps
            .checked_add(budget - r.left)
            .ok_or("source step count")?;
        Ok(result)
    }
    /// Separately enumerate the declared rectangles. The last coordinate
    /// advances first here. UM-S uses the opposite order and mixed radix.
    pub fn prove(&self, claims: &Report) -> Result<Observations> {
        if self.predicates.len() != claims.claims.len()
            || !(1..=64).contains(&self.predicates.len())
        {
            return Err("source claim count".into());
        }
        for ((key, axes), claim) in self.predicates.iter().zip(&claims.claims) {
            if key != &claim.function || axes != &claim.extents {
                return Err(format!("{key}: inconsistent claim or signature"));
            }
        }
        let (log, counts) = self.enumerate_predicates()?;
        for (claim, &count) in claims.claims.iter().zip(&counts) {
            if count != claim.cases {
                return Err(format!("{}: source count", claim.function));
            }
        }
        if counts.iter().sum::<u64>() != claims.cases {
            return Err("source total".into());
        }
        Ok(log)
    }

    /// Gather early development observations before a UM-S report exists.
    /// Only prove() checks agreement with the independently expanded program.
    pub fn predicate_observations(&self) -> Result<Observations> {
        self.enumerate_predicates().map(|(log, _)| log)
    }

    fn enumerate_predicates(&self) -> Result<(Observations, Vec<u64>)> {
        const LIMIT: u64 = 4_000_000_000;
        if !(1..=64).contains(&self.predicates.len()) {
            return Err("source claim count".into());
        }
        let mut log = self.observations();
        let mut r = Run {
            stack: Vec::with_capacity(256),
            left: LIMIT,
            hits: &mut log.outcomes,
            memory: &mut [],
        };
        let mut total = 0u64;
        let mut names = BTreeSet::new();
        let mut counts = Vec::with_capacity(self.predicates.len());
        for (key, axes) in &self.predicates {
            let i = *self.names.get(key).ok_or("missing source property")?;
            let f = &self.functions[i];
            if !(1..=8).contains(&axes.len())
                || axes.contains(&0)
                || f.ret != Ty::Bool
                || f.args != vec![Ty::Word; axes.len()]
                || !names.insert(key)
            {
                return Err(format!("{key}: inconsistent claim or signature"));
            }
            let mut args = vec![0i32; axes.len()];
            let mut count = 0u64;
            loop {
                r.stack.extend(&args);
                let result = r
                    .invoke(self, i)
                    .map_err(|e| format!("{key} {args:?}: {e}"))?;
                if result != 1 {
                    return Err(format!("{key} {args:?}: source counterexample"));
                }
                count += 1;
                total += 1;
                if total > super::super::MAX_CASES {
                    return Err("source case budget".into());
                }
                let mut carry = true;
                for (x, &bound) in args.iter_mut().zip(axes).rev() {
                    *x += 1;
                    if (*x as u32) < bound {
                        carry = false;
                        break;
                    }
                    *x = 0;
                }
                if carry {
                    break;
                }
            }
            counts.push(count);
        }
        log.steps = LIMIT - r.left;
        Ok((log, counts))
    }
}
