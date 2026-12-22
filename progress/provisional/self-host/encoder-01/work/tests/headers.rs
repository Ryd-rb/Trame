use num_traits::ToPrimitive;
use trame_bootstrap::{header_model, module_frontend};
use trame_systems_ir_provisional::{Module, machine::Data};

const SMALL: &str = "!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret []]]]]])";

fn read(s: &str, capacity: usize) -> ([u64; 2], Vec<u64>) {
    let m = header_model(s.as_bytes(), capacity, 250_000).unwrap();
    let result = m.result(0).expect("reader terminated");
    assert_eq!(m.allocation(1).unwrap().bytes(), s.as_bytes());
    assert_eq!(result.len(), 2);
    let status = std::array::from_fn(|i| match &result[i] {
        Data::Int(_, v) => v.to_u64().unwrap(),
        _ => panic!(),
    });
    let words = m
        .allocation(2)
        .unwrap()
        .bytes()
        .as_chunks::<8>()
        .0
        .iter()
        .copied()
        .map(u64::from_le_bytes)
        .collect();
    (status, words)
}
#[test]
fn basic_index_and_linkage() {
    module_frontend().unwrap();
    Module::decode(SMALL.as_bytes()).unwrap();
    let (result, index) = read(SMALL, 256);
    assert_eq!(result, [0, 1]);
    assert_eq!(index[2], 0);
    assert_eq!(index[4], 1);
}

fn raw(source: &str, packed: u64) -> &str {
    let a = packed as u32 as usize;
    let b = (packed >> 32) as usize;
    &source[a..b]
}

#[test]
fn preserve_exact_boundaries_order_and_linkage() {
    use trame_systems_ir_provisional::ir::Decl;
    let decls = [
        "[import pool1 pool pool_c]",
        "[static data [array '2' u8] '00f\\u{66}']",
        "[import port device port_c]",
        "[import mapwin window win_c]",
        "[import put procedure put_c]",
        "['f\\u{6e}' 'run_\\u{33}' [] [] c [[b [] [] [r ret []]]]]",
        "[fn run_30 [] [] c [[b [] [] [r ret []]]]]",
    ];
    let name = "a_very_long_module_identifier_012345";
    let t = format!(
        "!s1 (decls [\n{}\n] '\\u{{65}}ntry' run_3 name {name})\n",
        decls.join("\t\n ")
    );
    let m = Module::decode(t.as_bytes()).unwrap();
    let ([status, count], table) = read(&t, 1024);
    assert_eq!(status, 0);
    assert_eq!(count as usize, decls.len());
    assert_eq!(raw(&t, table[0]), m.name);
    assert_eq!(raw(&t, table[1]), m.entry);
    assert_eq!(table[2], 5);
    assert_eq!(table[4], count);
    let mut previous = 0;
    for (i, d) in m.decls.iter().enumerate() {
        let k = table[3] as usize + i * 4;
        let (kind, id) = match d {
            Decl::Function(f) => (1, &f.name),
            Decl::Import(name, ..) => (2, name),
            Decl::Static(name, ..) => (3, name),
        };
        assert_eq!(table[k], kind);
        assert_eq!(raw(&t, table[k + 1]).replace("\\u{33}", "3"), *id);
        let (a, b) = (table[k + 2] as usize, table[k + 3] as usize);
        assert!(a > previous);
        assert_eq!(&t[a..b], decls[i]);
        previous = b;
    }
}

#[test]
fn type_trees_and_empty_lists() {
    for types in [
        "bool ptr u8 u16 u32 u64 u128 i8 i16 i32 i64 i128",
        "[cell u128] [ticket Pool] [cell i8]",
        "[task [ptr [tx [u64 [rx []]]] [ticket _]]] bool",
        "[tx []] [rx [[task []]]] [tx [bool]]",
        "'i\\u{38}' ['\\u{74}icket' a_long_identifier_123]",
    ] {
        let input = SMALL.replace("[] [] c", &format!("[{types}] [u32 [rx []]] c"));
        Module::decode(input.as_bytes()).unwrap();
        assert_eq!(read(&input, 512).0, [0, 1], "{types}");
    }
    for types in [
        "u256",
        "i256",
        "f64",
        "[ticket 7]",
        "[cell bool]",
        "[cell ptr]",
        "[cell [ticket pool]]",
        "[ticket x y]",
        "[]",
        "[task [] u8]",
        "[tx u8]",
        "[rx [] []]",
        "[tuple [bool]]",
        "u8_with_long_suffix_aaaaaaaaaa",
        "[[tx []]]",
    ] {
        for sig in [format!("[{types}] [] c"), format!("[] [{types}] c")] {
            let input = SMALL.replace("[] [] c", &sig);
            assert!(Module::decode(input.as_bytes()).is_err());
            assert_eq!(read(&input, 512).0[0], 24, "{sig}");
        }
    }
}

#[test]
fn reject_non_names_bad_arity_duplicates_and_missing_entry() {
    for (from, to, status) in [
        ("name M", "'n\\u{61}me' M name N", 16),
        ("name M", "profile UM_S", 17),
        ("name M", "name_suffix_of_extra_bytes M", 19),
        ("name M", "", 19),
        ("name M", "name ''", 20),
        ("name M", "name '3abc'", 20),
        ("name M", "name a.b", 20),
        ("name M", "name 'é'", 20),
        ("name M", "name 'A\\u{0}B'", 20),
        ("entry f", "entry 'f-'", 20),
        ("fn f", "fn 'x y'", 20),
        ("fn f", "fn []", 20),
        ("[] c", "[] a.b", 20),
        ("[fn f", "[import '\\u{66}' procedure c] [fn f", 21),
        ("[fn f", "[static f u8 '00'] [fn f", 21),
        (
            "[fn f",
            "[import x procedure c] [static 'x' u8 '00'] [fn f",
            21,
        ),
        ("[fn f", "[import x system c] [fn f", 22),
        ("[fn f", "[import x pool c extra] [fn f", 22),
        ("[fn f", "[static x u8 'FF'] [fn f", 22),
        ("[fn f", "[static x u8 '1'] [fn f", 22),
        ("[fn f", "[static x ptr '00'] [fn f", 22),
        ("[fn f", "[static x [] '00'] [fn f", 22),
        ("[fn f", "[function f", 22),
        ("[[b [] [] [r ret []]]]", "[]", 22),
        ("[[b [] [] [r ret []]]]", "[[b [] [] [r ret []]]] extra", 22),
        ("entry f", "entry g", 23),
        ("[fn f", "[import f procedure c] [fn g", 23),
        ("[fn f", "[static f u8 '00'] [fn g", 23),
    ] {
        let input = SMALL.replacen(from, to, 1);
        assert_ne!(input, SMALL);
        let [code, offset] = read(&input, 512).0;
        assert_eq!(code, status, "{input}");
        assert!((offset as usize) <= input.len());
    }
}

#[test]
fn bounded_scratch_and_fuel_are_not_a_parse_verdict() {
    let ([code, required], words) = read(SMALL, 0);
    assert_eq!(code, 15);
    assert_eq!(words, vec![0xa5a5a5a5a5a5a5a5]);
    let cap = required as usize;
    let (result, short) = read(SMALL, cap - 1);
    assert_eq!(result, [15, required]);
    assert!(short.iter().all(|v| *v == 0xa5a5a5a5a5a5a5a5));
    let (result, exact) = read(SMALL, cap);
    assert_eq!(result, [0, 1]);
    let (result, large) = read(SMALL, cap + 1);
    assert_eq!(result, [0, 1]);
    assert_eq!(large[..cap], exact);
    assert_eq!(large[cap], 0xa5a5a5a5a5a5a5a5);
    assert!(header_model(SMALL.as_bytes(), cap, 1).is_err());
    assert!(header_model(SMALL.as_bytes(), cap, 250_001).is_err());
}

#[test]
fn an_index_does_not_authorize_execution() {
    for input in [
        SMALL.replace("[r ret []]", "[r undefined []]"),
        SMALL.replace("[fn f", "[static bad bool '02'] [fn f"),
        SMALL.replace("[fn f", "[static bad [unknown u8] '00'] [fn f"),
    ] {
        assert_eq!(
            read(&input, 512).0,
            [0, if input.contains("static") { 2 } else { 1 }]
        );
        assert!(Module::decode(input.as_bytes()).is_err());
    }
}
