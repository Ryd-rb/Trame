use super::*;
#[derive(Clone, Copy)]
pub(super) enum Code {
    Add,
    Sub,
    Mul,
    AddW,
    SubW,
    MulW,
    Div,
    Rem,
    And,
    Or,
    Xor,
    Inv,
    Shl,
    Lsr,
    Asr,
    Eq,
    Lt,
    Le,
    Select,
    Cast,
    Call(usize),
}
pub(super) struct Inst {
    pub code: Code,
    pub operands: Vec<Expr>,
    pub width: Width,
}
pub(super) fn opcode(step: &Step, w: Width, names: &BTreeMap<String, usize>) -> Result<Code> {
    use Code::*;
    let code = match &step.op {
        Op::Cast(_) => Cast,
        Op::Call(n) => Call(*names.get(n).ok_or("missing pure callee")?),
        Op::Simple(op) => match op.as_str() {
            "add" => Add,
            "sub" => Sub,
            "mul" => Mul,
            "addw" => AddW,
            "subw" => SubW,
            "mulw" => MulW,
            "div" => Div,
            "rem" => Rem,
            "and" => And,
            "or" => Or,
            "xor" => Xor,
            "inv" => Inv,
            "shl" if w == Width::I32 => Shl,
            "lsr" if w == Width::I32 => Lsr,
            "asr" if w == Width::I32 => Asr,
            "eq" => Eq,
            "lt" => Lt,
            "le" => Le,
            "select" => Select,
            _ => return Err(format!("unmodeled scalar operation {op}")),
        },
        _ => return Err("non-scalar claim operation".into()),
    };
    if matches!(code, AddW | SubW | MulW | Inv) && w == Width::U8 {
        return Err("unsupported short bit operation".into());
    }
    Ok(code)
}

type Stop<T> = std::result::Result<T, &'static str>;
fn scalar(n: i128, w: Width) -> Stop<i64> {
    let bad = "checked range";
    Ok(match w {
        Width::I32 => i64::from(i32::try_from(n).map_err(|_| bad)?),
        Width::I64 => i64::try_from(n).map_err(|_| bad)?,
        Width::U8 => i64::from(u8::try_from(n).map_err(|_| bad)?),
        Width::Flag => match n {
            0 => 0,
            1 => 1,
            _ => return Err("invalid Boolean"),
        },
    })
}
fn wrap(n: i128, w: Width) -> Stop<i64> {
    match w {
        Width::I32 => Ok(i64::from(n as i32)),
        Width::I64 => Ok(n as i64),
        _ => Err("wrapping width"),
    }
}
impl Expr {
    fn value(self, regs: &[i64]) -> i64 {
        match self {
            Expr::Lit(n) => n,
            Expr::Reg(i) => regs[i],
        }
    }
}
impl Inst {
    fn pure(&self, local: &[i64]) -> Stop<i64> {
        use Code::*;
        let x = i128::from(self.operands[0].value(local));
        let y = || i128::from(self.operands[1].value(local));
        let w = self.width;
        let result = match self.code {
            Add => x + y(),
            Sub => x - y(),
            Mul => x * y(),
            AddW => return wrap(x + y(), w),
            SubW => return wrap(x - y(), w),
            MulW => return wrap(x * y(), w),
            Div | Rem => {
                let d = y();
                if d == 0 {
                    return Err("zero divisor");
                }
                let q = x / d;
                scalar(q, w)?;
                if matches!(self.code, Div) {
                    q
                } else {
                    x - q * d
                }
            }
            And => x & y(),
            Or => x | y(),
            Xor => x ^ y(),
            Inv if w == Width::Flag => 1 - x,
            Inv => !x,
            Shl | Lsr | Asr => {
                let shift = y();
                if !(0..32).contains(&shift) {
                    return Err("shift range");
                }
                match self.code {
                    Shl => return wrap(x << shift, w),
                    Lsr => return wrap(i128::from(x as u32) >> shift, w),
                    _ => x >> shift,
                }
            }
            Eq => i128::from(x == y()),
            Lt => i128::from(x < y()),
            Le => i128::from(x <= y()),
            Select => {
                if x == 1 {
                    y()
                } else {
                    i128::from(self.operands[2].value(local))
                }
            }
            Cast => x,
            Call(_) => return Err("call in arithmetic"),
        };
        scalar(result, w)
    }
}
impl Plan {
    pub(super) fn run(
        &self,
        index: usize,
        params: &[i64],
        left: &mut u64,
        depth: usize,
    ) -> Stop<i64> {
        if depth >= MAX_DEPTH {
            return Err("finite stack limit");
        }
        let mut current = 0;
        let mut local = [0i64; LOCAL_LIMIT];
        let mut temp = [0i64; ARG_LIMIT];
        local[..params.len()].copy_from_slice(params);
        loop {
            let block = &self.bodies[index].0[current];
            for (i, step) in block.steps.iter().enumerate() {
                *left = left.checked_sub(1).ok_or("finite instruction limit")?;
                let result = if let Code::Call(callee) = step.code {
                    for (dst, expr) in temp.iter_mut().zip(&step.operands) {
                        *dst = expr.value(&local);
                    }
                    self.run(callee, &temp[..step.operands.len()], left, depth + 1)?
                } else {
                    step.pure(&local)?
                };
                local[block.params + i] = result;
            }
            *left = left.checked_sub(1).ok_or("finite instruction limit")?;
            let next = match &block.end {
                End::Return(x) => return Ok(x.value(&local)),
                End::Test(c, t, f) => {
                    if c.value(&local) == 1 {
                        t
                    } else {
                        f
                    }
                }
                End::Go(e) => e,
            };
            for (dst, expr) in temp.iter_mut().zip(&next.args) {
                *dst = expr.value(&local);
            }
            local[..next.args.len()].copy_from_slice(&temp[..next.args.len()]);
            current = next.dest;
        }
    }
}
