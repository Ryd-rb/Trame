use crate::measure::{Case, Input, Outcome, Side, batch};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};
use trame_native_bootstrap::{Machine, Region, bitset, deque, heap, ordered_map, vector};

pub fn cases() -> Vec<Case> {
    macro_rules! case {
        ($id:literal,$name:literal,$task:literal,$count:expr,$run:expr) => {
            Case {
                structure: $id,
                rust: $name,
                workload: $task,
                sizes: [32, 512],
                ops: |n| n * $count,
                run: $run,
            }
        };
    }
    vec![
        case!(
            "vector",
            "Vec<u64>",
            "push, shuffled get, replace, pop",
            4,
            sequence::<0>
        ),
        case!(
            "stack",
            "Vec<u64>",
            "push and pop in reverse order",
            2,
            sequence::<1>
        ),
        case!(
            "deque",
            "VecDeque<u64>",
            "alternating pushes and pops at both ends",
            2,
            sequence::<2>
        ),
        case!(
            "fifo",
            "VecDeque<u64>",
            "wrap with push_back and pop_front",
            2,
            sequence::<3>
        ),
        case!(
            "min_heap",
            "BinaryHeap<Reverse<u64>>",
            "insert then pop minima",
            2,
            sequence::<4>
        ),
        case!(
            "ordered_set",
            "sorted Vec<u64>",
            "insert, contains, remove",
            3,
            ordered::<false, false>
        ),
        case!(
            "ordered_set",
            "BTreeSet<u64>",
            "insert, contains, remove",
            3,
            ordered::<false, true>
        ),
        case!(
            "ordered_map",
            "sorted Vec<(u64,u64)>",
            "put, lookup, remove",
            3,
            ordered::<true, false>
        ),
        case!(
            "ordered_map",
            "BTreeMap<u64,u64>",
            "put, lookup, remove",
            3,
            ordered::<true, true>
        ),
        case!(
            "bitset",
            "packed Vec<u64>",
            "set, test, toggle each bit in shuffled order",
            3,
            bits
        ),
    ]
}

fn sequence<const K: usize>(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let cap = i.n as u64;
    if side == Side::Trame {
        let mut bytes = vec![0; 8 * i.n];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let mut n = 0;
        let mut h = 0;
        let mut out = batch(reps, trace, |sink| {
            for (j, &x) in i.values.iter().enumerate() {
                if K == 2 || K == 3 {
                    let (s, head, len, _) = if K == 2 && j % 2 == 1 {
                        deque::v_push_front(&mut m, p, cap, n, h, x)
                    } else {
                        deque::v_push_back(&mut m, p, cap, n, h, x)
                    }
                    .unwrap();
                    assert_eq!(s, 0);
                    h = head;
                    n = len;
                } else {
                    let (s, len, _) = if K == 4 {
                        heap::v_push(&mut m, p, cap, n, x)
                    } else {
                        vector::v_push(&mut m, p, cap, n, x)
                    }
                    .unwrap();
                    assert_eq!(s, 0);
                    n = len;
                }
            }
            if K == 0 {
                for &j in &i.indices {
                    let (s, _, x) = vector::v_get(&mut m, p, cap, n, j as u64).unwrap();
                    assert_eq!(s, 0);
                    sink.take(x);
                }
                for (&j, &x) in i.indices.iter().zip(&i.keys) {
                    let (s, _, old) = vector::v_set(&mut m, p, cap, n, j as u64, x).unwrap();
                    assert_eq!(s, 0);
                    sink.take(old);
                }
            }
            for j in 0..i.n {
                if K == 2 || K == 3 {
                    let (s, head, len, x) = if K == 2 && j % 2 == 1 {
                        deque::v_pop_back(&mut m, p, cap, n, h)
                    } else {
                        deque::v_pop_front(&mut m, p, cap, n, h)
                    }
                    .unwrap();
                    assert_eq!(s, 0);
                    h = head;
                    n = len;
                    sink.take(x);
                } else {
                    let (s, len, x) = if K == 4 {
                        heap::v_pop(&mut m, p, cap, n)
                    } else {
                        vector::v_pop(&mut m, p, cap, n)
                    }
                    .unwrap();
                    assert_eq!(s, 0);
                    n = len;
                    sink.take(x);
                }
            }
            assert_eq!(n, 0);
        });
        out.ticks = m.ticks();
        out
    } else {
        let mut v = Vec::with_capacity(i.n);
        let mut d = VecDeque::with_capacity(i.n);
        let mut h = BinaryHeap::with_capacity(i.n);
        batch(reps, trace, |sink| {
            for (j, &x) in i.values.iter().enumerate() {
                match K {
                    2 if j % 2 == 1 => d.push_front(x),
                    2 | 3 => d.push_back(x),
                    4 => h.push(Reverse(x)),
                    _ => v.push(x),
                }
            }
            if K == 0 {
                for &j in &i.indices {
                    sink.take(v[j])
                }
                for (&j, &x) in i.indices.iter().zip(&i.keys) {
                    sink.take(std::mem::replace(&mut v[j], x))
                }
            }
            for j in 0..i.n {
                sink.take(match K {
                    2 if j % 2 == 1 => d.pop_back().unwrap(),
                    2 | 3 => d.pop_front().unwrap(),
                    4 => h.pop().unwrap().0,
                    _ => v.pop().unwrap(),
                })
            }
            assert!(v.is_empty() && h.is_empty() && d.is_empty());
        })
    }
}

fn ordered<const MAP: bool, const BTREE: bool>(
    i: &Input,
    side: Side,
    reps: usize,
    trace: bool,
) -> Outcome {
    let c = i.n as u64;
    if side == Side::Trame {
        let mut keys = vec![0; 8 * i.n];
        let mut vals = vec![0; 8 * i.n];
        let mut regions = [
            Region::owned(&mut keys, 8).unwrap(),
            Region::owned(&mut vals, 8).unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let (p, q) = (m.base(0).unwrap(), m.base(1).unwrap());
        let mut n = 0;
        let mut out = batch(reps, trace, |sink| {
            for (&k, &v) in i.keys.iter().zip(&i.values) {
                let (s, len, prev) = if MAP {
                    ordered_map::v_put(&mut m, p, q, c, n, k, v)
                } else {
                    vector::v_set_insert(&mut m, p, c, n, k)
                }
                .unwrap();
                assert_eq!(s, 0);
                n = len;
                sink.take(prev);
            }
            for &k in i.keys.iter().rev() {
                let (s, _, x) = if MAP {
                    ordered_map::v_get(&mut m, p, q, c, n, k)
                } else {
                    vector::v_set_contains(&mut m, p, c, n, k)
                }
                .unwrap();
                assert_eq!(s, 0);
                sink.take(x);
            }
            for &k in &i.keys {
                let (s, len, x) = if MAP {
                    ordered_map::v_remove(&mut m, p, q, c, n, k)
                } else {
                    vector::v_set_remove(&mut m, p, c, n, k)
                }
                .unwrap();
                assert_eq!(s, 0);
                n = len;
                sink.take(x);
            }
            assert_eq!(n, 0);
        });
        out.ticks = m.ticks();
        out
    } else if BTREE && MAP {
        let mut map = BTreeMap::new();
        batch(reps, trace, |sink| {
            for (&k, &v) in i.keys.iter().zip(&i.values) {
                sink.take(map.insert(k, v).unwrap_or(0))
            }
            for k in i.keys.iter().rev() {
                sink.take(map[k])
            }
            for k in &i.keys {
                sink.take(map.remove(k).unwrap())
            }
            assert!(map.is_empty());
        })
    } else if BTREE {
        let mut set = BTreeSet::new();
        batch(reps, trace, |sink| {
            for &k in &i.keys {
                sink.take(set.insert(k).into())
            }
            for k in i.keys.iter().rev() {
                sink.take(set.contains(k).into())
            }
            for k in &i.keys {
                sink.take(set.remove(k).into())
            }
            assert!(set.is_empty());
        })
    } else if MAP {
        let mut map = Vec::<(u64, u64)>::with_capacity(i.n);
        batch(reps, trace, |sink| {
            for (&k, &v) in i.keys.iter().zip(&i.values) {
                match map.binary_search_by_key(&k, |p| p.0) {
                    Ok(j) => sink.take(std::mem::replace(&mut map[j].1, v)),
                    Err(j) => {
                        map.insert(j, (k, v));
                        sink.take(0)
                    }
                }
            }
            for &k in i.keys.iter().rev() {
                sink.take(map[map.binary_search_by_key(&k, |p| p.0).unwrap()].1)
            }
            for &k in &i.keys {
                sink.take(map.remove(map.binary_search_by_key(&k, |p| p.0).unwrap()).1)
            }
            assert!(map.is_empty());
        })
    } else {
        let mut set = Vec::<u64>::with_capacity(i.n);
        batch(reps, trace, |sink| {
            for &k in &i.keys {
                match set.binary_search(&k) {
                    Ok(_) => sink.take(0),
                    Err(j) => {
                        set.insert(j, k);
                        sink.take(1)
                    }
                }
            }
            for k in i.keys.iter().rev() {
                sink.take(set.binary_search(k).is_ok().into())
            }
            for k in &i.keys {
                let j = set.binary_search(k).unwrap();
                set.remove(j);
                sink.take(1)
            }
            assert!(set.is_empty());
        })
    }
}

fn bits(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let words = i.n.div_ceil(64);
    if side == Side::Trame {
        let mut bytes = vec![0; 8 * words];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let n = words as u64;
        let mut out = batch(reps, trace, |sink| {
            for op in 0..3 {
                for &j in &i.indices {
                    let (s, x) = match op {
                        0 => bitset::v_assign(&mut m, p, n, j as u64, true),
                        1 => bitset::v_test(&mut m, p, n, j as u64),
                        _ => bitset::v_toggle(&mut m, p, n, j as u64),
                    }
                    .unwrap();
                    assert_eq!(s, 0);
                    sink.take(x);
                }
            }
        });
        assert!(m.bytes(0).unwrap().iter().all(|v| *v == 0));
        out.ticks = m.ticks();
        out
    } else {
        let mut v = vec![0u64; words];
        let out = batch(reps, trace, |sink| {
            for op in 0..3 {
                for &j in &i.indices {
                    let mask = 1u64 << (j % 64);
                    let slot = &mut v[j / 64];
                    sink.take((*slot & mask != 0).into());
                    match op {
                        0 => *slot |= mask,
                        1 => (),
                        _ => *slot ^= mask,
                    }
                }
            }
        });
        assert!(v.iter().all(|x| *x == 0));
        out
    }
}
