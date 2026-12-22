//! Independent checker-side compact transport 1. No producer codec is linked.
//! Local adaptation of Trame checker-core compact.rs at a01996e, with a dedicated UM-S entry.
use crate::{Diagnostic, Result, invalid, unresolved};
use std::collections::BTreeMap;
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}
fn first(b: u8) -> bool {
    b.is_ascii_alphabetic() || b"_.$/@".contains(&b)
}
fn rest(b: u8) -> bool {
    first(b) || b.is_ascii_digit() || b":+-".contains(&b)
}
fn whitespace(b: u8) -> bool {
    b" \t\r\n".contains(&b)
}
fn decimal(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        None
    } else {
        s.parse().ok()
    }
}
pub fn parse(bytes: &[u8]) -> Result<Value> {
    read(bytes, b"!1 ")
}
/// Apply a receiver-specific limit before constructing any value (Objective: 1 MiB).
pub fn read(bytes: &[u8], header: &[u8]) -> Result<Value> {
    if bytes.len() > MAX_BYTES {
        return Err(unresolved(
            "transport.size",
            format!("record exceeds {} bytes", MAX_BYTES),
        ));
    }
    let text =
        std::str::from_utf8(bytes).map_err(|_| invalid("transport.utf8", "invalid UTF-8"))?;
    if !bytes.starts_with(header) {
        return Err(invalid("transport.header", "invalid header"));
    }
    let mut p = Parser {
        text,
        bytes,
        i: header.len(),
        left: 250_000,
    };
    p.ws();
    let v = p.value(0)?;
    p.ws();
    if p.i != bytes.len() {
        return Err(p.error());
    }
    ordinary_root(&v)?;
    Ok(v)
}
fn ordinary_root(value: &Value) -> Result<()> {
    if let Value::Object(o) = value
        && let Some(Value::String(format)) = o.get("format")
        && matches!(
            format.as_str(),
            "um.program/1" | "trame.systems/1" | "trame.web-app/1"
        )
    {
        return Err(invalid(
            "transport.source",
            "source records require their dedicated source header",
        ));
    }
    Ok(())
}
struct Parser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    i: usize,
    left: usize,
}
impl Parser<'_> {
    fn error(&self) -> Diagnostic {
        invalid(
            "transport.compact",
            format!("invalid compact text at byte {}", self.i),
        )
    }
    fn ws(&mut self) -> bool {
        let start = self.i;
        while self.bytes.get(self.i).is_some_and(|b| whitespace(*b)) {
            self.i += 1;
        }
        start != self.i
    }
    fn value(&mut self, depth: usize) -> Result<Value> {
        self.left = self
            .left
            .checked_sub(1)
            .ok_or_else(|| unresolved("limit", "node budget"))?;
        let b = *self.bytes.get(self.i).ok_or_else(|| self.error())?;
        match b {
            b'[' | b'(' => {
                if depth == 128 {
                    return Err(unresolved("transport.depth", "nesting exceeds 128"));
                }
                self.i += 1;
                self.ws();
                let close = if b == b'[' { b']' } else { b')' };
                let mut a = Vec::new();
                let mut o = BTreeMap::new();
                while self.bytes.get(self.i) != Some(&close) {
                    if b == b'[' {
                        a.push(self.value(depth + 1)?);
                    } else {
                        let key = self.string()?;
                        if !self.ws() {
                            return Err(self.error());
                        }
                        let val = self.value(depth + 1)?;
                        if o.insert(key, val).is_some() {
                            return Err(invalid("transport.duplicate", "duplicate decoded key"));
                        }
                    }
                    let sep = self.ws();
                    if self.bytes.get(self.i) != Some(&close) && !sep {
                        return Err(self.error());
                    }
                }
                self.i += 1;
                Ok(if b == b'[' {
                    Value::Array(a)
                } else {
                    Value::Object(o)
                })
            }
            b'\'' => self.string().map(Value::String),
            b'+' | b'-' | b'~' => {
                self.i += 1;
                Ok(match b {
                    b'+' => Value::Bool(true),
                    b'-' => Value::Bool(false),
                    _ => Value::Null,
                })
            }
            b'0'..=b'9' => {
                let start = self.i;
                while self.bytes.get(self.i).is_some_and(u8::is_ascii_digit) {
                    self.i += 1;
                }
                let s = &self.text[start..self.i];
                decimal(s).ok_or_else(|| {
                    invalid(
                        "transport.number",
                        "noncanonical or overflowing unsigned integer",
                    )
                })?;
                Ok(Value::Number(s.into()))
            }
            b if first(b) => self.string().map(Value::String),
            _ => Err(self.error()),
        }
    }
    fn string(&mut self) -> Result<String> {
        let b = *self.bytes.get(self.i).ok_or_else(|| self.error())?;
        if first(b) {
            let start = self.i;
            self.i += 1;
            while self.bytes.get(self.i).is_some_and(|b| rest(*b)) {
                self.i += 1;
            }
            return Ok(self.text[start..self.i].into());
        }
        if b != b'\'' {
            return Err(self.error());
        }
        self.i += 1;
        let mut out = String::new();
        loop {
            let c = self
                .text
                .get(self.i..)
                .and_then(|s| s.chars().next())
                .ok_or_else(|| self.error())?;
            self.i += c.len_utf8();
            match c {
                '\'' => return Ok(out),
                '\\' => {
                    let e = *self.bytes.get(self.i).ok_or_else(|| self.error())?;
                    self.i += 1;
                    out.push(match e {
                        b'\\' => '\\',
                        b'\'' => '\'',
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'u' => {
                            if self.bytes.get(self.i) != Some(&b'{') {
                                return Err(self.error());
                            }
                            self.i += 1;
                            let start = self.i;
                            while self.bytes.get(self.i).is_some_and(u8::is_ascii_hexdigit) {
                                self.i += 1;
                            }
                            if !(1..=6).contains(&(self.i - start))
                                || self.bytes.get(self.i) != Some(&b'}')
                            {
                                return Err(self.error());
                            }
                            let n = u32::from_str_radix(&self.text[start..self.i], 16)
                                .map_err(|_| self.error())?;
                            self.i += 1;
                            char::from_u32(n).ok_or_else(|| self.error())?
                        }
                        _ => return Err(self.error()),
                    });
                }
                c if c <= '\u{1f}' || c == '\u{7f}' => return Err(self.error()),
                c => out.push(c),
            }
        }
    }
}
/// Deterministic ordinary-record writer; rejects invalid manually built values.
pub fn encode(value: &Value) -> Result<Vec<u8>> {
    ordinary_root(value)?;
    let mut out = String::from("!1 ");
    write_value(value, &mut out, 0)?;
    if out.len() > MAX_BYTES {
        return Err(unresolved("transport.size", "record exceeds 4 MiB"));
    }
    Ok(out.into_bytes())
}
fn write_string(s: &str, out: &mut String) {
    if s.bytes().next().is_some_and(first) && s.bytes().all(rest) {
        out.push_str(s);
        return;
    }
    out.push('\'');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c <= '\u{1f}' || c == '\u{7f}' => {
                use std::fmt::Write;
                write!(out, "\\u{{{:x}}}", c as u32).expect("String write");
            }
            c => out.push(c),
        }
    }
    out.push('\'');
}
fn write_value(v: &Value, out: &mut String, depth: usize) -> Result<()> {
    if matches!(v, Value::Array(_) | Value::Object(_)) && depth == 128 {
        return Err(unresolved("transport.depth", "nesting exceeds 128"));
    }
    match v {
        Value::Null => out.push('~'),
        Value::Bool(b) => out.push(if *b { '+' } else { '-' }),
        Value::Number(s) => {
            decimal(s).ok_or_else(|| invalid("transport.number", "invalid unsigned integer"))?;
            out.push_str(s);
        }
        Value::String(s) => write_string(s, out),
        Value::Array(a) => {
            out.push('[');
            for (i, v) in a.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                write_value(v, out, depth + 1)?;
            }
            out.push(']');
        }
        Value::Object(o) => {
            out.push('(');
            for (i, (k, v)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                write_string(k, out);
                out.push(' ');
                write_value(v, out, depth + 1)?;
            }
            out.push(')');
        }
    }
    if out.len() > MAX_BYTES {
        return Err(unresolved("transport.size", "record exceeds 4 MiB"));
    }
    Ok(())
}
impl Value {
    pub fn array(&self) -> Result<&[Self]> {
        match self {
            Self::Array(a) => Ok(a),
            _ => Err(invalid("record.shape", "expected array")),
        }
    }
    pub fn string(&self) -> Result<&str> {
        match self {
            Self::String(s) => Ok(s),
            _ => Err(invalid("record.shape", "expected string")),
        }
    }
    pub fn uint(&self, max: u64) -> Result<u64> {
        match self {
            Self::Number(s) => decimal(s)
                .filter(|n| *n <= max)
                .ok_or_else(|| invalid("record.range", "unsigned integer out of range")),
            _ => Err(invalid("record.shape", "expected unsigned integer")),
        }
    }
    pub fn fields(&self, keys: &[&str]) -> Result<&BTreeMap<String, Self>> {
        match self {
            Self::Object(o) if o.len() == keys.len() && keys.iter().all(|k| o.contains_key(*k)) => {
                Ok(o)
            }
            _ => Err(invalid("record.fields", "missing or unknown fields")),
        }
    }
}
