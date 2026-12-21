//! Checker-local JSON reader: no floating point or lossy object construction.
use crate::{Diagnostic, Result, invalid, unresolved};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Value {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}
pub(crate) fn parse(bytes: &[u8]) -> Result<Value> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(unresolved(
            "transport.size",
            "record exceeds supported 4 MiB",
        ));
    }
    let text =
        std::str::from_utf8(bytes).map_err(|_| invalid("transport.utf8", "invalid UTF-8"))?;
    let mut p = Parser {
        text,
        s: text.as_bytes(),
        i: 0,
    };
    let value = p.value(1)?;
    p.ws();
    if p.i != p.s.len() {
        return Err(p.error());
    }
    Ok(value)
}
struct Parser<'a> {
    text: &'a str,
    s: &'a [u8],
    i: usize,
}
impl Parser<'_> {
    fn error(&self) -> Diagnostic {
        invalid("transport.json", format!("invalid JSON at byte {}", self.i))
    }
    fn ws(&mut self) {
        while self
            .s
            .get(self.i)
            .is_some_and(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
        {
            self.i += 1;
        }
    }
    fn take(&mut self, b: u8) -> Result<()> {
        if self.s.get(self.i) != Some(&b) {
            return Err(self.error());
        }
        self.i += 1;
        Ok(())
    }
    fn word(&mut self, word: &[u8], v: Value) -> Result<Value> {
        if self.s.get(self.i..self.i + word.len()) != Some(word) {
            return Err(self.error());
        }
        self.i += word.len();
        Ok(v)
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        self.ws();
        if depth > 128 && matches!(self.s.get(self.i), Some(b'[' | b'{')) {
            return Err(unresolved("transport.depth", "nesting exceeds 128"));
        }
        match self.s.get(self.i).copied() {
            Some(b'n') => self.word(b"null", Value::Null),
            Some(b't') => self.word(b"true", Value::Bool(true)),
            Some(b'f') => self.word(b"false", Value::Bool(false)),
            Some(b'"') => self.string().map(Value::String),
            Some(b'0'..=b'9') => {
                let start = self.i;
                self.i += 1;
                if self.s[start] != b'0' {
                    while self.s.get(self.i).is_some_and(u8::is_ascii_digit) {
                        self.i += 1;
                    }
                }
                Ok(Value::Number(
                    String::from_utf8(self.s[start..self.i].to_vec()).expect("ASCII digits"),
                ))
            }
            Some(b'[') => {
                self.i += 1;
                self.ws();
                let mut a = Vec::new();
                if self.s.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Value::Array(a));
                }
                loop {
                    a.push(self.value(depth + 1)?);
                    self.ws();
                    if self.s.get(self.i) == Some(&b']') {
                        self.i += 1;
                        break;
                    }
                    self.take(b',')?;
                }
                Ok(Value::Array(a))
            }
            Some(b'{') => {
                self.i += 1;
                self.ws();
                let mut o = BTreeMap::new();
                if self.s.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Value::Object(o));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    self.take(b':')?;
                    let v = self.value(depth + 1)?;
                    if o.insert(k, v).is_some() {
                        return Err(invalid(
                            "transport.duplicate",
                            "duplicate decoded object key",
                        ));
                    }
                    self.ws();
                    if self.s.get(self.i) == Some(&b'}') {
                        self.i += 1;
                        break;
                    }
                    self.take(b',')?;
                }
                Ok(Value::Object(o))
            }
            _ => Err(self.error()),
        }
    }
    fn hex4(&mut self) -> Result<u16> {
        let mut n = 0;
        for _ in 0..4 {
            let b = *self.s.get(self.i).ok_or_else(|| self.error())?;
            self.i += 1;
            let d = match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                b'A'..=b'F' => b - b'A' + 10,
                _ => return Err(self.error()),
            };
            n = n * 16 + u16::from(d);
        }
        Ok(n)
    }
    fn string(&mut self) -> Result<String> {
        self.take(b'"')?;
        let mut out = String::new();
        loop {
            let b = *self.s.get(self.i).ok_or_else(|| self.error())?;
            self.i += 1;
            match b {
                b'"' => return Ok(out),
                0..=31 => return Err(self.error()),
                b'\\' => {
                    let e = *self.s.get(self.i).ok_or_else(|| self.error())?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let h = self.hex4()?;
                            let scalar = if (0xd800..=0xdbff).contains(&h) {
                                self.take(b'\\')?;
                                self.take(b'u')?;
                                let l = self.hex4()?;
                                if !(0xdc00..=0xdfff).contains(&l) {
                                    return Err(self.error());
                                }
                                0x10000 + ((u32::from(h) - 0xd800) << 10) + (u32::from(l) - 0xdc00)
                            } else {
                                u32::from(h)
                            };
                            out.push(char::from_u32(scalar).ok_or_else(|| self.error())?);
                        }
                        _ => return Err(self.error()),
                    }
                }
                _ => {
                    self.i -= 1;
                    let c = self.text[self.i..].chars().next().expect("nonempty");
                    self.i += c.len_utf8();
                    out.push(c);
                }
            }
        }
    }
}
impl Value {
    pub(crate) fn array(&self) -> Result<&[Self]> {
        match self {
            Self::Array(a) => Ok(a),
            _ => Err(invalid("record.shape", "expected array")),
        }
    }
    pub(crate) fn string(&self) -> Result<&str> {
        match self {
            Self::String(s) => Ok(s),
            _ => Err(invalid("record.shape", "expected string")),
        }
    }
    pub(crate) fn uint(&self, max: u64) -> Result<u64> {
        match self {
            Self::Number(s) => s
                .parse::<u64>()
                .ok()
                .filter(|n| *n <= max)
                .ok_or_else(|| invalid("record.range", "unsigned integer out of range")),
            _ => Err(invalid("record.shape", "expected unsigned integer")),
        }
    }
    pub(crate) fn fields(&self, keys: &[&str]) -> Result<&BTreeMap<String, Self>> {
        match self {
            Self::Object(o) if o.len() == keys.len() && keys.iter().all(|k| o.contains_key(*k)) => {
                Ok(o)
            }
            _ => Err(invalid("record.fields", "missing or unknown fields")),
        }
    }
}
