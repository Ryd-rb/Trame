use crate::measure::{Case, Input, Outcome, Side, batch};
use trame_native_bootstrap::{Machine, Region, adjacency};
type Pair = (u16, u64);
type Edge = (usize, usize);

pub fn cases() -> Vec<Case> {
    let mut list = Vec::new();
    macro_rules! churn {
        ($hub:literal,$what:literal) => {
            for (rust, run) in [
                (
                    concat!("pool churn / ", $what),
                    mutate::<$hub, false> as fn(&Input, Side, usize, bool) -> Outcome,
                ),
                (
                    concat!("reserved rows churn / ", $what),
                    mutate::<$hub, true>,
                ),
            ] {
                list.push(Case {
                    structure: "adjacency",
                    rust,
                    workload: concat!($what, " churn, duplicate, full and absent"),
                    sizes: [16, 128],
                    ops: |n| 6 * n + 1,
                    run,
                });
            }
        };
    }
    churn!(false, "cycle");
    churn!(true, "hub");
    macro_rules! traversal {
        ($shape:ident,$what:literal) => {
            for (rust, run) in [
                (
                    concat!("pool / ", $what),
                    resident::<$shape, 0> as fn(&Input, Side, usize, bool) -> Outcome,
                ),
                (concat!("reserved rows / ", $what), resident::<$shape, 1>),
                (concat!("CSR / ", $what), resident::<$shape, 2>),
            ] {
                list.push(Case {
                    structure: "adjacency",
                    rust,
                    workload: concat!("resident BFS / ", $what),
                    sizes: [32, 512],
                    ops: |_| 2,
                    run,
                });
            }
        };
    }
    traversal!(UNIFORM, "uniform");
    traversal!(HUB, "hub");
    traversal!(PATH, "path");
    traversal!(CYCLE, "cycle");
    traversal!(SPARSE, "disconnected");
    list
}

// The summary groups by structure and Rust label alone, across all sizes.
#[test]
fn each_summary_group_has_one_case() {
    let mut labels = std::collections::BTreeSet::new();
    for case in cases() {
        assert!(labels.insert(case.rust), "duplicate label {}", case.rust);
    }
}

const UNIFORM: usize = 0;
const HUB: usize = 1;
const PATH: usize = 2;
const CYCLE: usize = 3;
const SPARSE: usize = 4;

fn edges(i: &Input, shape: usize) -> Vec<Edge> {
    let n = i.n;
    let mut out = vec![];
    for &u in &i.indices {
        match shape {
            UNIFORM => {
                for j in 1..=4.min(n) {
                    out.push((u, (u + j) % n))
                }
            }
            HUB => out.push((0, u)),
            PATH if u + 1 < n => out.push((u, u + 1)),
            CYCLE => out.push((u, (u + 1) % n)),
            SPARSE if u < n / 2 => out.push((u, u ^ 1)),
            PATH | SPARSE => {}
            _ => unreachable!(),
        }
    }
    out
}

// A separate Rust implementation with indexed records and a stack of spare IDs.
// Index zero terminates a row. All growth is bounded by the initial reservation.
struct Pool {
    heads: Vec<usize>,
    nodes: Vec<[usize; 2]>,
    spare: Vec<usize>,
}
impl Pool {
    fn new(n: usize, c: usize) -> Self {
        Self {
            heads: vec![0; n],
            nodes: vec![[0, 0]; c + 1],
            spare: (1..=c).rev().collect(),
        }
    }
    fn change(&mut self, add: bool, (u, v): Edge) -> Pair {
        if u >= self.heads.len() || v >= self.heads.len() {
            return (1, 0);
        }
        let (mut prev, mut at) = (0, self.heads[u]);
        while at != 0 {
            let [dst, next] = self.nodes[at];
            if dst == v {
                if add {
                    return (0, 0);
                }
                if prev == 0 {
                    self.heads[u] = next
                } else {
                    self.nodes[prev][1] = next
                }
                self.spare.push(at);
                return (0, 1);
            }
            prev = at;
            at = next;
        }
        if !add {
            return (1, 0);
        }
        let Some(id) = self.spare.pop() else {
            return (2, 0);
        };
        self.nodes[id] = [v, self.heads[u]];
        self.heads[u] = id;
        (0, 1)
    }
}

struct Rows {
    rows: Vec<Vec<u64>>,
    left: usize,
}
impl Rows {
    fn new(n: usize, items: &[Edge]) -> Self {
        let mut degree = vec![0; n];
        for &(u, _) in items {
            degree[u] += 1
        }
        Self {
            rows: degree.into_iter().map(Vec::with_capacity).collect(),
            left: items.len(),
        }
    }
    fn change(&mut self, add: bool, (u, v): Edge) -> Pair {
        if u >= self.rows.len() || v >= self.rows.len() {
            return (1, 0);
        }
        let row = &mut self.rows[u];
        if add {
            if row.contains(&(v as u64)) {
                return (0, 0);
            }
            if self.left == 0 {
                return (2, 0);
            }
            row.push(v as u64);
            self.left -= 1;
        } else {
            let Some(i) = row.iter().rposition(|&x| x == v as u64) else {
                return (1, 0);
            };
            row.remove(i);
            self.left += 1;
        }
        (0, 1)
    }
}

fn mutate<const HUB_ROW: bool, const VEC: bool>(
    i: &Input,
    side: Side,
    reps: usize,
    trace: bool,
) -> Outcome {
    let n = i.n;
    let items = edges(i, if HUB_ROW { HUB } else { CYCLE });
    let mut ops = Vec::with_capacity(6 * n + 1);
    for add in [true, true, false, false, true, false] {
        for &edge in &items {
            ops.push((add, edge))
        }
        if ops.len() == 2 * n {
            ops.push((
                true,
                if HUB_ROW {
                    (1, 0)
                } else {
                    (0, if n == 1 { 1 } else { 0 })
                },
            ))
        }
    }
    assert_eq!(ops.len(), 6 * n + 1);
    fn measure(
        ops: &[(bool, Edge)],
        reps: usize,
        trace: bool,
        mut change: impl FnMut(bool, Edge) -> Pair,
    ) -> Outcome {
        batch(reps, trace, |sink| {
            for &(add, edge) in ops {
                let (s, x) = change(add, edge);
                sink.take(s.into());
                sink.take(x);
            }
        })
    }
    if side == Side::Trame {
        let mut bytes = vec![0; 8 * (2 + 3 * n)];
        let mut r = [Region::owned(&mut bytes, 8).unwrap()];
        let mut m = Machine::<false>::new(&mut r, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        let k = n as u64;
        assert_eq!(adjacency::v_init(&mut m, p, k, k).unwrap().0, 0);
        let start = m.ticks();
        let mut out = measure(&ops, reps, trace, |insert, (u, v)| {
            if insert {
                adjacency::v_add(&mut m, p, k, k, u as u64, v as u64)
            } else {
                adjacency::v_remove(&mut m, p, k, k, u as u64, v as u64)
            }
            .unwrap()
        });
        out.ticks = m.ticks() - start;
        let g = m.bytes(0).unwrap();
        assert_eq!(word(g, 1), 0);
        assert!((0..n).all(|u| word(g, u + 2) == 0));
        check_spares(
            n,
            std::iter::successors(Some(word(g, 0) as usize), |&id| {
                (id != 0).then(|| word(g, n + 2 * id + 1) as usize)
            })
            .take_while(|&id| id != 0)
            .take(n + 1),
        );
        out
    } else if VEC {
        let mut rows = Rows::new(n, &items);
        let out = measure(&ops, reps, trace, |a, e| rows.change(a, e));
        assert!(rows.rows.iter().all(Vec::is_empty));
        assert_eq!(rows.left, n);
        out
    } else {
        let mut pool = Pool::new(n, n);
        let out = measure(&ops, reps, trace, |a, e| pool.change(a, e));
        assert_eq!(pool.heads, vec![0; n]);
        check_spares(n, pool.spare.into_iter());
        out
    }
}
fn check_spares(n: usize, ids: impl Iterator<Item = usize>) {
    let mut seen = vec![false; n + 1];
    for id in ids {
        assert!((1..=n).contains(&id) && !seen[id]);
        seen[id] = true;
    }
    assert!(seen[1..].iter().all(|&x| x));
}
fn word(bytes: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(bytes[8 * i..8 * i + 8].try_into().unwrap())
}

struct Csr {
    offsets: Vec<usize>,
    targets: Vec<u64>,
}
impl Csr {
    fn from_rows(rows: &Rows) -> Self {
        let mut offsets = vec![0];
        let mut targets = vec![];
        for row in &rows.rows {
            targets.extend(row.iter().rev().copied());
            offsets.push(targets.len());
        }
        Self { offsets, targets }
    }
}
trait Graph {
    fn visit(&self, u: usize, each: impl FnMut(usize));
    fn validate(&self, n: usize, count: usize) {
        let mut left = count;
        for u in 0..n {
            self.visit(u, |v| {
                assert!(left != 0 && v < n);
                left -= 1;
            });
        }
        assert_eq!(left, 0);
    }
}
impl Graph for Pool {
    fn visit(&self, u: usize, mut each: impl FnMut(usize)) {
        let mut id = self.heads[u];
        while id != 0 {
            let [v, next] = self.nodes[id];
            each(v);
            id = next;
        }
    }
}
impl Graph for Rows {
    fn visit(&self, u: usize, mut each: impl FnMut(usize)) {
        for &v in self.rows[u].iter().rev() {
            each(v as usize)
        }
    }
}
impl Graph for Csr {
    fn visit(&self, u: usize, mut each: impl FnMut(usize)) {
        for &v in &self.targets[self.offsets[u]..self.offsets[u + 1]] {
            each(v as usize)
        }
    }
    fn validate(&self, n: usize, count: usize) {
        assert_eq!(self.offsets.len(), n + 1);
        assert_eq!(self.offsets[0], 0);
        assert_eq!(self.offsets[n], count);
        assert_eq!(self.targets.len(), count);
        assert!(self.offsets.is_sorted() && self.targets.iter().all(|&v| v < n as u64));
    }
}

fn rust_bfs(
    g: impl Graph,
    n: usize,
    count: usize,
    starts: [usize; 2],
    reps: usize,
    trace: bool,
) -> Outcome {
    let (mut d, mut q) = (vec![0; n], vec![0; n]);
    batch(reps, trace, |sink| {
        for start in starts {
            g.validate(n, count);
            d.fill(u64::MAX);
            d[start] = 0;
            q[0] = start as u64;
            let (mut head, mut tail) = (0, 1);
            while head < tail {
                let u = q[head] as usize;
                head += 1;
                let next = d[u] + 1;
                g.visit(u, |v| {
                    if d[v] == u64::MAX {
                        d[v] = next;
                        q[tail] = v as u64;
                        tail += 1;
                    }
                });
            }
            sink.take(0);
            sink.take(tail as u64);
            for &x in d.iter().chain(&q) {
                sink.take(x)
            }
        }
    })
}

fn resident<const SHAPE: usize, const BASELINE: usize>(
    i: &Input,
    side: Side,
    reps: usize,
    trace: bool,
) -> Outcome {
    let n = i.n;
    let items = edges(i, SHAPE);
    let count = items.len();
    let starts = [0, n - 1];
    if side == Side::Rust {
        if BASELINE == 0 {
            let mut pool = Pool::new(n, count);
            for &edge in &items {
                assert_eq!(pool.change(true, edge), (0, 1))
            }
            return rust_bfs(pool, n, count, starts, reps, trace);
        }
        let mut rows = Rows::new(n, &items);
        for &edge in &items {
            assert_eq!(rows.change(true, edge), (0, 1))
        }
        if BASELINE == 1 {
            return rust_bfs(rows, n, count, starts, reps, trace);
        }
        return rust_bfs(Csr::from_rows(&rows), n, count, starts, reps, trace);
    }
    let mut graph = vec![0; 8 * (2 + n + 2 * count)];
    let (nn, cc) = (n as u64, count as u64);
    {
        let mut reg = [Region::owned(&mut graph, 8).unwrap()];
        let mut vm = Machine::<false>::new(&mut reg, u64::MAX).unwrap();
        let p = vm.base(0).unwrap();
        assert_eq!(adjacency::v_init(&mut vm, p, nn, cc).unwrap().0, 0);
        for &(u, v) in &items {
            assert_eq!(
                adjacency::v_add(&mut vm, p, nn, cc, u as u64, v as u64).unwrap(),
                (0, 1)
            );
        }
    }
    let (mut d, mut q) = (vec![0; 8 * n], vec![0; 8 * n]);
    let mut reg = [
        Region::input(&graph, 8).unwrap(),
        Region::owned(&mut d, 8).unwrap(),
        Region::owned(&mut q, 8).unwrap(),
    ];
    let mut vm = Machine::<false>::new(&mut reg, u64::MAX).unwrap();
    let [p, d, q] = [0, 1, 2].map(|idx| vm.base(idx).unwrap());
    let mut out = batch(reps, trace, |sink| {
        for start in starts {
            let (status, reached) =
                adjacency::v_bfs(&mut vm, p, nn, cc, start as u64, d, q, nn).unwrap();
            sink.take(status.into());
            sink.take(reached);
            for region in [1, 2] {
                let b = vm.bytes(region).unwrap();
                for j in 0..n {
                    sink.take(word(b, j))
                }
            }
        }
    });
    out.ticks = vm.ticks();
    out
}
