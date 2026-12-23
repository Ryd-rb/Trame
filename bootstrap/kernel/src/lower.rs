use super::*;
use std::fmt::Write;

pub(super) fn builtin(s: &str) -> bool {
    matches!(
        s,
        "let"
            | "set"
            | "if"
            | "for"
            | "while"
            | "ret"
            | "put"
            | "get"
            | "add"
            | "sub"
            | "mul"
            | "addw"
            | "subw"
            | "mulw"
            | "muldiv"
            | "div"
            | "rem"
            | "and"
            | "or"
            | "xor"
            | "bits"
            | "hex"
            | "shl"
            | "lsr"
            | "asr"
            | "lt"
            | "le"
            | "gt"
            | "ge"
            | "eq"
            | "ne"
            | "select"
            | "inv"
            | "neg"
            | "abs"
            | "min"
            | "max"
    )
}

// At a control transfer pass the whole visible environment by value. Source
// names never become compiler temporaries. Sibling branches cannot capture
// each other's local declarations.
struct Block {
    label: usize,
    vars: Locals,
    text: String,
}
impl Block {
    fn new(label: usize, vars: impl Iterator<Item = (String, Ty)>, short: bool) -> Self {
        let mut text = format!("[b{label} [");
        let mut locals = Locals::new();
        for (i, (n, ty)) in vars.enumerate() {
            // Block parameters are local to one block. Single letters are
            // disjoint from both p26... and the instruction results t0...
            let param = if short && i < 26 {
                char::from(b'a' + i as u8).to_string()
            } else {
                format!("p{i}")
            };
            write!(text, " [{param} {}]", ty.text()).unwrap();
            locals.insert(n, Atom { text: param, ty });
        }
        text.push_str("] [");
        Self {
            label,
            vars: locals,
            text,
        }
    }
    fn edge(&self, target: &Self) -> String {
        let mut edge = format!("[b{} [", target.label);
        for n in target.vars.keys() {
            write!(edge, " {}", self.vars[n].text).unwrap();
        }
        edge.push_str("]]");
        edge
    }
}
struct Builder<'a> {
    symbols: &'a Symbols<'a>,
    constants: &'a Locals,
    depths: &'a BTreeMap<&'a str, usize>,
    depth: usize,
    result: Ty,
    short: bool,
    labels: usize,
    sites: usize,
    body: String,
}
pub(super) fn function(
    f: &str,
    sig: &Signature<'_>,
    body: &[Value],
    symbols: &Symbols<'_>,
    constants: &Locals,
    depths: &BTreeMap<&str, usize>,
    short: bool,
) -> Result<(String, usize)> {
    let inputs = sig
        .params
        .iter()
        .map(|(_, ty)| ty.text())
        .collect::<Vec<_>>()
        .join(" ");
    let mut b = Builder {
        symbols,
        constants,
        depths,
        depth: 1,
        result: sig.result,
        short,
        labels: 1,
        sites: 0,
        body: format!(" [fn {f} [{inputs}] [{}] {f}_contract [", sig.result.text()),
    };
    let entry = Block::new(
        0,
        sig.params.iter().map(|(n, t)| (n.to_string(), *t)),
        short,
    );
    if b.statements(entry, body)?.is_some() {
        return Err("missing return".into());
    }
    b.body.push_str("]]");
    Ok((b.body, b.depth))
}
impl Builder<'_> {
    fn fresh(&mut self, env: &Locals) -> Result<Block> {
        if self.labels >= 128 {
            return Err("kernel block limit".into());
        }
        let n = self.labels;
        self.labels += 1;
        Ok(Block::new(
            n,
            env.iter().map(|(n, v)| (n.clone(), v.ty)),
            self.short,
        ))
    }
    fn finish(&mut self, block: Block, term: &str) {
        write!(self.body, " {}] [s{} {term}]]", block.text, self.sites).unwrap();
        self.sites += 1;
    }
    fn go(&mut self, block: Block, target: &Block) {
        let e = block.edge(target);
        self.finish(block, &format!("go {e}"));
    }
    fn branch(&mut self, block: Block, cond: Atom, yes: &Block, no: &Block) -> Result<()> {
        cond.ty.check(Ty::Bool)?;
        let term = format!("if {} {} {}", cond.text, block.edge(yes), block.edge(no));
        self.finish(block, &term);
        Ok(())
    }
    fn emit(&mut self, b: &mut Block, op: &str, args: &[&str], ty: &str) -> String {
        let i = self.sites;
        self.sites += 1;
        let n = format!("t{i}");
        let bindings = if ty.is_empty() {
            String::new()
        } else {
            format!("[{n} {ty}]")
        };
        write!(b.text, " [s{i} [{bindings}] [{op}] [{}]]", args.join(" ")).unwrap();
        n
    }
    fn op(&mut self, b: &mut Block, op: &str, args: &[&str], ty: Ty) -> Atom {
        Atom {
            text: self.emit(b, op, args, ty.text()),
            ty,
        }
    }
    fn expr(&mut self, b: &mut Block, v: &Value) -> Result<Atom> {
        if let Some(n) = v.as_str() {
            let n = name(n)?;
            return b
                .vars
                .get(n)
                .or_else(|| self.constants.get(n))
                .cloned()
                .ok_or_else(|| format!("unknown variable {n}"));
        }
        if !v.is_array() {
            return literal(v);
        }
        let (tag, operands) = list(v)?.split_first().ok_or("empty expression")?;
        let op = id(tag)?;
        if op == "hex" {
            return hex(operands);
        }
        if operands.len() > 64 || self.sites > 8192 {
            return Err("kernel expression limit".into());
        }
        let mut args = Vec::new();
        for operand in operands {
            let a = self.expr(b, operand)?;
            if a.ty == Ty::Unit {
                return Err(format!("void operand of {op}"));
            }
            args.push(a);
        }
        let text = args.iter().map(|v| v.text.as_str()).collect::<Vec<_>>();
        let word = Ty::Word;
        let flag = Ty::Bool;
        let r = match (op, args.as_slice()) {
            ("muldiv", [a, c, d]) => {
                for arg in [a, c, d] {
                    arg.ty.check(word)?;
                }
                // Every product of two signed 32-bit operands fits in i64.
                // Divide once, truncating towards zero, then check narrowing.
                let x = self.emit(b, "cast i64", &[text[0]], "i64");
                let y = self.emit(b, "cast i64", &[text[1]], "i64");
                let z = self.emit(b, "cast i64", &[text[2]], "i64");
                let product = self.emit(b, "mulw", &[&x, &y], "i64");
                let quotient = self.emit(b, "div", &[&product, &z], "i64");
                self.op(b, "cast i32", &[&quotient], word)
            }
            ("bits", positions) if (1..=32).contains(&positions.len()) => {
                let mut mask = None;
                for (i, a) in positions.iter().enumerate() {
                    a.ty.check(word)?;
                    if operands[i].as_u64().is_some_and(|v| v >= 32) {
                        return Err("bit position out of range".into());
                    }
                    let count = self.emit(b, "cast u8", &[&a.text], "u8");
                    let flag = self.op(b, "shl", &["[i32 '1']", &count], word);
                    mask = Some(match mask {
                        None => flag,
                        Some(Atom { text, .. }) => self.op(b, "or", &[&text, &flag.text], word),
                    });
                }
                mask.unwrap()
            }
            ("get", [array, index]) | ("put", [array, index, _]) => {
                array
                    .ty
                    .check(if op == "get" { Ty::View } else { Ty::Buf })?;
                index.ty.check(word)?;
                let idx = self.emit(b, "cast i128", &[text[1]], "i128");
                let offset = self.emit(b, "mulw", &[&idx, "[i128 '4']"], "i128");
                let p = self.emit(b, "off", &[text[0], &offset], "ptr");
                if op == "get" {
                    self.op(b, "load i32", &[&p], word)
                } else {
                    args[2].ty.check(word)?;
                    self.op(b, "store i32", &[&p, text[2]], Ty::Unit)
                }
            }
            ("neg" | "abs", [a]) => {
                a.ty.check(word)?;
                let neg = self.op(b, "sub", &["[i32 '0']", text[0]], word);
                if op == "neg" {
                    neg
                } else {
                    let lt = self.op(b, "lt", &[text[0], "[i32 '0']"], flag);
                    self.op(b, "select", &[&lt.text, &neg.text, text[0]], word)
                }
            }
            ("inv", [a]) if matches!(a.ty, Ty::Word | Ty::Bool) => self.op(b, op, &text, a.ty),
            ("select", [cond, a, c]) if a.ty == c.ty && matches!(a.ty, Ty::Word | Ty::Bool) => {
                cond.ty.check(flag)?;
                self.op(b, op, &text, a.ty)
            }
            ("eq" | "ne" | "and" | "or" | "xor", [a, c])
                if a.ty == c.ty && matches!(a.ty, Ty::Word | Ty::Bool) =>
            {
                if op == "ne" {
                    let eq = self.op(b, "eq", &text, flag);
                    self.op(b, "inv", &[&eq.text], flag)
                } else {
                    self.op(b, op, &text, if op == "eq" { flag } else { a.ty })
                }
            }
            ("shl" | "lsr" | "asr", [a, c]) => {
                a.ty.check(word)?;
                c.ty.check(word)?;
                let count = if let Some(n) = operands[1].as_u64() {
                    if n >= 32 {
                        return Err("shift count out of range".into());
                    }
                    format!("[u8 '{n}']")
                } else {
                    self.emit(b, "cast u8", &[text[1]], "u8")
                };
                self.op(b, op, &[text[0], &count], word)
            }
            (
                "add" | "sub" | "mul" | "addw" | "subw" | "mulw" | "div" | "rem" | "lt" | "gt"
                | "le" | "ge" | "min" | "max",
                [a, c],
            ) => {
                a.ty.check(word)?;
                c.ty.check(word)?;
                match op {
                    "min" | "max" => {
                        let lt = self.op(b, "lt", &text, flag);
                        let (x, y) = if op == "min" { (0, 1) } else { (1, 0) };
                        self.op(b, "select", &[&lt.text, text[x], text[y]], word)
                    }
                    "gt" | "ge" => self.op(
                        b,
                        if op == "gt" { "lt" } else { "le" },
                        &[text[1], text[0]],
                        flag,
                    ),
                    "lt" | "le" => self.op(b, op, &text, flag),
                    _ => self.op(b, op, &text, word),
                }
            }
            _ => {
                let sig = self
                    .symbols
                    .get(op)
                    .ok_or_else(|| format!("unknown function or invalid operands for {op}"))?;
                if sig.params.len() != args.len() {
                    return Err(format!("{op}: expected {} arguments", sig.params.len()));
                }
                for (a, (n, t)) in args.iter().zip(&sig.params) {
                    a.ty.check(*t).map_err(|e| format!("{op}.{n}: {e}"))?;
                }
                self.depth = self.depth.max(1 + self.depths[op]);
                self.op(b, &format!("call {op}"), &text, sig.result)
            }
        };
        Ok(r)
    }

    fn declare(&self, b: &mut Block, n: &str, v: Atom) -> Result<()> {
        if self.constants.contains_key(n)
            || b.vars.contains_key(n)
            || !matches!(v.ty, Ty::Word | Ty::Bool)
        {
            return Err(format!("invalid or duplicate local {n}"));
        }
        if b.vars.len() >= 96 {
            return Err("kernel local limit".into());
        }
        b.vars.insert(n.into(), v);
        Ok(())
    }
    fn statements(&mut self, mut b: Block, body: &[Value]) -> Result<Option<Block>> {
        for (i, s) in body.iter().enumerate() {
            let (tag, args) = list(s)?.split_first().ok_or("empty statement")?;
            let op = id(tag)?;
            if self.sites > 8192 {
                return Err("kernel instruction limit".into());
            }
            let next = self
                .statement(b, op, args, s)
                .map_err(|e| format!("{} {op}: {e}", i + 1))?;
            if let Some(block) = next {
                b = block;
            } else if i + 1 == body.len() {
                return Ok(None);
            } else {
                return Err(format!("unreachable statement {}", i + 2));
            }
        }
        Ok(Some(b))
    }
    fn statement(
        &mut self,
        mut b: Block,
        op: &str,
        args: &[Value],
        s: &Value,
    ) -> Result<Option<Block>> {
        match (op, args) {
            ("let" | "set", [n, value]) => {
                let n = id(n)?;
                let v = self.expr(&mut b, value)?;
                if op == "let" {
                    self.declare(&mut b, n, v)?;
                } else {
                    if b.vars.contains_key(&format!("#{n}")) {
                        return Err("immutable range counter".into());
                    }
                    let old = b
                        .vars
                        .get_mut(n)
                        .ok_or_else(|| format!("unknown variable {n}"))?;
                    if !matches!(old.ty, Ty::Word | Ty::Bool) {
                        return Err("cannot rebind a buffer".into());
                    }
                    v.ty.check(old.ty)?;
                    *old = v;
                }
            }
            ("ret", []) if self.result == Ty::Unit => {
                self.finish(b, "ret []");
                return Ok(None);
            }
            ("ret", [v]) if self.result != Ty::Unit => {
                let v = self.expr(&mut b, v)?;
                v.ty.check(self.result)?;
                self.finish(b, &format!("ret [{}]", v.text));
                return Ok(None);
            }
            ("if", [test, yes]) | ("if", [test, yes, _]) => {
                let v = self.expr(&mut b, test)?;
                let env = b.vars.clone();
                let a = self.fresh(&env)?;
                let z = self.fresh(&env)?;
                self.branch(b, v, &a, &z)?;
                let yes = self.statements(a, list(yes)?)?;
                if let Some(no) = args.get(2) {
                    let no = self.statements(z, list(no)?)?;
                    if yes.is_none() && no.is_none() {
                        return Ok(None);
                    }
                    b = self.fresh(&env)?;
                    if let Some(a) = yes {
                        self.go(a, &b);
                    }
                    if let Some(z) = no {
                        self.go(z, &b);
                    }
                } else {
                    if let Some(a) = yes {
                        self.go(a, &z);
                    }
                    b = z;
                }
            }
            ("for", [_, _, _, body]) | ("while", [_, body]) => {
                let env = b.vars.clone();
                let counter = if op == "for" {
                    let n = id(&args[0])?;
                    let start = self.expr(&mut b, &args[1])?;
                    let end = self.expr(&mut b, &args[2])?;
                    start.ty.check(Ty::Word)?;
                    end.ty.check(Ty::Word)?;
                    self.declare(&mut b, n, start)?;
                    self.declare(&mut b, &format!("#{n}"), end)?;
                    Some(n)
                } else {
                    None
                };
                let mut head = self.fresh(&b.vars)?;
                let inner = self.fresh(&b.vars)?;
                let done = self.fresh(&env)?;
                self.go(b, &head);
                let test = if let Some(n) = counter {
                    let a = head.vars[n].text.clone();
                    let z = head.vars[&format!("#{n}")].text.clone();
                    self.op(&mut head, "lt", &[&a, &z], Ty::Bool)
                } else {
                    self.expr(&mut head, &args[0])?
                };
                let target = Block {
                    label: head.label,
                    vars: head.vars.clone(),
                    text: String::new(),
                };
                self.branch(head, test, &inner, &done)?;
                if let Some(mut tail) = self.statements(inner, list(body)?)? {
                    if let Some(n) = counter {
                        let a = tail.vars[n].text.clone();
                        let new = self.op(&mut tail, "add", &[&a, "[i32 '1']"], Ty::Word);
                        tail.vars.insert(n.into(), new);
                    }
                    self.go(tail, &target);
                }
                b = done;
            }
            _ => {
                let v = self.expr(&mut b, s)?;
                v.ty.check(Ty::Unit)?;
            }
        }
        Ok(Some(b))
    }
}
