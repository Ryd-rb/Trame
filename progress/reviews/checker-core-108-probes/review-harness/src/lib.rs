#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use trame_checker_core::{compact::{self, Value}, *};

    #[test]
    fn reviewer_scalar_and_separator_controls() {
        for n in 0..=127u32 {
            let c = char::from_u32(n).unwrap();
            let encoded = compact::encode(&Value::String(c.to_string())).unwrap();
            assert_eq!(compact::parse(&encoded).unwrap(), Value::String(c.to_string()));
            let raw = format!("!1 '{c}'");
            assert_eq!(compact::parse(raw.as_bytes()).is_ok(), n >= 32 && n != 127 && c != '\'' && c != '\\');
            let raw = format!("!1 [0{c}1]");
            assert_eq!(compact::parse(raw.as_bytes()).is_ok(), matches!(c, ' ' | '\t' | '\r' | '\n'));
        }
        for invalid in [b"!1 '\xc0\xaf'".as_slice(), b"!1 '\xed\xa0\x80'", b"!1 '\xf4\x90\x80\x80'", b"!1 '\xe2\x82'"] {
            assert_eq!(compact::parse(invalid).unwrap_err().code, "transport.utf8");
        }
        for scalar in [0x80, 0x7ff, 0x800, 0xd7ff, 0xe000, 0xffff, 0x10000, 0x10ffff] {
            let c = char::from_u32(scalar).unwrap();
            let raw = format!("!1 '\\u{{{scalar:x}}}'");
            assert_eq!(compact::parse(raw.as_bytes()).unwrap(), Value::String(c.to_string()));
        }
        let value = Value::Object(BTreeMap::from([("😀".into(), Value::Null), ("é".into(), Value::Null), ("z".into(), Value::Null)]));
        assert_eq!(compact::encode(&value).unwrap(), "!1 (z ~ 'é' ~ '😀' ~)".as_bytes());
    }

    #[test]
    fn reviewer_source_and_alias_controls() {
        for newline in ["\n", "\r\n"] {
            for final_newline in ["", newline] {
                let raw = format!("!u1{newline}\tconst 15 65535\t {newline}shl 15 15 15{newline}ret 15 0 15{final_newline}");
                let code = parse_program(raw.as_bytes()).unwrap();
                assert_eq!(code.raw(), raw.as_bytes());
                assert_eq!(trace(&code, 42).result, [32768, 42, 32768]);
                assert_eq!(trace(&code, 42).ticks(), 3);
            }
        }
        let code = parse_program(b"!u1\nbr0 0 1\nret 0 0 0").unwrap();
        let r = replay(&code);
        assert_eq!(r.edges.len(), 2);
        assert_eq!(r.edges[0].to, r.edges[1].to);
        assert_eq!((r.edges[0].count, r.edges[1].count), (1, 65535));
        r.require_coverage().unwrap();
    }

    #[test]
    fn reviewer_exact_total_node_boundary() {
        let mut term = "0".to_string();
        for _ in 0..6 { term = format!("[add {term} {term}]"); }
        let raw = format!("!1 (format um.contract/1 profile UM16 input u16 revision 1 objective test effects [] maxTicks 64 outputs [{term} {term} 0])");
        let c = parse_contract(raw.as_bytes()).unwrap();
        assert_eq!(evaluate(&c, 65535).unwrap(), [0, 0, 0]);
        let over = raw.replace("outputs [", "outputs [[add 0 ");
        let over = over.replacen(&format!("{term} {term}"), &format!("{term}] {term}"), 1);
        assert_eq!(parse_contract(over.as_bytes()).unwrap_err().status, Status::Unresolved);
    }
}
