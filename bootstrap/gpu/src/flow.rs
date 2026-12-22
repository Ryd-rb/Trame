use super::*;
use spirv::{ExecutionMode, ExecutionModel};

impl Program {
    fn start(&mut self, ret: Ty, params: &[Ty]) -> u32 {
        let id = self.bin.id();
        let signature = self.bin.signature(ret, params);
        let ty = self.bin.ty(ret);
        self.bin.code.put(Op::Function, &[ty, id, 0, signature]);
        id
    }
    pub(super) fn function(&mut self, d: &[Value]) -> Result<()> {
        let [tag, func, inputs, result, body] = d else {
            return Err("graphics function shape".into());
        };
        let n = name(func)?;
        if tag.as_str() != Some("fn")
            || self.functions.contains_key(n)
            || self.bindings.contains_key(n)
            || expr::reserved(n)
        {
            return Err(format!("invalid graphics function {n}"));
        }
        let params = list(inputs)?;
        let (pairs, tail) = params.as_chunks::<2>();
        if !tail.is_empty() || pairs.len() > 32 {
            return Err(format!("{n}: parameter pairs"));
        }
        let types = pairs
            .iter()
            .map(|p| Ty::parse(&p[1]))
            .collect::<Result<Vec<_>>>()?;
        let result = Ty::parse(result)?;
        let id = self.start(result, &types);
        let mut env = Scope::new();
        for (pair, &ty) in pairs.iter().zip(&types) {
            let label = name(&pair[0])?;
            let arg = self.instruction(ty, Op::FunctionParameter, &[]);
            if env.insert(label.into(), arg).is_some() {
                return Err(format!("duplicate argument {label}"));
            }
        }
        let begin = self.bin.id();
        self.mark(begin);
        self.depth = 1;
        self.reads.clear();
        self.result = result;
        if !self
            .sequence(&mut env, list(body)?, &BTreeSet::new())
            .map_err(|e| format!("{n}: {e}"))?
        {
            return Err(format!("{n}: missing return"));
        }
        self.bin.code.put(Op::FunctionEnd, &[]);
        self.functions.insert(
            n.into(),
            Function {
                id,
                params: types,
                result,
                depth: self.depth,
                reads: std::mem::take(&mut self.reads),
            },
        );
        Ok(())
    }
    fn sequence(
        &mut self,
        vars: &mut Scope,
        body: &[Value],
        fixed: &BTreeSet<String>,
    ) -> Result<bool> {
        for (idx, item) in body.iter().enumerate() {
            self.spend()?;
            let (op, args) = list(item)?.split_first().ok_or("empty statement")?;
            match (op.as_str(), args) {
                (Some("let" | "set"), [n, e]) => {
                    let n = name(n)?;
                    let value = self.expr(vars, e).map_err(|e| format!("{n}: {e}"))?;
                    if op.as_str() == Some("let") {
                        if vars.len() >= 128
                            || vars.contains_key(n)
                            || self.bindings.contains_key(n)
                        {
                            return Err(format!("invalid local {n}"));
                        }
                    } else {
                        if fixed.contains(n) {
                            return Err("immutable loop counter".into());
                        }
                        value.expect(
                            vars.get(n)
                                .ok_or_else(|| format!("unknown variable {n}"))?
                                .ty,
                        )?;
                    }
                    vars.insert(n.into(), value);
                }
                (Some("ret"), [v]) => {
                    if idx + 1 != body.len() {
                        return Err("statement after return".into());
                    }
                    let value = self.expr(vars, v)?.expect(self.result)?;
                    self.bin.code.put(Op::ReturnValue, &[value.id]);
                    return Ok(true);
                }
                (Some("if"), [cond, yes]) | (Some("if"), [cond, yes, _]) => {
                    let cond = self.expr(vars, cond)?.expect(Ty::Bool)?;
                    let a = self.bin.id();
                    let b = self.bin.id();
                    let end = self.bin.id();
                    self.bin.code.put(Op::SelectionMerge, &[end, 0]);
                    self.bin.code.put(Op::BranchConditional, &[cond.id, a, b]);
                    self.mark(a);
                    let mut left = vars.clone();
                    let ra = self.sequence(&mut left, list(yes)?, fixed)?;
                    let la = self.label;
                    if !ra {
                        self.bin.code.put(Op::Branch, &[end]);
                    }
                    self.mark(b);
                    let mut right = vars.clone();
                    let rb = match args.get(2) {
                        None => false,
                        Some(z) => self.sequence(&mut right, list(z)?, fixed)?,
                    };
                    let lb = self.label;
                    if ra && rb {
                        return Err("use a final return after the conditional".into());
                    }
                    if !rb {
                        self.bin.code.put(Op::Branch, &[end]);
                    }
                    self.mark(end);
                    for (n, v) in vars.iter_mut() {
                        let (x, y) = (left[n], right[n]);
                        *v = if ra {
                            y
                        } else if rb || x == y {
                            x
                        } else {
                            self.instruction(v.ty, Op::Phi, &[x.id, la, y.id, lb])
                        };
                    }
                }
                (Some("for"), [var, lo, hi, nested]) => {
                    let n = name(var)?;
                    let (lo, hi) = (number(lo)?, number(hi)?);
                    if hi <= lo
                        || hi - lo > 64
                        || hi > i32::MAX as u32
                        || vars.contains_key(n)
                        || vars.len() >= 128
                    {
                        return Err(
                            "unrolled range must have 1..64 iterations and a fresh counter".into(),
                        );
                    }
                    let mut locks = fixed.clone();
                    locks.insert(n.to_string());
                    for i in lo..hi {
                        self.spend()?;
                        let mut inside = vars.clone();
                        inside.insert(n.to_string(), self.bin.constant(Ty::Int, i));
                        if self.sequence(&mut inside, list(nested)?, &locks)? {
                            return Err("unconditional return in unrolled range".into());
                        }
                        for (key, v) in vars.iter_mut() {
                            *v = inside[key];
                        }
                    }
                }
                _ => return Err(format!("invalid statement {}", idx + 1)),
            }
        }
        Ok(false)
    }
    pub(super) fn stage(&mut self, n: &str, kind: Stage) -> Result<()> {
        let f = self
            .functions
            .get(n)
            .ok_or_else(|| format!("missing entry function {n}"))?;
        let is_vertex = kind == Stage::Vertex;
        let arg = if is_vertex { Ty::Int } else { Ty::V2 };
        if f.params != [arg, Ty::Int] || f.result != Ty::V4 {
            return Err(format!("entry signature {n}"));
        }
        let call = f.id;
        let wrapper = self.start(Ty::Void, &[]);
        let label = self.bin.id();
        self.mark(label);
        let mut ports = Vec::new();
        let (a, b, target, stage) = if is_vertex {
            let vertex = self
                .bin
                .port(Class::Input, Ty::Int, Some(Built::VertexIndex), false);
            let instance = self
                .bin
                .port(Class::Input, Ty::Int, Some(Built::InstanceIndex), false);
            let output = self
                .bin
                .port(Class::Output, Ty::V4, Some(Built::Position), false);
            let vary = self.bin.port(Class::Output, Ty::Int, None, true);
            ports.extend([vertex, instance, output, vary]);
            let i = self.instruction(Ty::Int, Op::Load, &[vertex]);
            let j = self.instruction(Ty::Int, Op::Load, &[instance]);
            self.bin.code.put(Op::Store, &[vary, j.id]);
            (i, j, output, ExecutionModel::Vertex)
        } else {
            let position = self
                .bin
                .port(Class::Input, Ty::V4, Some(Built::FragCoord), false);
            let vary = self.bin.port(Class::Input, Ty::Int, None, true);
            let output = self.bin.port(Class::Output, Ty::V4, None, false);
            ports.extend([position, vary, output]);
            let pos = self.instruction(Ty::V4, Op::Load, &[position]);
            let xy = self.instruction(Ty::V2, Op::VectorShuffle, &[pos.id, pos.id, 0, 1]);
            let j = self.instruction(Ty::Int, Op::Load, &[vary]);
            self.bin.modes.put(
                Op::ExecutionMode,
                &[wrapper, ExecutionMode::OriginUpperLeft as u32],
            );
            (xy, j, output, ExecutionModel::Fragment)
        };
        self.bin.entry.put(
            Op::EntryPoint,
            &[&[stage as u32, wrapper][..], &string(n), &ports].concat(),
        );
        let color = self.instruction(Ty::V4, Op::FunctionCall, &[call, a.id, b.id]);
        self.bin.code.put(Op::Store, &[target, color.id]);
        self.bin.code.put(Op::Return, &[]);
        self.bin.code.put(Op::FunctionEnd, &[]);
        Ok(())
    }
}
