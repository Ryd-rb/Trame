//! Preflight only. The strict compact reader is still mandatory.
//! Track container and atom values, excluding object keys and headers.
//! Stop before allocation on overlarge sequences of otherwise tiny atoms.
use super::{Result, unknown};

pub fn bounded(raw: &[u8]) -> Result<()> {
    let Some(mut rest) = raw
        .strip_prefix(b"!1 ")
        .or_else(|| raw.strip_prefix(b"!s1 "))
    else {
        return Ok(());
    };
    let mut keys = [None; 129];
    let mut depth = 0;
    let mut values = 0;
    while let Some((&c, tail)) = rest.split_first() {
        rest = tail;
        if c.is_ascii_whitespace() {
            continue;
        }
        if matches!(c, b')' | b']') {
            if depth == 0 {
                return Ok(());
            }
            depth -= 1;
            continue;
        }
        let key = keys[depth].is_some_and(|x| x);
        keys[depth] = keys[depth].map(|x| !x);
        if !key {
            values += 1;
            if values > 250_000 {
                return Err(unknown("sys.values", "more than 250000 compact values"));
            }
        }
        match c {
            b'(' | b'[' => {
                depth += 1;
                if depth >= keys.len() {
                    return Err(unknown("sys.depth", "more than 128 compact containers"));
                }
                keys[depth] = (c == b'(').then_some(true);
            }
            b'\'' => {
                while let Some((&x, tail)) = rest.split_first() {
                    rest = tail;
                    if x == b'\'' {
                        break;
                    }
                    if x == b'\\' {
                        rest = rest.get(1..).unwrap_or_default()
                    }
                }
            }
            _ => {
                while rest
                    .first()
                    .is_some_and(|c| !c.is_ascii_whitespace() && !matches!(c, b']' | b')'))
                {
                    rest = &rest[1..];
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_value_budget_not_fooled_by_keys_or_quoted_brackets() {
        for n in [249_995, 249_996] {
            let record = format!("!1 ('k \\' a[' [ {}] key (x y) z '[]')", "1 ".repeat(n));
            assert_eq!(bounded(record.as_bytes()).is_ok(), n == 249_995);
        }
        assert!(bounded(format!("!1 {}0{}", "[".repeat(128), "]".repeat(128)).as_bytes()).is_ok());
        assert!(bounded(format!("!s1 {}", "[".repeat(129)).as_bytes()).is_err());
    }
}
