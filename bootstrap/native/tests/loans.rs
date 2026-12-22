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
    Tree,
    Split,
    Leaf(u64),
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
        Op::Push => &[3, 5, 4, 8, 5, 9],
        _ => &[1, 0, 11, 0, 1, 1, 22, 0, 1, 5, 33, 1],
    };
    for (out, x) in bytes.chunks_exact_mut(8).zip(initial) {
        out.copy_from_slice(&x.to_le_bytes());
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
        Op::Tree => {
            red_black::v_insert(&mut m, p, 4, 2, 1, 1).map(|(s, a, b, c)| vec![s.into(), a, b, c])
        }
        Op::Split => patricia::v_put(&mut m, p, 3, 1, 1, 11, 29)
            .map(|(s, a, b, c, d)| vec![s.into(), a, b, c, d]),
        Op::Leaf(i) => patricia::v_make_leaf(&mut m, p, i, 7, 42, 8).map(|()| vec![]),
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
        Tree,
        Split,
        Leaf(0),
        Leaf(1),
        Leaf(u64::MAX),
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
            (Unaligned, 168),
            (Offset, 168),
            (Foreign, 168),
            (Weak, 168),
            (Marked, 168),
        ] {
            let expected = run::<true>(op, grant, len, 2048);
            assert_ne!(expected.0, Err(Fault::Limit));
            if matches!(grant, Whole) && len == 168 {
                if matches!(op, Place(u64::MAX) | Leaf(0 | u64::MAX) | BadBit) {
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
    for (i, (x, y)) in a.chunks_exact_mut(8).zip(b.chunks_exact_mut(8)).enumerate() {
        x.copy_from_slice(&(i as u64).to_le_bytes());
        y.copy_from_slice(&1u64.to_le_bytes());
        c[i * 8..i * 8 + 8].copy_from_slice(&(10 + i as u64).to_le_bytes());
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
    let changed = emit(&src.replace("[call place] [h pos ", "[call place] [h h "));
    assert!(!changed.contains("fn column_v_sift_up("));
    assert!(!changed.contains("fn column_v_insert("));
    let changed = emit(&src.replace("[mul] [i [u64 '8']]", "[mul] [i [u64 '16']]"));
    assert!(!changed.contains("fn column_v_place("));
}
