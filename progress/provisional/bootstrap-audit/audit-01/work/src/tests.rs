use super::*;

fn image(words: &[[u8; 4]]) -> Vec<u8> {
    let mut b = b"UM16\x01\0".to_vec();
    b.extend_from_slice(&(words.len() as u16).to_le_bytes());
    for w in words {
        b.extend_from_slice(w);
    }
    b
}
fn pass(source: &str, words: &[[u8; 4]]) -> Report {
    let r = audit(source.as_bytes(), Product::Image(&image(words)));
    assert_eq!(r.status, Status::Pass, "{r:?}");
    assert_eq!(r.inputs, 65536);
    assert_eq!(
        audit(source.as_bytes(), Product::Rejected).status,
        Status::Fail
    );
    assert!(r.trace_sha256.is_some());
    r
}
#[test]
fn all_sixteen_shapes_and_overlapping_operands() {
    let rows = [
        ("const 15 65535", [1, 15, 255, 255]),
        ("mov 15 0", [2, 15, 0, 0]),
        ("addw 0 0 15", [3, 0, 0, 15]),
        ("subw 0 0 15", [4, 0, 0, 15]),
        ("ule 0 0 15", [5, 0, 0, 15]),
        ("eq 0 0 15", [6, 0, 0, 15]),
        ("and 0 0 15", [7, 0, 0, 15]),
        ("xor 0 0 15", [8, 0, 0, 15]),
        ("or 0 0 15", [9, 0, 0, 15]),
        ("shr 0 0 15", [10, 0, 0, 15]),
        ("shl 0 0 15", [11, 0, 0, 15]),
        ("mulw 0 0 15", [12, 0, 0, 15]),
        ("ult 0 0 15", [13, 0, 0, 15]),
        ("br0 0 1", [16, 0, 1, 0]),
        ("jmp 1", [17, 0, 1, 0]),
    ];
    for (line, word) in rows {
        pass(
            &format!("!u1\n{line}\nret 0 15 0\n"),
            &[word, [18, 0, 15, 0]],
        );
    }
    pass("!u1\nret 0 0 0\n", &[[18, 0, 0, 0]]);
}
#[test]
fn all_valid_text_layouts_and_exact_byte_bindings() {
    let canonical = pass(
        "!u1\nconst 1 256\nret 0 1 1\n",
        &[[1, 1, 0, 1], [18, 0, 1, 1]],
    );
    let alternate = pass(
        "!u1\r\n\t const\t1  256 \t\r\nret\t0 1\t1",
        &[[1, 1, 0, 1], [18, 0, 1, 1]],
    );
    assert_ne!(canonical.source, alternate.source);
    assert_eq!(canonical.image, alternate.image);
    assert_eq!(canonical.trace_sha256, alternate.trace_sha256);
}
#[test]
fn a80_two_identical_wrong_builds_are_both_rejected() {
    let source=b"!u1\nconst 1 2048\nule 2 0 1\nbr0 2 6\nsubw 3 1 0\nmov 4 0\nret 6 4 3\nconst 5 1\nret 5 6 6\n";
    let words = [
        [1, 1, 0, 8],
        [5, 2, 0, 1],
        [16, 2, 6, 0],
        [4, 3, 1, 0],
        [2, 4, 0, 0],
        [18, 6, 4, 3],
        [1, 5, 1, 0],
        [18, 5, 6, 6],
    ];
    let good = image(&words);
    assert_eq!(audit(source, Product::Image(&good)).status, Status::Pass);
    let mut first = good.clone();
    first[12] = 13; // Strict comparison is wrong at k=2048.
    let second = first.clone();
    assert_eq!(first, second);
    let a = audit(source, Product::Image(&first));
    let b = audit(source, Product::Image(&second));
    assert_eq!(a, b);
    assert_eq!(a.status, Status::Fail);
    assert_eq!(
        a.witness,
        Some(ByteWitness {
            offset: 12,
            pc: Some(1),
            expected: Some(5),
            actual: Some(13)
        })
    );
    // Independently demonstrate the functional witness, rather than relying on byte inequality alone.
    let src = parse_program(source).unwrap();
    let bad = decode(&first).unwrap();
    assert_eq!(trace(&src, 2048).result, [0, 2048, 0]);
    assert_eq!(trace(&bad, 2048).result, [1, 0, 0]);
    assert_ne!(a.source, a.image);
}
#[test]
fn matching_outputs_and_unreachable_code_never_hide_mistranslations() {
    let source = b"!u1\nret 0 0 0\nconst 1 7\nret 1 1 1\n";
    let good = image(&[[18, 0, 0, 0], [1, 1, 7, 0], [18, 1, 1, 1]]);
    assert_eq!(audit(source, Product::Image(&good)).status, Status::Pass);
    let mut bad = good.clone();
    bad[14] = 8;
    for k in 0..=u16::MAX {
        assert_eq!(
            trace(&decode(&good).unwrap(), k),
            trace(&decode(&bad).unwrap(), k)
        );
    }
    let r = audit(source, Product::Image(&bad));
    assert_eq!(r.status, Status::Fail);
    assert_eq!(r.witness.unwrap().pc, Some(1));
    let dead_bad = b"!u1\nret 0 0 0\nconst 16 7\nret 1 1 1\n";
    assert_eq!(audit(dead_bad, Product::Rejected).status, Status::Pass);
    assert_eq!(audit(dead_bad, Product::Image(&good)).status, Status::Fail);
}
#[test]
fn every_single_byte_substitution_and_length_change_is_rejected() {
    let src = b"!u1\nconst 1 65535\nret 0 1 1\n";
    let good = image(&[[1, 1, 255, 255], [18, 0, 1, 1]]);
    for i in 0..good.len() {
        for v in 0..=u8::MAX {
            if v == good[i] {
                continue;
            }
            let mut bad = good.clone();
            bad[i] = v;
            let r = audit(src, Product::Image(&bad));
            assert_eq!(r.status, Status::Fail);
            assert_eq!(r.witness.unwrap().offset, i);
        }
    }
    for length in 0..good.len() {
        assert_eq!(
            audit(src, Product::Image(&good[..length])).status,
            Status::Fail
        );
    }
    let mut extra = good;
    extra.push(0);
    assert_eq!(audit(src, Product::Image(&extra)).status, Status::Fail);
}
#[test]
fn invalid_sources_must_be_rejected_and_valid_sources_must_not() {
    for source in [
        "!u1",
        "!u1\n",
        "!u1\n\nret 0 0 0",
        "!u1\nret 0 0 0\n\n",
        "!u1\nRET 0 0 0",
        "!u1\nret 16 0 0",
        "!u1\nret 0 16 0",
        "!u1\nret 0 0 16",
        "!u1\nret 00 0 0",
        "!u1\nret +0 0 0",
        "!u1\nret -0 0 0",
        "!u1\nret 0x0 0 0",
        "!u1\nret 0 0",
        "!u1\nret 0 0 0 0",
        "!u1\nret 0 0 0 #comment",
        "!u1\nret 0 0 0\r",
        "!u1\nret 0\u{a0}0 0",
        "!u1\nconst 1 65536\nret 0 0 0",
        "!u1\nconst 1 18446744073709551616\nret 0 0 0",
        "!u1\nshr 1 0 16\nret 0 0 0",
        "!u1\nshl 1 0 16\nret 0 0 0",
        "!u1\njmp 0\nret 0 0 0",
        "!u1\njmp 2\nret 0 0 0",
        "!u1\nbr0 0 0\nret 0 0 0",
        "!u1\nbr0 0 2\nret 0 0 0",
        "!u1\nconst 1 0",
        "!u1\nbr0 0 1",
        "!u1\nret 0 0 0\nmov 0 0",
        "!1 (format um.program/1 profile UM16 code [])",
        "\u{feff}!u1\nret 0 0 0",
        "!u1 \nret 0 0 0",
        "!u1\nlabel: ret 0 0 0",
    ] {
        let r = audit(source.as_bytes(), Product::Rejected);
        assert_eq!(r.status, Status::Pass, "{source:?}: {r:?}");
        assert_eq!(r.inputs, 0);
    }
    assert_eq!(
        audit(b"!u1\nret 0 0 0", Product::Rejected).code,
        "audit.wrong-rejection"
    );
    assert_eq!(
        audit(b"!u1\nret 0 0 0", Product::Rejected).status,
        Status::Fail
    );
    assert_eq!(
        audit(b"!u1\nret 0 0 \xff", Product::Rejected).status,
        Status::Pass
    );
}
#[test]
fn resource_unsupported_and_count_boundaries() {
    for source in ["!s1 ()", "!w1 ()", "!u2\nret 0 0 0"] {
        assert_eq!(
            audit(source.as_bytes(), Product::Rejected).status,
            Status::Unresolved
        );
    }
    let mut max = b"!u1\n".to_vec();
    max.extend_from_slice(&b"mov 0 0\n".repeat(63));
    max.extend_from_slice(b"ret 0 0 0\n");
    let mut words = vec![[2, 0, 0, 0]; 63];
    words.push([18, 0, 0, 0]);
    assert_eq!(
        audit(&max, Product::Image(&image(&words))).status,
        Status::Pass
    );
    let excessive = format!("!u1\n{}ret 0 0 0\n", "mov 0 0\n".repeat(64));
    assert_eq!(
        audit(excessive.as_bytes(), Product::Rejected).status,
        Status::Pass
    );
    let too_large = vec![b' '; MAX_BYTES + 1];
    let r = audit(&too_large, Product::Rejected);
    assert_eq!(r.status, Status::Unresolved);
    assert!(r.source.is_none());
    let mut at_limit = b"!u1\nret 0 0 0".to_vec();
    at_limit.resize(MAX_BYTES, b' ');
    assert_eq!(audit(&at_limit, Product::Rejected).status, Status::Fail);
    assert_eq!(
        audit(b"!u1\nret 0 0 0", Product::Image(&too_large)).status,
        Status::Unresolved
    );
}
#[test]
fn compact_report_roundtrips_with_bound_artifacts() {
    let r = pass("!u1\nret 0 0 0", &[[18, 0, 0, 0]]);
    let b = r.to_compact();
    assert!(b.starts_with(b"!1 ("));
    let parsed = trame_checker_core::compact::parse(&b).unwrap();
    let Value::Object(m) = parsed else {
        panic!("record expected")
    };
    assert_eq!(m["status"], Value::String("pass".into()));
    assert_eq!(m["model"], Value::String(MODEL.into()));
    assert_eq!(m.len(), 13);
}
