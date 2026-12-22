#![forbid(unsafe_code)]
use trame_native_bootstrap::{
    Fault, Machine, Region, monotone_queue, patricia, red_black, robin_map,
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
}

#[derive(Clone, Copy, Debug)]
enum Grant {
    Whole,
    Immutable,
    Narrow,
    Unaligned,
    Offset,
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
        Op::Find | Op::BadBit => {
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
