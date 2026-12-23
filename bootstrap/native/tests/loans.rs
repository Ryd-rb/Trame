#![forbid(unsafe_code)]
use trame_native_bootstrap::{
    Fault, Machine, Region, adjacency, bplus, fenwick, indexed_heap, interval_tree, monotone_queue,
    patricia, rank_select, red_black, robin_map, rollback_dsu,
};
use trame_systems_ir_provisional::Module;

#[path = "../lower.rs"]
mod lower;
#[path = "fixtures/searches.rs"]
mod searches;

#[derive(Clone, Copy, Debug)]
enum Op {
    Insert,
    Remove,
    Lookup,
    Clear,
    Place(u64),
    Push,
    Front(u64),
    Tree,
    Split,
    Leaf(u64),
    Branch,
    Payload,
    Find,
    BadBit,
    Cycle,
}

#[derive(Clone, Copy, Debug)]
enum Grant {
    Whole,
    Immutable,
    Narrow,
    Unaligned,
    Offset,
    Alias,
    Foreign,
    Weak,
    Marked,
}

type Snapshot = (Result<Vec<u64>, Fault>, u64, Vec<u8>, Vec<bool>);

fn run<const TRACE: bool>(op: Op, grant: Grant, len: usize, fuel: u64) -> Snapshot {
    let mut bytes = vec![0; len];
    let initial: &[u64] = match op {
        Op::Tree => &[5, 2, 0, 0, 0, 2, 0, 0, 1, 1],
        Op::Split | Op::Find => &[0, 7, 42, 0, 0, 0, 0],
        Op::BadBit => &[1, 0, 0, 0, 0, 0, 64],
        Op::Cycle => &[1, 0, 0, 1, 1, 0, 0],
        Op::Push | Op::Front(_) => &[3, 5, 4, 8, 5, 9],
        _ => &[1, 0, 11, 0, 1, 1, 22, 0, 1, 5, 33, 1],
    };
    for (out, x) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(initial) {
        *out = x.to_le_bytes();
    }
    let mut marks = vec![true; len];
    let mut other = [Region::input(&[0; 8], 8).unwrap()];
    let stale = Machine::<false>::new(&mut other, 1)
        .unwrap()
        .base(0)
        .unwrap();
    let mut regions = [match grant {
        Grant::Immutable => Region::input(&bytes, 8),
        Grant::Marked => Region::uninitialized(&mut bytes, &mut marks, 8),
        Grant::Narrow => Region::owned(&mut bytes, 8)
            .unwrap()
            .restrict(0..len, 0..24),
        Grant::Weak => Region::owned(&mut bytes, 4),
        _ => Region::owned(&mut bytes, 8),
    }
    .unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, fuel).unwrap();
    let p = m.base(0).unwrap();
    let p = match grant {
        Grant::Offset => m.off(p, 8).unwrap(),
        Grant::Unaligned => m.off(p, 1).unwrap(),
        Grant::Foreign => stale,
        _ => p,
    };
    let answer = match op {
        Op::Insert => robin_map::v_put(&mut m, p, 4, 4, 77).map(|(s, a, b)| vec![s.into(), a, b]),
        Op::Remove => robin_map::v_remove(&mut m, p, 4, 1).map(|(s, x)| vec![s.into(), x]),
        Op::Lookup => robin_map::v_get(&mut m, p, 4, 5).map(|(s, x)| vec![s.into(), x]),
        Op::Clear => robin_map::v_clear(&mut m, p, 4).map(|(s,)| vec![s.into()]),
        Op::Place(i) => robin_map::v_place(&mut m, p, 4, i, 1, 77, 2, 1).map(|()| vec![]),
        Op::Push => monotone_queue::v_push(&mut m, p, 4, 3, 0, 3, 6, 6)
            .map(|(s, a, b, c, d, e)| vec![s.into(), a, b, c, d, e]),
        Op::Front(i) => monotone_queue::v_front(&mut m, p, i).map(|(a, b)| vec![a, b]),
        Op::Tree => {
            red_black::v_insert(&mut m, p, 4, 2, 1, 1).map(|(s, a, b, c)| vec![s.into(), a, b, c])
        }
        Op::Split => patricia::v_put(&mut m, p, 3, 1, 1, 11, 29)
            .map(|(s, a, b, c, d)| vec![s.into(), a, b, c, d]),
        Op::Leaf(i) => patricia::v_make_leaf(&mut m, p, i, 7, 42, 8).map(|()| vec![]),
        Op::Branch => patricia::v_make_branch(&mut m, p, 1, 7, 9, 13, 16).map(|()| vec![]),
        Op::Payload => robin_map::v_payload(&mut m, p, 7, 8, 9).map(|()| vec![]),
        Op::Find | Op::BadBit | Op::Cycle => {
            patricia::v_find(&mut m, p, 1, 1, 1, 7).map(|(s, a, b)| vec![s.into(), a, b])
        }
    };
    let ticks = m.ticks();
    if TRACE {
        assert_eq!(ticks as usize, m.trace().len());
    }
    (answer, ticks, bytes, marks)
}

#[test]
fn corrupt_links_stop_on_budget_even_without_a_write_or_return() {
    for limit in (0..256).chain([8191, 8192, 8193, 32768]) {
        let expected = run::<true>(Op::Cycle, Grant::Whole, 56, limit);
        assert_eq!(expected.0, Err(Fault::Limit));
        assert_eq!(expected.1, limit);
        assert_eq!(expected, run::<false>(Op::Cycle, Grant::Whole, 56, limit));
    }
}

#[test]
fn linked_walk_resumes_on_leaf_bad_predicate_incomplete_rows_and_cycles() {
    fn find<const TRACE: bool>(
        words: &[u64],
        key: u64,
        budget: u64,
    ) -> (Result<(u16, u64, u64), Fault>, u64) {
        let bytes = words
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>();
        let mut regions = [Region::input(&bytes, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
        let p = m.base(0).unwrap();
        (patricia::v_find(&mut m, p, 4, 4, 1, key), m.ticks())
    }
    let root = [
        1, 0, 0, 2, 4, 0, 0, 1, 0, 0, 3, 4, 1, 63, 0, 4, 9, 0, 0, 2, 0, 0, 5, 12, 0, 0, 1, 0,
    ];
    for (idx, val) in [
        (6, 0),
        (6, 64),
        (10, 1),
        (10, 0),
        (10, 5),
        (10, u64::MAX),
        (13, 64),
        (14, 1),
    ] {
        let mut graph = root;
        graph[idx] = val;
        for n in [7, 10, 14, 15, 17, 21, 28] {
            for key in [4, 5, u64::MAX] {
                for limit in 0..=94 {
                    let a = find::<true>(&graph[..n], key, limit);
                    let b = find::<false>(&graph[..n], key, limit);
                    assert_eq!(
                        a, b,
                        "word {idx}={val}, length {n}, key {key}, limit {limit}"
                    );
                }
            }
        }
    }
    let mut cycle = root;
    cycle[10] = 1;
    assert_eq!(find::<false>(&cycle, 4, 32768), (Err(Fault::Limit), 32768));
}

#[test]
fn linked_walk_requires_exact_backedge_and_uses_actual_predicate_and_fields() {
    let src = std::str::from_utf8(trame_patricia_checks::source("patricia")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_patricia_checks::contracts("patricia"),
        );
        code
    };
    let src = src
        .replace("[fn descend ", "[fn walk ")
        .replace("[call descend]", "[call walk]");
    let probe = "fuel.follow::<7,true,22>";
    let direct = "if let Some(row)=stopping_record";
    let full = emit(&src);
    assert!(full.contains(probe) && full.contains(direct));
    let altered = src.replace("[reached [id q]]", "[reached [key q]]");
    assert_ne!(src, altered);
    let code = emit(&altered);
    assert!(code.contains(probe) && !code.contains(direct));
    for (from, to) in [
        ("[visit [p child key]]", "[visit [p key child]]"),
        ("[visit [p child key]]", "[visit [q child key]]"),
        ("[call goes_left] [key bit]", "[call goes_left] [bit key]"),
        ("[eq] [kind [u64 '0']]", "[eq] [kind [u64 '1']]"),
        (
            "[left [i128 '24'] [i128 '32']]",
            "[left [i128 '24'] [i128 '56']]",
        ),
        (
            "[s9 [[slot ptr]] [off] [q delta]]",
            "[s9 [[slot ptr]] [off] [p delta]]",
        ),
    ] {
        let changed = src.replace(from, to);
        assert_ne!(src, changed);
        assert!(!emit(&changed).contains(probe), "{from}");
    }
    let code = emit(
        &src.replace(
            "[left [i128 '24'] [i128 '32']]",
            "[left [i128 '32'] [i128 '24']]",
        )
        .replace("[eq] [side [u64 '0']]", "[eq] [side [u64 '1']]"),
    );
    let walk = code
        .split_once(probe)
        .unwrap()
        .1
        .split_once("})?;")
        .unwrap()
        .0;
    assert!(walk.contains("if v_left {4}else{3}"));
    assert!(walk.contains("v_side == (1u64)"));
}

#[test]
fn repeated_callees_count_separately_against_the_expansion_limit() {
    let src = std::str::from_utf8(trame_robin_map_checks::source("robin_map")).unwrap();
    let mut extra = String::new();
    let mut previous = "next".to_string();
    let mut contracts = trame_robin_map_checks::contracts("robin_map");
    for n in 0..12 {
        let name = format!("two{n}");
        let contract = format!("{name}_contract");
        contracts.insert(contract.clone(), contracts["next_contract"].clone());
        extra.push_str(&format!(
            "[fn {name} [u64 u64] [u64] {contract} [
            [start [[i u64] [n u64]] [
                [a [[x u64]] [call {previous}] [i n]]
                [b [[y u64]] [call {previous}] [x n]]
            ] [done ret [y]]]
        ]] "
        ));
        previous = name;
    }
    let emit = |target: &str| {
        let source = src
            .replace("[call next]", &format!("[call {target}]"))
            .replace("decls [", &format!("decls [ {extra}"));
        let module = Module::decode(source.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(&mut code, "test", &module, &contracts);
        code
    };
    assert!(emit("two2").contains("fn loan_v_seek("));
    let large = emit("two11");
    assert!(!large.contains("fn loan_v_seek("));
    assert!(large.contains("pub fn v_seek<"));
}

#[test]
fn strided_fill_preserves_neighbor_words_last_partial_record_and_each_commit() {
    fn fill<const TRACE: bool>(len: usize, cap: u64, budget: u64) -> Snapshot {
        let mut data = vec![0xa7; len];
        let mut regions = [Region::owned(&mut data, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
        let p = m.base(0).unwrap();
        let r = robin_map::v_clear(&mut m, p, cap).map(|(s,)| vec![s.into()]);
        (r, m.ticks(), data, vec![])
    }
    // The smallest physical grant can hold zero complete words.
    for len in [1, 7, 8, 24, 32, 40, 64, 96, 103, 104, 112, 128] {
        for cap in [0, 1, 2, 4, 5, u64::MAX] {
            for limit in (0..=50).chain([u64::MAX]) {
                assert_eq!(
                    fill::<true>(len, cap, limit),
                    fill::<false>(len, cap, limit)
                );
            }
        }
    }
    let src = std::str::from_utf8(trame_robin_map_checks::source("robin_map")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_robin_map_checks::contracts("robin_map"),
        );
        code
    };
    let probe = "fuel.fill_records::<4>";
    assert!(emit(src).contains(probe));
    for (from, to) in [
        (
            "[reset [] [store u64] [q [u64 '0']]]",
            "[reset [] [store u64] [p [u64 '0']]]",
        ),
        ("[test [p c j]]", "[test [p j c]]"),
        (
            "[range [[more bool]] [lt] [i c]]",
            "[range [[more bool]] [le] [i c]]",
        ),
    ] {
        let changed = src.replace(from, to);
        assert_ne!(src, changed);
        assert!(!emit(&changed).contains(probe));
    }
}

#[test]
fn record_prefixes_match_scalar_including_nested_calls_and_partial_commits() {
    use Grant::*;
    use Op::*;
    for op in [
        Insert,
        Remove,
        Lookup,
        Clear,
        Place(0),
        Place(u64::MAX),
        Push,
        Front(0),
        Front(1),
        Front(2),
        Front(u64::MAX),
        Tree,
        Split,
        Leaf(0),
        Leaf(1),
        Leaf(u64::MAX),
        Branch,
        Payload,
        Find,
        BadBit,
    ] {
        for (grant, len) in [
            (Whole, 168),
            (Whole, 8),
            (Whole, 16),
            (Whole, 24),
            (Whole, 40),
            (Whole, 56),
            (Whole, 96),
            (Whole, 120),
            (Whole, 167),
            (Immutable, 168),
            (Narrow, 168),
            (Unaligned, 8),
            (Unaligned, 16),
            (Unaligned, 168),
            (Offset, 168),
            (Foreign, 168),
            (Weak, 168),
            (Marked, 168),
        ] {
            let expected = run::<true>(op, grant, len, 2048);
            assert_ne!(expected.0, Err(Fault::Limit));
            if matches!(grant, Whole) && len == 168 {
                if matches!(
                    op,
                    Place(u64::MAX) | Front(u64::MAX) | Leaf(0 | u64::MAX) | BadBit
                ) {
                    assert_eq!(expected.0, Err(Fault::Integer));
                } else {
                    assert!(expected.0.is_ok(), "{op:?} {expected:?}");
                }
            }
            assert_eq!(expected, run::<false>(op, grant, len, u64::MAX));
            for fuel in 0..=expected.1 + 1 {
                assert_eq!(
                    run::<true>(op, grant, len, fuel),
                    run::<false>(op, grant, len, fuel),
                    "{op:?} {grant:?} len={len} fuel={fuel}"
                );
            }
        }
    }
}

#[test]
fn grant_classification_tracks_the_entire_typed_helper_closure() {
    let src = std::str::from_utf8(trame_robin_map_checks::source("robin_map")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_robin_map_checks::contracts("robin_map"),
        );
        code
    };
    let renamed = src
        .replace("[fn seek ", "[fn probe ")
        .replace("[call seek]", "[call probe]");
    let code = emit(&renamed);
    assert!(code.contains("fn loan_v_probe(fuel:&mut loan::Fuel,words:&[[u8;8]]"));
    assert!(code.contains("fn loan_v_put(fuel:&mut loan::Fuel,words:&mut [[u8;8]]"));
    assert!(code.contains("fn loan_v_remove("));
    // One byte write nested several calls below the root disqualifies all
    // transitive writers. The independent read graph still qualifies.
    let changed = emit(&renamed.replace(
        "[key [] [store u64] [a k]]",
        "[key [] [store u8] [a [u8 '7']]]",
    ));
    for id in ["payload", "place", "put", "remove"] {
        assert!(!changed.contains(&format!("fn loan_v_{id}(")));
    }
    assert!(changed.contains("fn loan_v_probe("));
    assert!(changed.contains("fn loan_v_get("));
    // The address helper itself is reached from each record walk.
    // Multiplication by a non-word stride invalidates the entire closure.
    let changed = emit(&renamed.replace("[mul] [i [u64 '32']]", "[mul] [i [u64 '31']]"));
    for id in ["probe", "place", "get", "put", "remove"] {
        assert!(!changed.contains(&format!("fn loan_v_{id}(")));
    }
    let changed = emit(&renamed.replace("[off] [q [i128 '8']]", "[off] [q [i128 '7']]"));
    assert!(!changed.contains("fn loan_v_probe("));
    assert!(!changed.contains("fn loan_v_put("));
    let changed = emit(&renamed.replace(
        "[key_addr [[a ptr]] [off] [q [i128 '8']]]",
        "[back [[prior ptr]] [off] [q [i128 '-8']]]
         [same_address [[same_ptr bool]] [eq] [prior q]]
         [choose_addr [[a ptr]] [select] [same_ptr q prior]]
         [relative [[position u64]] [pos] [a]]",
    ));
    assert!(changed.contains("fn loan_v_probe("));
    assert!(changed.contains("v_prior == v_q"));
    assert!(changed.contains("if v_same_ptr { v_q } else { v_prior }"));
    assert!(changed.contains("(v_a as u64)<<3"));
    // The payload receives a shifted slot even via intermediate blocks.
    // A caller which forwards the origin unchanged can discard the offset.
    let body = |id: &str| {
        code.split_once(&format!("fn loan_v_{id}("))
            .unwrap()
            .1
            .split("\nfn ")
            .next()
            .unwrap()
    };
    assert!(body("probe").contains("let v_p=0usize;"));
    // place computes q in its entry, then carries p unchanged around the
    // loop. Only the payload callee's pointer is potentially nonzero.
    assert!(body("place").contains("let v_p=0usize;"));
    let probe = body("probe");
    assert!(probe.contains("fuel.record::<4,false>(v_p,v_i,words.len(),0)"));
    assert!(probe.contains("fuel.access_at(displacement,words.len(),8,1)"));
    // The full miss path has 24 ticks, including the checked successor.
    // It can settle just once because every intermediate has one entry.
    assert!(probe.contains("fuel.pay(24)?;"));
    assert!(!probe.contains("loan_v_next("));
    let changed = emit(&renamed.replace("[mul] [i [u64 '32']]", "[mulw] [i [u64 '32']]"));
    assert!(changed.contains("fn loan_v_probe("));
    assert!(!changed.contains("fuel.record::<4,false>"));
    assert!(!body("payload").contains("let v_q=0usize;"));
    assert!(body("payload").contains("first_chunk_mut::<4>"));
    // A shifted pointer returned to the next call site must invalidate
    // its zero-base assumption transitively even across loop edges.
    let shifted = emit(&renamed.replace(
        "[again go [test [p c j q n v]]]",
        "[again go [test [q c j q n v]]]",
    ));
    let slot = shifted
        .split_once("fn loan_v_slot(")
        .unwrap()
        .1
        .split("\nfn ")
        .next()
        .unwrap();
    assert!(!slot.contains("let v_p=0usize;"));
}

#[test]
fn short_word_operations_keep_their_inline_fallback() {
    let m = Module::decode(trame_collections_checks::source("vector")).unwrap();
    let mut code = String::new();
    lower::module(
        &mut code,
        "test",
        &m,
        &trame_collections_checks::contracts("vector"),
    );
    for id in ["get", "set", "push", "pop"] {
        assert!(code.contains(&format!("pub fn v_{id}<")));
        assert!(!code.contains(&format!("fn ordinary_column_v_{id}<")));
    }
    let m = Module::decode(trame_collections_checks::source("bitset")).unwrap();
    code.clear();
    lower::module(
        &mut code,
        "test",
        &m,
        &trame_collections_checks::contracts("bitset"),
    );
    for id in ["test", "assign", "toggle"] {
        assert!(code.contains(&format!("pub fn v_{id}<")));
        assert!(!code.contains(&format!("fn ordinary_column_v_{id}<")));
    }
    let m = Module::decode(trame_collections_checks::source("deque")).unwrap();
    code.clear();
    lower::module(
        &mut code,
        "test",
        &m,
        &trame_collections_checks::contracts("deque"),
    );
    for id in ["push_back", "push_front", "pop_back", "pop_front"] {
        assert!(code.contains(&format!("#[inline(always)]\npub fn v_{id}<")));
        assert!(!code.contains(&format!("fn ordinary_column_v_{id}<")));
    }
}

#[test]
fn circular_index_checks_head_before_wrap_even_at_maximum_width() {
    fn index<const TRACE: bool>(
        c: u64,
        h: u64,
        k: u64,
        limit: u64,
    ) -> (Result<(u64,), Fault>, u64) {
        let mut m = Machine::<TRACE>::new(&mut [], limit).unwrap();
        (
            trame_native_bootstrap::deque::v_ring_index(&mut m, c, h, k),
            m.ticks(),
        )
    }
    for c in [0, 1, 7, 63, u64::MAX - 1, u64::MAX] {
        for h in [0, 1, c / 2, c, c.saturating_add(1), u64::MAX] {
            let span = c.saturating_sub(h);
            for k in [
                0,
                1,
                span.saturating_sub(1),
                span,
                span.saturating_add(1),
                u64::MAX,
            ] {
                for limit in 0..=7 {
                    assert_eq!(
                        index::<true>(c, h, k, limit),
                        index::<false>(c, h, k, limit)
                    );
                }
            }
        }
    }
    let src = std::str::from_utf8(trame_collections_checks::source("deque")).unwrap();
    let emit = |text: &str| {
        let mut code = String::new();
        let m = Module::decode(text.as_bytes()).unwrap();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_collections_checks::contracts("deque"),
        );
        code
    };
    let probe = "let tail=v_c.wrapping_sub(v_h)";
    assert!(emit(src).contains(probe));
    for (from, to) in [
        ("[le] [tail i]", "[lt] [tail i]"),
        ("[wrapped [i tail]]", "[wrapped [tail i]]"),
        ("[sub] [i tail]", "[subw] [i tail]"),
        ("[straight [h i]]", "[straight [h c]]"),
    ] {
        let changed = src.replace(from, to);
        assert_ne!(src, changed);
        assert!(!emit(&changed).contains(probe), "{from}");
    }
}

type WordResult = (Result<(u64,), Fault>, u64);

#[test]
fn backwards_scan_includes_the_kept_row_and_the_empty_header() {
    fn trim<const TRACE: bool>(
        data: &[u8],
        cap: u64,
        head: u64,
        n: u64,
        budget: u64,
    ) -> WordResult {
        let mut regions = [Region::input(data, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
        let p = m.base(0).unwrap();
        let answer = monotone_queue::v_trim(&mut m, p, cap, head, n, 3);
        (answer, m.ticks())
    }

    for cap in 1..=6u64 {
        for head in 0..cap {
            for n in 0..=cap {
                for left in 0..=n {
                    let mut data = vec![0xff; cap as usize * 16];
                    if left > 0 {
                        let at = (head + left - 1) % cap;
                        let row = &mut data.as_chunks_mut::<16>().0[at as usize];
                        row[8..].copy_from_slice(&3u64.to_le_bytes());
                    }
                    let cost = if left == 0 {
                        18 * n + 3
                    } else {
                        18 * (n - left + 1) + 1
                    };
                    assert_eq!(trim::<false>(&data, cap, head, n, 512), (Ok((left,)), cost));
                    for limit in (0..=cost + 1).chain([18 * n + 3, u64::MAX]) {
                        assert_eq!(
                            trim::<false>(&data, cap, head, n, limit),
                            trim::<true>(&data, cap, head, n, limit)
                        );
                    }
                }
            }
        }
    }
    for (cap, head, n) in [(0, 0, 1), (2, 0, 3), (2, 3, 1), (4, 3, 2), (u64::MAX, 1, 1)] {
        for limit in 0..=100 {
            assert_eq!(
                trim::<false>(&[0xff; 40], cap, head, n, limit),
                trim::<true>(&[0xff; 40], cap, head, n, limit)
            );
        }
    }
}

#[test]
fn backwards_scan_verifies_wrap_arithmetic_field_bounds_and_returns() {
    let src = std::str::from_utf8(trame_monotone_queue_checks::source("monotone_queue")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_monotone_queue_checks::contracts("monotone_queue"),
        );
        code
    };
    let probe = "fuel.reverse_rows::<2,1>";
    assert!(emit(src).contains(probe));
    for (from, to) in [
        (
            "[cross [[wrap bool]] [le] [r k]]",
            "[cross [[wrap bool]] [lt] [r k]]",
        ),
        ("[wrapped [k r]]", "[wrapped [r k]]"),
        ("[call ring] [c h k]", "[call ring] [c h n]"),
        ("[off] [q [i128 '8']]", "[off] [q [i128 '16']]"),
        ("[entry [p c h k x]]", "[entry [p c h n x]]"),
        ("[keep [n]]", "[keep [c]]"),
    ] {
        let altered = src.replace(from, to);
        assert_ne!(altered, src);
        assert!(!emit(&altered).contains(probe), "{from}");
    }
}

#[derive(Clone, Copy, Debug)]
enum Update {
    Place(u64, u64),
    Remove,
}

fn update<const TRACE: bool>(
    bytes: &[u8],
    capacity: u64,
    start: u64,
    action: Update,
    limit: u64,
) -> (Result<(u16, u64), Fault>, u64, Vec<u8>) {
    let mut data = bytes.to_vec();
    let mut regions = [Region::owned(&mut data, 8).unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
    let p = m.base(0).unwrap();
    let key = 7 * capacity + start;
    let answer = match action {
        Update::Place(d, left) => {
            robin_map::v_place(&mut m, p, capacity, start, key, 73, d, left).map(|()| (0, 0))
        }
        Update::Remove => robin_map::v_remove(&mut m, p, capacity, key),
    };
    (answer, m.ticks(), data)
}

#[test]
fn circular_updates_match_all_committed_prefixes_and_exit_rows() {
    for cap in 1..=6u64 {
        for start in 0..cap {
            for stop in 0..=cap {
                let mut data = vec![0; 32 * cap as usize];
                for step in 0..cap {
                    let i = (start + step) % cap;
                    let row = &mut data.as_chunks_mut::<32>().0[i as usize];
                    let key = if step == 0 { 7 * cap + start } else { i };
                    let distance = if step == stop { 0 } else { step + 1 };
                    let tag = u64::from(step != stop || step % 2 == 0);
                    for (dst, x) in
                        row.as_chunks_mut::<8>()
                            .0
                            .iter_mut()
                            .zip([tag, key, i + 41, distance])
                    {
                        *dst = x.to_le_bytes();
                    }
                }
                for action in [
                    Update::Place(0, stop),
                    Update::Place(3, cap),
                    Update::Place(u64::MAX, cap + 1),
                    Update::Remove,
                ] {
                    let expected = update::<true>(&data, cap, start, action, u64::MAX);
                    assert!(expected.0.is_ok());
                    for limit in (0..=expected.1 + 1).chain([u64::MAX]) {
                        assert_eq!(
                            update::<false>(&data, cap, start, action, limit),
                            update::<true>(&data, cap, start, action, limit),
                            "{action:?} {cap} {start} {stop} {limit}"
                        );
                    }
                    let short = &data[..data.len() - 8];
                    assert_eq!(
                        update::<false>(short, cap, start, action, 512),
                        update::<true>(short, cap, start, action, 512)
                    );
                }
            }
        }
    }

    // The first iteration swaps three fields. The next increment fails.
    // A speculative failure may replay only the unfinished iteration.
    let mut bytes = [0xff; 96];
    bytes[24..32].copy_from_slice(&(u64::MAX - 1).to_le_bytes());
    let action = Update::Place(u64::MAX, 2);
    let (result, _, after) = update::<true>(&bytes, 3, 0, action, 1024);
    assert_eq!(result, Err(Fault::Integer));
    assert_eq!(after[16..24], 73u64.to_le_bytes());
    for limit in (0..=80).chain([1024, u64::MAX]) {
        assert_eq!(
            update::<false>(&bytes, 3, 0, action, limit),
            update::<true>(&bytes, 3, 0, action, limit)
        );
    }
}

#[test]
fn row_updates_require_verified_field_width_and_backedge_state() {
    let src = std::str::from_utf8(trame_robin_map_checks::source("robin_map")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_robin_map_checks::contracts("robin_map"),
        );
        code
    };
    let src = src
        .replace("[fn payload ", "[fn write_fields ")
        .replace("[call payload]", "[call write_fields]");
    let place = "fuel.update_rows::<4,32,_>";
    let remove = "fuel.update_rows::<4,34,_>";
    let original = emit(&src);
    assert!(original.contains(place) && original.contains(remove));
    for (from, to, missing) in [
        (
            "[visit [p c j k v n remaining]]",
            "[visit [p c i k v n remaining]]",
            place,
        ),
        (
            "[visit [p c j k v n remaining]]",
            "[visit [p c j k v n left]]",
            place,
        ),
        ("[test [p c j q n v]]", "[test [p c j hole n v]]", remove),
        ("[test [p c j q n v]]", "[test [p c j q left v]]", remove),
        (
            "[off] [q [i128 '24']]",
            "[off] [q [i128 '32']]",
            "fuel.update_rows",
        ),
        (
            "[mul] [i [u64 '32']]",
            "[mulw] [i [u64 '32']]",
            "fuel.update_rows",
        ),
        ("[end [u64 '0'] j]", "[end [u64 '1'] j]", "fuel.update_rows"),
        (
            "[consume [[n u64]] [sub] [left [u64 '1']]]",
            "[again_read [[seen u64]] [load u64] [hole]] [consume [[n u64]] [sub] [left [u64 '1']]]",
            remove,
        ),
    ] {
        let changed = src.replace(from, to);
        assert_ne!(src, changed);
        assert!(!emit(&changed).contains(missing), "{from}");
    }
}

#[test]
fn record_tests_preserve_stop_row_order_wrap_and_exact_budget() {
    fn seek<const TRACE: bool>(
        data: &[u8],
        cap: u64,
        key: u64,
        budget: u64,
    ) -> (Result<(u16, u64, u64), Fault>, u64) {
        let mut regions = [Region::input(data, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
        let p = m.base(0).unwrap();
        let result = robin_map::v_seek(&mut m, p, cap, key);
        (result, m.ticks())
    }

    for cap in 1..=6u64 {
        for home in 0..cap {
            let key = 2 * cap + home;
            for step in 0..cap {
                let i = (home + step) % cap;
                let hit = Ok((0, i, 73));
                for (tag, k, d, result) in [
                    (0, key, 0, Ok((1, i, step))),
                    (1, key, 0, hit),
                    (1, key, u64::MAX, hit),
                    (1, 0, u64::MAX, Ok((2, 0, 0))),
                    (
                        1,
                        0,
                        0,
                        if step == 0 {
                            Ok((2, 0, 0))
                        } else {
                            Ok((4, i, step))
                        },
                    ),
                ] {
                    let mut data = vec![0xff; cap as usize * 32];
                    let row = &mut data.as_chunks_mut::<32>().0[i as usize];
                    for (dst, x) in row.as_chunks_mut::<8>().0.iter_mut().zip([tag, k, 73, d]) {
                        *dst = x.to_le_bytes();
                    }
                    let (answer, cost) = seek::<true>(&data, cap, key, 1024);
                    assert_eq!(answer, result);
                    for limit in (0..=cost + 1).chain([1024, u64::MAX]) {
                        assert_eq!(
                            seek::<false>(&data, cap, key, limit),
                            seek::<true>(&data, cap, key, limit)
                        );
                    }
                    let short = &data[..data.len() - 8];
                    assert_eq!(
                        seek::<false>(short, cap, key, 1024),
                        seek::<true>(short, cap, key, 1024)
                    );
                }
            }
        }
    }
}

#[test]
fn record_test_lowering_checks_the_fields_helpers_and_each_carried_operand() {
    let src = std::str::from_utf8(trame_robin_map_checks::source("robin_map")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_robin_map_checks::contracts("robin_map"),
        );
        code
    };
    let renamed = src
        .replace("[fn seek ", "[fn probe ")
        .replace("[call seek]", "[call probe]");
    let probe = "fuel.resolve_rows::<4,24,_>";
    assert!(emit(&renamed).contains(probe));
    for (from, to) in [
        (
            "[step [[j u64]] [add] [i [u64 '1']]]",
            "[step [[j u64]] [addw] [i [u64 '1']]]",
        ),
        (
            "[found [i q]] [order [p c k i d q]]",
            "[found [i q]] [order [p c k d i q]]",
        ),
        ("[visit [p c k j n]]", "[visit [p c k j d]]"),
        (
            "[dist_addr [[e ptr]] [off] [q [i128 '24']]]",
            "[dist_addr [[e ptr]] [off] [q [i128 '32']]]",
        ),
        (
            "[shorter [[stop bool]] [lt] [r d]]",
            "[shorter [[stop bool]] [lt] [r i]]",
        ),
        (
            "[limit [[more bool]] [lt] [n c]]",
            "[limit [[more bool]] [le] [n c]]",
        ),
    ] {
        let changed = renamed.replace(from, to);
        assert_ne!(changed, renamed);
        assert!(!emit(&changed).contains(probe), "{from}");
    }
    let changed = emit(&renamed.replace("[eq] [x k]", "[lt] [x k]"));
    assert!(changed.contains(probe));
    assert!(changed.contains("u64::from_le_bytes(row[1]) < v_k"));
    // Check the final transfers independently of the continuing graph.
    // A changed but still representable return must use its new operands.
    let changed = emit(&renamed.replace("[free [i d]]", "[free [d i]]"));
    assert!(changed.contains(probe));
    assert!(changed.contains("((1u16),distance,slot,)"));
    for (from, to) in [
        ("[found [i q]]", "[found [i p]]"),
        (
            "[val_addr [[b ptr]] [off] [q [i128 '16']]]",
            "[val_addr [[b ptr]] [off] [q [i128 '32']]]",
        ),
        ("[free [i d]]", "[free [k d]]"),
    ] {
        let changed = renamed.replace(from, to);
        assert_ne!(renamed, changed);
        let code = emit(&changed);
        assert!(!code.contains(probe), "{from}");
        assert!(code.contains("fuel.test_rows::<4,24>"), "{from}");
    }
}

fn gap<const TRACE: bool>(data: &[u8], cap: u64, index: u64, skip: u64, budget: u64) -> WordResult {
    let mut regions = [Region::input(data, 8).unwrap()];
    let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
    let base = m.base(0).unwrap();
    let r = robin_map::v_gap_after(&mut m, base, cap, index, skip);
    (r, m.ticks())
}

#[test]
fn circular_scan_keeps_the_first_hit_and_each_cutoff() {
    for cap in 1..=6u64 {
        for mask in 0..(1 << cap) {
            let mut data = vec![0xff; cap as usize * 32];
            for (j, row) in data.as_chunks_mut::<32>().0.iter_mut().enumerate() {
                if mask & (1 << j) == 0 {
                    row[..8].fill(0)
                }
            }
            for index in 0..cap {
                for d in 0..=cap {
                    let hit = (1..cap - d)
                        .find(|n| mask & (1 << ((index + n) % cap)) == 0)
                        .unwrap_or(0);
                    let cost = if hit == 0 {
                        5 + 16 * (cap - d).saturating_sub(1)
                    } else {
                        3 + 16 * hit
                    };
                    let expected = (Ok((hit,)), cost);
                    assert_eq!(gap::<false>(&data, cap, index, d, u64::MAX), expected);
                    assert_eq!(gap::<true>(&data, cap, index, d, u64::MAX), expected);
                }
            }
        }
    }
    let mut data = [1; 224];
    for (cap, i, d, len) in [
        (7, 5, 0, 224),
        (7, 0, 0, 224),
        (7, 6, 0, 224),
        (7, 6, 1, 216),
        (7, 6, 0, 64),
        (7, 7, 0, 224),
        (7, u64::MAX, 0, 224),
        (7, 0, 8, 224),
        // Empty logical table, with a valid nonempty host allocation.
        (0, 0, 0, 8),
    ] {
        for gap_at in [None, Some(0), Some(2), Some(6)] {
            data.fill(1);
            if let Some(j) = gap_at {
                data[j * 32..j * 32 + 8].fill(0);
            }
            let bytes = &data[..len];
            let exact = gap::<true>(bytes, cap, i, d, 1024).1;
            for fuel in 0..=exact + 1 {
                assert_eq!(
                    gap::<false>(bytes, cap, i, d, fuel),
                    gap::<true>(bytes, cap, i, d, fuel)
                );
            }
        }
    }
}

#[test]
fn circular_scan_requires_the_checked_stride_successor_and_both_carries() {
    let src = std::str::from_utf8(trame_robin_map_checks::source("robin_map")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_robin_map_checks::contracts("robin_map"),
        );
        code
    };
    let renamed = src
        .replace("[fn next ", "[fn forward_one ")
        .replace("[call next]", "[call forward_one]");
    let code = emit(&renamed);
    for (function, probe) in [
        ("gap_after", "fuel.skip_ring::<4>"),
        ("seek", "fuel.resolve_rows::<4,24,_>"),
    ] {
        let body = code
            .split_once(&format!("fn loan_v_{function}("))
            .unwrap()
            .1;
        let body = body.split("\nfn ").next().unwrap();
        let (_, recovery) = body.split_once(probe).unwrap();
        let (_, ordinary) = recovery.split_once("return loan::separate(|| {").unwrap();
        assert!(ordinary.contains("loop {"));
        assert!(!ordinary.contains(probe));
    }
    assert!(
        emit(&renamed.replace("[mul] [i [u64 '32']]", "[mul] [i [u64 '40']]"))
            .contains("fuel.skip_ring::<5>")
    );
    for (before, after) in [
        (
            "[step [[j u64]] [add] [i [u64 '1']]]",
            "[step [[j u64]] [addw] [i [u64 '1']]]",
        ),
        ("[end [u64 '0'] j]", "[end [u64 '1'] j]"),
        ("[found [steps]]", "[found [count]]"),
        ("[done ret [steps]]", "[done ret [[u64 '1']]]"),
        ("[fail ret [[u64 '0']]]", "[fail ret [[u64 '2']]]"),
        ("[mul] [i [u64 '32']]", "[mulw] [i [u64 '32']]"),
        ("[eq] [tag [u64 '0']]", "[eq] [tag [u64 '1']]"),
        ("[test [p c j n count]]", "[test [p c i n count]]"),
        ("[test [p c j n count]]", "[test [p c j n steps]]"),
    ] {
        let changed = renamed.replace(before, after);
        assert_ne!(renamed, changed);
        assert!(!emit(&changed).contains("fuel.skip_ring::<"), "{before}");
    }
}

#[derive(Debug, Clone, Copy)]
enum BitOp {
    Pop,
    Leading,
    Select(u64),
}

fn bits<const TRACE: bool>(op: BitOp, x: u64, limit: u64) -> WordResult {
    let mut m = Machine::<TRACE>::new(&mut [], limit).unwrap();
    let answer = match op {
        BitOp::Pop => rank_select::v_population(&mut m, x),
        BitOp::Leading => patricia::v_split_bit(&mut m, x),
        BitOp::Select(k) => rank_select::v_within(&mut m, x, k),
    };
    (answer, m.ticks())
}

#[test]
fn word_shortcuts_preserve_zero_out_of_range_and_partial_fuel() {
    use BitOp::*;
    for x in [0u64, 1, 2, 3, 1 << 63, 0x8210_4483_1056_fae9, u64::MAX] {
        for op in [
            Pop,
            Leading,
            Select(0),
            Select(1),
            Select(16),
            Select(63),
            Select(64),
            Select(u64::MAX),
        ] {
            let expected = bits::<true>(op, x, u64::MAX);
            assert_ne!(expected.0, Err(Fault::Limit));
            assert_eq!(bits::<false>(op, x, u64::MAX), expected);
            for budget in 0..=expected.1 + 1 {
                assert_eq!(
                    bits::<false>(op, x, budget),
                    bits::<true>(op, x, budget),
                    "{op:?} x={x} limit={budget}"
                );
            }
        }
    }
    for i in 0..=65535u64 {
        let x = i.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let k = i % 65;
        assert_eq!(
            bits::<false>(Pop, x, u64::MAX),
            (Ok((x.count_ones().into(),)), 13)
        );
        assert_eq!(
            bits::<false>(Leading, x, u64::MAX),
            (Ok(((x | 1).leading_zeros().into(),)), 30)
        );
        let bit = (0..64).filter(|n| (x >> n) & 1 != 0).nth(k as usize);
        let expected = match bit {
            Some(n) => (Ok((n,)), 21 + 6 * k),
            None => (Err(Fault::Integer), 1 + 6 * u64::from(x.count_ones())),
        };
        assert_eq!(bits::<false>(Select(k), x, u64::MAX), expected);
    }
}

#[test]
fn bit_walks_keep_wrapping_values_partial_storage_and_budget_edges() {
    fn walk<const TRACE: bool>(
        n: u64,
        len: usize,
        index: u64,
        end: Option<u64>,
        limit: u64,
    ) -> Snapshot {
        let mut words = (0..35_u64)
            .flat_map(|i| (u64::MAX - i).to_le_bytes())
            .collect::<Vec<_>>();
        let mut regions = [Region::owned(&mut words[..len], 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        let outcome = match end {
            None => fenwick::v_add(&mut m, p, n, index, 7),
            Some(hi) => fenwick::v_range(&mut m, p, n, index, hi),
        };
        (
            outcome.map(|(s, x)| vec![u64::from(s), x]),
            m.ticks(),
            words,
            vec![],
        )
    }

    for (n, len) in [
        (0, 1),
        (1, 8),
        (2, 9),
        (31, 128),
        (31, 247),
        (31, 248),
        (32, 257),
        (33, 264),
        (u64::MAX, 8),
    ] {
        for i in [0, 1, 7, 15, 16, 30, 31, 32, 33, u64::MAX] {
            for end in [None, Some(i), Some(n)] {
                let expected = |budget| walk::<true>(n, len, i, end, budget);
                let last = expected(2000).1;
                for budget in (0..=last + 1).chain([1350, 1351, u64::MAX]) {
                    assert_eq!(
                        walk::<false>(n, len, i, end, budget),
                        expected(budget),
                        "count {n}, bytes {len}, index {i}, end {end:?}, limit {budget}"
                    );
                }
            }
        }
    }
}

#[test]
fn bit_walks_require_exact_cursor_payload_condition_and_return() {
    let src = std::str::from_utf8(trame_trees_checks::source("fenwick")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_trees_checks::contracts("fenwick"),
        );
        code
    };
    let src = src
        .replace("[fn prefix ", "[fn fold ")
        .replace("[call prefix]", "[call fold]");
    let set = "fuel.set_low_walk(";
    let clear = "fuel.clear_low_walk(";
    let code = emit(&src);
    assert!(code.contains(set) && code.contains(clear));
    for (from, to, a, b) in [
        ("[addw] [y x]", "[add] [y x]", false, true),
        ("[call write] [p i z]", "[call write] [p i x]", false, true),
        ("[or] [i next]", "[xor] [i next]", false, true),
        ("[lt] [j n]", "[le] [j n]", false, true),
        ("[p n j x]", "[p n j y]", false, true),
        ("[and] [end i]", "[or] [end i]", true, false),
        ("[addw] [sum x]", "[subw] [sum x]", true, false),
        ("[loop [p next total]]", "[loop [p next sum]]", true, false),
        ("[done [sum]]", "[done [end]]", true, false),
    ] {
        assert!(src.contains(from), "{from}");
        let changed = emit(&src.replace(from, to));
        assert_eq!(
            (changed.contains(set), changed.contains(clear)),
            (a, b),
            "{from}"
        );
    }
}

#[test]
fn read_only_queries_preserve_clock_and_fault_precedence_through_shared_helpers() {
    fn query<const TRACE: bool>(
        data: &[u8],
        directory: &[u8],
        pos: u64,
        ones: bool,
        limit: u64,
    ) -> (Result<(u16, u64), Fault>, u64) {
        let mut regions = [
            Region::input(data, 8).unwrap(),
            Region::input(directory, 8).unwrap(),
        ];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let (p, q) = (m.base(0).unwrap(), m.base(1).unwrap());
        let result = if ones {
            rank_select::v_rank1(&mut m, p, q, 1025, 7, pos)
        } else {
            rank_select::v_rank0(&mut m, p, q, 1025, 7, pos)
        };
        (result, m.ticks())
    }
    let words = [0x81u8; 17 * 8];
    for (n, d, prefix) in [
        (136, 56, 0),
        (136, 56, u64::MAX),
        (8, 56, 0),
        (136, 8, 0),
        (8, 9, 0),
    ] {
        let fields = [prefix, 7, 100, 8, 500, 0, 501]
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>();
        for pos in [0, 1, 63, 64, 65, 448, 511, 512, 520, 1024, 1025, 1026] {
            for ones in [true, false] {
                let expected = |limit| query::<true>(&words[..n], &fields[..d], pos, ones, limit);
                let end = expected(1_000).1;
                for budget in (0..=end + 1).chain([u64::MAX]) {
                    assert_eq!(
                        query::<false>(&words[..n], &fields[..d], pos, ones, budget),
                        expected(budget),
                        "data {n}, directory {d}, base {prefix}, position {pos}, ones {ones}, limit {budget}"
                    );
                }
            }
        }
    }
}

#[test]
fn packed_prefixes_and_select_keep_all_incomplete_words_and_budget_boundaries() {
    let values = [
        0,
        u64::MAX,
        0x1010,
        3,
        7,
        0,
        9,
        0x8000_0000_0000_0001,
        0xaaaa_aaaa_aaaa_aaaa,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
    ];
    let input = values
        .into_iter()
        .flat_map(u64::to_le_bytes)
        .collect::<Vec<_>>();
    for (len, n, w, start) in [
        (1, 0, 0, 0),
        (7, 448, 8, 0),
        (8, 448, 8, 0),
        (8, 511, 8, 0),
        (8, 512, 7, 0),
        (8, 512, 8, 0),
        (16, 1024, 16, 1),
        (15, 1024, 16, 1),
        (16, u64::MAX, u64::MAX, u64::MAX),
    ] {
        fn block<const TRACE: bool>(
            data: &[u8],
            n: u64,
            w: u64,
            start: u64,
            limit: u64,
        ) -> (Result<(u64, u64), Fault>, u64) {
            let mut regions = [Region::input(data, 8).unwrap()];
            let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
            let p = m.base(0).unwrap();
            (rank_select::v_block(&mut m, p, n, w, start), m.ticks())
        }
        let data = &input[..len * 8];
        let end = block::<true>(data, n, w, start, 500).1;
        if n == 512 && w == 8 {
            assert_eq!(end, 356)
        }
        for limit in (0..=end + 1).chain([u64::MAX]) {
            assert_eq!(
                block::<true>(data, n, w, start, limit),
                block::<false>(data, n, w, start, limit),
                "length {len}, bits {n}, words {w}, start {start}, limit {limit}"
            );
        }
    }

    fn select<const TRACE: bool>(
        data: &[u8],
        bits: u64,
        sentinel: u64,
        k: u64,
        ones: bool,
        limit: u64,
    ) -> (Result<(u16, u64), Fault>, u64) {
        let mut directory = [0; 24];
        directory[16..].copy_from_slice(&sentinel.to_le_bytes());
        let mut regions = [
            Region::input(data, 8).unwrap(),
            Region::input(&directory, 8).unwrap(),
        ];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let (p, q) = (m.base(0).unwrap(), m.base(1).unwrap());
        (
            rank_select::v_select_bit(&mut m, p, q, bits, 3, k, ones),
            m.ticks(),
        )
    }
    for (len, bits, sentinel) in [
        (8, 512, 76),
        (8, 512, 512),
        (8, 505, 76),
        (7, 512, 200),
        (1, 63, 63),
        (8, 512, 513),
    ] {
        let data = &input[..len * 8];
        for (ones, k) in [
            (true, 0),
            (true, 63),
            (true, 64),
            (true, 75),
            (true, 110),
            (false, 0),
            (false, 64),
            (false, 430),
        ] {
            let end = select::<true>(data, bits, sentinel, k, ones, 2000).1;
            for limit in (0..=end + 1).chain([u64::MAX]) {
                let expected = select::<true>(data, bits, sentinel, k, ones, limit);
                assert_eq!(
                    select::<false>(data, bits, sentinel, k, ones, limit),
                    expected,
                    "len {len}, bits {bits}, total {sentinel}, k {k}, ones {ones}, limit {limit}"
                );
            }
        }
    }
}

#[test]
fn packed_reductions_check_the_mask_prefix_stride_and_both_selection_paths() {
    let src = std::str::from_utf8(trame_rank_select_checks::source("rank_select")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_rank_select_checks::contracts("rank_select"),
        );
        code
    };
    let src = src
        .replace("[fn word ", "[fn masked ")
        .replace("[call word]", "[call masked]");
    let prefixes = "fuel.prefixes(";
    let select = "fuel.select_full(";
    let original = emit(&src);
    assert!(original.contains(prefixes) && original.contains(select));
    assert!(original.contains("fn column_v_rank(fuel:&mut impl loan::ReadClock"));
    assert!(original.contains("fuel.query(|clock|column_v_rank1(clock"));
    assert!(original.contains("fn column_v_build(fuel:&mut loan::Fuel"));
    assert!(original.contains("fn column_v_select_bit(fuel:&mut loan::Fuel"));
    for (from, to, first, second) in [
        (
            "[le] [[u64 '64'] width]",
            "[lt] [[u64 '64'] width]",
            false,
            false,
        ),
        ("[ones x inverse]", "[ones inverse x]", false, false),
        ("[mulw] [eight", "[mul] [eight", false, false),
        ("[mul] [j [u64 '9']]", "[mul] [j [u64 '8']]", false, true),
        (
            "[p n words ni nj acc out]",
            "[p n words ni nj acc pack]",
            false,
            true,
        ),
        (
            "[p n words i j next pack]",
            "[p n words i j acc pack]",
            false,
            true,
        ),
        ("[lt] [k weight]", "[le] [k weight]", true, false),
        ("[hit [i bits k]]", "[hit [k bits i]]", true, false),
        ("[p n next left ones]", "[p n next k ones]", true, false),
        (
            "[position [[pos u64]] [add] [base offset]]",
            "[position [[pos u64]] [add] [offset base]]",
            true,
            false,
        ),
    ] {
        let changed = src.replace(from, to);
        assert_ne!(src, changed);
        let code = emit(&changed);
        assert_eq!(
            (code.contains(prefixes), code.contains(select)),
            (first, second),
            "{from}"
        );
    }
}

#[test]
fn word_recognition_checks_constants_wrapping_and_loop_arguments() {
    let src = std::str::from_utf8(trame_rank_select_checks::source("rank_select")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_rank_select_checks::contracts("rank_select"),
        );
        code
    };
    let renamed = src
        .replace("[fn population ", "[fn weight ")
        .replace("[call population]", "[call weight]");
    assert!(emit(&renamed).contains("fuel.nth_set("));
    for (from, to) in [
        ("6148914691236517205", "6148914691236517204"),
        ("[mulw] [eight", "[mul] [eight"),
        ("[loop [x next]]", "[loop [bits next]]"),
        ("[found [bits prev]]", "[found [prev bits]]"),
        ("[sub] [bits [u64 '1']]", "[subw] [bits [u64 '1']]"),
    ] {
        let altered = renamed.replace(from, to);
        assert_ne!(renamed, altered);
        assert!(!emit(&altered).contains("fuel.nth_set("), "{from}");
    }
}

#[derive(Clone, Copy, Debug)]
enum Columns {
    Place(u64),
    Sift,
    Union,
    Rank,
    Build,
}

fn columns<const TRACE: bool>(op: Columns, grant: Grant, len: usize, fuel: u64) -> Snapshot {
    // Include a trailing byte in each allocation. The slot helpers can only
    // touch complete words, even if the last offset is position-valid.
    let mut a = [0; 65];
    let mut b = [0; 65];
    let mut c = [0; 65];
    let a_words = a.as_chunks_mut::<8>().0;
    let b_words = b.as_chunks_mut::<8>().0;
    for (i, z) in c.as_chunks_mut::<8>().0.iter_mut().enumerate() {
        a_words[i] = (i as u64).to_le_bytes();
        b_words[i] = 1u64.to_le_bytes();
        *z = (10 + i as u64).to_le_bytes();
    }
    let mut marks = vec![true; len];
    let mut other = [Region::input(&[0; 8], 8).unwrap()];
    let stale = Machine::<false>::new(&mut other, 1)
        .unwrap()
        .base(0)
        .unwrap();
    let mut regions = [
        if matches!(op, Columns::Build | Columns::Rank) {
            Region::input(&a, 8)
        } else {
            Region::owned(&mut a, 8)
        }
        .unwrap(),
        match grant {
            Grant::Immutable => Region::input(&b[..len], 8),
            Grant::Marked => Region::uninitialized(&mut b[..len], &mut marks, 8),
            Grant::Narrow => Region::owned(&mut b[..len], 8)
                .unwrap()
                .restrict(0..len, 0..8),
            Grant::Weak => Region::owned(&mut b[..len], 4),
            _ if matches!(op, Columns::Build | Columns::Place(_)) => {
                Region::owned(&mut b[..len], 8)
                    .unwrap()
                    .restrict(0..0, 0..len)
            }
            _ => Region::owned(&mut b[..len], 8),
        }
        .unwrap(),
        Region::owned(&mut c, 8).unwrap(),
    ];
    let mut m = Machine::<TRACE>::new(&mut regions, fuel).unwrap();
    let (a, b, c) = (m.base(0).unwrap(), m.base(1).unwrap(), m.base(2).unwrap());
    let b = match grant {
        Grant::Alias => a,
        Grant::Offset => m.off(b, 8).unwrap(),
        Grant::Unaligned => m.off(b, 1).unwrap(),
        Grant::Foreign => stale,
        _ => b,
    };
    let answer = match op {
        Columns::Place(i) => indexed_heap::v_place(&mut m, a, b, 2, i).map(|()| vec![]),
        Columns::Sift => indexed_heap::v_sift_up(&mut m, a, b, c, 2, 7, 7, 1).map(|()| vec![]),
        Columns::Union => rollback_dsu::v_union(&mut m, a, b, c, 8, 2, 0, 2, 5)
            .map(|(s, x, y)| vec![s.into(), x, y]),
        Columns::Rank => {
            rank_select::v_rank1(&mut m, a, b, 512, 3, 452).map(|(s, x)| vec![s.into(), x])
        }
        Columns::Build => {
            rank_select::v_build(&mut m, a, b, 509, 3).map(|(s, x)| vec![s.into(), x])
        }
    };
    let bytes = (0..3)
        .flat_map(|i| m.bytes(i).unwrap().iter().copied())
        .collect();
    (answer, m.ticks(), bytes, marks)
}

#[test]
fn disjoint_read_write_and_write_only_grants_preserve_each_partial_result() {
    use Columns::*;
    use Grant::*;
    for op in [
        Place(4),
        Place(8),
        Place(9),
        Place(u64::MAX),
        Sift,
        Union,
        Rank,
        Build,
    ] {
        for (grant, len) in [
            (Whole, 65),
            (Whole, 8),
            (Whole, 16),
            (Whole, 24),
            (Whole, 63),
            (Immutable, 65),
            (Narrow, 65),
            (Alias, 65),
            (Offset, 65),
            (Unaligned, 65),
            (Foreign, 65),
            (Weak, 65),
            (Marked, 65),
        ] {
            let expected = columns::<true>(op, grant, len, 4096);
            assert_ne!(expected.0, Err(Fault::Limit));
            if matches!(grant, Whole) && len == 65 {
                match op {
                    Place(8) => assert_eq!(expected.0, Err(Fault::Access)),
                    Place(9) => assert_eq!(expected.0, Err(Fault::Position)),
                    Place(u64::MAX) => assert_eq!(expected.0, Err(Fault::Integer)),
                    _ => assert!(expected.0.is_ok(), "{op:?} {expected:?}"),
                }
            }
            assert_eq!(columns::<false>(op, grant, len, u64::MAX), expected);
            for fuel in 0..=expected.1 + 1 {
                assert_eq!(
                    columns::<false>(op, grant, len, fuel),
                    columns::<true>(op, grant, len, fuel),
                    "{op:?} {grant:?} len={len} fuel={fuel}"
                )
            }
        }
    }
}

#[test]
fn field_loads_and_rotations_preserve_partial_rows_and_store_cutoffs() {
    fn rotate<const TRACE: bool>(len: usize, child: u64, beta: u64, limit: u64) -> Snapshot {
        let mut bytes = vec![0; len];
        // Child one is left of two. Its right subtree must acquire a
        // new parent after the two links and both parent fields change.
        let init: [u64; 16] = [1, 2, 3, 0, beta, 2, 0, 0, 4, 5, 6, 1, 0, 0, 0, 0];
        for (word, x) in bytes.as_chunks_mut::<8>().0.iter_mut().zip(init) {
            *word = x.to_le_bytes();
        }
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let p = m.base(0).unwrap();
        let result = interval_tree::v_rotate_links(&mut m, p, child).map(|()| vec![]);
        (result, m.ticks(), bytes, vec![])
    }
    for (child, beta) in [(0, 0), (1, 0), (1, 3), (1, u64::MAX), (2, 0), (u64::MAX, 0)] {
        for len in [8, 40, 47, 48, 88, 104, 111, 112, 113, 168, 176, 192] {
            for budget in (0..=150).chain([u64::MAX]) {
                let a = rotate::<true>(len, child, beta, budget);
                let b = rotate::<false>(len, child, beta, budget);
                assert_eq!(
                    a, b,
                    "child {child}, beta {beta}, bytes {len}, limit {budget}"
                );
            }
        }
    }
}

#[test]
fn constant_fields_require_exact_index_helpers_and_operand_order() {
    let src = std::str::from_utf8(trame_interval_tree_checks::source("interval_tree")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_interval_tree_checks::contracts("interval_tree"),
        );
        code.split_once("fn column_v_rotate_links(")
            .unwrap()
            .1
            .split("\nfn ")
            .next()
            .unwrap()
            .to_string()
    };
    let src = src
        .replace("[fn field ", "[fn index_of ")
        .replace("[call field]", "[call index_of]");
    let code = emit(&src);
    let probe = "fuel.field::<8,5>";
    assert!(code.contains(probe));
    assert!(code.contains("column_v_get_field("));
    assert!(code.contains("column_v_put_field("));
    for (from, to) in [
        ("[sub] [id [u64 '1']]", "[subw] [id [u64 '1']]"),
        (
            "[[base u64]] [mul] [i [u64 '8']]",
            "[[base u64]] [mulw] [i [u64 '8']]",
        ),
        ("[add] [base f]", "[add] [f base]"),
        ("[call index_of] [id f]", "[call index_of] [f id]"),
    ] {
        let changed = src.replace(from, to);
        assert_ne!(src, changed);
        assert!(!emit(&changed).contains(probe), "{from}");
    }
    let changed = emit(&src.replace("[call write] [p i x]", "[call write] [p x i]"));
    assert!(changed.matches(probe).count() < code.matches(probe).count());
}

#[test]
fn column_effects_reach_the_caller_and_aliasing_transfers_decline() {
    let src = std::str::from_utf8(trame_indexed_heap_checks::source("indexed_heap")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut out = String::new();
        lower::module(
            &mut out,
            "test",
            &m,
            &trame_indexed_heap_checks::contracts("indexed_heap"),
        );
        out
    };
    let code = emit(src);
    assert!(code.contains("fn column_v_sift_up(fuel:&mut loan::Fuel,v_h:&mut [[u8;8]],v_pos:&mut [[u8;8]],v_keys:&[[u8;8]]"));
    assert!(code.contains("fn column_v_insert("));
    assert!(code.contains("fuel.counted::<30,_>"));
    assert!(code.contains("fuel.try_pay(16)"));
    for (before, after) in [
        ("[add] [j [u64 '1']]", "[addw] [j [u64 '1']]"),
        (
            "[scan [h keys next end index winner low]]",
            "[scan [h keys next j index winner low]]",
        ),
        (
            "[scan [h keys next end index winner low]]",
            "[scan [h keys best end index winner low]]",
        ),
    ] {
        let changed = src.replace(before, after);
        assert_ne!(src, changed);
        assert!(!emit(&changed).contains("fuel.counted::<30,_>"));
    }
    let changed = emit(&src.replace("[call place] [h pos ", "[call place] [h h "));
    assert!(!changed.contains("fn column_v_sift_up("));
    assert!(!changed.contains("fn column_v_insert("));
    let changed = emit(&src.replace("[mul] [i [u64 '8']]", "[mul] [i [u64 '16']]"));
    assert!(!changed.contains("fn column_v_place("));
}

#[test]
fn indexed_repairs_match_every_write_and_resume_after_a_bad_child() {
    #[derive(Clone, Copy, Debug)]
    struct Repair {
        down: bool,
        degree: u64,
        size: u64,
        index: u64,
        key: u64,
        bad: Option<usize>,
        position_bytes: usize,
        key_bytes: usize,
    }

    fn repair<const TRACE: bool>(r: Repair, limit: u64) -> Snapshot {
        let mut ids = (0..22_u64).flat_map(u64::to_le_bytes).collect::<Vec<_>>();
        let mut positions = [0x55; 22 * 8 + 1];
        let keys = (0..22_u64)
            .flat_map(|i| (i / 3 + 1).to_le_bytes())
            .collect::<Vec<_>>();
        if let Some(i) = r.bad {
            ids.as_chunks_mut::<8>().0[i] = u64::MAX.to_le_bytes();
        }
        ids.extend([7; 3]);
        let (result, ticks) = {
            let mut regions = [
                Region::owned(&mut ids, 8).unwrap(),
                Region::owned(&mut positions[..r.position_bytes], 8).unwrap(),
                Region::input(&keys[..r.key_bytes], 8).unwrap(),
            ];
            let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
            let (h, p, k) = (m.base(0).unwrap(), m.base(1).unwrap(), m.base(2).unwrap());
            let result = if r.down {
                indexed_heap::v_sift_down(&mut m, h, p, k, r.size, r.degree, r.index, 21, r.key)
            } else {
                indexed_heap::v_sift_up(&mut m, h, p, k, r.degree, r.index, 21, r.key)
            };
            (result, m.ticks())
        };
        ids.extend(positions);
        (result.map(|()| vec![]), ticks, ids, vec![])
    }

    let up = Repair {
        down: false,
        degree: 2,
        size: 21,
        index: 20,
        key: 0,
        bad: None,
        position_bytes: 177,
        key_bytes: 176,
    };
    let down = Repair {
        down: true,
        index: 0,
        key: u64::MAX,
        ..up
    };
    for r in [up, down] {
        for degree in [0, 1, 2, 3, 4, 8, 16, u64::MAX] {
            for key in [0, 1, 2, 5, u64::MAX] {
                for bad in [None, Some(0), Some(1), Some(3), Some(4), Some(7), Some(9)] {
                    let case = Repair {
                        degree,
                        key,
                        bad,
                        ..r
                    };
                    let threshold = if r.down {
                        64 * 30 * degree.min(21) + 64 * 28 + 27
                    } else {
                        64 * 48 + 22
                    };
                    for budget in [threshold - 1, threshold, 100_000, u64::MAX] {
                        assert_eq!(
                            repair::<false>(case, budget),
                            repair::<true>(case, budget),
                            "{case:?} limit {budget}"
                        );
                    }
                }
            }
        }
    }
    for case in [
        up,
        down,
        Repair { bad: Some(4), ..up },
        Repair {
            position_bytes: 73,
            ..up
        },
        Repair {
            position_bytes: 175,
            ..down
        },
        Repair {
            key_bytes: 29,
            ..down
        },
        Repair {
            key_bytes: 80,
            ..up
        },
        Repair {
            bad: Some(3),
            ..down
        },
        Repair { size: 0, ..down },
        Repair { size: 1, ..down },
        Repair { size: 23, ..down },
        Repair { index: 22, ..down },
        Repair {
            index: u64::MAX,
            ..up
        },
        Repair {
            degree: 3,
            size: 19,
            ..down
        },
    ] {
        let end = repair::<true>(case, 10_000).1;
        for limit in (0..=end + 1).chain([u64::MAX]) {
            assert_eq!(
                repair::<false>(case, limit),
                repair::<true>(case, limit),
                "{case:?} limit {limit}"
            );
        }
    }
}

#[test]
fn page_headers_and_partition_search_preserve_short_buffers_and_exact_positions() {
    fn run<const TRACE: bool>(
        bytes: usize,
        id: u64,
        query: Option<(u64, u64, u64)>,
        budget: u64,
    ) -> Snapshot {
        // Deliberately unsorted with duplicates and a partial last page.
        let mut words = (0..129u64)
            .flat_map(|i| ((i * 3 + 2) % 7).to_le_bytes())
            .collect::<Vec<_>>();
        let mut regions = [Region::owned(&mut words[..bytes], 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
        let p = m.base(0).unwrap();
        let result = if let Some((key, n, d)) = query {
            bplus::v_bound(&mut m, p, id, key, n, d).map(|(slot,)| vec![slot])
        } else {
            bplus::v_page(&mut m, p, id, 9, 13, 17).map(|()| vec![])
        };
        (result, m.ticks(), words, vec![])
    }
    for (bytes, id) in [
        (31, 1),
        (32, 1),
        (40, 1),
        (55, 1),
        (63, 1),
        (64, 1),
        (511, 1),
        (512, 1),
        (520, 2),
        (1025, 2),
        (512, 0),
        (512, u64::MAX),
        (512, u64::MAX / 64 + 1),
        (512, u64::MAX / 512 + 1),
    ] {
        for query in [
            None,
            Some((3, 0, 1)),
            Some((0, 1, 1)),
            Some((4, 15, 0)),
            Some((4, 15, 1)),
            Some((3, 8, 2)),
            Some((u64::MAX, 56, 1)),
            Some((3, 57, 1)),
            Some((9, u64::MAX, 0)),
        ] {
            let expected = |limit| run::<true>(bytes, id, query, limit);
            let end = expected(10_000);
            if (id == 1 && bytes >= 512 || id == 2 && bytes >= 1024)
                && matches!(query, Some((_, 15, _)))
            {
                assert!(end.0.is_ok());
                assert_eq!(end.1, 132);
            }
            for limit in (0..=end.1 + 1).chain([u64::MAX]) {
                assert_eq!(
                    run::<false>(bytes, id, query, limit),
                    expected(limit),
                    "bytes {bytes}, page {id}, query {query:?}, budget {limit}"
                );
            }
        }
    }
}

#[test]
fn partition_recognition_checks_the_header_offset_midpoint_predicate_and_both_limits() {
    let src = std::str::from_utf8(trame_bplus_checks::source("bplus")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_bplus_checks::contracts("bplus"),
        );
        code
    };
    let src = src
        .replace("[fn key_at ", "[fn at_index ")
        .replace("[call key_at]", "[call at_index]");
    let probe = "fuel.partition::<64,8,32>";
    let direct = "fuel.prefixed_field::<64,4,0>";
    let full = emit(&src);
    assert!(full.contains(probe) && full.contains(direct));
    for (from, to, keeps_fields) in [
        ("[add] [b [u64 '4']]", "[addw] [b [u64 '4']]", false),
        ("[add] [i [u64 '4']]", "[addw] [i [u64 '4']]", true),
        ("[div] [sum [u64 '2']]", "[div] [sum [u64 '3']]", true),
        ("[and] [inner equal]", "[or] [inner equal]", true),
        (
            "[select] [right after lo]",
            "[select] [right after hi]",
            true,
        ),
        ("[p x key d a b]", "[p x key d b a]", true),
        ("[done [lo]]", "[done [hi]]", true),
    ] {
        assert!(src.contains(from), "{from}");
        let changed = emit(&src.replace(from, to));
        assert!(!changed.contains(probe), "{from}");
        assert_eq!(changed.contains(direct), keeps_fields, "{from}");
    }
}

#[test]
fn bounded_chains_keep_the_previous_link_and_both_stop_costs() {
    fn walk<const TRACE: bool>(
        words: &[u64],
        bytes: usize,
        args: [u64; 5],
        budget: u64,
    ) -> Snapshot {
        let data = words
            .iter()
            .copied()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>();
        let mut regions = [Region::input(&data[..bytes], 8).unwrap()];
        let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
        let p = m.base(0).unwrap();
        let [n, cap, link, needle, count] = args;
        let answer = adjacency::v_walk(&mut m, p, n, cap, link, needle, count)
            .map(|(tag, id, prev, next, len)| vec![u64::from(tag), id, prev, next, len]);
        (answer, m.ticks(), data, vec![])
    }
    // Three rows after a four-word prefix and row zero. Links visit
    // IDs 2, 1, 3. Positions 9 and 7 hold the second and third links.
    let rows = [0, 0, 2, 0, 0, 0, 1, 3, 2, 1, 3, 0];
    for (needle, out, cost) in [
        (2, vec![0, 2, 2, 1, 1], 44),
        (1, vec![0, 1, 9, 3, 2], 78),
        (3, vec![0, 3, 7, 0, 3], 112),
        (0, vec![0, 0, 0, 0, 3], 114),
    ] {
        let got = walk::<false>(&rows, 96, [4, 3, 2, needle, 3], u64::MAX);
        assert_eq!((got.0, got.1), (Ok(out), cost));
    }
    for (index, value) in [
        (2, 2),
        (2, 0),
        (2, 4),
        (9, 2),
        (6, 4),
        (7, 4),
        (11, 1),
        (9, u64::MAX),
    ] {
        let mut words = rows;
        words[index] = value;
        for (bytes, args) in [
            (96, [4, 3, 2, 0, 3]),
            (96, [4, 3, 2, 3, 3]),
            (96, [4, 3, 2, 2, 3]),
            (96, [4, 3, 2, 3, 1]),
            (96, [4, 3, 2, 0, 0]),
            (96, [4, 3, 2, 3, 4]),
            (96, [4, 3, 3, 3, 3]),
            (96, [u64::MAX, 3, 2, 3, 3]),
            (96, [4, u64::MAX, 2, 3, 3]),
            (95, [4, 3, 2, 3, 3]),
            (79, [4, 3, 2, 2, 3]),
            (23, [4, 3, 2, 0, 3]),
        ] {
            let end = walk::<true>(&words, bytes, args, 1000);
            for budget in (0..=end.1 + 1).chain([u64::MAX]) {
                assert_eq!(
                    walk::<false>(&words, bytes, args, budget),
                    walk::<true>(&words, bytes, args, budget),
                    "{index}={value}, bytes {bytes}, inputs {args:?}, budget {budget}"
                )
            }
        }
    }
}

#[test]
fn borrowed_initialization_and_nested_visits_preserve_every_partial_store() {
    fn explore<const TRACE: bool>(
        distance: usize,
        queue: usize,
        corrupt: bool,
        budget: u64,
    ) -> Snapshot {
        // 0 -> {1, 2}, 1 -> 2. A corrupt link fails the read-only audit.
        let rows = [0u64, 3, 1, 3, 0, 1, 2, 2, 0, 2, if corrupt { 4 } else { 0 }];
        let input = rows
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>();
        let mut d = vec![0x31; distance];
        let mut q = vec![0xfa; queue];
        let mut regions = [
            Region::input(&input, 8).unwrap(),
            Region::owned(&mut d, 8).unwrap(),
            Region::owned(&mut q, 8).unwrap(),
        ];
        let mut m = Machine::<TRACE>::new(&mut regions, budget).unwrap();
        let [p, dist, queue] = [0, 1, 2].map(|i| m.base(i).unwrap());
        let result = adjacency::v_bfs(&mut m, p, 3, 3, 0, dist, queue, 3)
            .map(|(tag, n)| vec![u64::from(tag), n]);
        let ticks = m.ticks();
        d.extend(q);
        (result, ticks, d, vec![])
    }
    for (d, q, corrupt) in [
        (24, 24, false),
        (25, 31, false),
        (23, 24, false),
        (24, 15, false),
        (16, 1, false),
        (24, 1, false),
        (24, 24, true),
    ] {
        let expected = explore::<true>(d, q, corrupt, 5000);
        if corrupt {
            assert_eq!(expected.0, Ok(vec![3, 0]));
        } else if d >= 24 && q >= 24 {
            assert_eq!(expected.0, Ok(vec![0, 3]));
        } else {
            assert!(expected.0.is_err());
        }
        for limit in (0..=expected.1 + 1).chain([u64::MAX]) {
            assert_eq!(
                explore::<false>(d, q, corrupt, limit),
                explore::<true>(d, q, corrupt, limit),
                "lengths {d},{q}, corrupt {corrupt}, credit {limit}"
            );
        }
    }
}

#[test]
fn chain_requires_the_checked_stride_bounds_match_and_carried_links() {
    let source = std::str::from_utf8(trame_adjacency_checks::source("adjacency")).unwrap();
    let emit = |text: &str| {
        let module = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &module,
            &trame_adjacency_checks::contracts("adjacency"),
        );
        code
    };
    let probe = "fuel.pair_chain(";
    let original = emit(source);
    assert!(original.contains(probe));
    let fill = "fuel.bulk_fill(";
    assert!(original.contains(fill) && original.contains("column_v_bfs("));
    for (from, to) in [
        (
            "[call write] [d i [u64 '18446744073709551615']]",
            "[call write] [d n [u64 '18446744073709551615']]",
        ),
        ("[clear [p n start d q j]]", "[clear [p n start d q start]]"),
        ("[clear [p n start d q j]]", "[clear [p n start q d j]]"),
    ] {
        assert!(source.contains(from), "{from}");
        assert!(!emit(&source.replace(from, to)).contains(fill), "{from}");
    }
    for (from, to) in [
        ("[mul] [id [u64 '2']]", "[mul] [id [u64 '3']]"),
        ("[lt] [seen limit]", "[le] [seen limit]"),
        ("[le] [next c]", "[lt] [next c]"),
        ("[eq] [v target]", "[le] [v target]"),
        (
            "[found [id link next length]]",
            "[found [id pos next length]]",
        ),
        (
            "[scan [p n c pos target limit next length]]",
            "[scan [p n c link target limit next length]]",
        ),
        ("[absent [seen]]", "[absent [limit]]"),
    ] {
        assert!(source.contains(from), "{from}");
        assert!(!emit(&source.replace(from, to)).contains(probe), "{from}");
    }
    let changed = source.replace(
        "ret [[u16 '0'] id link next length]",
        "ret [[u16 '2'] id next link length]",
    );
    assert_ne!(source, changed);
    let projected = emit(&changed);
    assert!(projected.contains(probe));
    assert!(
        projected
            .split_once(probe)
            .unwrap()
            .1
            .split_once("loan::separate")
            .unwrap()
            .0
            .contains("v_id,v_next,v_link,v_length")
    );
}

#[test]
fn fixed_point_recognizes_only_the_checked_visit_and_unchanged_invariants() {
    let src = std::str::from_utf8(trame_rollback_dsu_checks::source("rollback_dsu")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_rollback_dsu_checks::contracts("rollback_dsu"),
        );
        code
    };
    let probe = "fuel.fixed_point(";
    assert!(emit(src).contains(probe));
    for (from, to) in [
        ("[eq] [x y]", "[le] [x y]"),
        ("[edge [p s n y left]]", "[edge [p s n x left]]"),
        ("[and] [inside more]", "[or] [inside more]"),
        ("[walk [p s n y remaining]]", "[walk [p s n y left]]"),
        ("[walk [p s n y remaining]]", "[walk [s p n y remaining]]"),
    ] {
        assert!(src.contains(from), "{from}");
        assert!(!emit(&src.replace(from, to)).contains(probe), "{from}");
    }
}

#[test]
fn indirect_reduction_requires_the_comparator_seed_tie_policy_and_result_order() {
    let src = std::str::from_utf8(trame_indexed_heap_checks::source("indexed_heap")).unwrap();
    let emit = |text: &str| {
        let m = Module::decode(text.as_bytes()).unwrap();
        let mut code = String::new();
        lower::module(
            &mut code,
            "test",
            &m,
            &trame_indexed_heap_checks::contracts("indexed_heap"),
        );
        code
    };
    let src = src
        .replace("[fn min_child ", "[fn choose ")
        .replace("[call min_child]", "[call choose]");
    let probe = "fuel.indirect_min(";
    let original = emit(&src);
    assert!(original.contains(probe));
    assert!(original.contains("loan::key_pair("));
    let up = "fuel.indexed_sift::<false>(";
    let down = "fuel.indexed_sift::<true>(";
    assert!(original.contains(up) && original.contains(down));
    for (from, to, rise, fall) in [
        ("[lt] [x y]", "[le] [x y]", false, false),
        (
            "[call write] [pos id rank]",
            "[call write] [pos id i]",
            false,
            false,
        ),
        ("[div] [prev d]", "[div] [d prev]", false, false),
        (
            "[call less] [key id value other]",
            "[call less] [key other value id]",
            false,
            true,
        ),
        (
            "[loop [h pos keys d j id key]]",
            "[loop [h pos keys d i id key]]",
            false,
            true,
        ),
        (
            "[select] [partial remaining d]",
            "[select] [partial d remaining]",
            true,
            false,
        ),
        (
            "[call choose] [h keys first end]",
            "[call choose] [h keys first n]",
            true,
            false,
        ),
        ("[take j best]", "[take best j]", true, false),
        (
            "[loop [h pos keys n d last j id key]]",
            "[loop [h pos keys n d last i id key]]",
            true,
            false,
        ),
    ] {
        assert!(src.contains(from), "{from}");
        let changed = emit(&src.replace(from, to));
        assert_eq!(
            (changed.contains(up), changed.contains(down)),
            (rise, fall),
            "{from}"
        );
    }
    assert!(!emit(&src.replace("[lt] [x y]", "[le] [x y]")).contains("loan::key_pair("));
    for (from, to) in [
        ("[lt] [x y]", "[le] [x y]"),
        ("[or] [lower tie]", "[and] [lower tie]"),
        (
            "[h keys next end first id key]",
            "[h keys next end id first key]",
        ),
        ("[take j best]", "[take best j]"),
        ("[take other id]", "[take other key]"),
        ("[value other key id]", "[value key other id]"),
        (
            "[h keys next end index winner low]",
            "[h keys next end winner index low]",
        ),
        ("[s14 ret [best id key]]", "[s14 ret [id best key]]"),
    ] {
        let changed = src.replace(from, to);
        assert_ne!(src, changed);
        assert!(!emit(&changed).contains(probe), "{from}");
    }
}

#[test]
fn counted_read_replays_bad_indices_after_a_valid_prefix() {
    fn scan<const TRACE: bool>(ids: &[u64], start: u64, end: u64, limit: u64) -> Snapshot {
        let data = ids.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
        let keys = [5u64, 5, 7, 3, 18, 0, 9]
            .into_iter()
            .flat_map(u64::to_le_bytes)
            .collect::<Vec<_>>();
        let mut regions = [
            Region::input(&data, 8).unwrap(),
            Region::input(&keys, 8).unwrap(),
        ];
        let mut m = Machine::<TRACE>::new(&mut regions, limit).unwrap();
        let (p, q) = (m.base(0).unwrap(), m.base(1).unwrap());
        let result = indexed_heap::v_min_child(&mut m, p, q, start, end)
            .map(|(i, id, key)| vec![i, id, key]);
        (result, m.ticks(), data, vec![])
    }
    for last in [0, 1, 3, 5, 7, 8, u64::MAX] {
        let ids = [6, 1, 0, 2, last];
        for (start, end) in [
            (0, 0),
            (0, 1),
            (0, 5),
            (2, 5),
            (2, 1),
            (1, 4),
            (1, 5),
            (0, 6),
            (0, u64::MAX),
            (5, 7),
        ] {
            let expected = scan::<true>(&ids, start, end, u64::MAX);
            assert_ne!(expected.0, Err(Fault::Limit));
            assert_eq!(scan::<false>(&ids, start, end, u64::MAX), expected);
            for fuel in 0..=expected.1 + 1 {
                assert_eq!(
                    scan::<false>(&ids, start, end, fuel),
                    scan::<true>(&ids, start, end, fuel)
                );
            }
        }
    }
}
