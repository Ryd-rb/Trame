use trame_bootstrap::{Bootstrap, COMPILER, IMAGE_CAPACITY, SCANNER};
use trame_systems_ir_provisional::machine::Effect;
use trame_wire::{Kind, Record, parse_record};
const SPLIT: &[u8] = include_bytes!("../../../../../../examples/split.trame");
fn both(b: &Bootstrap, src: &[u8], expected: u8) {
    let result = b.interpret(src, IMAGE_CAPACITY).unwrap();
    let other = parse_record(Kind::Program, src);
    assert_eq!(result.status, expected, "{src:?} {result:?}");
    match other {
        Ok(rec) => {
            let Record::Program(program) = rec.record() else {
                panic!()
            };
            assert_eq!(
                result.image,
                Some(trame_encode::emit(program).unwrap()),
                "{src:?}"
            );
        }
        Err(e) => {
            assert!(result.image.is_none(), "{e} {src:?}");
            assert!(matches!(result.status, 1..=7 | 10));
            if result.status == 10 {
                assert_eq!(result.diagnostic(), e.code);
            }
            if matches!(result.status, 6 | 7) {
                assert_eq!(result.diagnostic(), e.code);
                assert_eq!(format!("/code/{}", result.position), e.path);
            }
        }
    }
}

#[test]
fn every_opcode_exact_little_endian_and_lexical_variants() {
    let b = Bootstrap::installed().unwrap();
    let all = "!u1\nconst 0 65535\nmov 15 0\naddw 0 1 2\nsubw 3 4 5\nule 6 7 8\neq 9 10 11\nand 12 13 14\nxor 15 15 15\nor 7 8 9\nshr 11 11 15\nshl 10 2 0\nmulw 1 2 3\nult 3 4 5\nbr0 0 14\njmp 15\nret 0 0 0";
    both(&b, all.as_bytes(), 0);
    both(
        &b,
        all.replace(' ', "\t  ").replace('\n', "\r\n \t").as_bytes(),
        0,
    );
    both(&b, b"!u1\r\n\tret 15 15 15  \t\r\n", 0);
    both(
        &b,
        b"!u1\nconst 15 0\nconst 15 256\nconst 0 32768\nret 1 0 15",
        0,
    );
    both(&b, b"!u1\nret 0 0 0\nret 1 2 3", 0);
    both(
        &b,
        format!("!u1\njmp 63\n{}ret 0 0 0\n", "mov 0 0\n".repeat(62)).as_bytes(),
        0,
    );
}

#[test]
fn reject_invalid_syntax_shapes_and_successors_even_after_a_return() {
    let b = Bootstrap::installed().unwrap();
    for (s, status) in [
        ("", 1),
        ("!u1", 5),
        ("!u1\n", 5),
        ("!u1\r", 1),
        ("\u{feff}!u1\nret 0 0 0", 1),
        ("!u1 \nret 0 0 0", 1),
        (
            "!1 (format um.program/1 profile UM16 code [[ret 0 0 0]])",
            1,
        ),
        (
            r#"{"format":"um.program/1","profile":"UM16","code":[["ret",0,0,0]]}"#,
            1,
        ),
        ("!u1\nRET 0 0 0", 2),
        ("!u1\nret 0 0 0\n\n", 2),
        ("!u1\n\n", 2),
        ("!u1\nconst1 2\nret 0 0 0", 3),
        ("!u1\nret 0 0", 3),
        ("!u1\nret 0 0 0 0", 3),
        ("!u1\nret 00 0 0", 3),
        ("!u1\nret -1 0 0", 3),
        ("!u1\nret +1 0 0", 3),
        ("!u1\nret 0 0 0\r", 3),
        ("!u1\nret 0 0 0#no", 3),
        ("!u1\nret 0 0 0\0", 3),
        ("!u1\nmov 0 0 0\nret 0 0 0", 3),
        ("!u1\nconst 0 65536\nret 0 0 0", 3),
        ("!u1\njmp 18446744073709551616\nret 0 0 0", 3),
        ("!u1\nret 16 0 0", 4),
        ("!u1\nret 0 16 0", 4),
        ("!u1\nshl 0 0 16\nret 0 0 0", 4),
        ("!u1\nret 0 0 0\nmov 0 16", 4),
        ("!u1\njmp 0\nret 0 0 0", 6),
        ("!u1\nbr0 1 2\nret 0 0 0", 6),
        ("!u1\nret 0 0 0\njmp 0", 6),
        ("!u1\nret 0 0 0\nbr0 0 2", 6),
        ("!u1\njmp 65535", 10),
        ("!u1\nbr0 0 64\nret 0 0 0", 10),
        ("!u1\njmp 63\nret 0 0 0", 6),
        ("!u1\nmov 0 0", 7),
        ("!u1\nret 0 0 0\nconst 0 1", 7),
    ] {
        both(&b, s.as_bytes(), status)
    }
    both(&b, b"!u1\n\xff 0 0 0", 2);
    both(
        &b,
        format!("!u1\n{}", "ret 0 0 0\n".repeat(65)).as_bytes(),
        5,
    );
}

#[test]
fn exact_buffer_permissions_count_and_no_partial_product() {
    let b = Bootstrap::installed().unwrap();
    for cap in [0, 1, 7, 8, 11, 12, 39] {
        let r = b.interpret(SPLIT, cap).unwrap();
        assert_eq!(r.status, 8);
        assert!(r.position > cap as u64);
        assert!(r.image.is_none());
    }
    let m = b.execute(SPLIT, 40, 50_000).unwrap();
    let writes: Vec<_> = m
        .trace()
        .iter()
        .filter_map(|e| {
            if let Effect::Store(p, bytes) = &e.effect {
                assert_eq!(p.allocation, 2);
                Some((p.offset, bytes.len()))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        writes,
        [
            (8, 4),
            (12, 4),
            (16, 4),
            (20, 4),
            (24, 4),
            (28, 4),
            (32, 4),
            (36, 4),
            (0, 8)
        ]
    );
    assert_eq!(m.allocation(1).unwrap().bytes(), SPLIT);
    assert_eq!(
        m.allocation(2).unwrap().bytes(),
        b.interpret(SPLIT, 40).unwrap().image.unwrap()
    );
    assert!(
        b.execute(SPLIT, 40, 10)
            .err()
            .unwrap()
            .0
            .starts_with("unresolved.")
    );
    assert!(
        b.interpret(&vec![0; 32769], 264)
            .unwrap_err()
            .0
            .starts_with("unresolved.")
    );
    assert!(
        b.interpret(SPLIT, 265)
            .unwrap_err()
            .0
            .starts_with("unresolved.")
    );
    assert!(COMPILER.starts_with(b"!s1 ") && SCANNER.starts_with(b"!s1 "));
}
