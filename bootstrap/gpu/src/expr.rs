use super::*;
use spirv::GLOp as Math;

pub(super) fn reserved(n: &str) -> bool {
    "let set ret if for get sample float int f2 f3 f4 x y z w xy xyz zw yx xzy yzx xyx add sub mul div addw subw mulw and or xor shl lsr asr lt le eq ne gt ge inv neg select abs min max clamp floor round ceil fract sin cos exp2 pow sqrt dot length mix smooth step sat".split_whitespace().any(|q|q==n)
}

impl Program {
    fn math(&mut self, ty: Ty, op: Math, terms: &[u32]) -> Term {
        self.instruction(
            ty,
            Op::ExtInst,
            &[&[self.bin.math, op as u32][..], terms].concat(),
        )
    }
    fn lanes(&mut self, v: Term, s: &str) -> Result<Term> {
        let ty = Ty::vector(s.len())?;
        if v.ty.lanes() < 2 {
            return Err("expected vector".into());
        }
        let mut pick = vec![];
        for c in s.bytes() {
            let i = b"xyzw"
                .iter()
                .position(|&b| b == c)
                .ok_or("invalid component")?;
            if i >= v.ty.lanes() {
                return Err("component out of range".into());
            }
            pick.push(i as u32);
        }
        Ok(if s.len() == 1 {
            self.instruction(ty, Op::CompositeExtract, &[v.id, pick[0]])
        } else {
            self.instruction(ty, Op::VectorShuffle, &[&[v.id, v.id][..], &pick].concat())
        })
    }
    fn splat(&mut self, t: Term, ty: Ty) -> Result<Term> {
        if t.ty == ty {
            return Ok(t);
        }
        if ty.lanes() < 2 || t.ty != Ty::Float {
            return Err("incompatible shapes".into());
        }
        Ok(self.instruction(ty, Op::CompositeConstruct, &vec![t.id; ty.lanes()]))
    }
    fn word(&mut self, buffer: u32, count: u32, index: Term) -> Result<Term> {
        let i = index.expect(Ty::Int)?.id;
        let zero = self.bin.constant(Ty::Int, 0).id;
        let end = self.bin.constant(Ty::Int, count).id;
        // An unsigned comparison also excludes every negative subscript.
        // Never form a reference to an inaccessible word, even if discarded.
        let ok = self.instruction(Ty::Bool, Op::ULessThan, &[i, end]);
        let safe = self.instruction(Ty::Int, Op::Select, &[ok.id, i, zero]);
        let t = self.bin.ty(Ty::Int);
        let ptr = self.bin.ptr(Class::StorageBuffer, t);
        let p = self.bin.id();
        self.bin
            .code
            .put(Op::AccessChain, &[ptr, p, buffer, zero, safe.id]);
        let read = self.instruction(Ty::Int, Op::Load, &[p]);
        Ok(self.instruction(Ty::Int, Op::Select, &[ok.id, read.id, zero]))
    }
    pub(super) fn expr(&mut self, vars: &Scope, value: &Value) -> Result<Term> {
        self.spend()?;
        if let Some(b) = value.as_bool() {
            return Ok(self.bin.constant(Ty::Bool, b as u32));
        }
        if let Some(n) = value.as_u64() {
            if n > i32::MAX as u64 {
                return Err("i32 literal range".into());
            }
            return Ok(self.bin.constant(Ty::Int, n as u32));
        }
        if let Some(text) = value.as_str() {
            if let Some(f) = text.strip_prefix('f')
                && let Ok(v) = f.parse::<f32>()
            {
                if !v.is_finite() {
                    return Err("nonfinite float".into());
                }
                return Ok(self.bin.constant(Ty::Float, v.to_bits()));
            }
            let (n, suffix) = text.split_once('.').unwrap_or((text, ""));
            let t = *vars.get(n).ok_or_else(|| format!("unknown variable {n}"))?;
            return if suffix.is_empty() && n == text {
                Ok(t)
            } else {
                self.lanes(t, suffix)
            };
        }
        let (tag, operands) = list(value)?
            .split_first()
            .ok_or("empty graphics expression")?;
        let op = tag.as_str().ok_or("expected graphics operation")?;
        if operands.len() > 32 {
            return Err("too many GPU operands".into());
        }
        if op == "get" || op == "sample" {
            let (id, params) = operands.split_first().ok_or("missing binding")?;
            let &(kind, buffer) = self
                .bindings
                .get(name(id)?)
                .ok_or("missing graphics binding")?;
            self.reads.insert(name(id)?.to_owned());
            return match (kind, op, params) {
                (Resource::Words(count), "get", [index]) => {
                    let index = self.expr(vars, index)?;
                    self.word(buffer, count, index)
                }
                (Resource::Image, "sample", [uv, lod]) => {
                    let uv = self.expr(vars, uv)?.expect(Ty::V2)?;
                    let level = self.expr(vars, lod)?.expect(Ty::Float)?;
                    let sampler = self.instruction(Ty::Sampled, Op::Load, &[buffer]);
                    Ok(self.instruction(
                        Ty::V4,
                        Op::ImageSampleExplicitLod,
                        &[
                            sampler.id,
                            uv.id,
                            spirv::ImageOperands::LOD.bits(),
                            level.id,
                        ],
                    ))
                }
                _ => Err("binding type or arity".into()),
            };
        }
        let mut values = Vec::new();
        for arg in operands {
            values.push(self.expr(vars, arg)?);
        }
        self.apply(op, &values).map_err(|e| format!("{op}: {e}"))
    }
    fn apply(&mut self, op: &str, values: &[Term]) -> Result<Term> {
        use Ty::*;
        let raw = values.iter().map(|t| t.id).collect::<Vec<_>>();
        if matches!(op, "f2" | "f3" | "f4") {
            let n = usize::from(op.as_bytes()[1] - b'0');
            let ty = Ty::vector(n)?;
            if values.len() == 1 {
                return self.splat(values[0], ty);
            }
            if values.iter().any(|t| t.ty.lanes() == 0)
                || values.iter().map(|t| t.ty.lanes()).sum::<usize>() != n
            {
                return Err("float constructor shape".into());
            }
            return Ok(self.instruction(ty, Op::CompositeConstruct, &raw));
        }
        if matches!(
            op,
            "x" | "y" | "z" | "w" | "xy" | "xyz" | "zw" | "yx" | "xzy" | "yzx" | "xyx"
        ) {
            let [v] = values else {
                return Err("component arity".into());
            };
            return self.lanes(*v, op);
        }
        if let Some(f) = self.functions.get(op) {
            if values.len() != f.params.len()
                || values.iter().zip(&f.params).any(|(x, t)| x.ty != *t)
            {
                return Err("signature mismatch".into());
            }
            self.depth = self.depth.max(f.depth + 1);
            self.reads.extend(f.reads.iter().cloned());
            if self.depth > 32 {
                return Err("GPU call depth".into());
            }
            return Ok(self.instruction(f.result, Op::FunctionCall, &[&[f.id][..], &raw].concat()));
        }
        let x = values.first().ok_or("missing argument")?.ty;
        match (op, values) {
            ("float", [_]) if x == Int => {
                return Ok(self.instruction(Float, Op::ConvertSToF, &raw));
            }
            ("int", [_]) if x == Float => {
                // Ordered finite interval guard makes conversion defined for
                // every input, including a non-finite intermediate.
                let lo = self.bin.constant(Float, (-2147483648f32).to_bits()).id;
                let hi = self.bin.constant(Float, 2147483648f32.to_bits()).id;
                let a = self.instruction(Bool, Op::FOrdGreaterThanEqual, &[raw[0], lo]);
                let b = self.instruction(Bool, Op::FOrdLessThan, &[raw[0], hi]);
                let ok = self.instruction(Bool, Op::LogicalAnd, &[a.id, b.id]);
                let zero = self.bin.constant(Float, 0).id;
                let safe = self.instruction(Float, Op::Select, &[ok.id, raw[0], zero]);
                return Ok(self.instruction(Int, Op::ConvertFToS, &[safe.id]));
            }
            ("select", [a, b, c]) if a.ty == Bool && b.ty == c.ty => {
                if b.ty.lanes() > 1 {
                    // Scalar conditions for vector OpSelect require SPIR-V 1.4.
                    let mut lanes = Vec::new();
                    for i in 0..b.ty.lanes() as u32 {
                        let l = self.instruction(Float, Op::CompositeExtract, &[b.id, i]);
                        let r = self.instruction(Float, Op::CompositeExtract, &[c.id, i]);
                        lanes.push(self.instruction(Float, Op::Select, &[a.id, l.id, r.id]).id);
                    }
                    return Ok(self.instruction(b.ty, Op::CompositeConstruct, &lanes));
                }
                return Ok(self.instruction(b.ty, Op::Select, &raw));
            }
            ("inv", [_]) if x == Bool => return Ok(self.instruction(Bool, Op::LogicalNot, &raw)),
            ("neg", [_]) if x == Int => return Ok(self.instruction(Int, Op::SNegate, &raw)),
            ("and" | "or" | "xor" | "eq" | "ne", [a, b]) if a.ty == Bool && b.ty == Bool => {
                let code = match op {
                    "and" => Op::LogicalAnd,
                    "or" => Op::LogicalOr,
                    "eq" => Op::LogicalEqual,
                    _ => Op::LogicalNotEqual,
                };
                return Ok(self.instruction(Bool, code, &raw));
            }
            (_, [a, b]) if a.ty == Int && b.ty == Int => {
                let code = match op {
                    "addw" => Op::IAdd,
                    "subw" => Op::ISub,
                    "mulw" => Op::IMul,
                    "and" => Op::BitwiseAnd,
                    "or" => Op::BitwiseOr,
                    "xor" => Op::BitwiseXor,
                    "shl" | "lsr" | "asr" => {
                        let code = match op {
                            "shl" => Op::ShiftLeftLogical,
                            "lsr" => Op::ShiftRightLogical,
                            _ => Op::ShiftRightArithmetic,
                        };
                        let mask = self.bin.constant(Int, 31).id;
                        let count = self.instruction(Int, Op::BitwiseAnd, &[b.id, mask]);
                        return Ok(self.instruction(Int, code, &[a.id, count.id]));
                    }
                    "eq" => Op::IEqual,
                    "ne" => Op::INotEqual,
                    "lt" => Op::SLessThan,
                    "le" => Op::SLessThanEqual,
                    "gt" => Op::SGreaterThan,
                    "ge" => Op::SGreaterThanEqual,
                    "min" => return Ok(self.math(Int, Math::SMin, &raw)),
                    "max" => return Ok(self.math(Int, Math::SMax, &raw)),
                    _ => return Err("integer operation".into()),
                };
                let result = if matches!(op, "eq" | "ne" | "lt" | "le" | "gt" | "ge") {
                    Bool
                } else {
                    Int
                };
                return Ok(self.instruction(result, code, &raw));
            }
            _ => (),
        }
        if values.iter().any(|v| v.ty.lanes() == 0) {
            return Err("expected float arguments".into());
        }
        let n = values.iter().map(|v| v.ty.lanes()).max().unwrap();
        let ty = Ty::vector(n)?;
        let mut wide = vec![];
        for t in values {
            wide.push(self.splat(*t, ty)?.id);
        }
        let result = match (op, values.len()) {
            ("add", 2) => self.instruction(ty, Op::FAdd, &wide),
            ("sub", 2) => self.instruction(ty, Op::FSub, &wide),
            ("mul", 2) => self.instruction(ty, Op::FMul, &wide),
            ("div", 2) => self.instruction(ty, Op::FDiv, &wide),
            ("neg", 1) => self.instruction(ty, Op::FNegate, &wide),
            ("dot", 2) if n > 1 => self.instruction(Float, Op::Dot, &wide),
            ("length", 1) if n > 1 => self.math(Float, Math::Length, &wide),
            ("lt" | "le" | "gt" | "ge" | "eq" | "ne", 2) if n == 1 => {
                let code = match op {
                    "lt" => Op::FOrdLessThan,
                    "le" => Op::FOrdLessThanEqual,
                    "gt" => Op::FOrdGreaterThan,
                    "ge" => Op::FOrdGreaterThanEqual,
                    "eq" => Op::FOrdEqual,
                    _ => Op::FOrdNotEqual,
                };
                self.instruction(Bool, code, &wide)
            }
            ("sat", 1) => {
                for bits in [0, 1f32.to_bits()] {
                    let v = self.bin.constant(Float, bits);
                    wide.push(self.splat(v, ty)?.id);
                }
                self.math(ty, Math::FClamp, &wide)
            }
            pair => {
                let code = match pair {
                    ("abs", 1) => Math::FAbs,
                    ("round", 1) => Math::RoundEven,
                    ("floor", 1) => Math::Floor,
                    ("ceil", 1) => Math::Ceil,
                    ("fract", 1) => Math::Fract,
                    ("sin", 1) => Math::Sin,
                    ("cos", 1) => Math::Cos,
                    ("exp2", 1) => Math::Exp2,
                    ("sqrt", 1) => Math::Sqrt,
                    ("min", 2) => Math::FMin,
                    ("max", 2) => Math::FMax,
                    ("pow", 2) => Math::Pow,
                    ("step", 2) => Math::Step,
                    ("smooth", 3) => Math::SmoothStep,
                    ("mix", 3) => Math::FMix,
                    ("clamp", 3) => Math::FClamp,
                    _ => return Err("unknown operation or arity".into()),
                };
                self.math(ty, code, &wide)
            }
        };
        Ok(result)
    }
}
