use crate::measure::{Case, Input, Outcome, Side, batch};
use std::collections::{BTreeMap, btree_map::Entry};
use trame_native_bootstrap::{Machine, Ptr, Region, patricia};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Work {
    Resident,
    Build,
    Churn,
}

pub fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    macro_rules! row {
        ($dist:literal, $label:literal, $task:ident, $ops:expr, $matched:literal, $baseline:literal) => {
            cases.push(Case {
                structure: "patricia",
                rust: concat!($baseline, " / ", $label, " / ", stringify!($task)),
                workload: concat!($label, " ", stringify!($task)),
                sizes: [32, 512],
                ops: $ops,
                run: |i, side, reps, trace| run(i, side, reps, trace, $dist, Work::$task, $matched),
            });
        };
    }
    macro_rules! distribution {
        ($dist:literal,$label:literal) => {
            row!($dist, $label, Resident, |n| 2 * n, false, "BTreeMap");
            row!($dist, $label, Resident, |n| 2 * n, true, "Binary trie");
            row!($dist, $label, Build, |n| 2 * n + 1, false, "BTreeMap");
            row!($dist, $label, Build, |n| 2 * n + 1, true, "Binary trie");
            row!($dist, $label, Churn, |n| 3 * n, false, "BTreeMap");
            row!($dist, $label, Churn, |n| 3 * n, true, "Binary trie");
        };
    }
    distribution!(0, "shared prefix");
    distribution!(1, "random bits");
    distribution!(2, "sequential");
    distribution!(3, "sparse");
    distribution!(4, "high bits");
    cases
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

#[derive(Clone, Copy)]
struct Item {
    key: u64,
    miss: u64,
    value: u64,
}
fn stream(i: &Input, dist: u8) -> Vec<Item> {
    assert!((1..=512).contains(&i.n));
    (0..i.n)
        .map(|j| {
            let x = j as u64;
            let (key, miss) = match dist {
                0 => {
                    let k = 0xdead_beef_cafe_0000 | ((x * 40502) & 0xffff);
                    (k, k | 1)
                }
                1 => (mix(2 * x), mix(2 * x + 1)),
                2 => (x, x + i.n as u64),
                3 => {
                    let k = (1u64 << (x % 32)) | (1u64 << (32 + x / 32));
                    (k, k | (1 << 63))
                }
                4 => (x.reverse_bits(), x.reverse_bits() | 1),
                _ => unreachable!(),
            };
            Item {
                key,
                miss,
                value: i.values[j],
            }
        })
        .collect()
}

// The two arena maps expose the actual root. BTreeMap only exposes whether
// the root exists, so its comparison consumes the same logical predicate.
type Put = (u16, u64, u64, u64, u64);
type Remove = (u16, u64, u64, u64);
trait Map {
    fn reset(&mut self);
    fn put(&mut self, k: u64, v: u64) -> Put;
    fn get(&mut self, k: u64) -> (u16, u64);
    fn remove(&mut self, k: u64) -> Remove;
    fn nodes(&self) -> u64;
    fn ticks(&self) -> u64 {
        0
    }
}
struct Guest<'a, 'b> {
    m: Machine<'a, 'b, false>,
    p: Ptr,
    cap: u64,
    n: u64,
    root: u64,
}
impl Map for Guest<'_, '_> {
    fn reset(&mut self) {
        self.n = 0;
        self.root = 0;
    }
    fn put(&mut self, k: u64, v: u64) -> Put {
        let out = patricia::v_put(&mut self.m, self.p, self.cap, self.n, self.root, k, v).unwrap();
        (self.n, self.root) = (out.1, out.2);
        out
    }
    fn get(&mut self, k: u64) -> (u16, u64) {
        patricia::v_get(&mut self.m, self.p, self.cap, self.n, self.root, k).unwrap()
    }
    fn remove(&mut self, k: u64) -> Remove {
        let out = patricia::v_remove(&mut self.m, self.p, self.cap, self.n, self.root, k).unwrap();
        (self.n, self.root) = (out.1, out.2);
        out
    }
    fn nodes(&self) -> u64 {
        self.n
    }
    fn ticks(&self) -> u64 {
        self.m.ticks()
    }
}

struct Standard {
    tree: BTreeMap<u64, u64>,
    limit: usize,
}
impl Map for Standard {
    fn reset(&mut self) {
        self.tree.clear()
    }
    fn nodes(&self) -> u64 {
        (2 * self.tree.len() as u64).saturating_sub(1)
    }
    fn put(&mut self, k: u64, v: u64) -> Put {
        let full = self.tree.len() == self.limit;
        let (status, inserted, old) = match self.tree.entry(k) {
            Entry::Occupied(mut e) => (0, 0, e.insert(v)),
            Entry::Vacant(_) if full => (2, 0, 0),
            Entry::Vacant(e) => {
                e.insert(v);
                (0, 1, 0)
            }
        };
        (status, self.nodes(), 1, inserted, old)
    }
    fn get(&mut self, k: u64) -> (u16, u64) {
        self.tree.get(&k).map_or((1, 0), |&v| (0, v))
    }
    fn remove(&mut self, k: u64) -> Remove {
        let old = self.tree.remove(&k);
        (
            u16::from(old.is_none()),
            self.nodes(),
            u64::from(!self.tree.is_empty()),
            old.unwrap_or_default(),
        )
    }
}

// Independently written compressed binary trie. Use one-based handles and
// Vec swap_remove, a prefix descent from the root, and the host leading_zeros.
#[derive(Clone, Copy, Default)]
struct Node {
    key: u64,
    value: u64,
    children: [u64; 2],
    up: u64,
    bit: u64,
    branch: u64,
}
struct Binary {
    nodes: Vec<Node>,
    root: u64,
    limit: usize,
}
impl Binary {
    fn at(&self, id: u64) -> &Node {
        &self.nodes[id as usize - 1]
    }
    fn at_mut(&mut self, id: u64) -> &mut Node {
        &mut self.nodes[id as usize - 1]
    }
    fn descend(&self, key: u64, stop: u64) -> u64 {
        let mut id = self.root;
        while id != 0 {
            let node = self.at(id);
            if node.branch == 0 || node.bit >= stop {
                break;
            }
            id = node.children[((key >> (63 - node.bit)) & 1) as usize];
        }
        id
    }
    fn connect(&mut self, parent: u64, old: u64, new: u64) {
        if parent == 0 {
            self.root = new;
        } else {
            let links = &mut self.at_mut(parent).children;
            links[usize::from(links[1] == old)] = new;
        }
        self.at_mut(new).up = parent;
    }
    fn erase(&mut self, id: u64) {
        let tail = self.nodes();
        self.nodes.swap_remove(id as usize - 1);
        if id != tail {
            let node = *self.at(id);
            self.connect(node.up, tail, id);
            if node.branch != 0 {
                for child in node.children {
                    self.at_mut(child).up = id;
                }
            }
        }
    }
}
impl Map for Binary {
    fn reset(&mut self) {
        self.nodes.clear();
        self.root = 0;
    }
    fn nodes(&self) -> u64 {
        self.nodes.len() as u64
    }
    fn get(&mut self, key: u64) -> (u16, u64) {
        let id = self.descend(key, 64);
        if id != 0 && self.at(id).key == key {
            (0, self.at(id).value)
        } else {
            (1, 0)
        }
    }
    fn put(&mut self, key: u64, value: u64) -> Put {
        let found = self.descend(key, 64);
        if found != 0 && self.at(found).key == key {
            let old = std::mem::replace(&mut self.at_mut(found).value, value);
            return (0, self.nodes(), self.root, 0, old);
        }
        let need = if found == 0 { 1 } else { 2 };
        if self.nodes.len() + need > self.limit {
            return (2, self.nodes(), self.root, 0, 0);
        }
        let leaf = Node {
            key,
            value,
            ..Node::default()
        };
        if found == 0 {
            self.nodes.push(leaf);
            self.root = 1;
        } else {
            let bit = u64::from((self.at(found).key ^ key).leading_zeros());
            let below = self.descend(key, bit);
            let up = self.at(below).up;
            let fresh = self.nodes() + 1;
            let fork = fresh + 1;
            let mut children = [below; 2];
            children[((key >> (63 - bit)) & 1) as usize] = fresh;
            self.nodes.push(Node { up: fork, ..leaf });
            self.nodes.push(Node {
                children,
                up,
                bit,
                branch: 1,
                ..Node::default()
            });
            self.at_mut(below).up = fork;
            self.connect(up, below, fork);
        }
        (0, self.nodes(), self.root, 1, 0)
    }
    fn remove(&mut self, key: u64) -> Remove {
        let hit = self.descend(key, 64);
        if hit == 0 || self.at(hit).key != key {
            return (1, self.nodes(), self.root, 0);
        }
        let leaf = *self.at(hit);
        if leaf.up == 0 {
            self.reset();
        } else {
            let fork = *self.at(leaf.up);
            let sibling = fork.children[usize::from(fork.children[0] == hit)];
            self.connect(fork.up, leaf.up, sibling);
            self.erase(hit.max(leaf.up));
            self.erase(hit.min(leaf.up));
        }
        (0, self.nodes(), self.root, leaf.value)
    }
}

struct Plan<'a> {
    items: &'a [Item],
    order: &'a [usize],
    work: Work,
    matched: bool,
}
fn measure_map(mut tree: impl Map, plan: &Plan<'_>, reps: usize, trace: bool) -> Outcome {
    let items = plan.items;
    if plan.work != Work::Build {
        for x in items {
            assert_eq!(tree.put(x.key, x.value).0, 0);
        }
    }
    let start = tree.ticks();
    let root_word = |n: u64, r: u64| {
        assert!(r <= n && (n == 0) == (r == 0));
        if plan.matched { r } else { u64::from(r != 0) }
    };
    let record = |sink: &mut crate::measure::Sink, (status, n, r, i, v): Put| {
        sink.take(status.into());
        sink.take(n);
        sink.take(root_word(n, r));
        sink.take(i);
        sink.take(v);
    };
    let mut out = batch(reps, trace, |sink| match plan.work {
        Work::Resident => {
            for &j in plan.order {
                let x = items[j];
                for k in [x.key, x.miss] {
                    let (s, v) = tree.get(k);
                    sink.take(s.into());
                    sink.take(v);
                }
            }
        }
        Work::Build => {
            tree.reset();
            for x in items {
                record(sink, tree.put(x.key, x.value));
            }
            for &j in plan.order {
                let x = items[j];
                record(sink, tree.put(x.key, !x.value));
            }
            record(sink, tree.put(items[0].miss, 0));
        }
        Work::Churn => {
            for &j in plan.order {
                let x = items[j];
                for k in [x.miss, x.key] {
                    let (s, n, r, v) = tree.remove(k);
                    sink.take(s.into());
                    sink.take(n);
                    sink.take(root_word(n, r));
                    sink.take(v);
                }
                record(sink, tree.put(x.key, x.value));
            }
        }
    });
    out.ticks = tree.ticks() - start;
    // Verify every final key/value and cardinality outside the clock.
    assert_eq!(tree.nodes(), 2 * items.len() as u64 - 1);
    for x in items {
        let expected = if plan.work == Work::Build {
            !x.value
        } else {
            x.value
        };
        assert_eq!(tree.get(x.key), (0, expected));
        assert_eq!(tree.get(x.miss), (1, 0));
    }
    out
}

fn run(
    i: &Input,
    side: Side,
    reps: usize,
    trace: bool,
    dist: u8,
    work: Work,
    matched: bool,
) -> Outcome {
    let items = stream(i, dist);
    let plan = Plan {
        items: &items,
        order: &i.indices,
        work,
        matched,
    };
    let limit = 2 * i.n - 1;
    if side == Side::Trame {
        let mut bytes = vec![0; 56 * limit];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        measure_map(
            Guest {
                m,
                p,
                cap: limit as u64,
                n: 0,
                root: 0,
            },
            &plan,
            reps,
            trace,
        )
    } else if matched {
        measure_map(
            Binary {
                nodes: Vec::with_capacity(limit),
                root: 0,
                limit,
            },
            &plan,
            reps,
            trace,
        )
    } else {
        measure_map(
            Standard {
                tree: BTreeMap::new(),
                limit: i.n,
            },
            &plan,
            reps,
            trace,
        )
    }
}

#[test]
fn query_profile() {
    use trame_native_bootstrap::Observed;
    assert_eq!(std::mem::size_of::<Node>(), 56);
    for dist in 0..5 {
        for n in [32, 512] {
            let items = stream(&Input::new(n), dist);
            let cap = 2 * n as u64 - 1;
            let mut bytes = vec![0; 56 * cap as usize];
            let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
            let mut m = Machine::<false>::new(&mut regions, 10_000_000).unwrap();
            let p = m.base(0).unwrap();
            let (mut count, mut root) = (0, 0);
            for x in &items {
                let (s, len, top, i, _) =
                    patricia::v_put(&mut m, p, cap, count, root, x.key, x.value).unwrap();
                assert_eq!((s, i), (0, 1));
                (count, root) = (len, top);
            }
            assert_eq!(count, cap);
            let mut ro = [Region::input(&bytes, 8).unwrap()];
            let mut m = Machine::<true>::new(&mut ro, 10_000_000).unwrap();
            let p = m.base(0).unwrap();
            for hit in [true, false] {
                let mut depths = Vec::new();
                let mut loads = 0;
                let start = m.ticks();
                for x in &items {
                    let at = m.trace().len();
                    let k = if hit { x.key } else { x.miss };
                    let got = patricia::v_get(&mut m, p, cap, count, root, k).unwrap();
                    assert_eq!(got, if hit { (0, x.value) } else { (1, 0) });
                    let slice = &m.trace()[at..];
                    let d = slice
                        .iter()
                        .filter(|e| e.function == "goes_left" && e.site == "s0")
                        .count();
                    let reads = slice
                        .iter()
                        .filter(|e| matches!(e.observed, Observed::Load(..)))
                        .count();
                    assert_eq!(reads, 3 * d + 2 + usize::from(hit));
                    depths.push(d);
                    loads += reads;
                }
                println!(
                    "profile {dist} {n} {hit} {} {} {loads} {}",
                    depths.iter().sum::<usize>(),
                    depths.iter().max().unwrap(),
                    m.ticks() - start
                );
            }
        }
    }
}
