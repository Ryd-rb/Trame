//! Check uses against decoded definitions. Ordinary arithmetic is matched by
//! decoding the operation back to a source operator. Compound operations use
//! explicit relations on their constituent instructions.
use super::*;

impl Reader<'_> {
    pub(super) fn term(&mut self, node: &Value, env: &Locals) -> Result<Ref> {
        self.spend()?;
        self.summary.expressions += 1;
        if let Some(b) = node.as_bool() {
            return self.dict.literal(Predicate, u32::from(b));
        }
        if node.as_u64().is_some() {
            return self.dict.literal(Word, integer(node)?);
        }
        if let Some(raw) = node.as_str() {
            if let Some(n) = raw.strip_prefix('f').and_then(|s| s.parse::<f32>().ok()) {
                require(n.is_finite(), "non-finite operand")?;
                return self.dict.literal(Real(1), n.to_bits());
            }
            if let Some((key, fields)) = raw.split_once('.') {
                let v = *env.get(key).ok_or("missing source vector")?;
                return self.components(v, fields);
            }
            return env
                .get(raw)
                .copied()
                .ok_or_else(|| format!("unknown source local {raw}"));
        }
        let [head, args @ ..] = array(node)? else {
            return Err("source expression".into());
        };
        let name = text(head)?;
        require(args.len() <= 32, "expression arity")?;
        match (name, args) {
            ("get", [key, index]) => {
                let &(descriptor, Resource::Words(_)) = self
                    .dict
                    .globals
                    .get(text(key)?)
                    .ok_or("missing word binding")?
                else {
                    return Err("source word descriptor".into());
                };
                let offset = self.term(index, env)?;
                // check_storage binds the remaining use-def chain and exact
                // array length. The source must name both the buffer and index.
                let [_, _, i, _] = self.need(Op::ULessThan)? else {
                    return Err("missing index guard".into());
                };
                require(offset.kind == Word && *i == offset.id, "wrong word index")?;
                self.need(Op::Select)?;
                let [_, _, base, _, _] = self.need(Op::AccessChain)? else {
                    return Err("missing subscript".into());
                };
                require(*base == descriptor, "wrong word binding")?;
                self.need(Op::Load)?;
                let [ty, id, _, _, _] = self.need(Op::Select)? else {
                    return Err("missing word result".into());
                };
                require(self.dict.kind(*ty)? == Word, "word type")?;
                return Ok(Ref {
                    kind: Word,
                    id: *id,
                });
            }
            ("sample", [key, p, l]) => {
                let &(descriptor, Resource::Image) = self
                    .dict
                    .globals
                    .get(text(key)?)
                    .ok_or("missing texture binding")?
                else {
                    return Err("source image descriptor".into());
                };
                let xy = self.term(p, env)?;
                let level = self.term(l, env)?;
                require(
                    xy.kind == Real(2) && level.kind == Real(1),
                    "sample signature",
                )?;
                let sampled = self.value(Op::Load, Combined, &[descriptor])?;
                return self.value(
                    Op::ImageSampleExplicitLod,
                    Real(4),
                    &[
                        sampled.id,
                        xy.id,
                        spirv::ImageOperands::LOD.bits(),
                        level.id,
                    ],
                );
            }
            _ => (),
        }
        let values = args
            .iter()
            .map(|arg| self.term(arg, env))
            .collect::<Result<Vec<_>>>()?;
        let ids = values.iter().map(|v| v.id).collect::<Vec<_>>();
        let items = values.as_slice();
        if self.dict.functions.contains_key(name) {
            return self.call(name, items);
        }
        match (name, items) {
            ("x" | "y" | "z" | "w" | "xy" | "xyz" | "zw" | "yx" | "xzy" | "yzx" | "xyx", [v]) => {
                self.components(*v, name)
            }
            ("f2" | "f3" | "f4", v) => {
                let size = u32::from(name.as_bytes()[1] - b'0');
                if let [v] = v {
                    return self.promote(*v, size);
                }
                let mut count = 0;
                for r in v {
                    let Real(n) = r.kind else {
                        return Err("non-real constructor argument".into());
                    };
                    count += n;
                }
                require(count == size, "constructor dimensions")?;
                self.value(Op::CompositeConstruct, Real(size), &ids)
            }
            ("select", [test, positive, negative]) => {
                require(
                    test.kind == Predicate && positive.kind == negative.kind,
                    "selection signature",
                )?;
                if let Real(n @ 2..=4) = positive.kind {
                    let mut parts = Vec::new();
                    for lane in 0..n {
                        let lhs =
                            self.value(Op::CompositeExtract, Real(1), &[positive.id, lane])?;
                        let rhs =
                            self.value(Op::CompositeExtract, Real(1), &[negative.id, lane])?;
                        parts.push(
                            self.value(Op::Select, Real(1), &[test.id, lhs.id, rhs.id])?
                                .id,
                        );
                    }
                    self.value(Op::CompositeConstruct, positive.kind, &parts)
                } else {
                    self.value(Op::Select, positive.kind, &ids)
                }
            }
            ("int", [Ref { kind: Real(1), id }]) => {
                // The independent storage pass already verifies all five
                // conversion instructions with the two ordered comparisons.
                let [_, _, source, _] = self.need(Op::FOrdGreaterThanEqual)? else {
                    return Err("conversion lower bound".into());
                };
                require(source == id, "wrong conversion argument")?;
                self.need(Op::FOrdLessThan)?;
                self.need(Op::LogicalAnd)?;
                let [_, guarded, _, _, _] = self.need(Op::Select)? else {
                    return Err("conversion guard".into());
                };
                self.value(Op::ConvertFToS, Word, &[*guarded])
            }
            ("float", [Ref { kind: Word, .. }]) => self.value(Op::ConvertSToF, Real(1), &ids),
            ("shl" | "lsr" | "asr", [Ref { kind: Word, id: x }, Ref { kind: Word, id: k }]) => {
                let mask = self.dict.literal(Word, 31)?;
                let distance = self.value(Op::BitwiseAnd, Word, &[*k, mask.id])?;
                self.ordinary(name, Word, &[*x, distance.id])
            }
            (_, [first, ..]) if matches!(first.kind, Word | Predicate) => {
                require(
                    values.iter().all(|v| v.kind == first.kind),
                    "heterogeneous scalar arguments",
                )?;
                self.ordinary(name, first.kind, &ids)
            }
            _ => {
                let mut width = 1;
                for r in items {
                    let Real(n) = r.kind else {
                        return Err("expected real expression".into());
                    };
                    width = width.max(n);
                }
                let mut args = Vec::new();
                for &v in items {
                    args.push(self.promote(v, width)?.id)
                }
                if name == "sat" {
                    require(items.len() == 1, "saturation arity")?;
                    for bits in [0, 0x3f800000] {
                        let scalar = self.dict.literal(Real(1), bits)?;
                        args.push(self.promote(scalar, width)?.id);
                    }
                    return self.ordinary("clamp", Real(width), &args);
                }
                self.ordinary(name, Real(width), &args)
            }
        }
    }

    fn promote(&mut self, value: Ref, width: u32) -> Result<Ref> {
        if value.kind == Real(width) {
            return Ok(value);
        }
        require(
            value.kind == Real(1) && (2..=4).contains(&width),
            "invalid broadcast",
        )?;
        self.value(
            Op::CompositeConstruct,
            Real(width),
            &vec![value.id; width as usize],
        )
    }
    fn components(&mut self, vector: Ref, pattern: &str) -> Result<Ref> {
        let Real(width @ 2..=4) = vector.kind else {
            return Err("extract from scalar".into());
        };
        require((1..=4).contains(&pattern.len()), "component count")?;
        let mut ids = vec![vector.id, vector.id];
        for byte in pattern.bytes() {
            let lane = match byte {
                b'x' => 0,
                b'y' => 1,
                b'z' => 2,
                b'w' => 3,
                _ => return Err("unknown component".into()),
            };
            require(lane < width, "component range")?;
            ids.push(lane);
        }
        let n = pattern.len() as u32;
        if n == 1 {
            self.value(Op::CompositeExtract, Real(1), &ids[1..])
        } else {
            self.value(Op::VectorShuffle, Real(n), &ids)
        }
    }

    fn ordinary(&mut self, name: &str, input: Kind, expected: &[u32]) -> Result<Ref> {
        let Instruction { op, a } = self.next()?;
        let [ty, id, tail @ ..] = a else {
            return Err("unexpected arithmetic instruction".into());
        };
        let result = self.dict.kind(*ty)?;
        let (meaning, args) = if op == Op::ExtInst {
            let [1, code, args @ ..] = tail else {
                return Err("unverified math import".into());
            };
            let math = GLOp::from_u32(*code).ok_or("math instruction")?;
            let semantic = match (math, input, args.len()) {
                (GLOp::SMin, Word, 2) => ("min", Word),
                (GLOp::SMax, Word, 2) => ("max", Word),
                (GLOp::Length, Real(2..=4), 1) => ("length", Real(1)),
                (op, Real(_), arity) => {
                    let label = match (op, arity) {
                        (GLOp::Ceil, 1) => "ceil",
                        (GLOp::Cos, 1) => "cos",
                        (GLOp::Exp2, 1) => "exp2",
                        (GLOp::FAbs, 1) => "abs",
                        (GLOp::Floor, 1) => "floor",
                        (GLOp::Fract, 1) => "fract",
                        (GLOp::RoundEven, 1) => "round",
                        (GLOp::Sin, 1) => "sin",
                        (GLOp::Sqrt, 1) => "sqrt",
                        (GLOp::FMax, 2) => "max",
                        (GLOp::FMin, 2) => "min",
                        (GLOp::Pow, 2) => "pow",
                        (GLOp::Step, 2) => "step",
                        (GLOp::FClamp, 3) => "clamp",
                        (GLOp::FMix, 3) => "mix",
                        (GLOp::SmoothStep, 3) => "smooth",
                        _ => return Err("unknown real math signature".into()),
                    };
                    (label, input)
                }
                _ => return Err("wrong math signature".into()),
            };
            (semantic, args)
        } else {
            let semantic = match (op, input, tail.len()) {
                (Op::FNegate, Real(_), 1) => ("neg", input),
                (Op::SNegate, Word, 1) => ("neg", Word),
                (Op::LogicalNot, Predicate, 1) => ("inv", Predicate),
                (Op::Dot, Real(2..=4), 2) => ("dot", Real(1)),
                (Op::FAdd, Real(_), 2) => ("add", input),
                (Op::FSub, Real(_), 2) => ("sub", input),
                (Op::FMul, Real(_), 2) => ("mul", input),
                (Op::FDiv, Real(_), 2) => ("div", input),
                (Op::FOrdLessThan, Real(1), 2) | (Op::SLessThan, Word, 2) => ("lt", Predicate),
                (Op::FOrdLessThanEqual, Real(1), 2) | (Op::SLessThanEqual, Word, 2) => {
                    ("le", Predicate)
                }
                (Op::FOrdGreaterThan, Real(1), 2) | (Op::SGreaterThan, Word, 2) => {
                    ("gt", Predicate)
                }
                (Op::FOrdGreaterThanEqual, Real(1), 2) | (Op::SGreaterThanEqual, Word, 2) => {
                    ("ge", Predicate)
                }
                (Op::FOrdEqual, Real(1), 2)
                | (Op::IEqual, Word, 2)
                | (Op::LogicalEqual, Predicate, 2) => ("eq", Predicate),
                (Op::FOrdNotEqual, Real(1), 2) | (Op::INotEqual, Word, 2) => ("ne", Predicate),
                (Op::LogicalNotEqual, Predicate, 2) if matches!(name, "xor" | "ne") => {
                    (name, Predicate)
                }
                (Op::LogicalAnd, Predicate, 2) => ("and", Predicate),
                (Op::LogicalOr, Predicate, 2) => ("or", Predicate),
                (Op::IAdd, Word, 2) => ("addw", Word),
                (Op::ISub, Word, 2) => ("subw", Word),
                (Op::IMul, Word, 2) => ("mulw", Word),
                (Op::BitwiseAnd, Word, 2) => ("and", Word),
                (Op::BitwiseOr, Word, 2) => ("or", Word),
                (Op::BitwiseXor, Word, 2) => ("xor", Word),
                (Op::ShiftLeftLogical, Word, 2) => ("shl", Word),
                (Op::ShiftRightLogical, Word, 2) => ("lsr", Word),
                (Op::ShiftRightArithmetic, Word, 2) => ("asr", Word),
                _ => return Err(format!("unsupported {op:?} with {input:?}")),
            };
            (semantic, tail)
        };
        if meaning != (name, result) || args != expected {
            return Err(format!(
                "expression {name} differs from {op:?} at %{id}: {args:?}, expected {expected:?}"
            ));
        }
        Ok(Ref {
            kind: result,
            id: *id,
        })
    }
}
