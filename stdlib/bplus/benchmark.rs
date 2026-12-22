use crate::measure::{Case, Input, Outcome, Side, Sink, batch};
use std::{collections::BTreeMap, hint::black_box};
use trame_native_bootstrap::{Machine, Ptr, Region, bplus};

include!("pages.rs");

const LOOKUP: usize = 100;
const CHURN: usize = 101;
const MANY: usize = 64;

pub fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    macro_rules! row {
        ($mode:expr,$name:literal,$desc:literal,$ops:expr) => {
            cases.push(Case {
                structure: "bplus",
                rust: concat!("BTreeMap / ", $name),
                workload: $desc,
                sizes: [64, 1024],
                ops: $ops,
                run: run::<false, $mode>,
            });
            cases.push(Case {
                structure: "bplus",
                rust: concat!("fixed B+ / ", $name),
                workload: $desc,
                sizes: [64, 1024],
                ops: $ops,
                run: run::<true, $mode>,
            });
        };
    }
    row!(LOOKUP, "hit-miss", "resident get hit and miss", |n| 2 * n);
    row!(
        CHURN,
        "churn",
        "reset, insert, replace, remove and absent remove",
        |n| 1 + 4 * n
    );
    row!(0, "empty", "inclusive range with no hits", queries);
    row!(1, "one", "inclusive range with one pair", queries);
    row!(
        8,
        "eight",
        "inclusive range with up to eight pairs",
        queries
    );
    row!(MANY, "many", "inclusive range with up to 64 pairs", queries);
    cases
}
fn queries(n: usize) -> usize {
    n.min(64)
}
fn word(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i * 8..][..8].try_into().unwrap())
}

trait Map {
    fn reset(&mut self) -> u16;
    fn put(&mut self, k: u64, v: u64) -> (u16, u64, u64);
    fn get(&mut self, k: u64) -> (u16, u64);
    fn remove(&mut self, k: u64) -> (u16, u64);
    fn scan_into(&mut self, lo: u64, hi: u64, n: usize, s: &mut Sink);
    fn len(&self) -> usize;
    fn ticks(&self) -> u64 {
        0
    }
}
struct Guest<'a, 'b> {
    m: Machine<'a, 'b, false>,
    p: Ptr,
    keys: Ptr,
    values: Ptr,
    c: u64,
}
impl Map for Guest<'_, '_> {
    fn reset(&mut self) -> u16 {
        bplus::v_init(&mut self.m, self.p, self.c).unwrap().0
    }
    fn put(&mut self, k: u64, v: u64) -> (u16, u64, u64) {
        bplus::v_put(&mut self.m, self.p, self.c, k, v).unwrap()
    }
    fn get(&mut self, k: u64) -> (u16, u64) {
        bplus::v_get(&mut self.m, self.p, self.c, k).unwrap()
    }
    fn remove(&mut self, k: u64) -> (u16, u64) {
        bplus::v_remove(&mut self.m, self.p, self.c, k).unwrap()
    }
    fn scan_into(&mut self, lo: u64, hi: u64, n: usize, s: &mut Sink) {
        let (status, count) = bplus::v_range(
            &mut self.m,
            self.p,
            self.c,
            lo,
            hi,
            self.keys,
            self.values,
            n as u64,
        )
        .unwrap();
        s.take(status.into());
        s.take(count);
        let a = black_box(self.m.bytes(1).unwrap());
        let b = black_box(self.m.bytes(2).unwrap());
        for i in 0..count as usize {
            s.take(word(a, i));
            s.take(word(b, i));
        }
    }
    fn len(&self) -> usize {
        word(self.m.bytes(0).unwrap(), 3) as usize
    }
    fn ticks(&self) -> u64 {
        self.m.ticks()
    }
}

type Tree = BTreeMap<u64, u64>;
trait RustMap {
    fn reset(&mut self);
    fn put(&mut self, k: u64, v: u64) -> (u16, u64, u64);
    fn get(&self, k: u64) -> Option<u64>;
    fn remove(&mut self, k: u64) -> Option<u64>;
    fn range(&self, lo: u64, hi: u64, a: &mut [u64], b: &mut [u64]) -> (u16, u64);
    fn len(&self) -> usize;
}
impl RustMap for Tree {
    fn reset(&mut self) {
        *self = Self::new();
    }
    fn put(&mut self, k: u64, v: u64) -> (u16, u64, u64) {
        self.insert(k, v).map_or((0, 1, 0), |old| (0, 0, old))
    }
    fn get(&self, k: u64) -> Option<u64> {
        Tree::get(self, &k).copied()
    }
    fn remove(&mut self, k: u64) -> Option<u64> {
        Tree::remove(self, &k)
    }
    fn range(&self, lo: u64, hi: u64, a: &mut [u64], b: &mut [u64]) -> (u16, u64) {
        if lo > hi {
            return (1, 0);
        }
        let count = Tree::range(self, lo..=hi).count();
        if count > a.len() {
            return (2, 0);
        }
        for (i, (&k, &v)) in Tree::range(self, lo..=hi).enumerate() {
            a[i] = k;
            b[i] = v;
        }
        (0, count as u64)
    }
    fn len(&self) -> usize {
        Tree::len(self)
    }
}
impl RustMap for Pages {
    fn reset(&mut self) {
        self.clear();
    }
    fn put(&mut self, k: u64, v: u64) -> (u16, u64, u64) {
        self.insert(k, v)
    }
    fn get(&self, k: u64) -> Option<u64> {
        self.lookup(k)
    }
    fn remove(&mut self, k: u64) -> Option<u64> {
        self.take(k)
    }
    fn range(&self, lo: u64, hi: u64, a: &mut [u64], b: &mut [u64]) -> (u16, u64) {
        self.scan(lo, hi, a, b)
    }
    fn len(&self) -> usize {
        self.len as usize
    }
}
struct Reference<T> {
    tree: T,
    a: [u64; MANY],
    b: [u64; MANY],
}
impl<T: RustMap> Map for Reference<T> {
    fn reset(&mut self) -> u16 {
        self.tree.reset();
        0
    }
    fn put(&mut self, k: u64, v: u64) -> (u16, u64, u64) {
        self.tree.put(k, v)
    }
    fn get(&mut self, k: u64) -> (u16, u64) {
        self.tree.get(k).map_or((1, 0), |v| (0, v))
    }
    fn remove(&mut self, k: u64) -> (u16, u64) {
        self.tree.remove(k).map_or((1, 0), |v| (0, v))
    }
    fn scan_into(&mut self, lo: u64, hi: u64, n: usize, s: &mut Sink) {
        let (status, count) = self.tree.range(lo, hi, &mut self.a[..n], &mut self.b[..n]);
        s.take(status.into());
        s.take(count);
        let a = black_box(&self.a);
        let b = black_box(&self.b);
        for i in 0..count as usize {
            s.take(a[i]);
            s.take(b[i]);
        }
    }
    fn len(&self) -> usize {
        self.tree.len()
    }
}
fn run<const MATCHED: bool, const MODE: usize>(
    i: &Input,
    side: Side,
    reps: usize,
    trace: bool,
) -> Outcome {
    let c = i.n.div_ceil(6) + 2;
    if side == Side::Trame {
        let mut bytes = vec![0; 32 + c * 512];
        let (mut a, mut b) = ([0; 8 * MANY], [0; 8 * MANY]);
        let mut regions = [
            Region::owned(&mut bytes, 8).unwrap(),
            Region::owned(&mut a, 8).unwrap(),
            Region::owned(&mut b, 8).unwrap(),
        ];
        let m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let guest = Guest {
            p: m.base(0).unwrap(),
            keys: m.base(1).unwrap(),
            values: m.base(2).unwrap(),
            c: c as u64,
            m,
        };
        exercise::<MODE>(i, guest, reps, trace)
    } else if MATCHED {
        exercise::<MODE>(
            i,
            Reference {
                tree: Pages::new(c),
                a: [0; MANY],
                b: [0; MANY],
            },
            reps,
            trace,
        )
    } else {
        exercise::<MODE>(
            i,
            Reference {
                tree: Tree::new(),
                a: [0; MANY],
                b: [0; MANY],
            },
            reps,
            trace,
        )
    }
}
fn exercise<const MODE: usize>(
    input: &Input,
    mut map: impl Map,
    reps: usize,
    trace: bool,
) -> Outcome {
    let n = input.n;
    let rows: Vec<_> = input
        .indices
        .iter()
        .zip(&input.values)
        .map(|(&i, &v)| (2 * i as u64, v))
        .collect();
    let width = MODE.min(n);
    let spans: Vec<_> = input
        .indices
        .iter()
        .take(queries(n))
        .map(|&j| {
            if width == 0 {
                let k = 2 * j as u64 + 1;
                (k, k)
            } else {
                let k = 2 * (j % (n + 1 - width)) as u64;
                (k, k + 2 * (width - 1) as u64)
            }
        })
        .collect();
    if MODE != CHURN {
        assert_eq!(map.reset(), 0);
        for &(k, v) in &rows {
            assert_eq!(map.put(k, v), (0, 1, 0));
        }
    }
    let before = map.ticks();
    let mut out = batch(reps, trace, |s| match MODE {
        CHURN => {
            s.take(map.reset().into());
            for replace in [false, true] {
                for &(k, v) in &rows {
                    let (status, new, old) = map.put(k, if replace { !v } else { v });
                    s.take(status.into());
                    s.take(new);
                    s.take(old);
                }
            }
            for &j in &input.indices {
                for k in [rows[j].0, rows[j].0] {
                    let (status, v) = map.remove(k);
                    s.take(status.into());
                    s.take(v);
                }
            }
        }
        LOOKUP => {
            for &j in &input.indices {
                for k in [rows[j].0, rows[j].0 + 1] {
                    let (status, v) = map.get(k);
                    s.take(status.into());
                    s.take(v);
                }
            }
        }
        _ => {
            for &(lo, hi) in &spans {
                map.scan_into(lo, hi, width, s);
            }
        }
    });
    out.ticks = map.ticks() - before;
    assert_eq!(map.len(), if MODE == CHURN { 0 } else { n });
    for &(k, v) in &rows {
        assert_eq!(map.get(k), if MODE == CHURN { (1, 0) } else { (0, v) });
    }
    out
}

#[test]
fn occupancy_and_reference_exhaustion() {
    let mut small = Pages::new(2);
    small.clear();
    for k in 0..15 {
        assert_eq!(small.insert(k, k), (0, 1, 0));
    }
    assert_eq!(small.insert(15, 9), (2, 0, 0));
    assert_eq!(small.insert(0, 7), (0, 0, 0));
    for n in [64, 1024] {
        let i = Input::new(n);
        let c = n.div_ceil(6) + 2;
        let mut tree = Pages::new(c);
        tree.clear();
        let mut bytes = vec![0; 32 + 512 * c];
        let mut r = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut r, 10_000_000).unwrap();
        let p = m.base(0).unwrap();
        assert_eq!(bplus::v_init(&mut m, p, c as u64).unwrap().0, 0);
        for (&j, &v) in i.indices.iter().zip(&i.values) {
            let k = j as u64 * 2;
            assert_eq!(
                bplus::v_put(&mut m, p, c as u64, k, v).unwrap(),
                tree.insert(k, v)
            );
        }
        let b = m.bytes(0).unwrap();
        assert_eq!(word(b, 2), tree.live);
        let mut leaves = 0;
        for id in 1..=c as u64 {
            let at = 4 + 64 * (id as usize - 1);
            let kind = word(b, at);
            if kind == 1 {
                leaves += 1;
            }
            assert_eq!((kind, word(b, at + 1)), (tree[id][0], tree[id][1]));
        }
        println!("n={n} capacity={c} live={} leaves={leaves}", tree.live);
    }
}
