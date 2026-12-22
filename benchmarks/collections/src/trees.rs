use crate::measure::{Case, Input, Outcome, Side, batch};
use std::collections::BTreeMap;
use trame_native_bootstrap::{Machine, Region, fenwick, segment_tree, treap};

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            structure: "fenwick",
            rust: "Fenwick Vec<u64>",
            workload: "reset, shuffled point add, range sum",
            sizes: [32, 512],
            ops: |n| 1 + 2 * n,
            run: range::<false>,
        },
        Case {
            structure: "segment_tree",
            rust: "iterative segment tree Vec<u64>",
            workload: "reset, point assignment, range sum",
            sizes: [32, 512],
            ops: |n| 1 + 2 * n,
            run: range::<true>,
        },
        Case {
            structure: "treap",
            rust: "indexed treap Vec<Node>",
            workload: "insert with priority, get, remove",
            sizes: [32, 512],
            ops: |n| 3 * n,
            run: search::<false>,
        },
        Case {
            structure: "treap",
            rust: "BTreeMap<u64,u64>",
            workload: "insert, get, remove",
            sizes: [32, 512],
            ops: |n| 3 * n,
            run: search::<true>,
        },
    ]
}
fn range<const SEG: bool>(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let n = i.n;
    let c = n as u64;
    let words = if SEG { 2 * n } else { n };
    let queries: Vec<_> = i
        .indices
        .iter()
        .enumerate()
        .map(|(a, &b)| (a.min(b), 1 + a.max(b)))
        .collect();
    if side == Side::Trame {
        let mut bytes = vec![0; words * 8];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let mut out = batch(reps, trace, |sink| {
            let (s, _) = if SEG {
                segment_tree::v_clear(&mut m, p, c)
            } else {
                fenwick::v_clear(&mut m, p, c)
            }
            .unwrap();
            assert_eq!(s, 0);
            for (&j, &x) in i.indices.iter().zip(&i.values) {
                let (s, prev) = if SEG {
                    segment_tree::v_set(&mut m, p, c, j as u64, x)
                } else {
                    fenwick::v_add(&mut m, p, c, j as u64, x)
                }
                .unwrap();
                assert_eq!(s, 0);
                if SEG {
                    sink.take(prev)
                }
            }
            for &(a, b) in &queries {
                let (s, total) = if SEG {
                    segment_tree::v_range(&mut m, p, c, a as u64, b as u64)
                } else {
                    fenwick::v_range(&mut m, p, c, a as u64, b as u64)
                }
                .unwrap();
                assert_eq!(s, 0);
                sink.take(total);
            }
        });
        out.ticks = m.ticks();
        out
    } else {
        let mut v = vec![0u64; words];
        batch(reps, trace, |sink| {
            if SEG {
                v[1..].fill(0)
            } else {
                v.fill(0)
            }
            for (&index, &x) in i.indices.iter().zip(&i.values) {
                if SEG {
                    let mut j = index + n;
                    sink.take(std::mem::replace(&mut v[j], x));
                    while j > 1 {
                        j /= 2;
                        v[j] = v[2 * j].wrapping_add(v[2 * j + 1]);
                    }
                } else {
                    let mut j = index;
                    while j < n {
                        v[j] = v[j].wrapping_add(x);
                        j |= j + 1;
                    }
                }
            }
            for &(a, b) in &queries {
                if SEG {
                    let (mut l, mut r) = (n + a, n + b);
                    let mut sum = 0u64;
                    while l < r {
                        if l % 2 == 1 {
                            sum = sum.wrapping_add(v[l]);
                            l += 1
                        }
                        if r % 2 == 1 {
                            r -= 1;
                            sum = sum.wrapping_add(v[r])
                        }
                        l /= 2;
                        r /= 2;
                    }
                    sink.take(sum);
                } else {
                    let prefix = |mut k: usize| {
                        let mut total = 0u64;
                        while k > 0 {
                            total = total.wrapping_add(v[k - 1]);
                            k &= k - 1;
                        }
                        total
                    };
                    sink.take(prefix(b).wrapping_sub(prefix(a)));
                }
            }
        })
    }
}

// Matched safe Rust reference. Slot 0 is null. Removal uses swap_remove and
// repairs the moved node's parent/child links. No per-node allocation.
#[derive(Clone, Copy, Default)]
struct Node {
    key: u64,
    value: u64,
    child: [usize; 2],
    parent: usize,
    priority: u64,
}
struct Treap {
    slots: Vec<Node>,
    root: usize,
}
impl Treap {
    fn with_capacity(n: usize) -> Self {
        let mut slots = Vec::with_capacity(n + 1);
        slots.push(Node::default());
        Self { slots, root: 0 }
    }
    fn attach(&mut self, parent: usize, child: usize, dir: usize) {
        if parent == 0 {
            self.root = child
        } else {
            self.slots[parent].child[dir] = child
        }
        if child != 0 {
            self.slots[child].parent = parent
        }
    }
    fn side(&self, parent: usize, id: usize) -> usize {
        usize::from(self.slots[parent].child[1] == id)
    }
    fn rotate_up(&mut self, id: usize) {
        let parent = self.slots[id].parent;
        let grand = self.slots[parent].parent;
        let side = self.side(parent, id);
        let inner = self.slots[id].child[1 - side];
        self.attach(grand, id, self.side(grand, parent));
        self.attach(parent, inner, side);
        self.attach(id, parent, 1 - side);
    }
    fn put(&mut self, key: u64, value: u64, priority: u64) -> u64 {
        let (mut parent, mut dir, mut j) = (0, 0, self.root);
        while j != 0 {
            let slot = &mut self.slots[j];
            if slot.key == key {
                return std::mem::replace(&mut slot.value, value);
            }
            dir = usize::from(key > slot.key);
            parent = j;
            j = slot.child[dir];
        }
        let id = self.slots.len();
        self.slots.push(Node {
            key,
            value,
            priority,
            parent,
            child: [0, 0],
        });
        self.attach(parent, id, dir);
        while self.slots[id].parent != 0 && self.slots[self.slots[id].parent].priority > priority {
            self.rotate_up(id);
        }
        0
    }
    fn find(&self, key: u64) -> Option<usize> {
        let mut j = self.root;
        while j != 0 {
            let node = self.slots[j];
            if key == node.key {
                return Some(j);
            }
            j = node.child[usize::from(key > node.key)];
        }
        None
    }
    fn remove(&mut self, key: u64) -> Option<u64> {
        let id = self.find(key)?;
        loop {
            let [l, r] = self.slots[id].child;
            if l == 0 && r == 0 {
                break;
            }
            let best = if r == 0 || (l != 0 && self.slots[l].priority <= self.slots[r].priority) {
                l
            } else {
                r
            };
            self.rotate_up(best);
        }
        let parent = self.slots[id].parent;
        self.attach(parent, 0, self.side(parent, id));
        let old = self.slots.swap_remove(id);
        if id < self.slots.len() {
            let moved = self.slots[id];
            self.attach(moved.parent, id, self.side(moved.parent, self.slots.len()));
            for c in moved.child {
                if c != 0 {
                    self.slots[c].parent = id
                }
            }
        }
        Some(old.value)
    }
}
fn search<const BTREE: bool>(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    // One deterministic priority per inserted key, independent of key order.
    let items: Vec<_> = i
        .keys
        .iter()
        .zip(&i.values)
        .map(|(&k, &priority)| (k, k.rotate_left(9), priority))
        .collect();
    if side == Side::Trame {
        let mut bytes = vec![0; 48 * i.n];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let c = i.n as u64;
        let (mut n, mut root) = (0, 0);
        let mut out = batch(reps, trace, |sink| {
            for &(k, v, priority) in &items {
                let (s, len, r, old) = treap::v_put(&mut m, p, c, n, root, k, v, priority).unwrap();
                assert_eq!(s, 0);
                n = len;
                root = r;
                sink.take(old)
            }
            for &k in i.keys.iter().rev() {
                let (s, _, v) = treap::v_get(&mut m, p, c, n, root, k).unwrap();
                assert_eq!(s, 0);
                sink.take(v)
            }
            for &k in &i.keys {
                let (s, len, r, v) = treap::v_remove(&mut m, p, c, n, root, k).unwrap();
                assert_eq!(s, 0);
                n = len;
                root = r;
                sink.take(v)
            }
            assert_eq!((n, root), (0, 0));
        });
        out.ticks = m.ticks();
        out
    } else if BTREE {
        let mut map = BTreeMap::new();
        batch(reps, trace, |sink| {
            for &(k, v, _) in &items {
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
    } else {
        let mut map = Treap::with_capacity(i.n);
        batch(reps, trace, |sink| {
            for &(k, v, prio) in &items {
                sink.take(map.put(k, v, prio))
            }
            for &k in i.keys.iter().rev() {
                sink.take(map.slots[map.find(k).unwrap()].value)
            }
            for &k in &i.keys {
                sink.take(map.remove(k).unwrap())
            }
            assert_eq!((map.slots.len(), map.root), (1, 0));
        })
    }
}
