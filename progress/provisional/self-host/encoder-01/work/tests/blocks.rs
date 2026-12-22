use num_traits::ToPrimitive;
use trame_bootstrap::{block_frontend, block_model};
use trame_systems_ir_provisional::machine::Data;

const SIMPLE: &str = "!s1 (name M entry f decls [[fn f [] [] c [[b [] [] [r ret []]]]]])";
fn read(raw: &str, n: usize) -> ([u64; 2], Vec<u64>) {
    let vm = block_model(raw.as_bytes(), n, 250_000).unwrap();
    let result = vm.result(0).expect("reader terminated");
    assert_eq!(vm.allocation(1).unwrap().bytes(), raw.as_bytes());
    assert_eq!(result.len(), 2);
    let status = std::array::from_fn(|i| match &result[i] {
        Data::Int(_, v) => v.to_u64().unwrap(),
        _ => panic!(),
    });
    let words = vm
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
fn same_scratch_as_headers() {
    block_frontend().unwrap();
    let (result, _) = read(SIMPLE, 0);
    assert_eq!(result[0], 15);
    let n = result[1] as usize;
    assert_eq!(read(SIMPLE, n - 1).0, result);
    let (res, w) = read(SIMPLE, n);
    assert_eq!(res, [0, 2]);
    assert_eq!(w[5], w[6] + 2);
    assert_eq!(w[6], w[3] + 4 * w[4]);
    for (word, kind, text) in [
        (w[w[6] as usize], 1, "[b "),
        (w[w[6] as usize + 1], 5, "[r "),
    ] {
        assert_eq!(word >> 32, kind);
        assert!(SIMPLE[word as u32 as usize..].starts_with(text));
    }
}

fn module(body: &str) -> String {
    format!("!s1 (name M entry f decls [[fn f [] [] c [{body}]]])")
}
fn status(body: &str) -> u64 {
    read(&module(body), 4096).0[0]
}

#[test]
fn the_index_preserves_source_order_and_exact_name_scopes() {
    let raw = "!s1 (decls [[fn f [u8] [u8] c [
       [a [[x u8]] [[s [[y u8]] [addw] [x [u8 '2']]]] [t if [bool +] [b [y]] [b [x]]]]
       [b [[x u8]] [] [u ret [x]]]]]
       [fn g [] [] c [[a [] [] [s ret []]]]]] name M entry f)";
    let (result, w) = read(raw, 4096);
    let order = [
        (1, "[a "),
        (2, "[x "),
        (3, "[s "),
        (4, "[y "),
        (5, "[t "),
        (1, "[b "),
        (2, "[x "),
        (5, "[u "),
        (1, "[a "),
        (5, "[s "),
    ];
    assert_eq!(result, [0, order.len() as u64]);
    assert_eq!(w[5] - w[6], order.len() as u64);
    let mut before = 0;
    for (&entry, (kind, text)) in w[w[6] as usize..w[5] as usize].iter().zip(order) {
        let at = entry as u32 as usize;
        assert!(at > before);
        assert!(raw[at..].starts_with(text));
        assert_eq!(entry >> 32, kind);
        before = at;
    }
}

#[test]
fn decoded_duplicates_are_rejected_in_the_right_namespace() {
    for (body, expected) in [
        ("[a [] [] [r ret []]] ['\\u{61}' [] [] [x ret []]]", 26),
        ("[a [[x bool] ['\\u{78}' ptr]] [] [r ret []]]", 28),
        ("[a [[x u8]] [[s [[x u16]] [cast u16] [x]]] [r ret []]]", 28),
        ("[a [] [[s [[x u8] [x u8]] [call f] []]] [r ret []]]", 28),
        ("[a [] [[s [] [call f] []]] ['\\u{73}' ret []]]", 30),
        ("[a [] [] [r ret []]] [b [] [] [r ret []]]", 30),
        (
            "[a [] [[r [] [call f] []]] [s ret []]] [b [] [] [r ret []]]",
            30,
        ),
        ("[same [[same bool]] [] [same ret []]]", 0),
        (
            "[abcdefghijklmnopq [] [] [x ret []]] [abcdefghijklmnopr [] [] [y ret []]]",
            0,
        ),
    ] {
        assert_eq!(status(body), expected, "{body}");
    }
}

#[test]
fn check_field_shapes_including_unvisited_blocks_and_both_alternatives() {
    for (body, expected) in [
        ("x", 25),
        ("[b [] [] [r ret []] extra]", 25),
        ("[b [[x]] [] [r ret []]]", 27),
        ("[b [[x u64 u64]] [] [r ret []]]", 27),
        ("[b [[x [task [[rx [[cell bool]]]]]]] [] [r ret []]]", 27),
        ("[b [[x [ticket '9']]] [] [r ret []]]", 27),
        ("[b [] [[s [] [] []]] [r ret []]]", 34),
        ("[b [] [[s [] [inv] [] bad]] [r ret []]]", 29),
        ("[b [] [[s [] [inv] [[bool ~]]]] [r ret []]]", 32),
        ("[b [] [] [r ret [[i8 1]]]]", 32),
        ("[b [] [] [r ret [[ptr '0']]]]", 32),
        ("[b [] [] [r ret []]] [d [] [] [s wrong []]]", 31),
        ("[b [] [] [r if [bool +] [b []]]]", 33),
        ("[b [] [] [r if [bool +] [b []] [b [] x]]]", 33),
        ("[b [] [] [r try_alloc pool [a] [b []] [b []]]]", 31),
        ("[b [] [] [r go [b []] [b []]]]", 31),
        ("[b [] [] [r try_alloc pool [a b] [b []] [b []]]]", 0),
        (
            "[b [[x [task [[rx [u128]] [tx []] [ticket S] [cell i8]]]]] [] [r ret [[i8 '-128']]]]",
            0,
        ),
    ] {
        assert_eq!(status(body), expected, "{body}");
    }
}

#[test]
fn this_structural_pass_alone_does_not_authorize_execution() {
    for b in [
        "[b [] [] [r go [absent []]]]",
        "[b [] [] [r ret [absent]]]",
        "[b [] [[s [] [unrecognized] []]] [r ret [[u8 '256']]]]",
        "[b [] [] [r ret [[i8 '-0']]]]",
    ] {
        assert_eq!(status(b), 0, "{b}");
    }
}
