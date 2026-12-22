use crate::measure::{Case, Input, Outcome, Side, batch};
use std::collections::BTreeSet;
use trame_native_bootstrap::{Machine, Ptr, Region, red_black};

#[derive(Clone, Copy)]
enum Work {
    Resident,
    Sliding,
    Ascending,
    Shuffled,
}

pub fn cases() -> Vec<Case> {
    macro_rules! comparison {
        ($work:ident, $label:literal, $ops:expr, $name:literal,$dense:literal) => {
            Case {
                structure: "red_black",
                rust: $name,
                workload: $label,
                sizes: [32, 512],
                ops: $ops,
                run: |i, s, r, t| run::<$dense>(i, s, r, t, Work::$work),
            }
        };
    }
    vec![
        comparison!(
            Resident,
            "resident exact, gap and absent bounds",
            |n| 3 * n,
            "BTreeSet bounds",
            false
        ),
        comparison!(
            Resident,
            "resident exact, gap and absent bounds",
            |n| 3 * n,
            "dense RB bounds",
            true
        ),
        comparison!(
            Sliding,
            "alternating remove and insert",
            |n| 4 * n,
            "BTreeSet sliding",
            false
        ),
        comparison!(
            Sliding,
            "alternating remove and insert",
            |n| 4 * n,
            "dense RB sliding",
            true
        ),
        comparison!(
            Ascending,
            "monotone fill and drain",
            |n| 2 * n + 2,
            "BTreeSet increasing",
            false
        ),
        comparison!(
            Ascending,
            "monotone fill and drain",
            |n| 2 * n + 2,
            "dense RB increasing",
            true
        ),
        comparison!(
            Shuffled,
            "shuffled fill and drain",
            |n| 2 * n + 2,
            "BTreeSet shuffled",
            false
        ),
        comparison!(
            Shuffled,
            "shuffled fill and drain",
            |n| 2 * n + 2,
            "dense RB shuffled",
            true
        ),
    ]
}

trait Set {
    fn insert(&mut self, k: u64) -> bool;
    fn remove(&mut self, k: u64) -> bool;
    fn lower(&mut self, k: u64) -> Option<u64>;
    fn len(&self) -> usize;
    fn ticks(&self) -> u64 {
        0
    }
}
impl Set for BTreeSet<u64> {
    fn insert(&mut self, k: u64) -> bool {
        BTreeSet::insert(self, k)
    }
    fn remove(&mut self, k: u64) -> bool {
        BTreeSet::remove(self, &k)
    }
    fn lower(&mut self, k: u64) -> Option<u64> {
        self.range(k..).next().copied()
    }
    fn len(&self) -> usize {
        BTreeSet::len(self)
    }
}
struct Guest<'a, 'b> {
    m: Machine<'a, 'b, false>,
    p: Ptr,
    cap: u64,
    n: u64,
    root: u64,
}
impl Guest<'_, '_> {
    fn update(&mut self, (status, n, root, flag): (u16, u64, u64, u64), deleting: bool) -> bool {
        assert!(flag <= 1);
        assert_eq!(status, u16::from(deleting && flag == 0));
        self.n = n;
        self.root = root;
        flag == 1
    }
}
impl Set for Guest<'_, '_> {
    fn insert(&mut self, k: u64) -> bool {
        let out = red_black::v_insert(&mut self.m, self.p, self.cap, self.n, self.root, k).unwrap();
        self.update(out, false)
    }
    fn remove(&mut self, k: u64) -> bool {
        let out = red_black::v_remove(&mut self.m, self.p, self.cap, self.n, self.root, k).unwrap();
        self.update(out, true)
    }
    fn lower(&mut self, k: u64) -> Option<u64> {
        let (s, key) =
            red_black::v_lower_bound(&mut self.m, self.p, self.cap, self.n, self.root, k).unwrap();
        match (s, key) {
            (0, x) => Some(x),
            (1, 0) => None,
            _ => panic!("invalid bound"),
        }
    }
    fn len(&self) -> usize {
        assert_eq!(self.n == 0, self.root == 0);
        self.n as usize
    }
    fn ticks(&self) -> u64 {
        self.m.ticks()
    }
}

fn run<const D: bool>(i: &Input, side: Side, reps: usize, trace: bool, work: Work) -> Outcome {
    let keys: Vec<u64> = match work {
        Work::Ascending => (0..i.n).map(|j| 4 * j as u64 + 2).collect(),
        _ => i.indices.iter().map(|&j| 4 * j as u64 + 2).collect(),
    };
    let probes: Vec<_> = keys
        .iter()
        .map(|&k| [k, k - 1, u64::MAX - (k - 2)])
        .collect();
    let changes: Vec<_> = i.indices.iter().map(|&j| (keys[j], keys[j] + 1)).collect();
    let plan = Plan {
        keys,
        probes,
        changes,
        work,
        reps,
        trace,
    };
    if side == Side::Trame {
        let mut bytes = vec![0; 40 * i.n];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        plan.measure(Guest {
            m,
            p,
            cap: i.n as u64,
            n: 0,
            root: 0,
        })
    } else if D {
        plan.measure(Dense::new(i.n))
    } else {
        plan.measure(BTreeSet::<u64>::new())
    }
}
struct Plan {
    keys: Vec<u64>,
    probes: Vec<[u64; 3]>,
    changes: Vec<(u64, u64)>,
    work: Work,
    reps: usize,
    trace: bool,
}
impl Plan {
    fn measure(&self, mut set: impl Set) -> Outcome {
        let resident = matches!(self.work, Work::Resident);
        if resident {
            for &k in &self.keys {
                assert!(set.insert(k))
            }
        }
        let start = set.ticks();
        let mut out = batch(self.reps, self.trace, |sink| {
            if resident {
                // Exact probes enumerate all n members on every round.
                for triple in &self.probes {
                    for &probe in triple {
                        let key = set.lower(probe);
                        sink.take(u64::from(key.is_some()));
                        sink.take(key.unwrap_or(0));
                    }
                }
                assert_eq!(set.len(), self.keys.len());
            } else {
                for &k in &self.keys {
                    sink.take(set.insert(k) as u64)
                }
                if matches!(self.work, Work::Sliding) {
                    for &(old, new) in &self.changes {
                        sink.take(set.remove(old) as u64);
                        sink.take(set.insert(new) as u64);
                    }
                    for &(_, new) in self.changes.iter().rev() {
                        sink.take(set.remove(new) as u64)
                    }
                } else {
                    sink.take(set.insert(self.keys[0]) as u64);
                    sink.take(set.remove(u64::MAX) as u64);
                    for &k in &self.keys {
                        sink.take(set.remove(k) as u64)
                    }
                }
                assert_eq!(set.len(), 0);
            }
            sink.take(set.len() as u64);
        });
        out.ticks = set.ticks() - start;
        out
    }
}

// Independent Rust control. The slot at index i-1 stores ID i. No sentinel.
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct Node {
    key: u64,
    child: [u64; 2],
    parent: u64,
    color: u64,
}
const _: () = assert!(std::mem::size_of::<Node>() == 40);
struct Dense {
    a: Vec<Node>,
    root: u64,
}
impl std::ops::Index<u64> for Dense {
    type Output = Node;
    fn index(&self, id: u64) -> &Node {
        &self.a[id as usize - 1]
    }
}
impl std::ops::IndexMut<u64> for Dense {
    fn index_mut(&mut self, id: u64) -> &mut Node {
        &mut self.a[id as usize - 1]
    }
}
impl Dense {
    fn new(n: usize) -> Self {
        Self {
            a: Vec::with_capacity(n),
            root: 0,
        }
    }
    fn red(&self, x: u64) -> bool {
        x != 0 && self[x].color == 1
    }
    fn replace(&mut self, old: u64, new: u64) -> usize {
        let up = self[old].parent;
        let mut d = 0;
        if up == 0 {
            self.root = new
        } else {
            d = usize::from(self[up].child[1] == old);
            self[up].child[d] = new;
        }
        if new != 0 {
            self[new].parent = up
        }
        d
    }
    fn rotate(&mut self, x: u64, d: usize) {
        let y = self[x].child[d];
        let middle = self[y].child[d ^ 1];
        self.replace(x, y);
        self[x].child[d] = middle;
        if middle != 0 {
            self[middle].parent = x
        }
        self[y].child[d ^ 1] = x;
        self[x].parent = y;
    }
    fn after_insert(&mut self, mut x: u64) {
        while self.red(self[x].parent) {
            let p = self[x].parent;
            let g = self[p].parent;
            let d = usize::from(self[g].child[1] == p);
            let u = self[g].child[d ^ 1];
            if self.red(u) {
                self[p].color = 0;
                self[u].color = 0;
                self[g].color = 1;
                x = g;
            } else {
                if self[p].child[d] != x {
                    self.rotate(p, d ^ 1)
                }
                let pivot = self[g].child[d];
                self[pivot].color = 0;
                self[g].color = 1;
                self.rotate(g, d);
                break;
            }
        }
        let root = self.root;
        self[root].color = 0;
    }
    fn after_erase(&mut self, mut x: u64, mut p: u64, mut d: usize) {
        while x != self.root && !self.red(x) {
            let mut s = self[p].child[d ^ 1];
            if self.red(s) {
                self[s].color = 0;
                self[p].color = 1;
                self.rotate(p, d ^ 1);
                s = self[p].child[d ^ 1];
            }
            if !self.red(self[s].child[d ^ 1]) {
                let near = self[s].child[d];
                if !self.red(near) {
                    self[s].color = 1;
                    x = p;
                    p = self[x].parent;
                    d = usize::from(p != 0 && self[p].child[1] == x);
                    continue;
                }
                self[near].color = 0;
                self[s].color = 1;
                self.rotate(s, d);
                s = near;
            }
            let far = self[s].child[d ^ 1];
            self[s].color = self[p].color;
            self[far].color = 0;
            self[p].color = 0;
            self.rotate(p, d ^ 1);
            return;
        }
        if x != 0 {
            self[x].color = 0
        }
    }
}
impl Set for Dense {
    fn len(&self) -> usize {
        assert_eq!(self.root == 0, self.a.is_empty());
        self.a.len()
    }
    fn lower(&mut self, key: u64) -> Option<u64> {
        let mut x = self.root;
        let mut answer = None;
        while x != 0 {
            let node = &self[x];
            if node.key >= key {
                answer = Some(node.key);
                if node.key == key {
                    break;
                }
            }
            x = node.child[usize::from(key > node.key)];
        }
        answer
    }
    fn insert(&mut self, key: u64) -> bool {
        let (mut x, mut p, mut d) = (self.root, 0, 0);
        while x != 0 {
            if self[x].key == key {
                return false;
            }
            p = x;
            d = usize::from(key > self[x].key);
            x = self[x].child[d];
        }
        self.a.push(Node {
            key,
            child: [0, 0],
            parent: p,
            color: 1,
        });
        let id = self.a.len() as u64;
        if p == 0 {
            self.root = id
        } else {
            self[p].child[d] = id
        }
        self.after_insert(id);
        true
    }
    fn remove(&mut self, k: u64) -> bool {
        let mut x = self.root;
        while x != 0 && self[x].key != k {
            x = self[x].child[usize::from(k > self[x].key)];
        }
        if x == 0 {
            return false;
        }
        let [l, r] = self[x].child;
        if l != 0 && r != 0 {
            let mut s = r;
            while self[s].child[0] != 0 {
                s = self[s].child[0]
            }
            self[x].key = self[s].key;
            x = s;
        }
        let [l, r] = self[x].child;
        let child = l.max(r);
        let parent = self[x].parent;
        let side = self.replace(x, child);
        if !self.red(x) {
            self.after_erase(child, parent, side)
        }
        let last = self.a.len() as u64;
        if last != x {
            self[x] = self[last];
            self.replace(last, x);
            for kid in self[x].child {
                if kid != 0 {
                    self[kid].parent = x
                }
            }
        }
        self.a.pop();
        true
    }
}
