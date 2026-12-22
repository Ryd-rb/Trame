use super::*;
const ID: &[u8] = b"!u1\nret 0 1 0\n";
const X: &str = "x86-64/1";
const A: &str = "aarch64/1";
const V: &str = "rv64i/1";
const ID_X: &str = "89f831d289f9";

#[test]
fn separate_histories_same_destination_and_coverage() {
    let branch = b"!u1\nbr0 0 1\nret 0 1 0\n";
    // Both native outcomes reach byte 4. Only the edge label distinguishes them.
    let r = custom(branch, ID, X, "85ff740089f831d289f9").unwrap();
    assert_eq!(r.cuts.len(), 2);
    assert_eq!((r.cuts[0].hi, r.cuts[1].lo), (0, 1));
    assert_eq!(r.cuts[1].source, vec![(0, 2), (1, 4)]);
    assert_eq!(r.cuts[1].postopt, vec![(0, 4)]);
    assert_eq!(r.cuts[1].ticks, 2);
    assert!(r.stages[4].witnesses.contains(&(2, "taken".into(), 0)));
    assert!(
        r.stages[4]
            .witnesses
            .contains(&(2, "fallthrough".into(), 1))
    );
    for (src, h) in [
        (b"!u1\nbr0 1 1\nret 0 1 0\n".as_slice(), ID_X),
        (ID, "31d2740089f889f9"),
        (ID, "eb0289f889f831d289f9"),
    ] {
        let err = custom(src, ID, X, h).unwrap_err();
        assert_eq!(err.code, "coverage");
        assert!(err.detail.contains("equivalent"));
    }
}

#[test]
fn structural_and_unknown_state() {
    for (p, h, code) in [
        (X, "eb01c3", "encoding"),
        (X, "6689f8", "encoding"),
        (X, "484089f8", "encoding"),
        (X, "8b07", "encoding"),
        (X, "0fb6c4", "encoding"),
        (X, "b800", "encoding"),
        (X, "e9ffffffff", "destination"),
        (X, "ebfe", "destination"),
        (X, "0f94c0", "undefined"),
        (X, "85ff0f94c031d289f9", "undefined"),
        (X, "85ff740289f889c131d2", "undefined"),
        (X, "89f80fafc70f94c1", "undefined"),
        (X, "89f889fa89f9bb00000000", "clobber"),
        (X, "85ff0f94c089c131d2", "undefined"),
        (X, "b80000010031d289f9", "result"),
        (X, "4889f848c1e02031d289f9", "result"),
        (A, "00000014", "destination"),
        (A, "c0035fd6", "encoding"),
        (A, "00008052ff", "encoding"),
        (A, "1f00046b", "undefined"),
        (A, "e1179f1a", "undefined"),
        (A, "1f000091", "encoding"),
        (A, "10008052", "clobber"),
        (A, "1f0000eb", "undefined"),
        (V, "130500", "encoding"),
        (V, "6f002000", "destination"),
        (V, "67800000", "encoding"),
        (V, "13010000", "clobber"),
        (V, "93520504", "encoding"),
        (V, "b3025302", "encoding"),
    ] {
        let issue = custom(ID, ID, p, h).unwrap_err();
        assert_eq!(issue.code, code, "{h} {issue:?}")
    }
}

#[test]
fn bitfields_flags_and_packed_lanes() {
    // zero-init via XOR. SETcc writes eight bits only, MOVZX reads just those bits.
    let eq = b"!u1\neq 1 0 1\nret 1 0 0\n";
    custom(eq, eq, X, "85ff0f94c00fb6c089fa89f9").unwrap();
    custom(eq, eq, X, "85ff400f94c6400fb6c689fa89f9").unwrap();
    custom(ID, ID, X, "4889f848c1e03048c1e83031d289f9").unwrap();
    custom(ID, ID, A, "e203002ae1031f2a").unwrap();
    // X4 holds two packed copies. Extract bits 16..31 to X2.
    custom(ID, ID, A, "e403002a044000aa827c50d3e1031f2a").unwrap();
    custom(ID, ID, A, "e403002a043c70b3827c50d3e1031f2a").unwrap();
    custom(ID, ID, V, "9312050393d602039305000013860600").unwrap();
    let sq = b"!u1\nmulw 0 0 0\nret 0 1 1\n";
    custom(sq, sq, X, "89f80fafc725ffff000031d231c9").unwrap();
    custom(sq, sq, A, "007c001b003c0012e1031f2ae2031f2a").unwrap();
    // A64 CMP W0,WZR then CSET W1,EQ. Early result copy preserves input.
    custom(eq, eq, A, "1f001f6be1179f1ae203002ae003012ae103022a").unwrap();
    let less = b"!u1\nconst 2 1\nult 3 0 2\nule 4 0 2\nret 3 4 0\n";
    custom(less, less, X, "83ff010f92c00f96c20fb6c00fb6d289f9").unwrap();
    custom(less, less, A, "230080521f00036be203002ae1879f1ae0279f1a").unwrap();
}
#[test]
fn source_boundaries_and_alias_partitions() {
    for t in [
        "!u1\nret 0 0 0\nbad 0",
        "!u1\nret 0 0 0\nmov 16 1\nret 0 0 0",
        "!u1\njmp 0",
        "!u1\njmp 1",
        "!u1\nshl 2 1 16\nret 0 0 0",
        "!u1\nret 0 0 0\n\n",
        "!u1\nconst 0 65536\nret 0 0 0",
        "!u1\nbr0 0 2\nret 0 1 0",
        "!u1\n",
        "!u1\rret 0 1 0",
    ] {
        assert!(image(t.as_bytes()).is_err(), "{t}")
    }
    let all=b"!u1\nconst 1 65535\nmov 2 0\naddw 3 2 1\nsubw 4 3 1\nule 5 1 4\neq 6 0 4\nand 7 3 2\nxor 8 7 1\nor 9 2 8\nshr 10 9 15\nshl 11 8 0\nmulw 12 11 3\nult 13 1 2\nmov 14 0\nbr0 0 15\njmp 16\nret 4 15 14\n";
    custom(all, ID, X, ID_X).unwrap();
    let mut many = format!("!u1\n{}ret 0 15 0\n", "mov 0 0\n".repeat(63));
    custom(many.as_bytes(), ID, X, ID_X).unwrap();
    many.insert_str(4, "mov 0 0\n");
    assert!(image(many.as_bytes()).is_err());
    for op in [
        "addw", "subw", "ule", "eq", "and", "xor", "or", "mulw", "ult",
    ] {
        for regs in ["0 0 0", "0 0 1", "0 1 0", "2 0 0", "2 0 1"] {
            let s = format!("!u1\nconst 1 65535\n{op} {regs}\nret 0 1 2\n");
            let a = trame_checker_core::parse_program(s.as_bytes()).unwrap();
            let b =
                trame_isa_models::source::Program::decode(&image(s.as_bytes()).unwrap()).unwrap();
            for k in [0, 1, 32767, 32768, 65534, 65535] {
                assert_eq!(trame_checker_core::trace(&a, k).result, b.run(k).outputs)
            }
        }
    }
}
#[test]
fn immutable_bindings_and_forged_evidence() {
    let r = &public().regions[2];
    let (u, out) = witness(r, &r.image, true);
    let report = check_bytes(&u, &out).unwrap();
    let mut claims = Claims {
        cuts: report.cuts.clone(),
        results: vec![(65535, [1, 0, 1])],
    };
    assert_eq!(
        check_evidence(&u, &out, Some(&claims)).unwrap_err().code,
        "result"
    );
    claims.results.clear();
    claims.cuts[0].source.remove(2);
    assert_eq!(
        check_evidence(&u, &out, Some(&claims)).unwrap_err().code,
        "path"
    );
    claims.cuts[0].lo = 1;
    assert_eq!(
        check_evidence(&u, &out, Some(&claims)).unwrap_err().code,
        "partition"
    );
    let mut changed = u.clone();
    changed.insert("source.trame".into(), ID.to_vec());
    assert_eq!(check_bytes(&changed, &out).unwrap_err().code, "binding");
    let mut b = u.clone();
    b.get_mut("source.um16").unwrap()[8] = 0xff;
    let new = sealed(&b, X, &r.image, &rows(&out));
    assert!(check_bytes(&b, &new).is_err());
    let mut alternate = out.clone();
    alternate.get_mut("map.trc").unwrap().push(b' ');
    assert_eq!(report.revalidate(&u, &alternate).unwrap_err().code, "stale");
    for (name, old, new, code) in [
        ("map.trc", "0000000000010000", "ffffffffffffffff", "layout"),
        ("map.trc", "64 0 39", "64 0 38", "spans"),
        ("map.trc", "64 0 39", "9 0 39", "spans"),
        ("target.trc", "cmp", "mov", "opcode"),
        ("target.trc", "81ff", "81fe", "selection"),
        ("target.trc", "6 ja", "7 ja", "selection"),
    ] {
        let mut o = out.clone();
        let rec = String::from_utf8(o[name].clone())
            .unwrap()
            .replace(old, new);
        o.insert(name.into(), rec.into_bytes());
        assert_eq!(check_bytes(&u, &o).unwrap_err().code, code)
    }
    for pins in [
        vec![(15, "89".into())],
        vec![(16, "fa".into())],
        vec![(15, "89fa".into()); 2],
        vec![(usize::MAX, "00".into())],
    ] {
        let a = unit(SPLIT, SPLIT, X, &pins);
        let b = sealed(&a, X, &r.image, &rows(&out));
        assert_eq!(check_bytes(&a, &b).unwrap_err().code, "pin-range");
    }
}
fn rows(out: &Closure) -> String {
    let t = std::str::from_utf8(&out["target.trc"]).unwrap();
    t.split_once("rows [")
        .unwrap()
        .1
        .strip_suffix("])")
        .unwrap()
        .into()
}

#[test]
fn llvm_register_vectors() {
    // Handwritten assembler, LLVM 22.1.8 integrated MC. No target code executed.
    // Six instructions per multiplier bit, then a 16-bit projection.
    let sq = b"!u1\nmulw 0 0 0\nret 0 1 1\n";
    let h = concat!(
        "930500009352050093f21200b30250401313050033735300b38565009352150093f21200b30250401313150033735300",
        "b38565009352250093f21200b30250401313250033735300b38565009352350093f21200b30250401313350033735300",
        "b38565009352450093f21200b30250401313450033735300b38565009352550093f21200b30250401313550033735300",
        "b38565009352650093f21200b30250401313650033735300b38565009352750093f21200b30250401313750033735300",
        "b38565009352850093f21200b30250401313850033735300b38565009352950093f21200b30250401313950033735300",
        "b38565009352a50093f21200b30250401313a50033735300b38565009352b50093f21200b30250401313b50033735300",
        "b38565009352c50093f21200b30250401313c50033735300b38565009352d50093f21200b30250401313d50033735300",
        "b38565009352e50093f21200b30250401313e50033735300b38565009352f50093f21200b30250401313f50033735300",
        "b385650013950503135505039305000013060000"
    );
    assert_eq!(custom(sq, sq, V, h).unwrap().selected.len(), 101);
    let high = b"!u1\nconst 1 65535\nule 2 1 0\neq 3 1 0\nret 0 2 3\n";
    custom(
        high,
        high,
        V,
        "b70201009382f2ffb335550093c5150033c3a20013361300",
    )
    .unwrap();
    custom(ID, ID, X, "4189f849c1e0104909f8410fb7c049c1e8104489c131d2").unwrap();
    custom(ID, ID, A, "030080d2e3ffdff2630000aa623c40d301008052").unwrap();
}
#[test]
fn address_and_span_rebinding() {
    for (i, base) in [
        (0, "0000000000010001"),
        (2, "0000800000000000"),
        (2, "0200000000000000"),
        (2, "00007ffffffffff0"),
        (3, "0001000000000000"),
        (3, "fffffffffffffffc"),
    ] {
        let r = &public().regions[i];
        let (mut u, mut out) = witness(r, &r.image, true);
        let old = hash(&u["plan.trc"]);
        let change = |v: &[u8]| {
            std::str::from_utf8(v)
                .unwrap()
                .replace("0000000000010000", base)
        };
        u.insert("plan.trc".into(), change(&u["plan.trc"]).into_bytes());
        out.insert(
            "map.trc".into(),
            change(&out["map.trc"])
                .replace(&old, &hash(&u["plan.trc"]))
                .into_bytes(),
        );
        assert_eq!(check_bytes(&u, &out).unwrap_err().code, "layout")
    }
    let r = &public().regions[0];
    let (u, mut out) = witness(r, &r.image, true);
    // The taken-only block cannot belong to a valid-path-only subtraction.
    let m = std::str::from_utf8(&out["map.trc"])
        .unwrap()
        .replace("[64 0 40]", "[64 0 28] [3 28 40]");
    out.insert("map.trc".into(), m.into_bytes());
    assert_eq!(check_bytes(&u, &out).unwrap_err().code, "spans")
}

#[test]
fn flag_boundaries_and_negative_immediates() {
    let zero = b"!u1\neq 1 0 1\nret 1 0 0\n";
    // CMP edi,1 and a zero shift leave CF set exactly for input zero.
    custom(zero, zero, X, "83ff01c1e7000f92c00fb6c089fa89f9").unwrap();
    // Carry out of k + 0xffffffff, then a low-byte overwrite.
    let nz = b"!u1\nult 1 1 0\nret 1 0 0\n";
    custom(nz, nz, X, "89f889fa89f983c0ff0f92c00fb6c0").unwrap();
    custom(zero, zero, X, "89f889fa89f983e8010f92c00fb6c0").unwrap();
    // Sign-extended negative LUI plus negative ADDI projects to 0xefff.
    let neg = b"!u1\nconst 1 61439\nret 0 1 0\n";
    custom(neg, neg, V, "b7f5ffff9385f5ff9395050393d5050313060500").unwrap();
    custom(ID, ID, A, "023c4092e1031f2a").unwrap();
    // CBZ to fallthrough still requires both labels.
    let a = custom(ID, ID, A, "20000034e203002ae1031f2a").unwrap();
    assert_eq!(a.cuts.len(), 2);
}
