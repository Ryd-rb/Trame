use super::*;

impl<'a> Cursor<'a> {
    fn end(&self) -> Result<&'a Term> {
        if self.pos != self.block.steps.len() {
            return Err(format!("extra step in {} at {}", self.block.name, self.pos));
        }
        Ok(&self.block.term)
    }
    fn jump(&self) -> Result<&'a str> {
        let Term::Go(edge) = self.end()? else {
            return Err("expected jump".into());
        };
        self.vars.supplies(edge)?;
        Ok(&edge.target)
    }
    fn split(&self, test: &Value) -> Result<(&'a Edge, &'a Edge)> {
        let Term::If(actual, yes, no) = self.end()? else {
            return Err("expected branch".into());
        };
        require(
            test == actual && yes.target != no.target,
            "condition or destinations",
        )?;
        self.vars.supplies(yes)?;
        Ok((yes, no))
    }
}

impl<'a> Graph<'a> {
    pub(super) fn check(&mut self, f: &Function, entry: &'a Block) -> Result<()> {
        let mut vars = Env::default();
        require(entry.params.len() == f.params.len(), "entry arity")?;
        for (n, (local, _)) in f.params.iter().zip(&entry.params) {
            vars.declare(n, Value::Local(local.clone()))?;
        }
        self.seen.insert(&entry.name);
        let start = Cursor {
            block: entry,
            pos: 0,
            vars,
        };
        require(self.walk(start, &f.body)?.is_none(), "missing return")
    }

    // Only syntactic loop backs may target previously consumed blocks.
    // The target label and full tuple are checked at the back edge.
    fn open(&mut self, label: &str, mut vars: Env) -> Result<Cursor<'a>> {
        let &block = self.blocks.get(label).ok_or("missing block")?;
        require(self.seen.insert(&block.name), "unexpected re-entry")?;
        require(vars.values.len() == block.params.len(), "edge arity")?;
        for (v, (n, _)) in vars.values.values_mut().zip(&block.params) {
            *v = Value::Local(n.clone());
        }
        Ok(Cursor {
            block,
            pos: 0,
            vars,
        })
    }

    fn walk(&mut self, mut c: Cursor<'a>, items: &Body) -> Result<Option<Cursor<'a>>> {
        let keep = c.vars.keys.len();
        for (i, s) in items.iter().enumerate() {
            use Statement::*;
            match s {
                Let(name, x) => {
                    let value = c.eval(x, self.source)?;
                    c.vars.declare(name, value)?;
                }
                Set(slot, x) => {
                    let value = c.eval(x, self.source)?;
                    c.vars.assign(*slot, value)?;
                }
                Eval(x) => c.effect(x, self.source)?,
                Return(x) => {
                    let values = c.expression(x, self.source)?;
                    let Term::Ret(actual) = c.end()? else {
                        return Err("return replaced".into());
                    };
                    require(
                        i + 1 == items.len() && actual == &values,
                        "return operands or trailing statements",
                    )?;
                    return Ok(None);
                }
                If(_, test, yes, no, explicit) => {
                    let v = c.eval(test, self.source)?;
                    let (t, f) = c.split(&v)?;
                    c.vars.supplies(f)?;
                    let first = self.open(&t.target, c.vars.clone())?;
                    let left = self.walk(first, yes)?;
                    let join = if *explicit {
                        let second = self.open(&f.target, c.vars.clone())?;
                        let right = self.walk(second, no)?;
                        match (left, right) {
                            (None, None) => {
                                require(i + 1 == items.len(), "body after two returns")?;
                                return Ok(None);
                            }
                            (Some(one), None) | (None, Some(one)) => one.jump()?,
                            (Some(a), Some(b)) => {
                                let x = a.jump()?;
                                require(b.jump()? == x, "split continuation")?;
                                x
                            }
                        }
                    } else {
                        if let Some(a) = left {
                            require(a.jump()? == f.target, "wrong implicit continuation")?;
                        }
                        &f.target
                    };
                    c = self.open(join, c.vars)?;
                }
                While(_, test, body) => {
                    let head = c.jump()?;
                    let mut header = self.open(head, c.vars)?;
                    let v = header.eval(test, self.source)?;
                    c = self.iteration(header, v, body, None)?;
                }
                For(_, name, start, limit, body) => {
                    let initial = c.eval(start, self.source)?;
                    let upper = c.eval(limit, self.source)?;
                    let hidden = format!("#{name}");
                    c.vars.declare(name, initial)?;
                    require(
                        c.vars.values.insert(hidden.clone(), upper).is_none(),
                        "counter limit collision",
                    )?;
                    let head = c.jump()?;
                    let mut header = self.open(head, c.vars)?;
                    let args = [
                        header.vars.values[name].clone(),
                        header.vars.values[&hidden].clone(),
                    ];
                    let v = header.simple("lt", &args)?;
                    c = self.iteration(header, v, body, Some((name, &hidden)))?;
                }
            }
        }
        c.vars.truncate(keep);
        Ok(Some(c))
    }

    fn iteration(
        &mut self,
        header: Cursor<'a>,
        test: Value,
        body: &Body,
        counter: Option<(&str, &str)>,
    ) -> Result<Cursor<'a>> {
        let (again, finish) = header.split(&test)?;
        let inner = self.open(&again.target, header.vars.clone())?;
        if let Some(mut tail) = self.walk(inner, body)? {
            if let Some((name, _)) = counter {
                let current = tail.vars.values[name].clone();
                let next = tail.simple("add", &[current, expressions::number("i32", 1)])?;
                tail.vars.values.insert(name.to_owned(), next);
            }
            require(
                tail.jump()? == header.block.name,
                "loop does not return to its test",
            )?;
        }
        let mut outer = header.vars;
        if let Some((name, bound)) = counter {
            require(outer.keys.pop().as_deref() == Some(name), "counter scope")?;
            outer.values.remove(name);
            outer.values.remove(bound);
        }
        outer.supplies(finish)?;
        self.open(&finish.target, outer)
    }
}
