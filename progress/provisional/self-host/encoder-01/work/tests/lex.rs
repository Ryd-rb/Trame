use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module,
    ir::Contracts,
    machine::{Allocation, Data, Effect, Effects, Machine, Pointer, Range},
};
struct Lexer {
    module: Module,
    contracts: Contracts,
}
impl Lexer {
    fn new() -> Self {
        let (module, contracts) = trame_bootstrap::frontend().unwrap();
        Self { module, contracts }
    }
    fn scan(&self, s: &[u8], n: u64, i: u64) -> [u64; 4] {
        self.run("next_token", s, n, Some(i))
    }
    fn layout(&self, s: &[u8]) -> [u64; 2] {
        self.run("layout", s, s.len() as u64, None)
    }
    fn run<const N: usize>(&self, entry: &str, s: &[u8], n: u64, offset: Option<u64>) -> [u64; N] {
        assert!(n <= s.len() as u64);
        let mut module = self.module.clone();
        entry.clone_into(&mut module.entry);
        let mut args = vec![
            Data::Ptr(Pointer {
                allocation: 1,
                offset: 0,
            }),
            Data::integer("u64", n).unwrap(),
        ];
        if let Some(i) = offset {
            args.push(Data::integer("u64", i).unwrap())
        }
        let source = if s.is_empty() { vec![0xa5] } else { s.to_vec() };
        let mut m = Machine::new(
            module,
            &self.contracts,
            args,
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
        assert_eq!(r.len(), N);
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

#[test]
fn layout_counts_containers_and_values_but_never_keys() {
    let l = Lexer::new();
    for (s, count) in [
        ("!s1 ()", 1),
        ("!s1   ( )\r\n", 1),
        ("!s1 (name X entry f decls [])", 4),
        ("!s1 (a [() [] + - ~ 4] 'b' 'abc')", 9),
        ("!s1 ('é'\t('δ'\n['☕' '\\u{24}']))", 5),
    ] {
        assert!(trame_wire::compact::parse(s.as_bytes()).is_ok());
        assert_eq!(l.layout(s.as_bytes()), [0, count], "{s}");
    }
    let depth = |n| format!("!s1 (k {}0{})", "[".repeat(n), "]".repeat(n));
    assert_eq!(l.layout(depth(127).as_bytes()), [0, 129]);
    assert_eq!(l.layout(depth(128).as_bytes()), [13, 134]);
}
#[test]
fn layout_reports_the_first_structural_error() {
    let l = Lexer::new();
    for (s, kind, at) in [
        ("", 8, 0),
        ("!s1\t()", 8, 0),
        ("!1 ()", 8, 0),
        ("!s1 []", 9, 4),
        ("!s1 (", 10, 5),
        ("!s1 (k)", 10, 6),
        ("!s1 (k [)", 10, 8),
        ("!s1 (k[])", 3, 6),
        ("!s1 ('k'[])", 11, 8),
        ("!s1 (k [1+])", 4, 9),
        ("!s1 (k []k 0)", 11, 9),
        ("!s1 (k [()()])", 11, 10),
        ("!s1 (0 k)", 12, 5),
        ("!s1 (+ [])", 12, 5),
        ("!s1 ([] k)", 12, 5),
        ("!s1 () x", 14, 7),
    ] {
        if s.starts_with("!s1 ") {
            assert!(trame_wire::compact::parse(s.as_bytes()).is_err(), "{s}");
        }
        assert_eq!(l.layout(s.as_bytes()), [kind, at], "{s}");
    }
    for s in [
        &b"!s1 (k '\xff')"[..],
        b"!s1 (k 18446744073709551616)",
        b"!s1 (k 01)",
        b"!s1 (k '\\x')",
    ] {
        assert_ne!(l.layout(s)[0], 0);
    }
}
#[test]
fn layout_does_not_authorize_unchecked_key_or_module_identity() {
    let l = Lexer::new();
    for s in [
        "!s1 (k 1 '\\u{6b}' 2)",
        "!s1 (format wrong)",
        "!s1 ('profile' spoof)",
    ] {
        assert_eq!(l.layout(s.as_bytes())[0], 0);
        assert!(trame_wire::compact::parse(s.as_bytes()).is_err());
    }
}

fn complete(s: &str, words: usize) -> [u64; 2] {
    let m = trame_bootstrap::record_model(s.as_bytes(), words, 250_000).unwrap();
    let result = m.result(0).unwrap();
    assert_eq!(m.allocation(1).unwrap().bytes(), s.as_bytes());
    assert_eq!(result.len(), 2);
    std::array::from_fn(|i| match &result[i] {
        Data::Int(_, v) => v.to_u64().unwrap(),
        _ => panic!(),
    })
}
#[test]
fn complete_names_are_decoded_and_scoped_to_their_record() {
    for s in [
        "!s1 ()",
        "!s1 (a 1 b 2)",
        "!s1 (k [(k 1) (k 2) (format 3 profile 4)] next (next []))",
        "!s1 ('' 0 'é' 1 'e\\u{301}' 2 '🦀' (k 0))",
        "!s1 ('\\u{0}' 0 '\\n' ~ 'format\\u{0}' +)",
        "!s1 (a () b () c () d () e () f () g () h () i () j ())",
    ] {
        let [status, n] = complete(s, 256);
        assert!(trame_wire::compact::parse(s.as_bytes()).is_ok(), "{s}");
        assert_eq!(status, 0, "{s}");
        assert_eq!(complete(s, 0), [15, 129 + 2 * n]);
        assert_eq!(complete(s, (129 + 2 * n) as usize), [0, n]);
    }
    for (s, key, code) in [
        ("!s1 (k 1 '\\u{6b}' 2)", "'\\u", 16),
        ("!s1 (x [(z [] 'z' 0)])", "'z'", 16),
        ("!s1 ('é' [] '\\u{e9}' 0)", "'\\u", 16),
        ("!s1 (a 1 b 2 c [()] a 3)", "a 3", 16),
        ("!s1 ('' ~ '' +)", "'' +", 16),
        ("!s1 (format um.app/1)", "format", 17),
        ("!s1 ('\\u{70}rofile' UM-S)", "'\\u", 17),
    ] {
        assert!(trame_wire::compact::parse(s.as_bytes()).is_err());
        assert_eq!(complete(s, 256), [code, s.find(key).unwrap() as u64], "{s}");
    }
}
#[test]
fn invalid_structure_and_short_scratch_do_not_touch_work() {
    for (s, cap, status) in [("!s1 (a [] b)", 1024, 10), ("!s1 (a 0)", 132, 15)] {
        let m = trame_bootstrap::record_model(s.as_bytes(), cap, 250_000).unwrap();
        assert_eq!(
            m.result(0).unwrap()[0],
            Data::integer("u8", status).unwrap()
        );
        assert!(!m.trace().iter().any(|e| matches!(
            &e.effect,
            Effect::Store(..) | Effect::Load(Pointer { allocation: 2, .. }, _)
        )));
        assert!(m.allocation(2).unwrap().bytes().iter().all(|&b| b == 0xa5));
    }
}
