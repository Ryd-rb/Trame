use Op::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Put(u64, u64, u64),
    Remove(u64, u64),
    Get(u64, u64),
    First(u64, u64),
    Collect(u64, u64, u64),
}
#[derive(Clone, Copy, Debug)]
pub struct Call(pub u64, pub u64, pub u64, pub Op);

pub trait Engine {
    fn run(&mut self, call: Call, tree: &mut [u8], out: &mut [u8]) -> Vec<u64>;
}

type Map = BTreeMap<(u64, u64), u64>;
const M: u64 = u64::MAX;

#[derive(Clone)]
pub struct Index {
    buf: Vec<u8>,
    oracle: Map,
    root: u64,
}

fn row(bytes: &[u8], slot: u64) -> [u64; 8] {
    let start = 8 + 64 * (slot as usize - 1);
    std::array::from_fn(|i| {
        u64::from_le_bytes(bytes[start + 8 * i..start + 8 * i + 8].try_into().unwrap())
    })
}

// Walk links independently. Return recomputed height and maximum, never cached data.
fn inspect(
    buf: &[u8],
    slot: u64,
    parent: u64,
    seen: &mut BTreeSet<u64>,
    items: &mut Vec<((u64, u64), u64)>,
) -> (u64, u64) {
    if slot == 0 {
        return (0, 0);
    }
    assert!(slot <= ((buf.len() - 16) / 64) as u64 && seen.insert(slot));
    let [lo, hi, id, l, r, up, height, maximum] = row(buf, slot);
    assert_eq!(up, parent);
    assert!(lo < hi);
    let (lh, lm) = inspect(buf, l, slot, seen, items);
    items.push(((lo, id), hi));
    let (rh, rm) = inspect(buf, r, slot, seen, items);
    assert!(lh.abs_diff(rh) <= 1);
    let actual = (1 + lh.max(rh), hi.max(lm).max(rm));
    assert_eq!((height, maximum), actual, "slot {slot}");
    actual
}

impl Index {
    pub fn new(c: usize) -> Self {
        Self {
            buf: vec![0xa5; 16 + c * 64],
            oracle: Map::new(),
            root: 0,
        }
    }
    fn verify(&self) {
        let mut seen = BTreeSet::new();
        let mut items = vec![];
        inspect(&self.buf, self.root, 0, &mut seen, &mut items);
        assert!(seen.into_iter().eq(1..=self.oracle.len() as u64));
        assert!(
            items
                .into_iter()
                .eq(self.oracle.iter().map(|(&k, &h)| (k, h)))
        );
    }
    pub fn apply(&mut self, engine: &mut impl Engine, op: Op) {
        let n = self.oracle.len() as u64;
        let c = ((self.buf.len() - 16) / 64) as u64;
        let old = self.buf.clone();
        let call = Call(c, n, self.root, op);
        let mut out = vec![0xd3; 16 + 24 * (c as usize + 1)];
        let mut expected = out.clone();
        let actual = engine.run(call, &mut self.buf, &mut out);
        let root = self.root;
        let mut changed = false;
        let answer = match op {
            Put(l, h, id) => {
                if l >= h {
                    vec![1, n, root, 0, 0]
                } else if n == c && !self.oracle.contains_key(&(l, id)) {
                    vec![2, n, root, 0, 0]
                } else {
                    let prior = self.oracle.insert((l, id), h);
                    changed = true;
                    self.root = actual[2];
                    if prior.is_some() {
                        assert_eq!(self.root, root);
                    }
                    vec![
                        0,
                        self.oracle.len() as u64,
                        self.root,
                        prior.is_none() as u64,
                        prior.unwrap_or_default(),
                    ]
                }
            }
            Remove(l, id) => match self.oracle.remove(&(l, id)) {
                Some(h) => {
                    changed = true;
                    self.root = actual[2];
                    vec![0, n - 1, self.root, h]
                }
                None => vec![1, n, root, 0],
            },
            Get(l, id) => match self.oracle.get(&(l, id)) {
                Some(h) => vec![0, *h],
                None => vec![1, 0],
            },
            First(a, b) | Collect(a, b, _) => {
                let hits: Vec<_> = self
                    .oracle
                    .iter()
                    .filter_map(|(&(l, id), &h)| (l < b && a < h).then_some([l, h, id]))
                    .collect();
                if let Collect(_, _, cap) = op {
                    let k = hits.len() as u64;
                    if a >= b {
                        vec![1, 0]
                    } else if k > cap {
                        vec![2, 0]
                    } else {
                        for (dst, x) in expected[8..]
                            .as_chunks_mut::<8>()
                            .0
                            .iter_mut()
                            .zip(hits.into_iter().flatten())
                        {
                            dst.copy_from_slice(&x.to_le_bytes());
                        }
                        vec![0, k]
                    }
                } else if a < b && !hits.is_empty() {
                    let [l, h, id] = hits[0];
                    vec![0, l, h, id]
                } else {
                    vec![1, 0, 0, 0]
                }
            }
        };
        assert_eq!(actual, answer, "{call:?}");
        assert_eq!(out, expected, "output tail or guard {call:?}");
        if changed {
            let end = 8 + 64 * (n as usize).max(self.oracle.len());
            assert_eq!(self.buf[..8], old[..8]);
            assert_eq!(self.buf[end..], old[end..]);
        } else {
            assert_eq!(self.buf, old, "nonmutating {call:?}");
        }
        if matches!(op, Put(..) | Remove(..)) {
            self.verify();
        }
    }
}

pub fn examples(e: &mut impl Engine) {
    let mut empty = Index::new(0);
    for op in [
        First(0, M),
        Collect(0, M, 0),
        Get(0, 0),
        Remove(0, 0),
        Put(1, 1, 1),
        Put(3, 2, 1),
        Put(1, M, 0),
    ] {
        empty.apply(e, op);
    }
    for keys in [[1, 2, 3], [3, 2, 1], [1, 3, 2], [3, 1, 2]] {
        let mut t = Index::new(3);
        for k in keys {
            t.apply(e, Put(k, k + 1, k));
        }
        assert_eq!(row(&t.buf, t.root)[0], 2);
        for op in [
            First(0, 1),
            First(1, 2),
            First(4, 5),
            Collect(1, 2, 1),
            Collect(0, 3, 1),
            Collect(0, 4, 3),
            Put(4, 5, 4),
            Put(1, M, 1),
            Put(2, 5, 2),
            Put(2, 3, 2),
            Get(1, 1),
            First(M - 1, M),
            Put(1, 2, 1),
            Get(1, 2),
            Remove(2, 2),
            Remove(1, 1),
            Remove(3, 3),
            Put(0, M, M),
            Remove(0, M),
        ] {
            t.apply(e, op);
        }
    }
    let mut t = Index::new(10);
    for op in [
        Put(8, 99, 1),
        Put(4, 6, 2),
        Put(14, 70, 3),
        Put(2, 3, 4),
        Put(6, 7, 5),
        Put(10, 20, 6),
        Put(16, 18, 7),
        Put(11, 12, 8),
        Collect(3, 4, 0),
        Collect(5, 11, 10),
        Collect(6, 8, 2),
        Remove(8, 1),
        First(70, M),
        Put(4, 6, M),
        Put(4, 6, 0),
        Put(0, M, 0),
        Get(4, M),
        Put(4, 4, 0),
        Put(4, 3, 0),
        First(4, 6),
        First(5, 5),
        First(8, 4),
        Collect(9, 8, 0),
        Collect(9, 9, 10),
        Collect(0, M, 0),
        Collect(0, M, 9),
        Collect(0, M, 10),
        Collect(M - 1, M, 1),
        Put(0, 1, 0),
        First(4, 6),
        Collect(4, 6, 3),
        Remove(14, 3),
        Remove(4, M),
        Remove(4, M),
        Remove(6, 5),
        Remove(2, 4),
        Remove(11, 8),
        Remove(0, 0),
        Remove(10, 6),
        Remove(4, 0),
        Remove(16, 7),
        Remove(4, 2),
        Put(M - 1, M, M),
        First(M - 1, M),
    ] {
        t.apply(e, op);
    }
}
