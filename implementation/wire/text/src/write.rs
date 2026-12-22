use super::*;
use std::fmt::Write;

fn quote(out: &mut String, s: &str) {
    if bare(s) {
        out.push_str(s);
        return;
    }
    out.push('\'');
    for c in s.chars() {
        match c {
            '\'' => out.push_str("\\'"),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0'..='\u{1f}' | '\u{7f}' => write!(out, "\\u{{{:x}}}", c as u32).unwrap(),
            _ => out.push(c),
        }
    }
    out.push('\'');
}
fn write_body(value: &Value, out: &mut String, depth: usize, skip_header: bool) -> Result<()> {
    if depth >= DEPTH && (value.is_array() || value.is_object()) {
        return Err(error("transport.depth", "more than 128 open containers"));
    }
    match value {
        Value::Bool(v) => out.push(if *v { '+' } else { '-' }),
        Value::Null => out.push('~'),
        Value::Number(n) => write!(out, "{n}").unwrap(),
        Value::String(s) => quote(out, s),
        Value::Array(a) => {
            out.push('[');
            for (i, v) in a.iter().enumerate() {
                if i != 0 {
                    out.push(' ')
                }
                write_body(v, out, depth + 1, false)?;
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('(');
            let mut first = true;
            for (key, v) in m {
                if skip_header && matches!(key.as_str(), "format" | "profile") {
                    continue;
                }
                if !first {
                    out.push(' ')
                }
                first = false;
                quote(out, key);
                out.push(' ');
                write_body(v, out, depth + 1, false)?;
            }
            out.push(')');
        }
    }
    if out.len() > LIMIT {
        return Err(error("transport.size", "record exceeds 4 MiB"));
    }
    Ok(())
}
fn source(v: &Value, out: &mut String) -> Result<()> {
    if v["profile"] != UM16 || v.as_object().is_none_or(|m| m.len() != 3) {
        return Err(bad("UM16 source header or fields"));
    }
    let code = v["code"]
        .as_array()
        .ok_or_else(|| bad("instruction list required"))?;
    if !(1..=64).contains(&code.len()) {
        return Err(bad("expected 1 to 64 rows"));
    }
    out.push_str("!u1\n");
    for instr in code {
        let row = instr.as_array().ok_or_else(|| bad("instruction row"))?;
        let name = row
            .first()
            .and_then(Value::as_str)
            .ok_or_else(|| bad("expected mnemonic"))?;
        if !bare(name)
            || !name
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            || row.len() > 4
        {
            return Err(bad("invalid instruction row"));
        }
        out.push_str(name);
        for operand in &row[1..] {
            let n = operand
                .as_u64()
                .ok_or_else(|| bad("unsigned operand expected"))?;
            write!(out, " {n}").unwrap();
        }
        out.push('\n');
        if out.len() > LIMIT {
            return Err(error("transport.size", "source exceeds 4 MiB"));
        }
    }
    Ok(())
}
/// Encode a structural value. Callers must still validate the intended semantic
/// record after encoding. No unknown or redundant source fields are discarded.
pub fn encode(v: &Value) -> Result<Vec<u8>> {
    let mut out = String::new();
    match v["format"].as_str() {
        Some(PROGRAM) => source(v, &mut out)?,
        Some(tag @ (SYSTEMS | APP)) => {
            let (header, expected) = if tag == SYSTEMS {
                ("!s1 ", UMS)
            } else {
                ("!w1 ", WEB)
            };
            if v["profile"] != expected {
                return Err(bad("profile mismatch"));
            }
            out.push_str(header);
            write_body(v, &mut out, 0, true)?;
        }
        _ => {
            out.push_str("!1 ");
            write_body(v, &mut out, 0, false)?;
        }
    }
    Ok(out.into_bytes())
}
pub fn to_vec<T: Serialize + ?Sized>(v: &T) -> Result<Vec<u8>> {
    encode(&to_value(v)?)
}
pub fn to_string<T: Serialize + ?Sized>(v: &T) -> Result<String> {
    String::from_utf8(to_vec(v)?).map_err(|_| bad("invalid encoder UTF-8"))
}
pub fn to_writer<T: Serialize + ?Sized>(mut out: impl std::io::Write, v: &T) -> Result<()> {
    out.write_all(&to_vec(v)?)
        .map_err(|e| error("transport.io", e.to_string()))
}
