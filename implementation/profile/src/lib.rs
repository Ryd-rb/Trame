//! Exact semantics granted to UM16 generation roles. The installed model
//! identity and the independent checker remain separate verification inputs.
#![forbid(unsafe_code)]

pub const UM16: &[u8] = include_bytes!("../um16.trc");

#[cfg(test)]
mod tests {
    use super::*;
    use trame_wire::{compact, parse_attachment};

    #[test]
    fn production_scope_contains_only_the_machine_and_contract_rules() {
        let v = parse_attachment(UM16).unwrap();
        assert_eq!(compact::to_vec(&v).unwrap(), UM16);
        assert_eq!(v["format"], "trame.semantics/1");
        assert_eq!(v["profile"], "UM16");
        assert_eq!(v.as_object().unwrap().len(), 7);
        let text = std::str::from_utf8(UM16).unwrap().to_ascii_lowercase();
        for forbidden in [
            "split",
            "2048",
            "public solution",
            "../",
            "fixture",
            "examples/",
            "https:",
            "json",
            "16 logical ticks",
        ] {
            assert!(!text.contains(forbidden), "{forbidden}");
        }
        for required in [
            "!u1",
            "65536 inputs",
            "all branch outcomes",
            "including return",
            "one logical tick",
            "0..15",
            "255 nodes",
            "32 nodes",
            "witness every",
            "ask on ambiguity",
            "no unreachable exemption",
        ] {
            assert!(text.contains(required), "{required}");
        }
    }

    #[test]
    fn full_instruction_vocabulary_has_exact_arities() {
        let v = parse_attachment(UM16).unwrap();
        let rows = v["instructions"].as_array().unwrap();
        let expected = [
            ("const", "AW"),
            ("mov", "AB"),
            ("addw", "ABC"),
            ("subw", "ABC"),
            ("ule", "ABC"),
            ("eq", "ABC"),
            ("and", "ABC"),
            ("xor", "ABC"),
            ("or", "ABC"),
            ("shr", "ABC"),
            ("shl", "ABC"),
            ("mulw", "ABC"),
            ("ult", "ABC"),
            ("br0", "AW"),
            ("jmp", "W"),
            ("ret", "ABC"),
        ];
        assert_eq!(rows.len(), expected.len());
        for (row, (op, args)) in rows.iter().zip(expected) {
            let fields = row.as_array().unwrap();
            assert_eq!(fields[0], op);
            assert_eq!(fields.len(), args.len() + 2);
            let operands: String = fields[1..fields.len() - 1]
                .iter()
                .map(|x| x.as_str().unwrap())
                .collect();
            assert_eq!(operands, args);
            assert!(!fields.last().unwrap().as_str().unwrap().trim().is_empty());
        }
    }
}
