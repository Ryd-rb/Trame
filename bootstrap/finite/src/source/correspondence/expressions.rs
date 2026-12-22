use super::*;
use trame_systems_ir_provisional::ir::Step;

pub(super) fn number(kind: &str, x: i32) -> Value {
    Value::Int(Int::parse(kind).expect("internal integer width"), x.into())
}

impl<'a> Cursor<'a> {
    fn take(&mut self, operands: &[Value]) -> Result<&'a Step> {
        let step = self
            .block
            .steps
            .get(self.pos)
            .ok_or_else(|| format!("missing step in {} at {}", self.block.name, self.pos))?;
        self.pos += 1;
        if step.args != operands {
            return Err(format!(
                "operand mismatch in {} at {}",
                self.block.name, step.site
            ));
        }
        Ok(step)
    }
    fn output(s: &Step) -> Result<Value> {
        let [(n, _)] = s.out.as_slice() else {
            return Err("expected one result".into());
        };
        Ok(Value::Local(n.clone()))
    }
    pub(super) fn simple(&mut self, expected: &str, args: &[Value]) -> Result<Value> {
        let s = self.take(args)?;
        if !matches!(&s.op,Inst::Simple(op) if op==expected) {
            return Err(format!("{} expected {expected}, found {:?}", s.site, s.op));
        }
        Self::output(s)
    }
    fn cast(&mut self, x: &Value, target: &str) -> Result<Value> {
        let s = self.take(std::slice::from_ref(x))?;
        require(
            matches!(s.op,Inst::Cast(t) if Some(t)==Int::parse(target)),
            "cast width or sign",
        )?;
        Self::output(s)
    }

    pub(super) fn expression(&mut self, code: &Expression, source: &Source) -> Result<Vec<Value>> {
        let mut stack = Vec::new();
        for &token in code {
            match token {
                Token::Read(n) => stack.push(self.vars.get(n)?),
                Token::Push(x, ty) => match ty {
                    Ty::Bool => stack.push(Value::Bool(x != 0)),
                    Ty::Word => stack.push(number("i32", x)),
                    Ty::Void => require(code.len() == 1, "embedded void value")?,
                    _ => return Err("unexpected pointer literal".into()),
                },
                Token::Invoke(index) => {
                    let f = &source.functions[index];
                    let args = stack.split_off(
                        stack
                            .len()
                            .checked_sub(f.args.len())
                            .ok_or("call arguments")?,
                    );
                    let s = self.take(&args)?;
                    require(
                        matches!(&s.op,Inst::Call(target) if target==&f.name),
                        "callee changed",
                    )?;
                    if f.ret == Ty::Void {
                        require(s.out.is_empty(), "call returned a value")?;
                    } else {
                        stack.push(Self::output(s)?);
                    }
                }
                Token::Apply(op, width) => {
                    let args = stack
                        .split_off(stack.len().checked_sub(width).ok_or("operator arguments")?);
                    if let Some(result) = self.operator(op, &args)? {
                        stack.push(result);
                    }
                }
            }
        }
        Ok(stack)
    }
    pub(super) fn eval(&mut self, code: &Expression, source: &Source) -> Result<Value> {
        let mut r = self.expression(code, source)?;
        require(r.len() == 1, "missing value")?;
        r.pop().ok_or("expression result".into())
    }
    pub(super) fn effect(&mut self, code: &Expression, source: &Source) -> Result<()> {
        require(self.expression(code, source)?.is_empty(), "unused result")
    }

    fn operator(&mut self, op: Op, args: &[Value]) -> Result<Option<Value>> {
        use Op::*;
        let x = &args[0];
        let value = match op {
            Get | Put => {
                let wide = self.cast(&args[1], "i128")?;
                let bytes = self.simple("mulw", &[wide, number("i128", 4)])?;
                let p = self.simple("off", &[x.clone(), bytes])?;
                if op == Put {
                    let s = self.take(&[p, args[2].clone()])?;
                    require(
                        matches!(&s.op,Inst::Store(t) if *t==Type::integer("i32"))
                            && s.out.is_empty(),
                        "store width or effect",
                    )?;
                    return Ok(None);
                }
                let s = self.take(&[p])?;
                require(
                    matches!(&s.op,Inst::Load(t) if *t==Type::integer("i32")),
                    "load width",
                )?;
                Self::output(s)?
            }
            ProductDiv => {
                let a = self.cast(x, "i64")?;
                let b = self.cast(&args[1], "i64")?;
                let d = self.cast(&args[2], "i64")?;
                // The exact product of any pair of i32 inputs fits in i64.
                let product = self.simple("mulw", &[a, b])?;
                let q = self.simple("div", &[product, d])?;
                self.cast(&q, "i32")?
            }
            Mask => {
                let mut result = None;
                for position in args {
                    let count = self.cast(position, "u8")?;
                    let bit = self.simple("shl", &[number("i32", 1), count])?;
                    result = Some(match result {
                        None => bit,
                        Some(prior) => self.simple("or", &[prior, bit])?,
                    });
                }
                result.ok_or("empty bit set")?
            }
            Left | Right | SignedRight => {
                let n = &args[1];
                let count = if self
                    .block
                    .steps
                    .get(self.pos)
                    .is_some_and(|s| matches!(s.op, Inst::Cast(_)))
                {
                    self.cast(n, "u8")?
                } else {
                    let Value::Int(t, v) = n else {
                        return Err("nonliteral shift without cast".into());
                    };
                    let value = i32::try_from(v).map_err(|_| "shift literal")?;
                    require(
                        Some(*t) == Int::parse("i32") && (0..32).contains(&value),
                        "unchecked shift",
                    )?;
                    number("u8", value)
                };
                let name = if op == Left {
                    "shl"
                } else if op == Right {
                    "lsr"
                } else {
                    "asr"
                };
                self.simple(name, &[x.clone(), count])?
            }
            Neg | Abs => {
                let zero = number("i32", 0);
                let minus = self.simple("sub", &[zero.clone(), x.clone()])?;
                if op == Neg {
                    minus
                } else {
                    let negative = self.simple("lt", &[x.clone(), zero])?;
                    self.simple("select", &[negative, minus, x.clone()])?
                }
            }
            Min | Max => {
                let less = self.simple("lt", args)?;
                let first = usize::from(op == Max);
                self.simple(
                    "select",
                    &[less, args[first].clone(), args[first ^ 1].clone()],
                )?
            }
            Gt | Ge => self.simple(
                if op == Gt { "lt" } else { "le" },
                &[args[1].clone(), x.clone()],
            )?,
            Ne => {
                let equal = self.simple("eq", args)?;
                self.simple("inv", &[equal])?
            }
            Add => self.simple("add", args)?,
            Sub => self.simple("sub", args)?,
            Mul => self.simple("mul", args)?,
            AddMod => self.simple("addw", args)?,
            SubMod => self.simple("subw", args)?,
            MulMod => self.simple("mulw", args)?,
            Div => self.simple("div", args)?,
            Rem => self.simple("rem", args)?,
            And => self.simple("and", args)?,
            Or => self.simple("or", args)?,
            Xor => self.simple("xor", args)?,
            Not | Complement => self.simple("inv", args)?,
            Lt => self.simple("lt", args)?,
            Le => self.simple("le", args)?,
            Eq => self.simple("eq", args)?,
            Pick => self.simple("select", args)?,
        };
        Ok(Some(value))
    }
}
