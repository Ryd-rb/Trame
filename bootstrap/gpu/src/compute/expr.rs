use super::flow::Env;
use super::*;
use spirv::GLOp;

impl Builder<'_> {
    fn literal(&mut self, v: &Value) -> Result<Term> {
        Ok(match v {
            Value::Bool(b) => flag(self.bin.boolean(*b)),
            Value::Number(_) => word(self.bin.int(positive(v)?)),
            Value::Array(values) => match values.as_slice() {
                [op, x] if name(op)? == "hex" => word(self.bin.int(hex(x)?)),
                [op, args @ ..] if name(op)? == "bits" && (1..=32).contains(&args.len()) => {
                    let mut mask = 0;
                    for p in args {
                        let p = p
                            .as_str()
                            .and_then(|n| self.program.constants.get(n))
                            .unwrap_or(p);
                        mask |= 1u32
                            .checked_shl(positive(p)?)
                            .ok_or("invalid bit position")?;
                    }
                    word(self.bin.int(mask))
                }
                _ => return Err("invalid constant".into()),
            },
            _ => return Err("expected constant".into()),
        })
    }
    /// Never manufacture an out-of-range pointer, even for an unused value.
    /// No invalid store is redirected to an otherwise valid location.
    pub fn access(
        &mut self,
        op: &str,
        array: Term,
        index: u32,
        value: Option<u32>,
    ) -> Result<Term> {
        let slot = array.expect(if op == "get" { Ty::View } else { Ty::Buf })?;
        let res = self.buffers[&slot];
        if value.is_some() && res.ty != Ty::Buf {
            return Err("read-only storage".into());
        }
        let len = self.bin.int(res.words);
        let valid = self.op(Op::ULessThan, BOOL, &[index, len]);
        let zero = self.bin.int(0);
        let safe = self.op(Op::Select, I32, &[valid, index, zero]);
        let yes = self.bin.id();
        let bad = self.bin.id();
        let done = self.bin.id();
        self.arms(valid, yes, bad, done);
        self.label(yes);
        let ptr = self.address(slot, safe);
        let mut read = 0;
        if let Some(value) = value {
            if op == "put" {
                self.store(ptr, value);
            } else {
                let atom = match op {
                    "atomAdd" => Op::AtomicIAdd,
                    "atomMin" => Op::AtomicSMin,
                    "atomMax" => Op::AtomicSMax,
                    "atomOr" => Op::AtomicOr,
                    "atomAnd" => Op::AtomicAnd,
                    "atomXor" => Op::AtomicXor,
                    _ => return Err("unknown atomic".into()),
                };
                let scope = self.bin.int(if slot == SHARED { 2 } else { 1 });
                self.op(atom, I32, &[ptr, scope, zero, value]);
            }
        } else {
            read = self.load(I32, ptr);
        }
        self.jump(done);
        self.label(bad);
        let error = self.bin.int(self.layout.private_words() - 1);
        let fault = self.address(self.layout.storage.len() as u32, error);
        let one = self.bin.int(1);
        self.op(Op::AtomicOr, I32, &[fault, one, zero, one]);
        self.jump(done);
        self.label(done);
        Ok(if value.is_some() {
            VOID_TERM
        } else {
            word(self.op(Op::Phi, I32, &[read, yes, zero, bad]))
        })
    }
    pub fn builtin(&mut self, kind: BuiltIn, axis: u32) -> u32 {
        let var = self.bin.input(kind);
        let vec = self.load(VEC, var);
        self.op(Op::CompositeExtract, I32, &[vec, axis])
    }
    pub fn expr(&mut self, env: &Env, v: &Value) -> Result<Term> {
        let compute = self.program.functions[self.current].compute;
        if let Some(n) = v.as_str() {
            if let Some(var) = env.get(n) {
                let mut t = var.value;
                if t.ty.scalar() {
                    t.id = self.load(t.ty.id(), t.id)
                }
                return Ok(t);
            }
            if let Some(c) = self.program.constants.get(n) {
                return self.literal(c);
            }
            if self.is_entry
                && let Some(&binding) = self.names.get(n)
            {
                return Ok(binding);
            }
            return Err(format!("undeclared name {n}"));
        }
        if !v.is_array() {
            return self.literal(v);
        }
        let (op, operands) = list(v)?.split_first().ok_or("empty expression")?;
        let op = name(op)?;
        if operands.len() > 64 {
            return Err("operand limit".into());
        }
        if op == "hex" {
            return self.literal(v);
        }
        if compute && matches!(op, "gid" | "group" | "local" | "groups") {
            let [axis] = operands else {
                return Err("expected dimension".into());
            };
            let axis = number(axis)?;
            if axis > 2 {
                return Err("invalid dimension".into());
            }
            let kind = match op {
                "gid" => BuiltIn::GlobalInvocationId,
                "group" => BuiltIn::WorkgroupId,
                "local" => BuiltIn::LocalInvocationId,
                _ => BuiltIn::NumWorkgroups,
            };
            return Ok(word(self.builtin(kind, axis)));
        }
        let mut args = Vec::with_capacity(operands.len());
        for v in operands {
            let arg = self.expr(env, v)?;
            if arg.ty == Ty::Unit {
                return Err(format!("void operand of {op}"));
            }
            args.push(arg)
        }
        let r = match (op, args.as_slice()) {
            ("get", [a, i]) => self.access(op, *a, i.expect(Ty::Word)?, None)?,
            ("put", [a, i, x]) => {
                self.access(op, *a, i.expect(Ty::Word)?, Some(x.expect(Ty::Word)?))?
            }
            ("atomAdd" | "atomMin" | "atomMax" | "atomOr" | "atomAnd" | "atomXor", [a, i, x])
                if compute =>
            {
                self.access(op, *a, i.expect(Ty::Word)?, Some(x.expect(Ty::Word)?))?
            }
            ("popcount", [x]) if compute => {
                word(self.op(Op::BitCount, I32, &[x.expect(Ty::Word)?]))
            }
            ("firstbit", [x]) if compute => word(self.op(
                Op::ExtInst,
                I32,
                &[MATH, GLOp::FindILsb as u32, x.expect(Ty::Word)?],
            )),
            ("bits", values) if (1..=32).contains(&values.len()) => {
                let mut x = self.bin.int(0);
                let one = self.bin.int(1);
                for (i, p) in values.iter().enumerate() {
                    if operands[i].as_u64().is_some_and(|a| a >= 32) {
                        return Err("bit position out of range".into());
                    }
                    let n = self.bound(p.expect(Ty::Word)?, 31, 2);
                    let value = self.op(Op::ShiftLeftLogical, I32, &[one, n]);
                    x = self.op(Op::BitwiseOr, I32, &[x, value]);
                }
                word(x)
            }
            ("inv", [x]) if x.ty.scalar() => Term {
                ty: x.ty,
                id: self.op(
                    if x.ty == Ty::Flag {
                        Op::LogicalNot
                    } else {
                        Op::Not
                    },
                    x.ty.id(),
                    &[x.id],
                ),
            },
            ("select", [p, t, f]) if t.ty.scalar() && f.ty == t.ty => Term {
                ty: t.ty,
                id: self.op(Op::Select, t.ty.id(), &[p.expect(Ty::Flag)?, t.id, f.id]),
            },
            ("and" | "or" | "xor" | "eq" | "ne", [a, b])
                if a.ty == Ty::Flag && b.ty == Ty::Flag =>
            {
                let which = match op {
                    "and" => Op::LogicalAnd,
                    "or" => Op::LogicalOr,
                    "eq" => Op::LogicalEqual,
                    _ => Op::LogicalNotEqual,
                };
                flag(self.op(which, BOOL, &[a.id, b.id]))
            }
            ("neg" | "abs", [x]) => {
                let x = x.expect(Ty::Word)?;
                let low = self.bin.int(0x80000000);
                let valid = self.op(Op::INotEqual, BOOL, &[x, low]);
                self.fault(valid, 2);
                let n = self.op(Op::SNegate, I32, &[x]);
                if op == "neg" {
                    word(n)
                } else {
                    let zero = self.bin.int(0);
                    let sign = self.op(Op::SLessThan, BOOL, &[x, zero]);
                    word(self.op(Op::Select, I32, &[sign, n, x]))
                }
            }
            ("muldiv", [a, b, c]) => {
                self.bin.wide();
                let a = self.op(Op::SConvert, I64, &[a.expect(Ty::Word)?]);
                let b = self.op(Op::SConvert, I64, &[b.expect(Ty::Word)?]);
                let c = self.divisor(None, c.expect(Ty::Word)?);
                let c = self.op(Op::SConvert, I64, &[c]);
                let ab = self.op(Op::IMul, I64, &[a, b]);
                let q = self.op(Op::SDiv, I64, &[ab, c]);
                word(self.narrow(q))
            }
            (
                "add" | "sub" | "mul" | "addw" | "subw" | "mulw" | "div" | "rem" | "lt" | "le"
                | "gt" | "ge" | "eq" | "ne" | "min" | "max" | "and" | "or" | "xor" | "shl" | "lsr"
                | "asr",
                [a, b],
            ) => {
                let (a, b) = (a.expect(Ty::Word)?, b.expect(Ty::Word)?);
                if matches!(op, "shl" | "lsr" | "asr")
                    && operands[1].as_u64().is_some_and(|a| a >= 32)
                {
                    return Err("shift count out of range".into());
                }
                self.binary(op, a, b)
            }
            _ => self.call(op, &args)?,
        };
        Ok(r)
    }
    fn divisor(&mut self, a: Option<u32>, b: u32) -> u32 {
        let zero = self.bin.int(0);
        let one = self.bin.int(1);
        let mut valid = self.op(Op::INotEqual, BOOL, &[b, zero]);
        if let Some(a) = a {
            let min = self.bin.int(0x80000000);
            let neg = self.bin.int(u32::MAX);
            let x = self.op(Op::INotEqual, BOOL, &[a, min]);
            let y = self.op(Op::INotEqual, BOOL, &[b, neg]);
            let ok = self.op(Op::LogicalOr, BOOL, &[x, y]);
            valid = self.op(Op::LogicalAnd, BOOL, &[valid, ok]);
        }
        self.fault(valid, 2);
        self.op(Op::Select, I32, &[valid, b, one])
    }
    fn narrow(&mut self, x: u32) -> u32 {
        let n = self.op(Op::SConvert, I32, &[x]);
        let wide = self.op(Op::SConvert, I64, &[n]);
        let ok = self.op(Op::IEqual, BOOL, &[wide, x]);
        self.fault(ok, 2);
        n
    }
    fn binary(&mut self, op: &str, a: u32, b: u32) -> Term {
        let which = match op {
            "add" | "addw" => Op::IAdd,
            "sub" | "subw" => Op::ISub,
            "mul" | "mulw" => Op::IMul,
            "lt" => Op::SLessThan,
            "le" => Op::SLessThanEqual,
            "gt" => Op::SGreaterThan,
            "ge" => Op::SGreaterThanEqual,
            "eq" => Op::IEqual,
            "ne" => Op::INotEqual,
            "and" => Op::BitwiseAnd,
            "or" => Op::BitwiseOr,
            "xor" => Op::BitwiseXor,
            "shl" => Op::ShiftLeftLogical,
            "lsr" => Op::ShiftRightLogical,
            "asr" => Op::ShiftRightArithmetic,
            "div" => Op::SDiv,
            "rem" => Op::SRem,
            "min" | "max" => {
                let test = self.op(Op::SLessThan, BOOL, &[a, b]);
                let (x, y) = if op == "min" { (a, b) } else { (b, a) };
                return word(self.op(Op::Select, I32, &[test, x, y]));
            }
            _ => unreachable!(),
        };
        match op {
            "lt" | "le" | "gt" | "ge" | "eq" | "ne" => flag(self.op(which, BOOL, &[a, b])),
            "add" | "sub" | "mul" => {
                self.bin.wide();
                let x = self.op(Op::SConvert, I64, &[a]);
                let y = self.op(Op::SConvert, I64, &[b]);
                let wide = self.op(which, I64, &[x, y]);
                word(self.narrow(wide))
            }
            "shl" | "lsr" | "asr" => {
                let n = self.bound(b, 31, 2);
                word(self.op(which, I32, &[a, n]))
            }
            "div" | "rem" => {
                let den = self.divisor(Some(a), b);
                word(self.op(which, I32, &[a, den]))
            }
            _ => word(self.op(which, I32, &[a, b])),
        }
    }
    fn call(&mut self, n: &str, args: &[Term]) -> Result<Term> {
        let i = *self
            .program
            .indices
            .get(n)
            .ok_or_else(|| format!("invalid operation or unknown function {n}"))?;
        let f = &self.program.functions[i];
        if i >= self.current
            || f.params.len() != args.len()
            || !self.program.functions[self.current].compute && f.compute
        {
            return Err(format!("invalid call or declaration order for {n}"));
        }
        let mut args_out = vec![0];
        let mut slots = vec![];
        let mut loans = Map::new();
        for (a, (_, t)) in args.iter().zip(&f.params) {
            let id = a.expect(*t)?;
            if t.scalar() {
                args_out.push(id)
            } else {
                if let Some(prev) = loans.insert(id, *t)
                    && (prev == Ty::Buf || *t == Ty::Buf)
                {
                    return Err(format!("aliased write loan to {n}"));
                }
                slots.push(id);
            }
        }
        args_out[0] = self.request(i, slots)?;
        Ok(Term {
            ty: f.result,
            id: self.op(Op::FunctionCall, f.result.id(), &args_out),
        })
    }
}
