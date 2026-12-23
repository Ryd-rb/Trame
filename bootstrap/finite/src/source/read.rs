use super::*;

fn hex(s: &Spec) -> Result<i32> {
    let v = text(s)?;
    if v.is_empty() || v.len() > 8 || !v.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("hexadecimal word".into());
    }
    Ok(u32::from_str_radix(v, 16).map_err(|e| e.to_string())? as i32)
}

fn op(n: &str, a: &[Ty]) -> Result<(Op, Ty)> {
    use Op::*;
    use Ty::*;
    let binary = matches!(a, [Word, Word]);
    let same = matches!(a, [Word, Word] | [Bool, Bool]);
    Ok(match n {
        "add" if binary => (Add, Word),
        "sub" if binary => (Sub, Word),
        "mul" if binary => (Mul, Word),
        "addw" if binary => (AddMod, Word),
        "subw" if binary => (SubMod, Word),
        "mulw" if binary => (MulMod, Word),
        "div" if binary => (Div, Word),
        "rem" if binary => (Rem, Word),
        "muldiv" if a == [Word, Word, Word] => (ProductDiv, Word),
        "min" if binary => (Min, Word),
        "max" if binary => (Max, Word),
        "neg" if a == [Word] => (Neg, Word),
        "abs" if a == [Word] => (Abs, Word),
        "inv" if a == [Word] => (Complement, Word),
        "inv" if a == [Bool] => (Not, Bool),
        "and" if same => (And, a[0]),
        "or" if same => (Or, a[0]),
        "xor" if same => (Xor, a[0]),
        "shl" if binary => (Left, Word),
        "lsr" if binary => (Right, Word),
        "asr" if binary => (SignedRight, Word),
        "bits" if (1..=32).contains(&a.len()) && a.iter().all(|&x| x == Word) => (Mask, Word),
        "lt" if binary => (Lt, Bool),
        "le" if binary => (Le, Bool),
        "gt" if binary => (Gt, Bool),
        "ge" if binary => (Ge, Bool),
        "eq" if same => (Eq, Bool),
        "ne" if same => (Ne, Bool),
        "select" if matches!(a, [Bool, Word, Word] | [Bool, Bool, Bool]) => (Pick, a[1]),
        "get" if matches!(a, [Read | Write, Word]) => (Get, Word),
        "put" if a == [Write, Word, Word] => (Put, Void),
        _ => return Err(format!("invalid source operator {n} on {a:?}")),
    })
}

impl Source {
    pub(super) fn read_constants(&mut self, vals: &BTreeMap<String, Spec>) -> Result<()> {
        for (n, v) in vals {
            let item = match v {
                Spec::Number(_) => (natural(v)?, Ty::Word),
                Spec::Bool(b) => (i32::from(*b), Ty::Bool),
                Spec::Array(a) => match a.as_slice() {
                    [tag, value] if text(tag)? == "hex" => (hex(value)?, Ty::Word),
                    [tag, rest @ ..] if text(tag)? == "bits" && (1..=32).contains(&rest.len()) => {
                        let mut mask = 0i32;
                        for value in rest {
                            let p = match value.as_str() {
                                Some(k) => vals.get(k).ok_or("missing bit constant")?,
                                None => value,
                            };
                            mask |= 1i32.checked_shl(natural(p)? as u32).ok_or("bit position")?;
                        }
                        (mask, Ty::Word)
                    }
                    _ => return Err("source constant expression".into()),
                },
                _ => return Err("source constant".into()),
            };
            self.constants.insert(n.to_string(), item);
        }
        Ok(())
    }

    pub(super) fn declare(&mut self, f: &Spec) -> Result<()> {
        let [tag, key, params, out, body] = list(f)? else {
            return Err("source function".into());
        };
        let name = text(key)?;
        if self.functions.len() >= 1024 {
            return Err("source kernel declaration limit".into());
        }
        if text(tag)? != "fn" || self.names.contains_key(name) {
            return Err("invalid or duplicate source function".into());
        }
        let ret = Ty::parse(out)?;
        if !(ret.scalar() || ret == Ty::Void) {
            return Err("pointer escape".into());
        }
        let mut env = Scope::new();
        let mut args = Vec::new();
        let (pairs, rest) = list(params)?.as_chunks::<2>();
        if !rest.is_empty() || pairs.len() > 64 {
            return Err("source arity".into());
        }
        for [id, kind] in pairs {
            let ty = Ty::parse(kind)?;
            let n = text(id)?;
            if ty == Ty::Void
                || self.constants.contains_key(n)
                || env
                    .insert(n.into(), (args.len(), ty, ty.scalar()))
                    .is_some()
            {
                return Err("invalid source argument".into());
            }
            args.push(ty);
        }
        let mut r = Reader {
            source: self,
            depth: 1,
            ret,
            func: name,
            site: 0,
        };
        let body = r
            .body(list(body)?, env)
            .map_err(|e| format!("{name}: {e}"))?;
        let depth = r.depth;
        if depth > 64 {
            return Err("excessive source call depth".into());
        }
        self.names.insert(name.to_string(), self.functions.len());
        self.functions.push(Function {
            name: name.to_owned(),
            params: pairs
                .iter()
                .map(|p| text(&p[0]).map(str::to_owned))
                .collect::<Result<_>>()?,
            args,
            ret,
            body,
            depth,
        });
        Ok(())
    }
}
struct Reader<'a> {
    source: &'a mut Source,
    depth: usize,
    ret: Ty,
    func: &'a str,
    site: usize,
}
impl Reader<'_> {
    fn expr(&mut self, v: &Spec, env: &Scope, code: &mut Expression) -> Result<Ty> {
        match v {
            Spec::Bool(b) => {
                code.push(Token::Push(i32::from(*b), Ty::Bool));
                Ok(Ty::Bool)
            }
            Spec::Number(_) => {
                code.push(Token::Push(natural(v)?, Ty::Word));
                Ok(Ty::Word)
            }
            Spec::String(n) => {
                if let Some(&(slot, t, _)) = env.get(n) {
                    code.push(Token::Read(slot));
                    Ok(t)
                } else {
                    let &(x, t) = self
                        .source
                        .constants
                        .get(n)
                        .ok_or_else(|| format!("unbound {n}"))?;
                    code.push(Token::Push(x, t));
                    Ok(t)
                }
            }
            Spec::Array(a) => {
                let (head, rest) = a.split_first().ok_or("empty expression")?;
                let name = text(head)?;
                if rest.len() > 64 {
                    return Err("source arity".into());
                }
                if name == "hex" && rest.len() == 1 {
                    code.push(Token::Push(hex(&rest[0])?, Ty::Word));
                    return Ok(Ty::Word);
                }
                let args = rest
                    .iter()
                    .map(|x| self.expr(x, env, code))
                    .collect::<Result<Vec<_>>>()?;
                if let Some(&i) = self.source.names.get(name) {
                    let f = &self.source.functions[i];
                    if f.args.len() != args.len()
                        || !f
                            .args
                            .iter()
                            .zip(&args)
                            .all(|(param, &arg)| param.accepts(arg))
                    {
                        return Err(format!("wrong source call {name}"));
                    }
                    self.depth = self.depth.max(f.depth + 1);
                    code.push(Token::Invoke(i));
                    Ok(f.ret)
                } else {
                    let (op, ty) = op(name, &args)?;
                    code.push(Token::Apply(op, args.len()));
                    Ok(ty)
                }
            }
            _ => Err("source operand".into()),
        }
    }
    fn typed(&mut self, v: &Spec, env: &Scope, ty: Ty) -> Result<Expression> {
        let mut code = vec![];
        if self.expr(v, env, &mut code)? != ty {
            return Err(format!("expected {ty:?}"));
        }
        Ok(code)
    }
    fn insert(&self, env: &mut Scope, n: &str, ty: Ty, write: bool) -> Result<()> {
        if !ty.scalar()
            || self.source.constants.contains_key(n)
            || env.len() >= 96
            || env.insert(n.to_string(), (env.len(), ty, write)).is_some()
        {
            return Err(format!("invalid local {n}"));
        }
        Ok(())
    }
    fn decision(&mut self, tag: &str) -> usize {
        let index = self.source.sites.len();
        self.source
            .sites
            .push(format!("{} {} {tag}", self.func, self.site));
        self.site += 1;
        index
    }
    fn body(&mut self, rows: &[Spec], mut env: Scope) -> Result<Body> {
        use Statement::*;
        let mut block = Vec::new();
        for row in rows {
            let (tag, args) = list(row)?.split_first().ok_or("empty statement")?;
            let label = text(tag)?;
            block.push(match (label, args) {
                ("let", [id, v]) => {
                    let mut code = vec![];
                    let ty = self.expr(v, &env, &mut code)?;
                    self.insert(&mut env, text(id)?, ty, true)?;
                    Let(text(id)?.to_owned(), code)
                }
                ("set", [id, v]) => {
                    let &(reg, ty, true) = env.get(text(id)?).ok_or("unknown assignment")? else {
                        return Err("immutable binding".into());
                    };
                    Set(reg, self.typed(v, &env, ty)?)
                }
                ("if", [test, yes, rest @ ..]) if rest.len() <= 1 => {
                    let site = self.decision(label);
                    let cond = self.typed(test, &env, Ty::Bool)?;
                    let a = self.body(list(yes)?, env.clone())?;
                    let b = if rest.is_empty() {
                        vec![]
                    } else {
                        self.body(list(&rest[0])?, env.clone())?
                    };
                    If(site, cond, a, b, !rest.is_empty())
                }
                ("for", [id, start, end, child]) => {
                    let site = self.decision(label);
                    let lo = self.typed(start, &env, Ty::Word)?;
                    let hi = self.typed(end, &env, Ty::Word)?;
                    let mut scope = env.clone();
                    self.insert(&mut scope, text(id)?, Ty::Word, false)?;
                    For(
                        site,
                        text(id)?.to_owned(),
                        lo,
                        hi,
                        self.body(list(child)?, scope)?,
                    )
                }
                ("while", [cond, child]) => While(
                    self.decision(label),
                    self.typed(cond, &env, Ty::Bool)?,
                    self.body(list(child)?, env.clone())?,
                ),
                ("ret", []) if self.ret == Ty::Void => Return(vec![Token::Push(0, Ty::Void)]),
                ("ret", [v]) if self.ret != Ty::Void => Return(self.typed(v, &env, self.ret)?),
                _ => Eval(self.typed(row, &env, Ty::Void)?),
            });
        }
        Ok(block)
    }
}
