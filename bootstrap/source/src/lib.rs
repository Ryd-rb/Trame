//! Source revision 2. This is separate from the immutable compact wire grammar.
#![forbid(unsafe_code)]
use trame_compact::{DEPTH, LIMIT, Map, Value};
type Result<T> = std::result::Result<T, String>;

fn operation(s: &str, profile: u8) -> Option<(&str, usize)> {
    if profile == b'c' {
        match s {
            "gid" | "group" | "local" | "groups" | "popcount" | "firstbit" => return Some((s, 1)),
            "atomMin" | "atomMax" | "atomAdd" | "atomOr" | "atomAnd" | "atomXor" => {
                return Some((s, 3));
            }
            "barrier" => return Some((s, 0)),
            "launch" | "syncFor" => return Some((s, 4)),
            _ => {}
        }
    }
    if matches!(profile, b'k' | b'c')
        && matches!(
            s,
            "float"
                | "int"
                | "floor"
                | "round"
                | "ceil"
                | "fract"
                | "sin"
                | "cos"
                | "exp2"
                | "sqrt"
                | "length"
                | "sat"
                | "clamp"
                | "mix"
                | "smooth"
                | "sample"
                | "pow"
                | "dot"
                | "step"
                | "image"
                | "vertex"
                | "fragment"
                | "poll"
                | "quit"
                | "present"
                | "draw"
                | "words"
        )
    {
        return None;
    }
    if matches!(profile, b'a' | b'd')
        && !matches!(s, "words" | "image" | "poll" | "quit" | "present" | "draw")
    {
        return None;
    }
    if profile == b'b' && s != "neg" {
        return None;
    }
    Some(match s {
        "let" | "set" | "while" | "get" | "words" => (s, 2),
        "image" | "vertex" | "fragment" | "poll" | "quit" => (s, 1),
        "present" => (s, 0),
        "draw" => (s, 7),
        "if" => (s, 2),
        "otherwise" => ("if", 3),
        "for" => (s, 4),
        "ret" => (s, 0),
        "return" => ("ret", 1),
        "put" | "select" | "clamp" | "mix" | "smooth" | "sample" => (s, 3),
        "hex" | "neg" | "abs" | "inv" | "float" | "int" | "floor" | "round" | "ceil" | "fract"
        | "sin" | "cos" | "exp2" | "sqrt" | "length" | "sat" => (s, 1),
        "add" | "sub" | "mul" | "div" | "rem" | "and" | "or" | "xor" | "lt" | "le" | "eq"
        | "ne" | "gt" | "ge" | "min" | "max" | "pow" | "dot" | "step" => (s, 2),
        "v2" if profile == b'g' => ("f2", 2),
        "v3" if profile == b'g' => ("f3", 3),
        "v4" if profile == b'g' => ("f4", 4),
        "++" => ("addw", 2),
        "--" => ("subw", 2),
        "**" => ("mulw", 2),
        ">>>" => ("lsr", 2),
        ">>" => ("asr", 2),
        "<<" => ("shl", 2),
        "*/" => ("muldiv", 3),
        _ => return None,
    })
}
fn canonical(s: &str) -> &str {
    match s {
        "addw" => "++",
        "subw" => "--",
        "mulw" => "**",
        "lsr" => ">>>",
        "asr" => ">>",
        "shl" => "<<",
        "muldiv" => "*/",
        _ => s,
    }
}
fn canonical_head(op: &str, len: usize, profile: u8) -> &str {
    match (op, len, profile) {
        ("ret", 2, b'k' | b'g') => "return",
        ("if", 4, b'k' | b'g') => "otherwise",
        ("f2", 3, b'g') => "v2",
        ("f3", 4, b'g') => "v3",
        ("f4", 5, b'g') => "v4",
        _ => canonical(op),
    }
}
fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .enumerate()
            .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
}
fn dotted(s: &str) -> Option<Value> {
    let (a, b) = s.split_once('.')?;
    if !identifier(a) {
        return None;
    }
    let index = if identifier(b) {
        Value::from(b)
    } else {
        if b.is_empty()
            || (b.len() > 1 && b.starts_with('0'))
            || !b.bytes().all(|c| c.is_ascii_digit())
        {
            return None;
        }
        Value::Number(b.parse().ok()?)
    };
    Some(Value::Array(vec!["get".into(), a.into(), index]))
}
fn fractional(s: &str) -> bool {
    s.contains('.')
        && s.as_bytes()
            .first()
            .is_some_and(|c| c.is_ascii_digit() || *c == b'.' || *c == b'-')
}
fn short_type(s: &str) -> &str {
    match s {
        "i32" => "i",
        "bool" => "b",
        "void" => "v",
        "buf" => "m",
        "view" => "r",
        _ => s,
    }
}
fn full_type(s: &str) -> &str {
    match s {
        "i" => "i32",
        "b" => "bool",
        "v" => "void",
        "m" => "buf",
        "r" => "view",
        _ => s,
    }
}
#[derive(Clone)]
struct Token {
    text: String,
    line: usize,
    col: usize,
    indent: usize,
}
fn tokens(s: &str) -> Result<Vec<Token>> {
    let b = s.as_bytes();
    let (mut i, mut line, mut col) = (0, 1, 0);
    let mut out = vec![];
    let mut line_indent = None;
    while i < b.len() {
        match b[i] {
            b'\n' => {
                i += 1;
                line += 1;
                col = 0;
                line_indent = None;
                continue;
            }
            b' ' => {
                i += 1;
                col += 1;
                continue;
            }
            b'\r' if b.get(i + 1) == Some(&b'\n') => {
                i += 1;
                col += 1;
                continue;
            }
            b'\r' => return Err(format!("line {line}: bare carriage return")),
            b'\t' | 0x0b | 0x0c => return Err(format!("line {line}: unsupported whitespace")),
            b'[' | b']' => return Err(format!("line {line}: legacy brackets; use trame-migrate")),
            _ => {}
        }
        let (start, column) = (i, col);
        if b[i] == b'\'' {
            i += 1;
            loop {
                match b.get(i) {
                    Some(b'\\') => i += 2,
                    Some(b'\'') => {
                        i += 1;
                        break;
                    }
                    Some(b'\n' | b'\r') | None => {
                        return Err(format!("line {line}: unterminated string"));
                    }
                    _ => i += 1,
                }
            }
        } else if b"();".contains(&b[i]) {
            i += 1;
        } else {
            while i < b.len() && !b[i].is_ascii_whitespace() && !b"()[];".contains(&b[i]) {
                i += 1;
            }
        }
        col += i - start;
        out.push(Token {
            text: s[start..i].into(),
            line,
            col: column,
            indent: *line_indent.get_or_insert(column),
        });
    }
    Ok(out)
}
struct Reader {
    profile: u8,
    tokens: Vec<Token>,
    at: usize,
    functions: std::collections::BTreeMap<String, usize>,
    imports: std::collections::BTreeMap<String, usize>,
    used: std::collections::BTreeSet<String>,
    in_function: bool,
}
impl Reader {
    fn take(&mut self) -> Result<Token> {
        let t = self
            .tokens
            .get(self.at)
            .cloned()
            .ok_or("unexpected end of source")?;
        self.at += 1;
        Ok(t)
    }
    fn atom(t: &Token) -> Result<Value> {
        trame_compact::parse(format!("!1 {}", t.text).as_bytes())
            .map_err(|e| format!("line {}: {e}", t.line))
    }
    fn arguments(&mut self, n: usize, depth: usize, line: usize) -> Result<Vec<Value>> {
        let mut a = vec![];
        let mut expected = line;
        let mut continuation = false;
        for _ in 0..n {
            let next = self.tokens.get(self.at).ok_or("missing prefix operand")?;
            if !continuation && next.line != expected {
                return Err(format!("line {expected}: missing prefix operand"));
            }
            let start = next.line;
            a.push(self.value(depth + 1)?);
            let end = self.tokens[self.at - 1].line;
            continuation = end > start;
            expected = end;
        }
        Ok(a)
    }
    fn row(&mut self, depth: usize) -> Result<Value> {
        let t = self.take()?;
        let indent = t.indent;
        let fixed = operation(&t.text, self.profile).or_else(|| {
            if self.in_function {
                self.functions.get(&t.text).map(|&n| (t.text.as_str(), n))
            } else {
                None
            }
        });
        if self.in_function && self.imports.contains_key(&t.text) {
            self.used.insert(t.text.clone());
        }
        let head = if let Some((op, _)) = fixed {
            Value::from(op)
        } else {
            Self::atom(&t)?
        };
        let mut a = vec![head];
        let mut multiline = false;
        while let Some(next) = self.tokens.get(self.at) {
            if next.text == ";" || next.text == ")" {
                break;
            }
            if next.line != t.line
                && !(multiline && next.col == indent && next.text.starts_with(':'))
            {
                break;
            }
            let start = next.line;
            a.push(self.value(depth + 1)?);
            multiline = self.tokens[self.at - 1].line > start;
        }
        if let Some((_, n)) = fixed
            && a.len() != n + 1
        {
            return Err(format!(
                "line {}: {} expects {n} operands, found {}",
                t.line,
                t.text,
                a.len() - 1
            ));
        }
        Ok(Value::Array(a))
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        if depth > DEPTH {
            return Err("source nesting bound".into());
        }
        let t = self.take()?;
        if t.text == "(" {
            let mut m = Map::new();
            loop {
                let key = self.take()?;
                if key.text == ")" {
                    break;
                }
                let key = Self::atom(&key)?
                    .as_str()
                    .ok_or("map key must be text")?
                    .to_owned();
                let v = self.value(depth + 1)?;
                if m.insert(key, v).is_some() {
                    return Err("duplicate source field".into());
                }
            }
            return Ok(Value::Object(m));
        }
        if t.text == ":" || t.text == "::" {
            let next = self
                .tokens
                .get(self.at)
                .ok_or("empty layout list; use :0")?;
            if next.line <= t.line {
                return Err("layout list requires a new line".into());
            }
            let indent = next.col;
            // The containing row, rather than the colon column, defines its parent.
            let parent = t.indent;
            if indent <= parent {
                return Err("layout list requires indentation".into());
            }
            let mut a = vec![];
            while let Some(n) = self.tokens.get(self.at) {
                if n.col < indent {
                    break;
                }
                if n.col != indent {
                    return Err(format!("line {}: inconsistent indentation", n.line));
                }
                loop {
                    let line = self.tokens[self.at].line;
                    a.push(if t.text == "::" {
                        self.row(depth + 1)?
                    } else {
                        self.value(depth + 1)?
                    });
                    if !self.tokens.get(self.at).is_some_and(|x| x.line == line) {
                        break;
                    }
                    if self.take()?.text != ";" {
                        return Err(format!("line {line}: expected semicolon between values"));
                    }
                    if !self.tokens.get(self.at).is_some_and(|x| x.line == line) {
                        return Err("semicolon requires a following value on the same line".into());
                    }
                }
            }
            return Ok(Value::Array(a));
        }
        if let Some(n) = t.text.strip_prefix(':') {
            if n.is_empty()
                || !n.bytes().all(|b| b.is_ascii_digit())
                || (n.len() > 1 && n.starts_with('0'))
            {
                return Err("noncanonical list arity".into());
            }
            let n = n.parse::<usize>().map_err(|_| "invalid list arity")?;
            if n > LIMIT / 2 {
                return Err("list arity bound".into());
            }
            // An explicit counted bits node retains its literal operator tag.
            if matches!(self.profile, b'k' | b'c')
                && n > 0
                && self
                    .tokens
                    .get(self.at)
                    .is_some_and(|x| x.text == "bits" && x.line == t.line)
            {
                self.take()?;
                let mut a = vec![Value::from("bits")];
                a.extend(self.arguments(n - 1, depth, t.line)?);
                return Ok(Value::Array(a));
            }
            return Ok(Value::Array(self.arguments(n, depth, t.line)?));
        }
        let bit_tail = matches!(self.profile, b'k' | b'c') && t.text == "bits";
        if bit_tail || (self.profile == b'g' && matches!(t.text.as_str(), "vec2" | "vec3" | "vec4"))
        {
            let mut a = vec![if bit_tail {
                Value::from("bits")
            } else {
                Value::from(format!("f{}", &t.text[3..]))
            }];
            while self
                .tokens
                .get(self.at)
                .is_some_and(|x| x.line == t.line && x.text != ")" && x.text != ";")
            {
                a.push(self.value(depth + 1)?);
            }
            if bit_tail && !(2..=33).contains(&a.len()) {
                return Err(format!("line {}: bits expects 1..32 positions", t.line));
            }
            return Ok(Value::Array(a));
        }
        if b"kgc".contains(&self.profile) && t.text == "fn" {
            let name = Self::atom(&self.take()?)?;
            let result = Self::atom(&self.take()?)?;
            let result = Value::from(full_type(result.as_str().ok_or("function result type")?));
            let mut params = vec![];
            while let Some(p) = self.tokens.get(self.at) {
                if p.text.starts_with(':') || p.line != t.line {
                    break;
                }
                let p = self.take()?;
                let (name, ty) = p.text.split_once(':').unwrap_or((&p.text, "i"));
                if name.is_empty() || ty.is_empty() || params.len() >= 512 {
                    return Err("invalid parameter".into());
                }
                params.push(Value::from(name));
                params.push(Value::from(full_type(ty)));
            }
            let function = name.as_str().ok_or("function name")?;
            if self.imports.contains_key(function) {
                return Err(format!(
                    "line {}: imported signature conflicts with local definition {function}",
                    t.line
                ));
            }
            self.functions.insert(function.into(), params.len() / 2);
            if !self.tokens.get(self.at).is_some_and(|x| x.line == t.line) {
                return Err(
                    "function body colon must follow parameters on the declaration line".into(),
                );
            }
            let previous = self.in_function;
            self.in_function = true;
            let body = self.value(depth + 1)?;
            self.in_function = previous;
            return Ok(Value::Array(vec![
                "fn".into(),
                name,
                Value::Array(params),
                result,
                body,
            ]));
        }
        if self.profile == b'g' {
            match t.text.as_str() {
                "zero" => return Ok(Value::from("f0")),
                "one" => return Ok(Value::from("f1")),
                _ => {}
            }
            if fractional(&t.text) {
                return Ok(Value::from(format!("f{}", t.text)));
            }
        }
        if matches!(self.profile, b'k' | b'c')
            && let Some(v) = dotted(&t.text)
        {
            return Ok(v);
        }
        if let Some((op, n)) = operation(&t.text, self.profile)
            .or_else(|| self.functions.get(&t.text).map(|&n| (t.text.as_str(), n)))
        {
            let mut a = vec![Value::from(op)];
            if self.in_function && self.imports.contains_key(&t.text) {
                self.used.insert(t.text.clone());
            }
            a.extend(self.arguments(n, depth, t.line)?);
            return Ok(Value::Array(a));
        }
        Self::atom(&t)
    }
}
/// Only current source revision 2 is accepted. Compute kernels and device plans use c and d.
pub fn parse(bytes: &[u8], profile: u8) -> Result<Value> {
    if bytes.len() > LIMIT || !b"kgabcd".contains(&profile) {
        return Err("source profile or size".into());
    }
    let s = std::str::from_utf8(bytes).map_err(|_| "source UTF-8")?;
    let header = format!("!{}2 ", profile as char);
    let body = s
        .strip_prefix(&header)
        .ok_or("expected source revision 2; migrate legacy source with trame-migrate")?;
    let mut r = Reader {
        profile,
        tokens: tokens(body)?,
        at: 0,
        functions: Default::default(),
        imports: Default::default(),
        used: Default::default(),
        in_function: false,
    };
    let mut import_lines = std::collections::BTreeMap::new();
    if matches!(profile, b'k' | b'c') && r.tokens.first().is_some_and(|t| t.text == "uses") {
        r.take()?;
        while r.tokens.get(r.at).is_some_and(|t| t.text != "(") {
            let t = r.take()?;
            let (name, n) = t
                .text
                .split_once(':')
                .ok_or_else(|| format!("line {}: expected name:arity signature", t.line))?;
            if reserved_cpu(name)
                || !identifier(name)
                || n.is_empty()
                || !n.bytes().all(|c| c.is_ascii_digit())
                || (n.len() > 1 && n.starts_with('0'))
            {
                return Err(format!("line {}: noncanonical signature", t.line));
            }
            let n = n
                .parse::<usize>()
                .ok()
                .filter(|n| *n <= 64)
                .ok_or_else(|| format!("line {}: signature arity bound", t.line))?;
            import_lines.insert(name.to_owned(), t.line);
            if r.imports.insert(name.into(), n).is_some() {
                return Err(format!("line {}: duplicate signature", t.line));
            }
        }
        if r.imports.is_empty() {
            return Err("line 1: empty uses declaration".into());
        }
        r.functions = r.imports.clone();
    }
    let v = r.value(0)?;
    if let Some(name) = r.imports.keys().find(|name| !r.used.contains(*name)) {
        return Err(format!(
            "line {}: unused imported signature {name}; each must occur in a checked function call",
            import_lines[name]
        ));
    }
    if r.at != r.tokens.len() {
        return Err("trailing source tokens".into());
    }
    Ok(v)
}
/// Explicit offline conversion, never an active source fallback.
pub fn migrate(bytes: &[u8]) -> Result<String> {
    if bytes.len() > LIMIT
        || bytes.len() < 4
        || bytes[0] != b'!'
        || !b"kgab".contains(&bytes[1])
        || &bytes[2..4] != b"1 "
    {
        return Err("expected legacy source revision 1".into());
    }
    let v = trame_compact::parse(&[b"!1 ", &bytes[4..]].concat()).map_err(|e| e.to_string())?;
    encode(&v, bytes[1])
}
fn scalar(v: &Value) -> Result<String> {
    let s = trame_compact::to_string(v).map_err(|e| e.to_string())?;
    Ok(s.strip_prefix("!1 ")
        .ok_or("compact scalar header")?
        .to_owned())
}
fn emit(
    v: &Value,
    indent: usize,
    tail: bool,
    profile: u8,
    funcs: &std::collections::BTreeMap<String, usize>,
    visible: &std::collections::BTreeMap<String, usize>,
) -> Result<String> {
    Ok(match v {
        Value::Object(m) => {
            let mut s = "(".to_owned();
            for (k, v) in m {
                s.push_str(&format!(
                    "\n{}{} {}",
                    " ".repeat(indent),
                    scalar(&Value::from(k.as_str()))?,
                    emit(v, indent, true, profile, funcs, visible)?
                ));
            }
            s.push_str(&format!("\n{})", " ".repeat(indent)));
            s
        }
        Value::Array(a) => {
            if profile == b'k'
                && a.len() == 3
                && a[0].as_str() == Some("get")
                && a[1].as_str().is_some_and(identifier)
                && (a[2].as_str().is_some_and(identifier) || a[2].as_u64().is_some())
            {
                return Ok(format!(
                    "{}.{}",
                    a[1].as_str().unwrap(),
                    a[2].as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| a[2].as_u64().unwrap().to_string())
                ));
            }
            if b"kg".contains(&profile)
                && a.len() == 5
                && a[0].as_str() == Some("fn")
                && a[1].as_str().is_some()
                && a[2].as_array().is_some_and(|p| {
                    p.len().is_multiple_of(2) && p.iter().all(|v| v.as_str().is_some())
                })
                && a[3].as_str().is_some()
            {
                let p = a[2].as_array().unwrap();
                let mut s = format!(
                    "fn {} {}",
                    scalar(&a[1])?,
                    short_type(a[3].as_str().unwrap())
                );
                for pair in p.as_chunks::<2>().0 {
                    let ty = short_type(pair[1].as_str().unwrap());
                    s.push_str(&format!(
                        " {}{}",
                        pair[0].as_str().unwrap(),
                        if ty == "i" {
                            String::new()
                        } else {
                            format!(":{ty}")
                        }
                    ));
                }
                s.push(' ');
                s.push_str(&emit(&a[4], indent, true, profile, funcs, visible)?);
                s
            } else if !a.is_empty() && a.iter().all(Value::is_array) {
                let rows = a.iter().all(|v| {
                    v.as_array().is_some_and(|r| {
                        r.first().is_some_and(|h| {
                            !h.is_array() && !h.is_object() && h.as_str() != Some("fn")
                        })
                    })
                });
                let mut s = if rows { "::" } else { ":" }.to_owned();
                let mut width = 100;
                let mut available = visible.clone();
                for v in a {
                    if let Some(r) = v.as_array()
                        && r.len() == 5
                        && r[0].as_str() == Some("fn")
                        && let (Some(n), Some(p)) = (r[1].as_str(), r[2].as_array())
                    {
                        available.insert(n.into(), p.len() / 2);
                    }
                    let part = if rows {
                        emit_row(
                            v.as_array().unwrap(),
                            indent + 2,
                            profile,
                            funcs,
                            &available,
                        )?
                    } else {
                        emit(v, indent + 2, true, profile, funcs, &available)?
                    };
                    if !part.contains('\n') && width + part.len() + 2 <= 100 {
                        s.push_str("; ");
                        width += part.len() + 2;
                    } else {
                        s.push('\n');
                        s.push_str(&" ".repeat(indent + 2));
                        width = if part.contains('\n') {
                            100
                        } else {
                            indent + 2 + part.len()
                        };
                    }
                    s.push_str(&part);
                }
                s
            } else {
                let vector = profile == b'g'
                    && tail
                    && !matches!(
                        (a.first().and_then(Value::as_str), a.len()),
                        (Some("f2"), 3) | (Some("f3"), 4) | (Some("f4"), 5)
                    )
                    && a.first()
                        .and_then(Value::as_str)
                        .is_some_and(|s| matches!(s, "f2" | "f3" | "f4"));
                let mut head = None;
                if let Some(op) = a.first().and_then(Value::as_str) {
                    let alias = canonical_head(op, a.len(), profile);
                    if !(profile == b'k' && alias == "bits")
                        && !(profile == b'g'
                            && (matches!(alias, "zero" | "one" | "vec2" | "vec3" | "vec4")
                                || fractional(alias)))
                        && operation(alias, profile)
                            .or_else(|| visible.get(alias).map(|&n| (alias, n)))
                            .is_some_and(|(o, n)| o == op && n + 1 == a.len())
                    {
                        head = Some(alias);
                    }
                }
                let bits = profile == b'k'
                    && tail
                    && a.first().and_then(Value::as_str) == Some("bits")
                    && (2..=33).contains(&a.len());
                let (mut s, start) = if bits {
                    ("bits".into(), 1)
                } else if vector {
                    (format!("vec{}", &a[0].as_str().unwrap()[1..]), 1)
                } else {
                    head.map_or((format!(":{}", a.len()), 0), |h| (h.to_owned(), 1))
                };
                let mut multiline = false;
                for (i, v) in a[start..].iter().enumerate() {
                    if multiline {
                        s.push('\n');
                        s.push_str(&" ".repeat(indent));
                    } else {
                        s.push(' ');
                    }
                    let part =
                        if profile == b'k' && start == 0 && i == 0 && v.as_str() == Some("bits") {
                            "bits".into()
                        } else {
                            emit(
                                v,
                                indent,
                                tail && i + start + 1 == a.len(),
                                profile,
                                funcs,
                                visible,
                            )?
                        };
                    multiline = part.contains('\n');
                    s.push_str(&part);
                }
                s
            }
        }
        Value::String(s) if profile == b'g' && s == "f0" => "zero".into(),
        Value::String(s) if profile == b'g' && s == "f1" => "one".into(),
        Value::String(s) if profile == b'g' && s.strip_prefix('f').is_some_and(fractional) => {
            s[1..].into()
        }
        Value::String(s)
            if (profile == b'g' && (s == "zero" || s == "one" || fractional(s)))
                || (profile == b'k'
                    && (matches!(s.as_str(), "uses" | "bits") || dotted(s).is_some()))
                || operation(s, profile).is_some()
                || matches!(s.as_str(), "vec2" | "vec3" | "vec4")
                || funcs.contains_key(s)
                || s == "fn"
                || s.starts_with(':') =>
        {
            format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
        }
        _ => scalar(v)?,
    })
}
fn emit_row(
    a: &[Value],
    indent: usize,
    profile: u8,
    funcs: &std::collections::BTreeMap<String, usize>,
    visible: &std::collections::BTreeMap<String, usize>,
) -> Result<String> {
    let mut s = if let Some(op) = a[0].as_str() {
        let candidate = canonical_head(op, a.len(), profile);
        if operation(candidate, profile).is_some_and(|(o, n)| o == op && n + 1 == a.len()) {
            candidate.into()
        } else if operation(op, profile).is_some() {
            format!("'{}'", op.replace('\\', "\\\\").replace('\'', "\\'"))
        } else {
            scalar(&a[0])?
        }
    } else {
        scalar(&a[0])?
    };
    let mut multiline = false;
    for (i, v) in a.iter().enumerate().skip(1) {
        if multiline {
            s.push('\n');
            s.push_str(&" ".repeat(indent));
        } else {
            s.push(' ');
        }
        let part = emit(v, indent, i + 1 == a.len(), profile, funcs, visible)?;
        multiline = part.contains('\n');
        s.push_str(&part);
    }
    Ok(s)
}
fn reserved_cpu(name: &str) -> bool {
    operation(name, b'k').is_some()
        || operation(canonical(name), b'k').is_some()
        || matches!(name, "bits" | "hex" | "fn")
}
fn external_signatures(
    v: &Value,
    locals: &std::collections::BTreeMap<String, usize>,
) -> std::collections::BTreeMap<String, usize> {
    type Found = std::collections::BTreeMap<String, Option<(usize, usize)>>;
    fn expr(v: &Value, locals: &std::collections::BTreeMap<String, usize>, found: &mut Found) {
        let Some(a) = v.as_array() else {
            return;
        };
        let Some(op) = a.first().and_then(Value::as_str) else {
            return;
        };
        let builtin = reserved_cpu(op);
        if !builtin && !locals.contains_key(op) && identifier(op) && a.len() <= 65 {
            let n = a.len() - 1;
            found
                .entry(op.into())
                .and_modify(|prior| {
                    if let Some((arity, count)) = prior {
                        if *arity == n {
                            *count += 1;
                        } else {
                            *prior = None;
                        }
                    }
                })
                .or_insert(Some((n, 1)));
        }
        for v in &a[1..] {
            expr(v, locals, found);
        }
    }
    fn block(v: &Value, locals: &std::collections::BTreeMap<String, usize>, found: &mut Found) {
        let Some(rows) = v.as_array() else {
            return;
        };
        for row in rows {
            let Some(a) = row.as_array() else {
                continue;
            };
            match (a.first().and_then(Value::as_str), a.len()) {
                (Some("let" | "set"), 3) => expr(&a[2], locals, found),
                (Some("ret"), 2) => expr(&a[1], locals, found),
                (Some("if"), 3 | 4) => {
                    expr(&a[1], locals, found);
                    for b in &a[2..] {
                        block(b, locals, found);
                    }
                }
                (Some("for"), 5) => {
                    expr(&a[2], locals, found);
                    expr(&a[3], locals, found);
                    block(&a[4], locals, found);
                }
                (Some("while"), 3) => {
                    expr(&a[1], locals, found);
                    block(&a[2], locals, found);
                }
                _ => {
                    for argument in a.iter().skip(1) {
                        expr(argument, locals, found);
                    }
                }
            }
        }
    }
    let mut found = Found::new();
    if let Some(decls) = v
        .as_object()
        .and_then(|m| m.get("decls"))
        .and_then(Value::as_array)
    {
        for d in decls {
            if let Some(a) = d.as_array()
                && a.len() == 5
                && a[0].as_str() == Some("fn")
            {
                block(&a[4], locals, &mut found);
            }
        }
    }
    found
        .into_iter()
        .filter_map(|(name, n)| n.filter(|(_, count)| *count >= 3).map(|(n, _)| (name, n)))
        .collect()
}
pub fn encode(v: &Value, profile: u8) -> Result<String> {
    if !b"kgab".contains(&profile) {
        return Err("unknown source profile".into());
    }
    // Preserve the existing canonical-value size/depth bounds before recursive emission.
    let _ = trame_compact::encode(v).map_err(|e| e.to_string())?;
    fn collect(v: &Value, funcs: &mut std::collections::BTreeMap<String, usize>) {
        match v {
            Value::Array(a) => {
                if a.len() == 5
                    && a[0].as_str() == Some("fn")
                    && let (Some(n), Some(p)) = (a[1].as_str(), a[2].as_array())
                {
                    funcs.insert(n.into(), p.len() / 2);
                }
                for v in a {
                    collect(v, funcs);
                }
            }
            Value::Object(m) => {
                for v in m.values() {
                    collect(v, funcs);
                }
            }
            _ => {}
        }
    }
    let mut funcs = Default::default();
    collect(v, &mut funcs);
    let imports = if profile == b'k' {
        external_signatures(v, &funcs)
    } else {
        Default::default()
    };
    funcs.extend(imports.clone());
    let declaration = if imports.is_empty() {
        String::new()
    } else {
        let mut text = "uses".to_owned();
        let mut width = 8;
        for (name, n) in &imports {
            let item = format!("{name}:{n}");
            if width + item.len() + 1 > 100 {
                text.push_str("\n  ");
                width = 2;
            } else {
                text.push(' ');
                width += 1;
            }
            text.push_str(&item);
            width += item.len();
        }
        text.push('\n');
        text
    };
    let out = format!(
        "!{}2 {}{}\n",
        profile as char,
        declaration,
        emit(v, 0, true, profile, &funcs, &imports)?
    );
    if out.len() > LIMIT {
        return Err("source size".into());
    }
    if parse(out.as_bytes(), profile)? != *v {
        return Err("source encoding round-trip mismatch".into());
    }
    Ok(out)
}
