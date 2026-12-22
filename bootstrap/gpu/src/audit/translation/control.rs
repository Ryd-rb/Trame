//! Replay lexical scopes while reading the structured binary edges. A block
//! has either a final return or one known predecessor for its continuation.
use super::*;

impl Reader<'_> {
    fn mark(&mut self, expected: Option<u32>) -> Result<()> {
        let [id] = self.need(Op::Label)? else {
            return Err("block label".into());
        };
        require(
            expected.is_none_or(|n| n == *id),
            "wrong branch destination",
        )?;
        self.label = *id;
        Ok(())
    }
    pub(super) fn begin(&mut self, result: Kind, keys: &[Kind]) -> Result<(u32, Vec<Ref>)> {
        let [ty, id, 0, _] = self.need(Op::Function)? else {
            return Err("function header".into());
        };
        require(self.dict.kind(*ty)? == result, "return type")?;
        let mut args = Vec::new();
        for &kind in keys {
            args.push(self.value(Op::FunctionParameter, kind, &[])?);
        }
        self.mark(None)?;
        Ok((*id, args))
    }
    pub(super) fn procedure(&mut self, row: &[Value]) -> Result<()> {
        let [tag, func, raw, ret, statements] = row else {
            return Err("source function".into());
        };
        let name = text(func)?;
        require(
            text(tag)? == "fn" && !self.dict.functions.contains_key(name),
            "source function declaration",
        )?;
        let (pairs, excess) = array(raw)?.as_chunks::<2>();
        require(excess.is_empty() && pairs.len() <= 32, "source parameters")?;
        let params = pairs
            .iter()
            .map(|p| annotation(&p[1]))
            .collect::<Result<Vec<_>>>()?;
        let result = annotation(ret)?;
        let (id, values) = self.begin(result, &params)?;
        let mut state = Locals::new();
        for ([key, _], r) in pairs.iter().zip(values) {
            require(
                state.insert(text(key)?.to_string(), r).is_none(),
                "repeated parameter",
            )?;
        }
        let end = self
            .block(&mut state, array(statements)?, result, &Set::new())
            .map_err(|e| format!("{name}: {e}"))?;
        require(end.is_none(), "missing final return")?;
        self.effect(Op::FunctionEnd, &[])?;
        self.dict
            .functions
            .insert(name.to_string(), Procedure { id, result, params });
        self.summary.functions += 1;
        Ok(())
    }
    fn block(
        &mut self,
        env: &mut Locals,
        statements: &[Value],
        result: Kind,
        counters: &Set<String>,
    ) -> Result<Option<u32>> {
        for (i, s) in statements.iter().enumerate() {
            self.spend()?;
            let [op, args @ ..] = array(s)? else {
                return Err("empty statement".into());
            };
            match (text(op)?, args) {
                (mode @ ("let" | "set"), [n, value]) => {
                    let key = text(n)?;
                    let reference = self.term(value, env)?;
                    let valid = match env.get(key) {
                        None => mode == "let" && env.len() < 128,
                        Some(old) => {
                            mode == "set" && old.kind == reference.kind && !counters.contains(key)
                        }
                    };
                    require(valid, "source binding")?;
                    env.insert(key.to_string(), reference);
                }
                ("ret", [value]) => {
                    let r = self.term(value, env)?;
                    require(i + 1 == statements.len() && r.kind == result, "return site")?;
                    self.effect(Op::ReturnValue, &[r.id])?;
                    return Ok(None);
                }
                ("for", [n, low, high, body]) => {
                    let (key, start, end) = (text(n)?, integer(low)?, integer(high)?);
                    require(
                        start < end
                            && end - start <= 64
                            && !env.contains_key(key)
                            && env.len() < 128,
                        "source loop",
                    )?;
                    let mut fixed = counters.clone();
                    fixed.insert(key.to_string());
                    for index in start..end {
                        self.spend()?;
                        let mut local = env.clone();
                        local.insert(key.to_string(), self.dict.literal(Word, index)?);
                        require(
                            self.block(&mut local, array(body)?, result, &fixed)?
                                .is_some(),
                            "premature loop exit",
                        )?;
                        for (name, value) in env.iter_mut() {
                            *value = local[name];
                        }
                    }
                }
                ("if", [test, positive, rest @ ..]) if rest.len() <= 1 => {
                    let c = self.term(test, env)?;
                    require(c.kind == Predicate, "branch condition")?;
                    let [merge, 0] = self.need(Op::SelectionMerge)? else {
                        return Err("missing merge label".into());
                    };
                    let [cond, t, f] = self.need(Op::BranchConditional)? else {
                        return Err("missing branch edges".into());
                    };
                    require(
                        *cond == c.id && t != f && f != merge && t != merge,
                        "branch condition or destination",
                    )?;
                    self.summary.decisions += 1;
                    let negative = match rest {
                        [] => &[][..],
                        [v] => array(v)?,
                        _ => return Err("source branch".into()),
                    };
                    let mut continuing = Vec::new();
                    for (dst, body) in [(*t, array(positive)?), (*f, negative)] {
                        self.mark(Some(dst))?;
                        let mut local = env.clone();
                        if let Some(pred) = self.block(&mut local, body, result, counters)? {
                            self.effect(Op::Branch, &[*merge])?;
                            continuing.push((pred, local));
                        }
                    }
                    self.mark(Some(*merge))?;
                    // A phi must choose the value produced on its own
                    // incoming edge. A returning arm cannot supply a value.
                    for (key, value) in env.iter_mut() {
                        *value = match continuing.as_slice() {
                            [(_, only)] => only[key],
                            [(_, a), (_, b)] if a[key] == b[key] => a[key],
                            [(first, a), (second, b)] => {
                                self.summary.merges += 1;
                                self.value(
                                    Op::Phi,
                                    value.kind,
                                    &[a[key].id, *first, b[key].id, *second],
                                )?
                            }
                            _ => return Err("invalid control join".into()),
                        };
                    }
                    require(!continuing.is_empty(), "no continuing branch")?;
                }
                _ => return Err("unsupported source statement".into()),
            }
        }
        Ok(Some(self.label))
    }
}
