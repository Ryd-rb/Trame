use crate::measure::Sink;
use crate::measure::{Case, Input, Outcome, Side, batch};
use std::collections::BTreeMap;
use trame_native_bootstrap::{Machine, Region, interval_tree};

type Item = [u64; 3];
type Key = (u64, u64);
type Query = (u64, u64);
fn key([lo, _, id]: Item) -> Key {
    (lo, id)
}

// Independent Rust control. Recursion on bounded AVL height, no parent links.
// Slot 0 has zero height and maximum. Rotations return subtree roots.
#[derive(Clone, Copy, Default)]
struct Node {
    item: Item,
    child: [usize; 2],
    height: usize,
    max: u64,
}
struct Arena {
    v: Vec<Node>,
    root: usize,
}
impl Arena {
    fn new(n: usize) -> Self {
        let mut v = Vec::with_capacity(n + 1);
        v.push(Node::default());
        Self { v, root: 0 }
    }
    fn update(&mut self, x: usize) {
        let [l, r] = self.v[x].child;
        self.v[x].height = 1 + self.v[l].height.max(self.v[r].height);
        self.v[x].max = self.v[x].item[1].max(self.v[l].max).max(self.v[r].max);
    }
    fn rotate(&mut self, x: usize, d: usize) -> usize {
        let y = self.v[x].child[d];
        self.v[x].child[d] = self.v[y].child[1 - d];
        self.v[y].child[1 - d] = x;
        self.update(x);
        self.update(y);
        y
    }
    fn fix(&mut self, x: usize) -> usize {
        let [l, r] = self.v[x].child.map(|i| self.v[i].height);
        if l.abs_diff(r) <= 1 {
            self.update(x);
            return x;
        }
        let d = usize::from(l < r);
        let y = self.v[x].child[d];
        let sub = self.v[y].child;
        if self.v[sub[d]].height < self.v[sub[1 - d]].height {
            self.v[x].child[d] = self.rotate(y, 1 - d);
        }
        self.rotate(x, d)
    }
    fn insert(&mut self, x: usize, item: Item) -> (usize, u64) {
        if x == 0 {
            self.v.push(Node {
                item,
                child: [0; 2],
                height: 1,
                max: item[1],
            });
            return (self.v.len() - 1, 0);
        }
        let pivot = key(self.v[x].item);
        if key(item) == pivot {
            let old = std::mem::replace(&mut self.v[x].item, item);
            self.update(x);
            return (x, old[1]);
        }
        let side = usize::from(key(item) > pivot);
        let (child, old) = self.insert(self.v[x].child[side], item);
        self.v[x].child[side] = child;
        (self.fix(x), old)
    }
    fn put(&mut self, item: Item) -> u64 {
        let (r, old) = self.insert(self.root, item);
        self.root = r;
        old
    }
    fn erase(&mut self, x: usize, k: Key) -> (usize, usize, u64) {
        if x == 0 {
            return (0, 0, 0);
        }
        let pivot = key(self.v[x].item);
        let [l, r] = self.v[x].child;
        if k == pivot {
            let old = self.v[x].item[1];
            if l == 0 || r == 0 {
                return (l.max(r), x, old);
            }
            let mut y = r;
            while self.v[y].child[0] != 0 {
                y = self.v[y].child[0];
            }
            self.v[x].item = self.v[y].item;
            let (child, hole, _) = self.erase(r, key(self.v[y].item));
            self.v[x].child[1] = child;
            return (self.fix(x), hole, old);
        }
        let side = usize::from(k > pivot);
        let (child, hole, old) = self.erase(self.v[x].child[side], k);
        if hole == 0 {
            return (x, 0, 0);
        }
        self.v[x].child[side] = child;
        (self.fix(x), hole, old)
    }
    fn remove(&mut self, k: Key) -> u64 {
        let (r, hole, old) = self.erase(self.root, k);
        if hole == 0 {
            return 0;
        }
        self.root = r;
        let last = self.v.len() - 1;
        if hole != last {
            let moved = key(self.v[last].item);
            let mut edge = &mut self.root;
            while *edge != last {
                let x = *edge;
                let d = usize::from(key(self.v[x].item) < moved);
                edge = &mut self.v[x].child[d];
            }
            *edge = hole;
        }
        self.v.swap_remove(hole);
        old
    }
    fn walk(&self, x: usize, q: Query, emit: &mut impl FnMut(Item) -> bool) -> bool {
        let node = &self.v[x];
        if node.max <= q.0 {
            return true;
        }
        let [l, r] = node.child;
        if !self.walk(l, q, emit) || node.item[0] >= q.1 {
            return false;
        }
        if q.0 < node.item[1] && !emit(node.item) {
            return false;
        }
        self.walk(r, q, emit)
    }
}

trait Scan: Sized {
    fn resident(entries: &[Item]) -> Self;
    fn scan(&self, q: Query, emit: impl FnMut(Item) -> bool);
}
impl Scan for Arena {
    fn resident(entries: &[Item]) -> Self {
        let mut t = Self::new(entries.len());
        for &item in entries {
            assert_eq!(t.put(item), 0);
        }
        t
    }
    fn scan(&self, q: Query, mut emit: impl FnMut(Item) -> bool) {
        self.walk(self.root, q, &mut emit);
    }
}
impl Scan for Vec<Item> {
    fn resident(entries: &[Item]) -> Self {
        let mut v = entries.to_vec();
        v.sort_unstable_by_key(|&x| key(x));
        v
    }
    fn scan(&self, (a, b): Query, mut emit: impl FnMut(Item) -> bool) {
        for &x in self {
            if x[0] >= b || (x[1] > a && !emit(x)) {
                break;
            }
        }
    }
}
type Map = BTreeMap<Key, u64>;
impl Scan for Map {
    fn resident(entries: &[Item]) -> Self {
        entries.iter().map(|&x| (key(x), x[1])).collect()
    }
    fn scan(&self, (a, b): Query, mut emit: impl FnMut(Item) -> bool) {
        for (&(l, id), &h) in self.range(..(b, 0)) {
            if a < h && !emit([l, h, id]) {
                break;
            }
        }
    }
}

fn first_result(sink: &mut Sink, s: u16, item: Item) {
    sink.take(s.into());
    for v in item {
        sink.take(v);
    }
}
fn collection(sink: &mut Sink, s: u16, k: u64, bytes: &[u8]) {
    sink.take(s.into());
    sink.take(k);
    for v in bytes[..24 * k as usize].as_chunks::<8>().0 {
        sink.take(u64::from_le_bytes(*v));
    }
}
fn inputs(i: &Input, shape: usize, all: bool) -> (Vec<Item>, Vec<Query>) {
    let n = i.n as u64;
    let entries: Vec<_> = i
        .indices
        .iter()
        .map(|&j| {
            let x = j as u64;
            let (lo, hi) = match shape {
                0 => (4 * x, 4 * x + 2),
                1 => (x, 2 * n - x),
                2 => (x % 16, 32 + x % 13),
                _ => {
                    let base = 64 * (x / 8);
                    (base + x % 4, base + 5 + x % 8)
                }
            };
            [lo, hi, i.keys[j]]
        })
        .collect();
    let count = if all { i.n.min(16) } else { i.n };
    let mut probes: Vec<_> = entries
        .iter()
        .take(count)
        .enumerate()
        .map(|(j, &[l, h, _])| {
            let point = if j % 4 == 3 { h } else { l };
            (point, point + 1)
        })
        .collect();
    probes.push((0, u64::MAX));
    probes.push((u64::MAX - 1, u64::MAX));
    (entries, probes)
}

fn queries<S: Scan, const SHAPE: usize, const ALL: bool>(
    i: &Input,
    side: Side,
    reps: usize,
    trace: bool,
) -> Outcome {
    let (entries, probes) = inputs(i, SHAPE, ALL);
    let mut output = vec![0; 24 * i.n];
    if side == Side::Trame {
        let mut bytes = vec![0; 64 * i.n];
        let (c, r) = populate(&mut bytes, &entries);
        let mut regions = [
            Region::input(&bytes, 8).unwrap(),
            Region::owned(&mut output, 8)
                .unwrap()
                .restrict(0..0, 0..24 * i.n)
                .unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let out = m.base(1).unwrap();
        let mut result = batch(reps, trace, |sink| {
            for &(a, b) in &probes {
                if ALL {
                    let (s, k) =
                        interval_tree::v_collect(&mut m, p, c, c, r, a, b, out, c).unwrap();
                    collection(sink, s, k, m.bytes(1).unwrap());
                } else {
                    let (s, l, h, id) =
                        interval_tree::v_first_overlap(&mut m, p, c, c, r, a, b).unwrap();
                    first_result(sink, s, [l, h, id]);
                }
            }
        });
        result.ticks = m.ticks();
        result
    } else {
        let index = S::resident(&entries);
        batch(reps, trace, |sink| {
            for &q in &probes {
                if ALL {
                    // Capacity n suffices for every query. A single pass is safe here.
                    let mut k = 0;
                    index.scan(q, |item| {
                        for (j, v) in item.into_iter().enumerate() {
                            let start = 24 * k + 8 * j;
                            output[start..start + 8].copy_from_slice(&v.to_le_bytes());
                        }
                        k += 1;
                        true
                    });
                    collection(sink, 0, k as u64, &output);
                } else {
                    let mut first = None;
                    index.scan(q, |item| {
                        first = Some(item);
                        false
                    });
                    first_result(sink, first.is_none() as u16, first.unwrap_or_default());
                }
            }
        })
    }
}

fn populate(bytes: &mut [u8], entries: &[Item]) -> (u64, u64) {
    let mut regions = [Region::owned(bytes, 8).unwrap()];
    let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
    let p = m.base(0).unwrap();
    let (mut n, mut root) = (0, 0);
    for &[lo, hi, id] in entries {
        let (s, k, r, f, h) =
            interval_tree::v_put(&mut m, p, entries.len() as u64, n, root, lo, hi, id).unwrap();
        assert_eq!((s, f, h), (0, 1, 0));
        n = k;
        root = r;
    }
    assert_eq!(n, entries.len() as u64);
    (n, root)
}

#[derive(Clone, Copy)]
enum Change {
    Put(Item),
    Remove(Key),
}
fn changes(i: &Input) -> Vec<Change> {
    let (entries, _) = inputs(i, 3, false);
    let mut v = Vec::with_capacity(i.n * 6);
    v.extend(entries.iter().copied().map(Change::Put));
    for &[l, h, id] in &entries {
        v.push(Change::Put([l, h + 20, id]));
    }
    for &j in &i.indices {
        let item = entries[j];
        v.push(Change::Remove(key(item)));
        v.push(Change::Remove(key(item)));
        v.push(Change::Put(item));
    }
    v.extend(entries.iter().rev().map(|&x| Change::Remove(key(x))));
    v
}

fn churn(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let ops = changes(i);
    let cap = i.n as u64;
    if side == Side::Trame {
        let mut bytes = vec![0; 64 * i.n];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let mut result = batch(reps, trace, |sink| {
            let (mut n, mut r) = (0, 0);
            for &op in &ops {
                match op {
                    Change::Put([l, h, id]) => {
                        let (s, k, t, flag, old) =
                            interval_tree::v_put(&mut m, p, cap, n, r, l, h, id).unwrap();
                        (n, r) = (k, t);
                        for x in [s.into(), n, r, flag, old] {
                            sink.take(x);
                        }
                    }
                    Change::Remove((l, id)) => {
                        let (s, k, t, old) =
                            interval_tree::v_remove(&mut m, p, cap, n, r, l, id).unwrap();
                        (n, r) = (k, t);
                        for x in [s.into(), n, r, old] {
                            sink.take(x);
                        }
                    }
                }
            }
            assert_eq!((n, r), (0, 0));
        });
        result.ticks = m.ticks();
        result
    } else {
        let mut t = Arena::new(i.n);
        batch(reps, trace, |sink| {
            for &op in &ops {
                match op {
                    Change::Put(item) => {
                        let old = t.put(item);
                        for x in [
                            0,
                            t.v.len() as u64 - 1,
                            t.root as u64,
                            (old == 0) as u64,
                            old,
                        ] {
                            sink.take(x);
                        }
                    }
                    Change::Remove(k) => {
                        let old = t.remove(k);
                        for x in [(old == 0) as u64, t.v.len() as u64 - 1, t.root as u64, old] {
                            sink.take(x);
                        }
                    }
                }
            }
            assert_eq!((t.v.len(), t.root), (1, 0));
        })
    }
}

pub fn cases() -> Vec<Case> {
    let mut list = Vec::new();
    macro_rules! group {
        ($shape:literal,$name:literal,$all:literal,$verb:literal) => {{
            let workload = concat!($name, " / ", $verb);
            macro_rules! row {
                ($ty:ty,$label:literal) => {
                    list.push(Case {
                        structure: "interval_tree",
                        rust: concat!($label, " / ", $name, " / ", $verb),
                        workload,
                        sizes: [32, 512],
                        ops: |n| if $all { n.min(16) + 2 } else { n + 2 },
                        run: queries::<$ty, $shape, $all>,
                    });
                };
            }
            row!(Arena, "arena AVL");
            row!(Vec<Item>, "sorted Vec scan");
            row!(Map, "simple BTreeMap scan");
        }};
    }
    group!(0, "disjoint", false, "first");
    group!(0, "disjoint", true, "collect");
    group!(1, "nested", false, "first");
    group!(1, "nested", true, "collect");
    group!(2, "high overlap", false, "first");
    group!(2, "high overlap", true, "collect");
    group!(3, "clusters", false, "first");
    group!(3, "clusters", true, "collect");
    list.push(Case {
        structure: "interval_tree",
        rust: "arena AVL / churn",
        workload: "insert, replace, erase twice, reuse and drain",
        sizes: [32, 512],
        ops: |n| 6 * n,
        run: churn,
    });
    list
}

#[cfg(test)]
#[test]
fn traversal_profile() {
    use trame_native_bootstrap::Observed;
    // One trace per operation bounds peak scratch, even on the large churn case.
    for n in [32, 512] {
        let input = Input::new(n);
        for shape in 0..=4 {
            for all in [false, true] {
                if shape == 4 && all {
                    continue;
                }
                let (entries, probes) = inputs(&input, shape, all);
                let mut bytes = vec![0; 64 * n];
                let mut out = vec![0; 24 * n];
                let (c, mut r) = if shape == 4 {
                    (n as u64, 0)
                } else {
                    populate(&mut bytes, &entries)
                };
                let mut regions = [
                    Region::owned(&mut bytes, 8).unwrap(),
                    Region::owned(&mut out, 8).unwrap(),
                ];
                let (mut visits, mut loads, mut stores, mut ticks) = (0, 0, 0, 0);
                let mut last = vec![0; n];
                let mut hits = 0;
                let mut len = 0;
                let ops = if shape == 4 { changes(&input) } else { vec![] };
                let calls = if shape == 4 { ops.len() } else { probes.len() };
                for i in 0..calls {
                    let mut m = Machine::<true>::new(&mut regions, 500_000).unwrap();
                    let p = m.base(0).unwrap();
                    let q = m.base(1).unwrap();
                    if shape == 4 {
                        match ops[i] {
                            Change::Put([l, h, id]) => {
                                let (s, k, t, _, _) =
                                    interval_tree::v_put(&mut m, p, c, len, r, l, h, id).unwrap();
                                (len, r) = (k, t);
                                hits += u64::from(s == 0);
                            }
                            Change::Remove((l, id)) => {
                                let (s, k, t, _) =
                                    interval_tree::v_remove(&mut m, p, c, len, r, l, id).unwrap();
                                (len, r) = (k, t);
                                hits += u64::from(s == 0);
                            }
                        }
                    } else {
                        let (a, b) = probes[i];
                        if all {
                            let (s, k) =
                                interval_tree::v_collect(&mut m, p, c, c, r, a, b, q, c).unwrap();
                            assert_eq!(s, 0);
                            hits += k;
                        } else {
                            let (s, _, _, _) =
                                interval_tree::v_first_overlap(&mut m, p, c, c, r, a, b).unwrap();
                            hits += u64::from(s == 0);
                        }
                    }
                    ticks += m.ticks();
                    for site in m.trace() {
                        if let Observed::Load(0, pos, 8, _) | Observed::Store(0, pos, 8, _) =
                            site.observed
                        {
                            let stamp = &mut last[pos as usize / 64];
                            if *stamp != i + 1 {
                                visits += 1;
                                *stamp = i + 1;
                            }
                            if pos % 64 == 56 {
                                if matches!(site.observed, Observed::Load(..)) {
                                    loads += 1;
                                } else {
                                    stores += 1;
                                }
                            }
                        }
                    }
                }
                if shape == 4 {
                    assert_eq!((len, r), (0, 0));
                }
                println!(
                    "PROFILE {n} {shape} {all} {calls} {hits} {visits} {loads} {stores} {ticks}"
                );
            }
        }
    }
}
