#![forbid(unsafe_code)]
use trame_native_bootstrap::{
    Fault, Machine, Region, indexed_heap, monotone_queue, patricia, rank_select, red_black,
    robin_map, rollback_dsu,
};
use trame_systems_ir_provisional::Module;

#[path = "../lower.rs"]
mod lower;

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
    assert!(body("probe").contains("fuel.access_at(displacement,words.len(),3,2)"));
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
}

type WordResult = (Result<(u64,), Fault>, u64);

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
    assert!(emit(&renamed).contains("fuel.skip_ring::<4>"));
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
    for last in [1, 3, 5, 7, 8, u64::MAX] {
        let ids = [6, 1, 0, 2, last];
        for (start, end) in [
            (0, 0),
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
