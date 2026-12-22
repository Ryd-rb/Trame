use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module, Type,
    ir::{Contract, Contracts, Decl},
    machine::{Allocation, Data, Effect, Effects, Machine, Pointer, Range},
};
const LEX: &[u8] = include_bytes!("../../../../../../stdlib/bytes/lex.trame");
const SCAN: &[u8] = include_bytes!("../../../../../../stdlib/bytes/scan.trame");
struct Lexer {
    module: Module,
    contracts: Contracts,
}
impl Lexer {
    fn new() -> Self {
        let mut module = Module::decode(LEX).unwrap();
        let scan = Module::decode(SCAN).unwrap();
        let mut contracts = Contracts::new();
        for (name, ins, outs) in [
            ("byte_at", "ptr u64 u64", "u16"),
            ("lex_space", "u16", "bool"),
            ("lex_initial", "u16", "bool"),
            ("lex_continue", "u16", "bool"),
            ("lex_delimiter", "u16", "bool"),
            ("lex_hex", "u16", "u32"),
            ("lex_scalar", "u32", "bool"),
            ("lex_utf8", "ptr u64 u64", "bool u64"),
            ("lex_escape", "ptr u64 u64", "bool u64"),
            ("lex_quoted", "ptr u64 u64", "u8 u64"),
            ("lex_number", "ptr u64 u64", "u8 u64"),
            ("lex_bare", "ptr u64 u64", "u8 u64"),
            ("next_token", "ptr u64 u64", "u8 u8 u64 u64"),
        ] {
            let types = |s: &str| {
                s.split_whitespace()
                    .map(|t| match t {
                        "ptr" => Type::Ptr,
                        "bool" => Type::Bool,
                        _ => Type::integer(t),
                    })
                    .collect()
            };
            contracts.insert(
                format!("{name}_contract"),
                Contract {
                    inputs: types(ins),
                    outputs: types(outs),
                    ..Contract::default()
                },
            );
        }
        module.validate(&contracts).unwrap();
        assert_eq!(module.name, "CompactLex");
        assert_eq!(module.entry, "next_token");
        assert!(
            matches!(&module.decls[0],Decl::Import(n,_,c) if n=="byte_at" && c=="byte_at_contract")
        );
        module.decls[0] = Decl::Function(scan.function("byte_at").unwrap().clone());
        module.validate(&contracts).unwrap();
        Self { module, contracts }
    }
    fn scan(&self, s: &[u8], n: u64, i: u64) -> [u64; 4] {
        assert!(n <= s.len() as u64);
        let source = if s.is_empty() { vec![0xa5] } else { s.to_vec() };
        let mut m = Machine::new(
            self.module.clone(),
            &self.contracts,
            vec![
                Data::Ptr(Pointer {
                    allocation: 1,
                    offset: 0,
                }),
                Data::integer("u64", n).unwrap(),
                Data::integer("u64", i).unwrap(),
            ],
            BTreeMap::from([(1, Allocation::owned(source, true, 1, 0).unwrap())]),
            Effects {
                reads: vec![Range {
                    allocation: 1,
                    start: 0,
                    end: n,
                }],
                writes: vec![],
            },
        )
        .unwrap();
        m.run_isolated(100_000).unwrap();
        for e in m.trace() {
            match &e.effect {
                Effect::Load(p, b) => {
                    assert_eq!(p.allocation, 1);
                    assert_eq!(b.len(), 1);
                    assert!(p.offset < n);
                }
                Effect::Store(..) => panic!("scanner wrote"),
                _ => (),
            }
        }
        assert_eq!(&m.allocation(1).unwrap().bytes()[..s.len()], s);
        let r = m.result(0).unwrap();
        std::array::from_fn(|j| match &r[j] {
            Data::Int(_, v) => v.to_u64().unwrap(),
            _ => panic!(),
        })
    }
    fn token(&self, s: &[u8]) -> [u64; 4] {
        self.scan(s, s.len() as u64, 0)
    }
}
#[test]
fn exact_spans_and_kinds() {
    let l = Lexer::new();
    for (s, k) in [
        ("[", 1),
        ("]", 2),
        ("(", 3),
        (")", 4),
        ("name", 5),
        ("_.$/@AZaz09:+-", 5),
        ("'text'", 6),
        ("''", 6),
        ("0", 7),
        ("18446744073709551615", 7),
        ("+", 8),
        ("-", 9),
        ("~", 10),
    ] {
        assert_eq!(l.token(s.as_bytes()), [0, k, 0, s.len() as u64], "{s}");
        let padded = format!(" \t\r\n{s}  ");
        assert_eq!(l.token(padded.as_bytes()), [0, k, 4, 4 + s.len() as u64]);
    }
    assert_eq!(l.token(b" \t\r\n"), [1, 0, 4, 4]);
    assert_eq!(l.token(b""), [1, 0, 0, 0]);
    assert_eq!(l.scan(b"abc", 3, 3), [1, 0, 3, 3]);
    assert_eq!(l.scan(b"abc", 3, 4), [2, 0, 4, 4]);
    assert_eq!(l.scan(b"abc", 3, u64::MAX), [2, 0, u64::MAX, u64::MAX]);
    // The caller's logical length, rather than the allocation, bounds reads.
    assert_eq!(l.scan(b"abc!", 3, 0), [0, 5, 0, 3]);
    assert_eq!(l.scan(b"'abc'", 4, 0), [5, 6, 0, 4]);
}
#[test]
fn quoted_scalars_and_all_escapes() {
    let l = Lexer::new();
    for s in [
        r"'\\\'\n\r\t'",
        r"'\u{0}\u{1f}\u{7F}\u{D7ff}\u{E000}\u{10ffff}'",
        "'é中🦀'",
        "'\u{80}\u{7ff}\u{800}\u{ffff}\u{10000}\u{10ffff}'",
    ] {
        assert_eq!(l.token(s.as_bytes()), [0, 6, 0, s.len() as u64], "{s}");
        assert!(trame_wire::compact::parse(format!("!1 {s}").as_bytes()).is_ok());
    }
    for (s, status, pos) in [
        ("'", 5, 1),
        ("'abc", 5, 4),
        ("'\n'", 3, 1),
        ("'\u{7f}'", 3, 1),
        (r"'\x'", 6, 2),
        (r"'\u{}'", 6, 4),
        (r"'\u{1234567}'", 6, 10),
        (r"'\u{d800}'", 6, 8),
        (r"'\u{110000}'", 6, 10),
        (r"'\u1'", 6, 3),
        ("'\\", 6, 2),
    ] {
        let r = l.token(s.as_bytes());
        assert_eq!(r, [status, 6, 0, pos], "{s} {r:?}");
        assert!(trame_wire::compact::parse(format!("!1 {s}").as_bytes()).is_err());
    }
}
#[test]
fn malformed_utf8_is_rejected_without_overread() {
    let l = Lexer::new();
    for bytes in [
        &b"\x80"[..],
        b"\xc0\x80",
        b"\xc1\xbf",
        b"\xc2",
        b"\xe0\x80\x80",
        b"\xed\xa0\x80",
        b"\xf0\x80\x80\x80",
        b"\xf4\x90\x80\x80",
        b"\xf5\x80\x80\x80",
        b"\xff",
        b"\xe2\x28\xa1",
        b"\xf0\x9f\x92",
    ] {
        let mut s = vec![b'\''];
        s.extend_from_slice(bytes);
        s.push(b'\'');
        assert_eq!(l.token(&s)[0], 7, "{s:?}");
    }
    for scalar in [
        0x80, 0x7ff, 0x800, 0xd7ff, 0xe000, 0xffff, 0x10000, 0x10ffff,
    ] {
        let s = format!("'{}'", char::from_u32(scalar).unwrap());
        assert_eq!(l.token(s.as_bytes()), [0, 6, 0, s.len() as u64]);
    }
}
#[test]
fn numeric_and_atom_errors() {
    let l = Lexer::new();
    for s in [
        "00",
        "01",
        "18446744073709551616",
        "9999999999999999999999999999999999999999",
        "1x",
        "1.0",
        "1e2",
        "1[",
        "0'",
        "1,",
        "1_",
    ] {
        assert_eq!(l.token(s.as_bytes())[0], 4, "{s}");
        assert!(trame_wire::compact::parse(format!("!1 {s}").as_bytes()).is_err());
    }
    for s in [
        "+1", "-1", "~x", ":a", "a[", "a(", "a'", "a,", "#", ";", "!s1", "é", "\0",
    ] {
        assert_eq!(l.token(s.as_bytes())[0], 3, "{s}");
    }
    assert_eq!(l.token(b"12]"), [0, 7, 0, 2]);
    assert_eq!(l.token(b"name)"), [0, 5, 0, 4]);
    assert_eq!(l.token(b"+edge"), [3, 0, 0, 1]);
}
#[test]
fn actual_ums_input_and_parser_boundary() {
    let l = Lexer::new();
    let s = include_bytes!("../../../../../../implementation/wire/vectors/put.trame");
    assert!(trame_wire::compact::parse(s).is_ok());
    let mut i = 4;
    let mut count = 0;
    loop {
        let r = l.scan(s, s.len() as u64, i);
        if r[0] == 1 {
            assert_eq!(r[2], s.len() as u64);
            break;
        }
        assert_eq!(r[0], 0, "offset {i}");
        assert!(r[3] > r[2]);
        i = r[3];
        count += 1;
    }
    assert!(count > 100);
    // Lexing is not parsing: these tokenize, but are invalid complete records.
    for s in [
        "[a b)",
        "[[] []] []",
        "(x 1 x 2)",
        "['a'b]",
        "[[] []]garbage",
    ] {
        assert!(trame_wire::compact::parse(format!("!1 {s}").as_bytes()).is_err());
        // First token is still a valid opener; no schema/record acceptance is implied.
        assert_eq!(l.token(s.as_bytes())[0], 0);
    }
}
#[test]
fn exhaustive_ascii_classes_and_truncated_quoted_input() {
    let l = Lexer::new();
    for c in 0u8..=127 {
        let source = [c, b'a', b'b'];
        let initial = c.is_ascii_alphabetic() || b"_.$/@".contains(&c);
        let result = l.token(&source);
        if initial {
            assert_eq!(result, [0, 5, 0, 3], "byte {c}");
        } else if b" \t\r\n".contains(&c) {
            assert_eq!(result, [0, 5, 1, 3], "byte {c}");
        } else if b"[]()".contains(&c) {
            assert_eq!(result[0], 0, "byte {c}");
            assert_eq!(result[3], 1, "byte {c}");
        } else {
            assert_ne!(result[0], 0, "byte {c}");
        }
        if !b"'\\".contains(&c) {
            let quoted = [b'\'', c, b'\''];
            let status = if c < 32 || c == 127 { 3 } else { 0 };
            assert_eq!(l.token(&quoted)[0], status, "quoted byte {c}");
        }
    }
    let source = "'a\\n\\u{10ffff}🦀'".as_bytes();
    for n in 1..source.len() {
        let result = l.scan(source, n as u64, 0);
        assert!(matches!(result[0], 5..=7), "prefix {n}: {result:?}");
        assert!(result[3] <= n as u64);
    }
    assert_eq!(l.token(source), [0, 6, 0, source.len() as u64]);
}
