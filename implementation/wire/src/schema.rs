//! Interpreter for the exact JSON Schema vocabulary used by the frozen UM1 schema.
use crate::Diagnostic;
use serde_json::Value;
use std::sync::LazyLock;
static SCHEMA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../design/interfaces/um1.schema.json"))
        .expect("frozen schema")
});
pub(crate) fn validate(name: &str, value: &Value) -> Result<(), Diagnostic> {
    check(&SCHEMA["$defs"][name], value, "")
}
fn fail(path: &str, detail: impl Into<String>) -> Diagnostic {
    Diagnostic::new("schema.invalid", path, detail)
}
fn check(s: &Value, v: &Value, path: &str) -> Result<(), Diagnostic> {
    if let Some(r) = s["$ref"].as_str() {
        return check(SCHEMA.pointer(&r[1..]).expect("schema reference"), v, path);
    }
    if let Some(c) = s.get("const")
        && v != c
    {
        return Err(fail(path, format!("expected {c}")));
    }
    if let Some(e) = s["enum"].as_array()
        && !e.contains(v)
    {
        return Err(fail(path, "unknown tag"));
    }
    if let Some(choices) = s["oneOf"].as_array() {
        let mut count = 0;
        let mut errors = Vec::new();
        for choice in choices {
            match check(choice, v, path) {
                Ok(()) => count += 1,
                Err(e) => errors.push(e.to_string()),
            }
        }
        if count != 1 {
            return Err(fail(
                path,
                format!("expected exactly one schema variant; {}", errors.join("; ")),
            ));
        }
    }
    if let Some(t) = s["type"].as_str() {
        let valid = match t {
            "object" => v.is_object(),
            "array" => v.is_array(),
            "string" => v.is_string(),
            "integer" => v.as_u64().is_some(),
            _ => false,
        };
        if !valid {
            return Err(fail(path, format!("expected {t}")));
        }
    }
    if let Some(n) = v.as_u64()
        && (s["minimum"].as_u64().is_some_and(|min| n < min)
            || s["maximum"].as_u64().is_some_and(|max| n > max))
    {
        return Err(fail(path, "integer out of range"));
    }
    if let Some(text) = v.as_str() {
        if s["minLength"]
            .as_u64()
            .is_some_and(|min| text.chars().count() < min as usize)
        {
            return Err(fail(path, "string too short"));
        }
        if let Some(pattern) = s["pattern"].as_str() {
            let valid = match pattern {
                "^[a-z0-9][a-z0-9._-]{0,95}$" => crate::valid_id(text),
                "^[a-f0-9]{64}$" => {
                    text.len() == 64
                        && text
                            .bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                }
                _ => return Err(fail(path, "unsupported schema pattern")),
            };
            if !valid {
                return Err(fail(path, "string pattern mismatch"));
            }
        }
    }
    if let Some(a) = v.as_array() {
        if s["minItems"]
            .as_u64()
            .is_some_and(|min| a.len() < min as usize)
            || s["maxItems"]
                .as_u64()
                .is_some_and(|max| a.len() > max as usize)
        {
            return Err(fail(path, "array length out of range"));
        }
        let prefix = s["prefixItems"].as_array();
        for (i, item) in a.iter().enumerate() {
            let child = prefix.and_then(|p| p.get(i)).or_else(|| s.get("items"));
            if let Some(child) = child {
                if child == &Value::Bool(false) {
                    return Err(fail(path, "extra array field"));
                }
                check(child, item, &format!("{path}/{i}"))?;
            }
        }
    }
    if let Some(o) = v.as_object() {
        if let Some(required) = s["required"].as_array() {
            for k in required {
                let k = k.as_str().unwrap();
                if !o.contains_key(k) {
                    return Err(fail(path, format!("missing field {k}")));
                }
            }
        }
        for (k, item) in o {
            if let Some(child) = s["properties"].get(k) {
                check(
                    child,
                    item,
                    &format!("{path}/{}", k.replace('~', "~0").replace('/', "~1")),
                )?;
            } else if s["additionalProperties"] == false {
                return Err(fail(path, format!("unknown field {k}")));
            }
        }
    }
    Ok(())
}
