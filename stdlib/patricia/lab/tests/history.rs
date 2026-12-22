#![forbid(unsafe_code)]
use std::collections::BTreeMap;
use trame_native_bootstrap::{Machine, Region, patricia::*};
type Model = BTreeMap<u64, u64>;
const HIGH: u64 = 1 << 63;
const MAX: u64 = u64::MAX;

fn word(bytes: &[u8], id: u64, field: usize) -> u64 {
    let start = 8 + 56 * (id as usize - 1) + 8 * field;
    u64::from_le_bytes(bytes[start..start + 8].try_into().unwrap())
}

// The walker never uses the subject's descent or search. Each path carries
// all its ancestor constraints. Subtree extrema independently locate splits.
fn verify(bytes: &[u8], n: u64, root: u64, expected: &Model) {
    assert_eq!(bytes[..8], [0xa5; 8]);
    assert_eq!(bytes[bytes.len() - 8..], [0xa5; 8]);
    assert_eq!(n, (2 * expected.len() as u64).saturating_sub(1));
    assert_eq!(root == 0, n == 0);
    if n == 0 {
        return;
    }
    struct Audit<'a> {
        bytes: &'a [u8],
        seen: Vec<bool>,
        leaves: Model,
    }
    impl Audit<'_> {
        fn visit(
            &mut self,
            id: u64,
            parent: u64,
            min_bit: u64,
            mask: u64,
            pattern: u64,
        ) -> (u64, u64) {
            assert!(id > 0 && (id as usize) < self.seen.len());
            assert!(!std::mem::replace(&mut self.seen[id as usize], true));
            let field = |f| word(self.bytes, id, f);
            assert_eq!(field(5), parent);
            match field(0) {
                0 => {
                    let key = field(1);
                    assert_eq!(key & mask, pattern);
                    assert_eq!((field(3), field(4)), (0, 0));
                    assert!(self.leaves.insert(key, field(2)).is_none());
                    (key, key)
                }
                1 => {
                    let (l, r, b) = (field(3), field(4), field(6));
                    assert!((min_bit..64).contains(&b));
                    let m = HIGH >> b;
                    let (lo, a) = self.visit(l, id, b + 1, mask | m, pattern);
                    let (z, hi) = self.visit(r, id, b + 1, mask | m, pattern | m);
                    assert!(a < z);
                    assert_eq!(u64::from((lo ^ hi).leading_zeros()), b);
                    (lo, hi)
                }
                _ => panic!("invalid kind"),
            }
        }
    }
    let mut audit = Audit {
        bytes,
        seen: vec![false; n as usize + 1],
        leaves: Model::new(),
    };
    audit.visit(root, 0, 0, 0, 0);
    assert!(audit.seen[1..].iter().all(|&b| b));
    assert_eq!(&audit.leaves, expected);
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Put(u64, u64),
    Get(u64),
    Remove(u64),
}
use Op::*;

fn history(c: u64, ops: impl IntoIterator<Item = Op>) {
    let size = 16 + c as usize * 56;
    let mut bytes = vec![0xa5; size];
    let mut marks = vec![false; size];
    let reg = Region::uninitialized(&mut bytes, &mut marks, 8)
        .unwrap()
        .restrict(8..size - 8, 8..size - 8)
        .unwrap();
    let mut regions = [reg];
    let mut m = Machine::<false>::new(&mut regions, 200_000_000).unwrap();
    let p = m.off(m.base(0).unwrap(), 8).unwrap();
    let mut model = Model::new();
    let (mut n, mut r) = (0, 0);
    for (index, op) in ops.into_iter().enumerate() {
        let before = m.bytes(0).unwrap().to_vec();
        let start = m.ticks();
        let unchanged = match op {
            Put(k, v) => {
                let old = model.get(&k).copied();
                let out = v_put(&mut m, p, c, n, r, k, v).unwrap();
                if old.is_none() && c - n < if n == 0 { 1 } else { 2 } {
                    assert_eq!(out, (2, n, r, 0, 0));
                    true
                } else {
                    assert_eq!(
                        (out.0, out.3, out.4),
                        (0, u64::from(old.is_none()), old.unwrap_or_default())
                    );
                    if old.is_some() {
                        assert_eq!((out.1, out.2), (n, r));
                    }
                    model.insert(k, v);
                    (n, r) = (out.1, out.2);
                    false
                }
            }
            Remove(k) => {
                let out = v_remove(&mut m, p, c, n, r, k).unwrap();
                if let Some(old) = model.remove(&k) {
                    assert_eq!((out.0, out.3), (0, old));
                    (n, r) = (out.1, out.2);
                    false
                } else {
                    assert_eq!(out, (1, n, r, 0));
                    true
                }
            }
            Get(k) => {
                assert_eq!(
                    v_get(&mut m, p, c, n, r, k).unwrap(),
                    model.get(&k).map_or((1, 0), |&v| (0, v))
                );
                true
            }
        };
        assert!(m.ticks() - start < 10_000);
        if unchanged {
            assert_eq!(m.bytes(0).unwrap(), before, "step {index} {op:?}");
        }
        verify(m.bytes(0).unwrap(), n, r, &model);
        let edge = |pair: Option<(&u64, &u64)>| pair.map_or((1, 0, 0), |(&k, &v)| (0, k, v));
        assert_eq!(
            v_first(&mut m, p, c, n, r).unwrap(),
            edge(model.first_key_value())
        );
        assert_eq!(
            v_last(&mut m, p, c, n, r).unwrap(),
            edge(model.last_key_value())
        );
    }
}

fn permutations(a: &mut [u64], start: usize, apply: &mut impl FnMut(&[u64])) {
    if start == a.len() {
        apply(a);
        return;
    }
    for i in start..a.len() {
        a.swap(start, i);
        permutations(a, start + 1, apply);
        a.swap(start, i);
    }
}

#[test]
fn every_insert_and_remove_order() {
    let keys = [0, 1, HIGH, MAX];
    permutations(&mut keys.clone(), 0, &mut |ins| {
        permutations(&mut keys.clone(), 0, &mut |del| {
            let ops = ins
                .iter()
                .map(|&k| Put(k, !k))
                .chain([Get(2), Remove(2), Put(2, 0), Put(ins[0], MAX)])
                .chain(keys.map(Get))
                .chain(del.iter().copied().map(Remove))
                .chain([Remove(1), Put(0, 0), Get(0)]);
            history(7, ops);
        });
    });
}

#[test]
fn all_dense_numberings_of_four_leaves() {
    // The branch at depth zero can be the last node or the second tail.
    // Numbering is independent of the subject's allocation order.
    let keys = [0, 1, HIGH, HIGH + 1];
    let expected = Model::from(keys.map(|k| (k, !k)));
    permutations(&mut [1, 2, 3, 4, 5, 6, 7], 0, &mut |id| {
        let mut bytes = vec![0xa5; 16 + 7 * 56];
        for i in 0..7 {
            let parent = if i == 0 { 0 } else { id[(i - 1) / 2] };
            let row = if i < 3 {
                [
                    1,
                    MAX,
                    MAX,
                    id[2 * i + 1],
                    id[2 * i + 2],
                    parent,
                    if i == 0 { 0 } else { 63 },
                ]
            } else {
                let k = keys[i - 3];
                [0, k, !k, 0, 0, parent, MAX]
            };
            for (f, v) in row.into_iter().enumerate() {
                let at = 8 + 56 * (id[i] as usize - 1) + 8 * f;
                bytes[at..at + 8].copy_from_slice(&v.to_le_bytes());
            }
        }
        for k in keys {
            let mut work = bytes.clone();
            let mut regions = [Region::owned(&mut work, 8).unwrap()];
            let mut m = Machine::<false>::new(&mut regions, 10_000).unwrap();
            let p = m.off(m.base(0).unwrap(), 8).unwrap();
            let (s, n, r, v) = v_remove(&mut m, p, 7, 7, id[0], k).unwrap();
            assert_eq!((s, n, v), (0, 5, !k));
            let mut left = expected.clone();
            left.remove(&k);
            verify(m.bytes(0).unwrap(), n, r, &left);
        }
    });
}

#[test]
fn boundaries_deep_chain_and_reversed_bits() {
    history(0, [Put(0, 0), Get(0), Remove(0)]);
    for c in 1..=4 {
        history(
            c,
            [
                Put(MAX, MAX),
                Put(MAX, 0),
                Put(MAX - 1, 0),
                Put(0, 1),
                Remove(MAX),
                Remove(MAX - 1),
                Put(0, MAX),
            ],
        );
    }
    let chain: Vec<_> = std::iter::once(0)
        .chain((0..64).map(|i| 1u64 << i))
        .collect();
    let rev: Vec<_> = (0..128u64).map(u64::reverse_bits).collect();
    for keys in [chain, rev] {
        let ops = keys
            .iter()
            .map(|&k| Put(k, k))
            .chain(keys.iter().copied().map(Get))
            .chain(keys.iter().rev().copied().map(Remove));
        history(2 * keys.len() as u64 - 1, ops);
    }
}

#[test]
fn seeded_mixed_histories() {
    for mut x in [
        0x6a09e667f3bcc909u64,
        0xd1b54a32d192ed03,
        0x243f6a8885a308d3,
    ] {
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let keys: Vec<_> = (0..96).map(|_| next()).collect();
        let ops = (0..2048).map(|_| {
            let pick = next();
            let k = if pick & 15 == 0 {
                next()
            } else {
                keys[((pick >> 8) % 96) as usize]
            };
            match pick % 5 {
                0 => Get(k),
                1 | 2 => Remove(k),
                _ => Put(k, next()),
            }
        });
        history(127, ops);
    }
}
