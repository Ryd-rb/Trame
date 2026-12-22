use std::collections::{BTreeMap, BTreeSet};
use trame_native_bootstrap::{Machine, Region, bplus};
const MAX: u64 = u64::MAX;
const POISON: u8 = 0xa7;

fn word(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i * 8..][..8].try_into().unwrap())
}
fn at(x: u64) -> usize {
    4 + 64 * (x as usize - 1)
}
fn page(b: &[u8], x: u64, i: usize) -> u64 {
    word(b, at(x) + i)
}

// Walk from the root, never by sibling links, to reconstruct the expected chain.
#[derive(Default)]
struct Audit {
    seen: BTreeSet<u64>,
    leaves: Vec<u64>,
    depth: Option<usize>,
    items: Vec<(u64, u64)>,
}
impl Audit {
    fn visit(&mut self, b: &[u8], x: u64, parent: u64, depth: usize) -> u64 {
        assert!(x > 0 && x <= (b.len() as u64 - 32) / 512 && self.seen.insert(x));
        let f = |i| page(b, x, i);
        assert_eq!(f(2), parent);
        let count = f(1) as usize;
        assert!((1..=15).contains(&count));
        if f(0) == 1 {
            assert!(parent == 0 || count >= 8);
            assert_eq!(*self.depth.get_or_insert(depth), depth);
            self.leaves.push(x);
            for j in 0..count {
                self.items.push((f(4 + j), f(19 + j)));
            }
            return f(4);
        }
        assert_eq!(f(0), 2);
        assert!(parent == 0 || count >= 7);
        let min = self.visit(b, f(19), x, depth + 1);
        for j in 0..count {
            assert_eq!(self.visit(b, f(20 + j), x, depth + 1), f(4 + j));
        }
        min
    }
}
fn audit(b: &[u8], model: &BTreeMap<u64, u64>) -> usize {
    let c = (b.len() - 32) / 512;
    let mut check = Audit::default();
    let root = word(b, 0);
    assert_eq!(root == 0, model.is_empty());
    assert_eq!(word(b, 3), model.len() as u64);
    if root != 0 {
        check.visit(b, root, 0, 1);
    }
    assert_eq!(check.seen.len(), word(b, 2) as usize);
    assert!(
        check
            .items
            .iter()
            .copied()
            .eq(model.iter().map(|(&k, &v)| (k, v)))
    );
    for (j, &leaf) in check.leaves.iter().enumerate() {
        assert_eq!(page(b, leaf, 3), *check.leaves.get(j + 1).unwrap_or(&0));
    }
    let mut free = word(b, 1);
    while free != 0 {
        assert!(free <= c as u64 && check.seen.insert(free));
        assert_eq!(page(b, free, 0), 0);
        free = page(b, free, 3);
    }
    assert_eq!(check.seen.len(), c);
    check.depth.unwrap_or(0)
}

// Predict exhaustion independently on descent, resetting the consecutive
// full suffix at each non-full page. No guest parent traversal is reused.
fn fits(b: &[u8], key: u64, c: u64) -> bool {
    let (mut cost, mut x) = (1, word(b, 0));
    while x != 0 {
        let n = page(b, x, 1) as usize;
        cost = if n == 15 { cost + 1 } else { 0 };
        if page(b, x, 0) == 1 {
            break;
        }
        let j = (0..n).take_while(|i| key >= page(b, x, 4 + i)).count();
        x = page(b, x, 19 + j);
    }
    cost <= c - word(b, 2)
}
#[derive(Clone, Copy, Debug)]
enum Op {
    Put(u64, u64),
    Remove(u64),
    Get(u64),
    Lower(u64),
    Scan(u64, u64, usize),
}
use Op::*;

#[derive(Clone)]
struct State {
    b: Vec<u8>,
    model: BTreeMap<u64, u64>,
    height: usize,
}
impl State {
    fn new(c: u64) -> Self {
        let mut b = vec![POISON; 32 + c as usize * 512];
        {
            let mut r = [Region::owned(&mut b, 8)
                .unwrap()
                .restrict(0..0, 0..32 + 512 * c as usize)
                .unwrap()];
            let mut m = Machine::<false>::new(&mut r, 200_000).unwrap();
            let p = m.base(0).unwrap();
            assert_eq!(bplus::v_init(&mut m, p, c).unwrap(), (0,));
        }
        let s = Self {
            b,
            model: BTreeMap::new(),
            height: 0,
        };
        audit(&s.b, &s.model);
        s
    }
    fn scan(&self, lo: u64, hi: u64, cap: usize) {
        let expected: Vec<_> = if lo <= hi {
            self.model.range(lo..=hi).map(|(&k, &v)| (k, v)).collect()
        } else {
            vec![]
        };
        let status = if lo > hi {
            1
        } else if expected.len() > cap {
            2
        } else {
            0
        };
        let n = if status == 0 { expected.len() } else { 0 };
        let mut a = vec![POISON; 8 * (cap + 2)];
        let mut b = a.clone();
        let limit = 8..8 + 8 * n;
        {
            let mut r = [
                Region::input(&self.b, 8).unwrap(),
                Region::owned(&mut a, 8)
                    .unwrap()
                    .restrict(0..0, limit.clone())
                    .unwrap(),
                Region::owned(&mut b, 8)
                    .unwrap()
                    .restrict(0..0, limit)
                    .unwrap(),
            ];
            let mut m = Machine::<false>::new(&mut r, 1_000_000).unwrap();
            let p = m.base(0).unwrap();
            let keys = m.off(m.base(1).unwrap(), 8).unwrap();
            let vals = m.off(m.base(2).unwrap(), 8).unwrap();
            let c = ((self.b.len() - 32) / 512) as u64;
            assert_eq!(
                bplus::v_range(&mut m, p, c, lo, hi, keys, vals, cap as u64).unwrap(),
                (status, n as u64)
            );
        }
        for (i, &kv) in expected.iter().take(n).enumerate() {
            assert_eq!((word(&a, i + 1), word(&b, i + 1)), kv);
        }
        for out in [&a, &b] {
            assert!(
                out[..8]
                    .iter()
                    .chain(&out[8 * (1 + n)..])
                    .all(|&x| x == POISON)
            );
        }
    }
    fn step(&mut self, op: Op) {
        let snapshot = self.b.clone();
        let c = ((self.b.len() - 32) / 512) as u64;
        if let Scan(l, h, n) = op {
            self.scan(l, h, n);
        } else {
            let mut r = [Region::owned(&mut self.b, 8).unwrap()];
            let mut m = Machine::<false>::new(&mut r, 200_000).unwrap();
            let p = m.base(0).unwrap();
            let changed = match op {
                Put(k, v) => {
                    let expected = if let Some(old) = self.model.get_mut(&k) {
                        (0, 0, std::mem::replace(old, v))
                    } else if fits(&snapshot, k, c) {
                        self.model.insert(k, v);
                        (0, 1, 0)
                    } else {
                        (2, 0, 0)
                    };
                    assert_eq!(
                        bplus::v_put(&mut m, p, c, k, v).unwrap(),
                        expected,
                        "{op:?}"
                    );
                    expected.0 == 0
                }
                Remove(k) => {
                    let expected = self.model.remove(&k).map_or((1, 0), |v| (0, v));
                    assert_eq!(bplus::v_remove(&mut m, p, c, k).unwrap(), expected);
                    expected.0 == 0
                }
                Get(k) => {
                    assert_eq!(
                        bplus::v_get(&mut m, p, c, k).unwrap(),
                        self.model.get(&k).map_or((1, 0), |&v| (0, v))
                    );
                    false
                }
                Lower(k) => {
                    assert_eq!(
                        bplus::v_lower_bound(&mut m, p, c, k).unwrap(),
                        self.model
                            .range(k..)
                            .next()
                            .map_or((1, 0, 0), |(&k, &v)| (0, k, v))
                    );
                    false
                }
                Scan(..) => unreachable!(),
            };
            if !changed {
                assert_eq!(self.b, snapshot, "{op:?}");
            }
        }
        self.height = audit(&self.b, &self.model);
        self.scan(0, MAX, self.model.len());
    }
    fn put_all(&mut self, keys: impl Iterator<Item = u64>) {
        for k in keys {
            self.step(Put(k, !k));
        }
    }
}
#[test]
fn short_histories() {
    fn visit(s: &State, n: usize) {
        if n == 0 {
            return;
        }
        for op in [
            Put(0, 0),
            Put(0, MAX),
            Put(MAX, 0),
            Remove(0),
            Remove(MAX),
            Get(0),
            Lower(1),
            Scan(0, MAX, 1),
        ] {
            let mut branch = s.clone();
            branch.step(op);
            visit(&branch, n - 1)
        }
    }
    for c in [0, 1] {
        visit(&State::new(c), 4)
    }
}
#[test]
fn exact_split_budget_and_duplicates() {
    for (n, c, need) in [(15, 2, 2), (135, 19, 3)] {
        let mut s = State::new(c);
        s.put_all(0..n);
        assert_eq!(s.model.len() as u64, n);
        assert_eq!(c - word(&s.b, 2), need - 1);
        s.step(Put(n, 0));
        assert!(!s.model.contains_key(&n));
        s.step(Put(n - 1, MAX));
        let mut t = State::new(c + 1);
        t.put_all(0..=n);
        assert_eq!(word(&t.b, 2), c + 1);
        assert_eq!(t.model.len() as u64, n + 1);
        t.step(Put(n, 0));
        t.step(Put(n, MAX));
        t.step(Remove(MAX));
    }
    let mut s = State::new(1);
    s.put_all(0..15);
    s.step(Put(3, 0));
    s.step(Put(MAX, MAX));
    assert_eq!(s.model[&3], 0);
    assert!(!s.model.contains_key(&MAX));
}
#[test]
fn directions_and_ranges() {
    for (extra, del) in [(Some(32), 0), (Some(1), 16), (None, 0), (None, 16)] {
        let mut s = State::new(3);
        s.put_all((0..32).step_by(2));
        if let Some(k) = extra {
            s.step(Put(k, 0));
        }
        s.step(Remove(del));
        assert_eq!(s.height, if extra.is_some() { 2 } else { 1 });
        if extra.is_some() {
            assert_eq!((page(&s.b, 1, 1), page(&s.b, 2, 1)), (8, 8));
        }
        s.step(Put(MAX, MAX));
        for op in [
            Get(MAX),
            Get(del),
            Lower(15),
            Lower(MAX),
            Scan(1, 0, 4),
            Scan(MAX, MAX, 1),
            Scan(MAX, MAX, 0),
            Scan(99, 100, 0),
            Scan(2, 14, 6),
            Scan(2, 14, 7),
            Scan(2, 14, 9),
        ] {
            s.step(op);
        }
    }
    let mut s = State::new(4);
    s.put_all(0..17);
    s.step(Remove(8));
    assert_eq!(page(&s.b, word(&s.b, 0), 4), 9);
    s.step(Lower(8));
    s.step(Scan(8, 10, 2));
}
#[test]
fn multi_level_reuse() {
    let mut s = State::new(180);
    for reverse in [false, true] {
        let n = if reverse { 294 } else { 1136 };
        let key = |i| if reverse { n - i - 1 } else { i };
        s.put_all((0..n).map(key));
        assert_eq!(s.model.len(), n as usize);
        assert!(s.height >= if reverse { 3 } else { 4 });
        for i in 0..n {
            s.step(Remove(key(i)));
        }
        assert_eq!((s.height, word(&s.b, 2)), (0, 0));
    }
}
#[test]
fn randomized() {
    for c in [1, 5, 37, 60] {
        let mut s = State::new(c);
        let mut x = 0x94d049bb133111ebu64 ^ c;
        for i in 0..1400 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let k = match i % 67 {
                0 => 0,
                1 => MAX,
                _ => x % 347,
            };
            s.step(match (x >> 32) % 10 {
                0 => Get(k),
                1 => Lower(k),
                2 | 3 => Remove(k),
                4 => Scan(k, (x >> 17) % 348, ((x >> 26) % 32) as usize),
                _ => Put(k, !x),
            });
        }
    }
}
