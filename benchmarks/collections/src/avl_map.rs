use crate::measure::{Case, Input, Outcome, Side, batch};
use std::collections::BTreeMap;
use trame_native_bootstrap::{Machine, Region, avl};
pub fn cases() -> Vec<Case> {
    vec![
        Case {
            structure: "avl",
            rust: "BTreeMap<u64,u64>",
            workload: "insert, replace, lookup, remove",
            sizes: [32, 512],
            ops: |n| 4 * n,
            run: map::<false>,
        },
        Case {
            structure: "avl",
            rust: "indexed AVL Vec<Node>",
            workload: "insert, replace, lookup, remove",
            sizes: [32, 512],
            ops: |n| 4 * n,
            run: map::<true>,
        },
        Case {
            structure: "avl",
            rust: "resident indexed AVL",
            workload: "resident lower bound, rank and select",
            sizes: [32, 512],
            ops: |n| 3 * n,
            run: order,
        },
    ]
}
fn map<const MATCHED: bool>(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let c = i.n as u64;
    let entries: Vec<_> = i
        .keys
        .iter()
        .copied()
        .zip(i.values.iter().copied())
        .collect();
    if side == Side::Trame {
        let mut bytes = vec![0; 7 * 8 * i.n];
        let mut r = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let mut out = batch(reps, trace, |sink| {
            let (mut n, mut root) = (0, 0);
            for replace in [false, true] {
                for &(k, v) in &entries {
                    let (status, len, top, old) =
                        avl::v_put(&mut m, p, c, n, root, k, if replace { !v } else { v }).unwrap();
                    assert_eq!(status, 0);
                    n = len;
                    root = top;
                    sink.take(old);
                }
            }
            for &j in &i.indices {
                let (s, k, v) = avl::v_get(&mut m, p, c, n, root, i.keys[j]).unwrap();
                assert_eq!(s, 0);
                sink.take(k);
                sink.take(v)
            }
            for &j in i.indices.iter().rev() {
                let (s, len, top, old) = avl::v_remove(&mut m, p, c, n, root, i.keys[j]).unwrap();
                assert_eq!(s, 0);
                n = len;
                root = top;
                sink.take(old)
            }
            assert_eq!((n, root), (0, 0));
        });
        out.ticks = m.ticks();
        out
    } else if MATCHED {
        let mut a = Tree::new(i.n);
        batch(reps, trace, |sink| {
            for replace in [false, true] {
                for &(k, v) in &entries {
                    sink.take(a.put(k, if replace { !v } else { v }).unwrap_or(0))
                }
            }
            for &j in &i.indices {
                let idx = a.find(i.keys[j]).unwrap();
                sink.take(a.nodes[idx].key);
                sink.take(a.nodes[idx].value)
            }
            for &j in i.indices.iter().rev() {
                sink.take(a.remove(i.keys[j]).unwrap())
            }
            assert_eq!(a.root, 0);
        })
    } else {
        let mut a = BTreeMap::new();
        batch(reps, trace, |sink| {
            for replace in [false, true] {
                for &(k, v) in &entries {
                    sink.take(a.insert(k, if replace { !v } else { v }).unwrap_or(0))
                }
            }
            for &j in &i.indices {
                let (&k, &v) = a.get_key_value(&i.keys[j]).unwrap();
                sink.take(k);
                sink.take(v)
            }
            for &j in i.indices.iter().rev() {
                sink.take(a.remove(&i.keys[j]).unwrap())
            }
            assert!(a.is_empty());
        })
    }
}
fn order(i: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let c = i.n as u64;
    let probes: Vec<_> = i
        .indices
        .iter()
        .map(|&j| {
            (
                if j % 2 == 0 {
                    i.keys[j]
                } else {
                    i.keys[j].saturating_sub(1)
                },
                j as u64,
            )
        })
        .collect();
    if side == Side::Trame {
        let mut bytes = vec![0; 7 * 8 * i.n];
        let mut r = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let (mut n, mut root) = (0, 0);
        for (&k, &v) in i.keys.iter().zip(&i.values) {
            let (status, len, top, _) = avl::v_put(&mut m, p, c, n, root, k, v).unwrap();
            assert_eq!(status, 0);
            n = len;
            root = top;
        }
        let start = m.ticks();
        let mut out = batch(reps, trace, |sink| {
            for &(x, j) in &probes {
                let (s, k, v) = avl::v_lower_bound(&mut m, p, c, n, root, x).unwrap();
                assert_eq!(s, 0);
                sink.take(k);
                sink.take(v);
                let (s, r) = avl::v_rank(&mut m, p, c, n, root, x).unwrap();
                assert_eq!(s, 0);
                sink.take(r);
                let (s, k, v) = avl::v_select(&mut m, p, c, n, root, j).unwrap();
                assert_eq!(s, 0);
                sink.take(k);
                sink.take(v);
            }
        });
        out.ticks = m.ticks() - start;
        out
    } else {
        let mut a = Tree::new(i.n);
        for (&k, &v) in i.keys.iter().zip(&i.values) {
            a.put(k, v);
        }
        batch(reps, trace, |sink| {
            for &(x, j) in &probes {
                let (k, v) = a.lower(x).unwrap();
                sink.take(k);
                sink.take(v);
                sink.take(a.rank(x) as u64);
                let (k, v) = a.select(j as usize).unwrap();
                sink.take(k);
                sink.take(v);
            }
        })
    }
}

/// Index zero is a read-only empty node. Child zero is the left child.
#[derive(Clone, Copy, Default)]
struct Node {
    key: u64,
    value: u64,
    child: [usize; 2],
    parent: usize,
    height: usize,
    size: usize,
}
struct Tree {
    nodes: Vec<Node>,
    root: usize,
}
impl Tree {
    fn new(cap: usize) -> Self {
        let mut nodes = Vec::with_capacity(cap + 1);
        nodes.push(Node::default());
        Self { nodes, root: 0 }
    }
    fn place(&mut self, parent: usize, old: usize, new: usize) {
        if parent == 0 {
            self.root = new
        } else {
            let d = usize::from(self.nodes[parent].child[1] == old);
            self.nodes[parent].child[d] = new;
        }
        if new != 0 {
            self.nodes[new].parent = parent
        }
    }
    fn update(&mut self, u: usize) {
        let [l, r] = self.nodes[u].child;
        self.nodes[u].height = 1 + self.nodes[l].height.max(self.nodes[r].height);
        self.nodes[u].size = 1 + self.nodes[l].size + self.nodes[r].size;
    }
    fn rotate(&mut self, u: usize, d: usize) -> usize {
        let v = self.nodes[u].child[d];
        let inner = self.nodes[v].child[1 - d];
        self.place(self.nodes[u].parent, u, v);
        self.nodes[u].child[d] = inner;
        if inner != 0 {
            self.nodes[inner].parent = u
        }
        self.nodes[v].child[1 - d] = u;
        self.nodes[u].parent = v;
        self.update(u);
        self.update(v);
        v
    }
    fn balance(&mut self, mut u: usize) {
        while u != 0 {
            self.update(u);
            let [l, r] = self.nodes[u].child;
            let (hl, hr) = (self.nodes[l].height, self.nodes[r].height);
            if hl.abs_diff(hr) > 1 {
                let d = usize::from(hr > hl);
                let v = self.nodes[u].child[d];
                let sub = self.nodes[v].child;
                if self.nodes[sub[d]].height < self.nodes[sub[1 - d]].height {
                    self.rotate(v, 1 - d);
                }
                u = self.rotate(u, d);
            }
            u = self.nodes[u].parent;
        }
    }
    fn put(&mut self, key: u64, value: u64) -> Option<u64> {
        let mut at = self.root;
        let mut parent = 0;
        while at != 0 {
            if key == self.nodes[at].key {
                return Some(std::mem::replace(&mut self.nodes[at].value, value));
            }
            parent = at;
            at = self.nodes[at].child[usize::from(key > self.nodes[at].key)];
        }
        let new = self.nodes.len();
        self.nodes.push(Node {
            key,
            value,
            child: [0, 0],
            parent,
            height: 1,
            size: 1,
        });
        if parent == 0 {
            self.root = new
        } else {
            let d = usize::from(key > self.nodes[parent].key);
            self.nodes[parent].child[d] = new;
        }
        self.balance(parent);
        None
    }
    fn remove(&mut self, key: u64) -> Option<u64> {
        let mut u = self.find(key)?;
        let old = self.nodes[u].value;
        let [left, right] = self.nodes[u].child;
        if left != 0 && right != 0 {
            let mut v = right;
            while self.nodes[v].child[0] != 0 {
                v = self.nodes[v].child[0]
            }
            self.nodes[u].key = self.nodes[v].key;
            self.nodes[u].value = self.nodes[v].value;
            u = v;
        }
        let mut parent = self.nodes[u].parent;
        let [l, r] = self.nodes[u].child;
        self.place(parent, u, l.max(r));
        self.nodes.swap_remove(u);
        let last = self.nodes.len();
        if u != last {
            self.place(self.nodes[u].parent, last, u);
            for child in self.nodes[u].child {
                if child != 0 {
                    self.nodes[child].parent = u
                }
            }
            if parent == last {
                parent = u
            }
        }
        self.balance(parent);
        Some(old)
    }
    fn find(&self, key: u64) -> Option<usize> {
        let mut x = self.root;
        while x != 0 {
            let n = &self.nodes[x];
            if n.key == key {
                return Some(x);
            }
            x = n.child[usize::from(n.key < key)];
        }
        None
    }
    fn lower(&self, key: u64) -> Option<(u64, u64)> {
        let mut x = self.root;
        let mut best = None;
        while x != 0 {
            let n = &self.nodes[x];
            if n.key >= key {
                best = Some((n.key, n.value));
                if n.key == key {
                    break;
                }
            }
            x = n.child[usize::from(n.key < key)];
        }
        best
    }
    fn rank(&self, key: u64) -> usize {
        let mut x = self.root;
        let mut r = 0;
        while x != 0 {
            let n = &self.nodes[x];
            if n.key == key {
                return r + self.nodes[n.child[0]].size;
            }
            if n.key < key {
                r += 1 + self.nodes[n.child[0]].size
            }
            x = n.child[usize::from(n.key < key)];
        }
        r
    }
    fn select(&self, mut j: usize) -> Option<(u64, u64)> {
        let mut x = self.root;
        while x != 0 {
            let n = &self.nodes[x];
            let left = self.nodes[n.child[0]].size;
            if j == left {
                return Some((n.key, n.value));
            }
            if j < left {
                x = n.child[0]
            } else {
                x = n.child[1];
                j -= left + 1
            }
        }
        None
    }
}
