//! Guarded decoding only: every content span is previously validated compact
//! string content, excludes its outer quotes, and lies in one readable live source
//! allocation. Bare spans contain only the compact bare alphabet. Quoted spans
//! contain complete shortest UTF-8 scalars or legal complete scalar escapes.
//! key_scalar additionally requires i < end at a scalar/escape boundary; its end
//! is the content end, never the closing quote. Equal/reserved admit empty spans
//! with start == end; start > end is outside their contracts. No normalization.
//! decode_* helpers are internal and inherit the guarded scalar/tail assumptions.
//! Tests validate bodies independently before guest execution and grant only
//! their exact byte intervals, including nonzero offsets and empty spans. Invalid
//! input rejection belongs to CompactLex/parser, not these infallible helpers.
use num_traits::ToPrimitive;
use std::collections::BTreeMap;
use trame_systems_ir_provisional::{
    Module,
    ir::Contracts,
    machine::{Allocation, Data, Effect, Effects, Machine, Pointer, Range},
};
struct Decoder {
    module: Module,
    contracts: Contracts,
}
impl Decoder {
    fn new() -> Self {
        let (module, contracts) = trame_bootstrap::frontend().unwrap();
        Self { module, contracts }
    }
    fn run(&self, name: &str, source: &[u8], args: &[u64], spans: &[(u64, u64)]) -> Vec<Data> {
        let mut module = self.module.clone();
        module.entry = name.into();
        let mut values = vec![Data::Ptr(Pointer {
            allocation: 1,
            offset: 0,
        })];
        values.extend(args.iter().map(|n| Data::integer("u64", *n).unwrap()));
        let reads = spans
            .iter()
            .map(|&(start, end)| {
                assert!(start <= end && end <= source.len() as u64);
                Range {
                    allocation: 1,
                    start,
                    end,
                }
            })
            .collect();
        let mut machine = Machine::new(
            module,
            &self.contracts,
            values,
            BTreeMap::from([(
                1,
                Allocation::owned(
                    if source.is_empty() {
                        vec![0xa5]
                    } else {
                        source.to_vec()
                    },
                    true,
                    1,
                    0,
                )
                .unwrap(),
            )]),
            Effects {
                reads,
                writes: vec![],
            },
        )
        .unwrap();
        machine.run_isolated(30_000).unwrap();
        for event in machine.trace() {
            match &event.effect {
                Effect::Load(p, bytes) => {
                    assert_eq!(p.allocation, 1);
                    assert_eq!(bytes.len(), 1);
                    assert!(spans.iter().any(|&(a, b)| a <= p.offset && p.offset < b));
                }
                Effect::Store(..) => panic!("decoder wrote"),
                _ => (),
            }
        }
        assert_eq!(
            &machine.allocation(1).unwrap().bytes()[..source.len()],
            source
        );
        machine.result(0).unwrap().to_vec()
    }
    fn scalar(&self, source: &[u8], i: u64, end: u64) -> (u32, u64) {
        assert!(i < end);
        let result = self.run("key_scalar", source, &[end, i], &[(i, end)]);
        let [Data::Int(_, code), Data::Int(_, next)] = result.as_slice() else {
            panic!()
        };
        (code.to_u32().unwrap(), next.to_u64().unwrap())
    }
    fn equal(&self, a: &str, b: &str) -> bool {
        let expected = body(a) == body(b);
        let source = format!("?!{a};{b}!?");
        let start_a = 2;
        let end_a = start_a + a.len() as u64;
        let start_b = end_a + 1;
        let end_b = start_b + b.len() as u64;
        let result = self.run(
            "key_equal",
            source.as_bytes(),
            &[start_a, end_a, start_b, end_b],
            &[(start_a, end_a), (start_b, end_b)],
        );
        let [Data::Bool(actual)] = result.as_slice() else {
            panic!()
        };
        assert_eq!(*actual, expected, "{a:?} vs {b:?}");
        *actual
    }
    fn reserved(&self, a: &str) -> bool {
        let decoded = body(a);
        let source = format!("?!{a}!?");
        let end = 2 + a.len() as u64;
        let result = self.run("key_reserved", source.as_bytes(), &[2, end], &[(2, end)]);
        let [Data::Bool(actual)] = result.as_slice() else {
            panic!()
        };
        assert_eq!(
            *actual,
            matches!(decoded.as_str(), "format" | "profile"),
            "{a:?}"
        );
        *actual
    }
}
fn body(source: &str) -> String {
    trame_wire::compact::parse(format!("!1 '{source}'").as_bytes())
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned()
}
#[test]
fn exact_scalar_values_and_next_positions() {
    let d = Decoder::new();
    for content in [
        "_.$/@AZaz09:+-",
        r"\\\'\n\r\t",
        r"\u{0}\u{1}\u{1f}\u{7F}\u{D7ff}\u{E000}\u{10ffff}",
        "é中🦀",
        r"\u{000061}z",
    ] {
        let expected = body(content);
        let source = format!("?!{content}!?");
        let end = 2 + content.len() as u64;
        let mut cursor = 2;
        for scalar in expected.chars() {
            let (code, next) = d.scalar(source.as_bytes(), cursor, end);
            assert_eq!(code, scalar as u32, "{content} at {cursor}");
            assert!(cursor < next && next <= end);
            cursor = next;
        }
        assert_eq!(cursor, end);
    }
    for (content, expected) in [
        ("a", 1),
        ("é", 2),
        ("中", 3),
        ("🦀", 4),
        (r"\n", 2),
        (r"\u{41}", 6),
        (r"\u{10ffff}", 10),
    ] {
        let decoded = body(content);
        assert_eq!(
            d.scalar(content.as_bytes(), 0, content.len() as u64),
            (decoded.chars().next().unwrap() as u32, expected)
        );
    }
}
#[test]
fn literal_and_escaped_scalar_boundaries() {
    let d = Decoder::new();
    for code in [
        0x20, 0x7e, 0x80, 0x7ff, 0x800, 0xd7ff, 0xe000, 0xffff, 0x10000, 0x10ffff,
    ] {
        let literal = char::from_u32(code).unwrap().to_string();
        let escaped = format!(r"\u{{{code:X}}}");
        assert!(d.equal(&literal, &escaped));
        assert!(d.equal(&escaped, &literal));
        assert_eq!(
            d.scalar(literal.as_bytes(), 0, literal.len() as u64),
            (code, literal.len() as u64)
        );
    }
    for code in [0, 1, 9, 10, 13, 31, 127] {
        let minimal = format!(r"\u{{{code:x}}}");
        let padded = format!(r"\u{{{code:06X}}}");
        assert!(d.equal(&minimal, &padded));
    }
}
#[test]
fn equality_is_decoded_and_normalization_free() {
    let d = Decoder::new();
    for (a, b) in [
        ("", ""),
        ("same", "same"),
        ("format", r"f\u{6f}rmat"),
        (r"\n", r"\u{a}"),
        (r"\'", r"\u{27}"),
        (r"\\", r"\u{5c}"),
    ] {
        assert!(d.equal(a, b));
        assert!(d.equal(b, a));
    }
    for (a, b) in [
        ("", "x"),
        ("x", ""),
        ("a", "b"),
        ("abc", "ab"),
        ("ab", "abc"),
        ("é", r"e\u{301}"),
        (r"a\u{0}", "a"),
        (r"\n", "n"),
        ("Format", "format"),
        ("🦀", "🦁"),
    ] {
        assert!(!d.equal(a, b));
        assert!(!d.equal(b, a));
    }
    let empty = d.run("key_equal", b"", &[0, 0, 0, 0], &[]);
    assert_eq!(empty, vec![Data::Bool(true)]);
}
#[test]
fn reserved_names_match_decoded_content_exactly() {
    let d = Decoder::new();
    for text in [
        "format",
        "profile",
        r"\u{66}ormat",
        r"pro\u{0066}ile",
        r"\u{66}\u{6F}\u{72}\u{6d}\u{61}\u{74}",
    ] {
        assert!(d.reserved(text));
    }
    for text in [
        "",
        "form",
        "formatx",
        "xformat",
        "Format",
        "profiles",
        "Profile",
        r"format\u{0}",
        r"profi\u{301}le",
        "é",
        r"\n",
    ] {
        assert!(!d.reserved(text));
    }
    assert_eq!(
        d.run("key_reserved", b"", &[0, 0], &[]),
        vec![Data::Bool(false)]
    );
}
