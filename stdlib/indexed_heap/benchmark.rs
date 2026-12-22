use crate::measure::{Case, Input, Outcome, Side, batch};
use std::{cmp::Reverse, collections::BinaryHeap, hint::black_box};
use trame_native_bootstrap::{Machine, Region, indexed_heap};

const DECREASE: u8 = 0;
const TRAFFIC: u8 = 1;
const TIES: u8 = 2;
const SPARSE: u8 = 3;

pub fn cases() -> Vec<Case> {
    let mut list = Vec::new();
    macro_rules! row {
        ($kind:ident,$label:literal,$d:literal,$lazy:literal,$name:literal) => {
            list.push(Case {
                structure: "indexed_heap",
                rust: concat!($name, " / ", $label, " / d=", stringify!($d)),
                workload: concat!(
                    $label,
                    ", d=",
                    stringify!($d),
                    ", reset, fill, rejection checks and full drain"
                ),
                sizes: [32, 1024],
                ops: operations::<$kind>,
                run: run::<$kind, $d, $lazy>,
            });
        };
    }
    macro_rules! family {
        ($kind:ident,$label:literal) => {
            row!($kind, $label, 2, false, "indexed");
            row!($kind, $label, 3, false, "indexed");
            row!($kind, $label, 4, false, "indexed");
            row!($kind, $label, 8, false, "indexed");
            row!($kind, $label, 16, false, "indexed");
            row!($kind, $label, 2, true, "BinaryHeap lazy duplicates");
            row!($kind, $label, 4, true, "BinaryHeap lazy duplicates");
            row!($kind, $label, 16, true, "BinaryHeap lazy duplicates");
        };
    }
    family!(DECREASE, "three decrease passes");
    family!(TRAFFIC, "push and pop");
    family!(TIES, "equal keys");
    family!(SPARSE, "sparse IDs");
    list
}

#[derive(Clone, Copy)]
enum Op {
    Insert(usize, u64),
    Decrease(usize, u64),
    Pop,
}
use Op::*;

fn passes(kind: u8) -> usize {
    match kind {
        DECREASE => 3,
        SPARSE => 1,
        _ => 0,
    }
}

fn operations<const KIND: u8>(n: usize) -> usize {
    // One reset, three rejected inserts, one empty pop, and all successful calls.
    (2 + passes(KIND)) * n + 5
}

fn script(i: &Input, kind: u8) -> (usize, Vec<Op>) {
    let stride = if kind == SPARSE { 64 } else { 1 };
    let domain = i.n * stride + 1;
    let mut ops = Vec::new();
    let rounds = passes(kind);
    // Each phase has a disjoint range, so all scheduled reductions are strict.
    for &j in &i.indices {
        let key = match kind {
            TIES => u64::MAX,
            TRAFFIC => i.values[j],
            _ => (i.values[j] >> 2) | ((rounds as u64) << 62),
        };
        ops.push(Insert(j * stride, key));
    }
    ops.extend([Insert(0, 0), Insert(domain, 0), Insert(domain - 1, 0)]);
    for level in (0..rounds).rev() {
        for &j in i.indices.iter().rev() {
            let key = (i.keys[j].rotate_left(11 * level as u32) >> 2) | ((level as u64) << 62);
            ops.push(Decrease(j * stride, key));
        }
    }
    ops.extend(std::iter::repeat_n(Pop, i.n + 1));
    (domain, ops)
}

fn run<const KIND: u8, const D: usize, const LAZY: bool>(
    i: &Input,
    side: Side,
    reps: usize,
    trace: bool,
) -> Outcome {
    let (domain, ops) = script(i, KIND);
    assert_eq!(ops.len() + 1, operations::<KIND>(i.n));
    let d = black_box(D);
    if side == Side::Trame {
        return guest(i.n, domain, d, &ops, reps, trace);
    }
    if LAZY {
        let mut heap = Lazy::new(i.n, domain, passes(KIND));
        let out = batch(reps, trace, |sink| {
            heap.reset();
            sink.take(0);
            for &op in &ops {
                for v in heap.step(op) {
                    sink.take(v);
                }
            }
            assert_eq!(heap.len, 0);
        });
        assert!(heap.q.is_empty() && heap.current.iter().all(Option::is_none));
        out
    } else {
        let mut heap = Indexed::new(i.n, domain, d);
        let out = batch(reps, trace, |sink| {
            heap.pos.fill(0);
            sink.take(0);
            for &op in &ops {
                for v in heap.step(op) {
                    sink.take(v);
                }
            }
            assert!(heap.ids.is_empty());
        });
        assert!(heap.pos.iter().all(|&x| x == 0));
        out
    }
}

// Use the same four-word sink layout for both implementations. Missing payloads are zero.
fn guest(cap: usize, domain: usize, d: usize, ops: &[Op], reps: usize, trace: bool) -> Outcome {
    let mut buf = [cap, domain, domain].map(|size| vec![0; 8 * size]);
    let [h, p, k] = &mut buf;
    let mut regions = [h, p, k].map(|b| Region::owned(b, 8).unwrap());
    let mut vm = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
    let [h, p, k] = [0, 1, 2].map(|j| vm.base(j).unwrap());
    let (c, m, d) = (cap as u64, domain as u64, d as u64);
    let mut out = batch(reps, trace, |sink| {
        let mut n = 0;
        let (s,) = indexed_heap::v_init(&mut vm, p, m).unwrap();
        sink.take(s.into());
        for &op in ops {
            let (s, size, a, b) = match op {
                Insert(id, key) => {
                    let (s, l) =
                        indexed_heap::v_insert(&mut vm, h, p, k, c, m, n, d, id as u64, key)
                            .unwrap();
                    (s, l, 0, 0)
                }
                Decrease(id, key) => {
                    let (s, l, old) =
                        indexed_heap::v_decrease(&mut vm, h, p, k, c, m, n, d, id as u64, key)
                            .unwrap();
                    (s, l, old, 0)
                }
                Pop => indexed_heap::v_pop(&mut vm, h, p, k, c, m, n, d).unwrap(),
            };
            n = size;
            for v in [s.into(), n, a, b] {
                sink.take(v);
            }
        }
        assert_eq!(n, 0);
    });
    out.ticks = vm.ticks();
    assert!(vm.bytes(1).unwrap().iter().all(|&b| b == 0));
    out
}

// Independent runtime-arity baseline with a one-based inverse and zero-based slots.
struct Indexed {
    ids: Vec<usize>,
    pos: Vec<usize>,
    keys: Vec<u64>,
    cap: usize,
    d: usize,
}
impl Indexed {
    fn new(cap: usize, m: usize, d: usize) -> Self {
        Self {
            ids: Vec::with_capacity(cap),
            pos: vec![0; m],
            keys: vec![0; m],
            cap,
            d,
        }
    }
    fn pair(&self, id: usize) -> (u64, usize) {
        (self.keys[id], id)
    }
    fn set(&mut self, at: usize, id: usize) {
        self.ids[at] = id;
        self.pos[id] = at + 1;
    }
    fn rise(&mut self, mut at: usize, id: usize) {
        while at != 0 {
            let parent = (at - 1) / self.d;
            let x = self.ids[parent];
            if self.pair(x) <= self.pair(id) {
                break;
            }
            self.set(at, x);
            at = parent;
        }
        self.set(at, id);
    }
    fn pop(&mut self) -> Option<(usize, u64)> {
        let min = *self.ids.first()?;
        self.pos[min] = 0;
        let x = self.ids.pop().unwrap();
        let n = self.ids.len();
        if n > 0 {
            let mut at = 0;
            while n >= 2 && at <= (n - 2) / self.d {
                let first = at * self.d + 1;
                let end = first + self.d.min(n - first);
                let mut best = first;
                for child in first + 1..end {
                    if self.pair(self.ids[child]) < self.pair(self.ids[best]) {
                        best = child;
                    }
                }
                let candidate = self.ids[best];
                if self.pair(x) <= self.pair(candidate) {
                    break;
                }
                self.set(at, candidate);
                at = best;
            }
            self.set(at, x);
        }
        Some((min, self.keys[min]))
    }
    fn step(&mut self, op: Op) -> [u64; 4] {
        let n = self.ids.len();
        let size = n as u64;
        match op {
            Insert(i, k) => {
                if i >= self.pos.len() || self.pos[i] != 0 {
                    return [1, size, 0, 0];
                }
                if n == self.cap {
                    return [2, size, 0, 0];
                }
                self.ids.push(i);
                self.keys[i] = k;
                self.rise(n, i);
                [0, size + 1, 0, 0]
            }
            Decrease(i, k) => {
                if i >= self.pos.len() || self.pos[i] == 0 || k > self.keys[i] {
                    return [1, size, 0, 0];
                }
                let old = self.keys[i];
                if k < old {
                    self.keys[i] = k;
                    self.rise(self.pos[i] - 1, i);
                }
                [0, size, old, 0]
            }
            Pop => self
                .pop()
                .map_or([1, size, 0, 0], |(i, k)| [0, size - 1, i as u64, k]),
        }
    }
}

// One ID lifetime per round. Each strict decrease enqueues another immutable pair.
struct Lazy {
    q: BinaryHeap<Reverse<(u64, usize)>>,
    current: Vec<Option<u64>>,
    cap: usize,
    len: usize,
    #[cfg(test)]
    stale: usize,
}
impl Lazy {
    fn new(cap: usize, m: usize, passes: usize) -> Self {
        Self {
            q: BinaryHeap::with_capacity(cap * (1 + passes)),
            current: vec![None; m],
            cap,
            len: 0,
            #[cfg(test)]
            stale: 0,
        }
    }
    fn reset(&mut self) {
        assert!(self.q.is_empty());
        self.current.fill(None);
        self.len = 0;
    }
    fn step(&mut self, op: Op) -> [u64; 4] {
        let n = self.len as u64;
        match op {
            Insert(i, k) => {
                if i >= self.current.len() || self.current[i].is_some() {
                    return [1, n, 0, 0];
                }
                if self.len == self.cap {
                    return [2, n, 0, 0];
                }
                self.current[i] = Some(k);
                self.q.push(Reverse((k, i)));
                self.len += 1;
                [0, n + 1, 0, 0]
            }
            Decrease(i, k) => {
                let Some(&Some(old)) = self.current.get(i) else {
                    return [1, n, 0, 0];
                };
                if k > old {
                    return [1, n, 0, 0];
                }
                if k < old {
                    self.q.push(Reverse((k, i)));
                    self.current[i] = Some(k);
                }
                [0, n, old, 0]
            }
            Pop => {
                while let Some(Reverse((k, i))) = self.q.pop() {
                    if self.current[i] == Some(k) {
                        self.current[i] = None;
                        self.len -= 1;
                        return [0, n - 1, i as u64, k];
                    }
                    #[cfg(test)]
                    {
                        self.stale += 1;
                    }
                }
                [1, n, 0, 0]
            }
        }
    }
}

#[test]
fn lazy_accounting() {
    for kind in [DECREASE, TRAFFIC, TIES, SPARSE] {
        for n in [1, 32, 1024] {
            let (m, ops) = script(&Input::new(n), kind);
            let extra = n * passes(kind);
            let mut lazy = Lazy::new(n, m, passes(kind));
            let mut indexed = Indexed::new(n, m, 3);
            let mut peak = 0;
            let capacity = lazy.q.capacity();
            for op in ops {
                assert_eq!(indexed.step(op), lazy.step(op));
                peak = peak.max(lazy.q.len());
            }
            assert_eq!(peak, n + extra);
            assert_eq!(lazy.stale, extra);
            assert_eq!(lazy.q.capacity(), capacity);
            assert!(lazy.q.is_empty());
        }
    }
}
