use super::*;

fn ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\r' | b'\n')
}
fn number(s: &str) -> Result<u64> {
    if s.is_empty()
        || (s.starts_with('0') && s.len() != 1)
        || !s.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(error(
            "transport.number",
            "expected canonical unsigned decimal",
        ));
    }
    s.parse()
        .map_err(|_| error("transport.number", "unsigned integer exceeds u64"))
}
fn program(s: &str) -> Result<Value> {
    let rows = s
        .strip_prefix("!u1\n")
        .or_else(|| s.strip_prefix("!u1\r\n"))
        .ok_or_else(|| bad("expected !u1 header line"))?;
    let mut code = Vec::new();
    for line in rows.split_terminator('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.contains('\r') || code.len() >= 64 {
            return Err(bad("invalid line ending or more than 64 instructions"));
        }
        let mut parts = line.split([' ', '\t']).filter(|p| !p.is_empty());
        let op = parts.next().ok_or_else(|| bad("empty instruction line"))?;
        if !op
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            || !bare(op)
        {
            return Err(bad("invalid mnemonic"));
        }
        let mut row = vec![Value::from(op)];
        for field in parts {
            if row.len() == 4 {
                return Err(bad("too many operands"));
            }
            row.push(Value::Number(number(field)?));
        }
        code.push(Value::Array(row));
    }
    if rows.ends_with('\r') || code.is_empty() {
        return Err(bad("missing instruction or bare CR"));
    }
    Ok(Value::Object(Map::from([
        ("format".into(), PROGRAM.into()),
        ("profile".into(), UM16.into()),
        ("code".into(), Value::Array(code)),
    ])))
}
struct Cursor<'a> {
    s: &'a str,
    i: usize,
}
impl Cursor<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.i).copied()
    }
    fn skip(&mut self) -> bool {
        let start = self.i;
        while self.peek().is_some_and(ws) {
            self.i += 1
        }
        self.i != start
    }
    fn escape(&mut self) -> Result<char> {
        let c = self.peek().ok_or_else(|| bad("missing escape code"))?;
        self.i += 1;
        Ok(match c {
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'\\' => '\\',
            b'\'' => '\'',
            b'u' if self.peek() == Some(b'{') => {
                self.i += 1;
                let start = self.i;
                while self.peek().is_some_and(|b| b.is_ascii_hexdigit()) {
                    self.i += 1;
                }
                if !(1..=6).contains(&(self.i - start)) || self.peek() != Some(b'}') {
                    return Err(bad("invalid scalar escape"));
                }
                let code = u32::from_str_radix(&self.s[start..self.i], 16)
                    .map_err(|_| bad("invalid scalar"))?;
                self.i += 1;
                char::from_u32(code).ok_or_else(|| bad("invalid Unicode scalar"))?
            }
            _ => return Err(bad("invalid string escape")),
        })
    }
    fn quoted(&mut self) -> Result<String> {
        self.i += 1;
        let mut text = String::new();
        loop {
            let start = self.i;
            while let Some(c) = self.peek() {
                if matches!(c, b'\\' | b'\'' | 0..=31 | 127) {
                    break;
                }
                self.i += 1;
            }
            text.push_str(&self.s[start..self.i]);
            match self.peek() {
                Some(b'\'') => {
                    self.i += 1;
                    return Ok(text);
                }
                Some(b'\\') => {
                    self.i += 1;
                    text.push(self.escape()?);
                }
                _ => return Err(bad("unclosed string or unescaped control")),
            }
        }
    }
    fn word(&mut self) -> &str {
        let start = self.i;
        while let Some(c) = self.peek() {
            if ws(c) || matches!(c, b')' | b']') {
                break;
            }
            self.i += 1;
        }
        &self.s[start..self.i]
    }
    fn key(&mut self) -> Result<String> {
        if self.peek() == Some(b'\'') {
            return self.quoted();
        }
        let s = self.word();
        if bare(s) {
            Ok(s.into())
        } else {
            Err(bad("expected string key"))
        }
    }
    fn atom(&mut self) -> Result<Value> {
        if self.peek() == Some(b'\'') {
            return self.quoted().map(Value::String);
        }
        let s = self.word();
        match s {
            "+" => Ok(Value::Bool(true)),
            "-" => Ok(Value::Bool(false)),
            "~" => Ok(Value::Null),
            _ if bare(s) => Ok(Value::from(s)),
            _ if s.as_bytes().first().is_some_and(u8::is_ascii_digit) => {
                number(s).map(Value::Number)
            }
            _ => Err(bad("invalid atom or missing value")),
        }
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        let opening = match self.peek() {
            Some(c @ (b'(' | b'[')) => c,
            _ => return self.atom(),
        };
        if depth == DEPTH {
            return Err(error("transport.depth", "more than 128 open containers"));
        }
        self.i += 1;
        self.skip();
        let mut map = Map::new();
        let mut seq = Vec::new();
        let end = if opening == b'(' { b')' } else { b']' };
        while self.peek() != Some(end) {
            if end == b')' {
                let key = self.key()?;
                if !self.skip() {
                    return Err(bad("missing key separator"));
                }
                if map.contains_key(&key) {
                    return Err(bad("duplicate key"));
                }
                map.insert(key, self.value(depth + 1)?);
            } else {
                seq.push(self.value(depth + 1)?)
            }
            if !self.skip() && self.peek() != Some(end) {
                return Err(bad("missing separator or wrong closing delimiter"));
            }
        }
        self.i += 1;
        Ok(if end == b')' {
            Value::Object(map)
        } else {
            Value::Array(seq)
        })
    }
}
pub fn parse(b: &[u8]) -> Result<Value> {
    if b.len() > LIMIT {
        return Err(error("transport.size", "record exceeds 4 MiB"));
    }
    let s = std::str::from_utf8(b).map_err(|_| error("transport.utf8", "invalid UTF-8"))?;
    if s.starts_with("!u1") {
        return program(s);
    }
    let (body, profile) = if let Some(rest) = s.strip_prefix("!1 ") {
        (rest, None)
    } else if let Some(rest) = s.strip_prefix("!s1 ") {
        (rest, Some((SYSTEMS, UMS)))
    } else if let Some(rest) = s.strip_prefix("!w1 ") {
        (rest, Some((APP, WEB)))
    } else {
        return Err(error(
            "transport.version",
            "compact transport 1 header required",
        ));
    };
    let mut p = Cursor { s: body, i: 0 };
    p.skip();
    let mut root = p.value(0)?;
    p.skip();
    if p.i != body.len() {
        return Err(bad("trailing data"));
    }
    if let Some((tag, profile)) = profile {
        let m = root
            .as_object_mut()
            .ok_or_else(|| bad("source body must be a named record"))?;
        if m.contains_key("format") || m.contains_key("profile") {
            return Err(bad("duplicate source header"));
        }
        m.insert("format".into(), tag.into());
        m.insert("profile".into(), profile.into());
    } else if matches!(root["format"].as_str(), Some(PROGRAM | SYSTEMS | APP)) {
        return Err(bad("dedicated compact source header required"));
    }
    Ok(root)
}
