use crate::measure::Sink;
use crate::measure::{Case, Input, Outcome, Side, batch};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};
use trame_native_bootstrap::{Machine, Region, monotone_queue};

type Sample = (u64, u64);
type Answer = (u16, u64, u64);
type Push = (u16, u64, u64, u64, u64, u64);

pub fn cases() -> Vec<Case> {
    let mut list = Vec::new();
    macro_rules! row {
        ($name:literal,$desc:literal,$f:expr,$sizes:expr,$ops:expr) => {
            list.push(Case {
                structure: "monotone_queue",
                rust: $name,
                workload: $desc,
                sizes: $sizes,
                ops: $ops,
                run: $f,
            })
        };
    }
    macro_rules! streams {
        ($d:literal,$r:literal,$desc:literal,$kind:ident,$w:literal,$c:literal) => {{
            row!(
                $d,
                $desc,
                |i, s, n, t| stream::<Deque>(i, s, n, t, Pattern::$kind, ($w, $c)),
                [32, 2048],
                |n| n + 3
            );
            row!(
                $r,
                $desc,
                |i, s, n, t| stream::<Ring>(i, s, n, t, Pattern::$kind, ($w, $c)),
                [32, 2048],
                |n| n + 3
            );
        }};
    }
    streams!(
        "VecDeque random 17/17",
        "Ring random 17/17",
        "random w17 c17",
        Random,
        17,
        17
    );
    streams!(
        "VecDeque random 17/29",
        "Ring random 17/29",
        "random w17 c29",
        Random,
        17,
        29
    );
    streams!(
        "VecDeque rising 64/64",
        "Ring rising 64/64",
        "increasing w64 c64",
        Rising,
        64,
        64
    );
    streams!(
        "VecDeque falling 8/11",
        "Ring falling 8/11",
        "decreasing w8 c11",
        Falling,
        8,
        11
    );
    streams!(
        "VecDeque equal 16/16",
        "Ring equal 16/16",
        "equal w16 c16",
        Equal,
        16,
        16
    );
    streams!(
        "VecDeque alternate 31/40",
        "Ring alternate 31/40",
        "alternating extremes w31 c40",
        Alternate,
        31,
        40
    );
    streams!(
        "VecDeque unit 1/1",
        "Ring unit 1/1",
        "random w1 c1",
        Random,
        1,
        1
    );
    row!(
        "Extra scan 17/17",
        "additional raw window scan, random w17 c17",
        |i, s, n, t| stream::<Scan>(i, s, n, t, Pattern::Random, (17, 17)),
        [32, 2048],
        |n| n + 3
    );
    row!(
        "Extra lazy heap 17/17",
        "additional lazy heap, random w17 c17",
        |i, s, n, t| stream::<Heap>(i, s, n, t, Pattern::Random, (17, 17)),
        [32, 2048],
        |n| n + 3
    );
    row!(
        "VecDeque collapse",
        "single push after rising window w=c=size",
        collapse::<Deque>,
        [16, 256],
        |_| 1
    );
    row!(
        "Ring collapse",
        "single push after rising window w=c=size",
        collapse::<Ring>,
        [16, 256],
        |_| 1
    );
    list
}

enum Pattern {
    Random,
    Rising,
    Falling,
    Equal,
    Alternate,
}

// Only the Rust comparisons implement this interface. The checked guest uses
// the generated functions directly. Samples are (absolute index, value).
trait Model {
    const CANDIDATES: bool = true;
    fn new(cap: usize, len: usize) -> Self;
    fn reset(&mut self);
    fn push(&mut self, i: u64, x: u64, w: u64) -> Sample;
    fn peek(&self) -> Option<Sample>;
    fn state(&self) -> (usize, usize) {
        (0, 0)
    }
    fn at(&self, _: usize) -> Sample {
        unreachable!()
    }
}

struct Deque {
    queue: VecDeque<Sample>,
    head: usize,
    cap: usize,
}
impl Model for Deque {
    fn new(cap: usize, _: usize) -> Self {
        Self {
            queue: VecDeque::with_capacity(cap),
            head: 0,
            cap,
        }
    }
    fn reset(&mut self) {
        self.queue.clear();
        self.head = 0;
    }
    fn push(&mut self, i: u64, x: u64, w: u64) -> Sample {
        if i >= w && self.queue.front().is_some_and(|p| p.0 <= i - w) {
            self.queue.pop_front();
            self.head += 1;
            if self.head == self.cap {
                self.head = 0;
            }
        }
        while self.queue.back().is_some_and(|p| p.1 > x) {
            self.queue.pop_back();
        }
        self.queue.push_back((i, x));
        self.queue[0]
    }
    fn peek(&self) -> Option<Sample> {
        self.queue.front().copied()
    }
    fn state(&self) -> (usize, usize) {
        (self.head, self.queue.len())
    }
    fn at(&self, k: usize) -> Sample {
        self.queue[k]
    }
}

struct Ring {
    slots: Vec<Sample>,
    head: usize,
    count: usize,
}
impl Ring {
    fn slot(&self, k: usize) -> usize {
        let j = self.head + k;
        if j >= self.slots.len() {
            j - self.slots.len()
        } else {
            j
        }
    }
}
impl Model for Ring {
    fn new(cap: usize, _: usize) -> Self {
        Self {
            slots: vec![(0, 0); cap],
            head: 0,
            count: 0,
        }
    }
    fn reset(&mut self) {
        self.head = 0;
        self.count = 0;
    }
    fn push(&mut self, i: u64, x: u64, w: u64) -> Sample {
        if self.count > 0 && i - self.slots[self.head].0 >= w {
            self.head = self.slot(1);
            self.count -= 1;
        }
        while self.count != 0 && self.at(self.count - 1).1 > x {
            self.count -= 1;
        }
        let j = self.slot(self.count);
        self.slots[j] = (i, x);
        self.count += 1;
        self.slots[self.head]
    }
    fn peek(&self) -> Option<Sample> {
        (self.count > 0).then(|| self.slots[self.head])
    }
    fn state(&self) -> (usize, usize) {
        (self.head, self.count)
    }
    fn at(&self, k: usize) -> Sample {
        self.slots[self.slot(k)]
    }
}

struct Scan(VecDeque<Sample>);
impl Model for Scan {
    const CANDIDATES: bool = false;
    fn new(cap: usize, _: usize) -> Self {
        Self(VecDeque::with_capacity(cap))
    }
    fn reset(&mut self) {
        self.0.clear();
    }
    fn push(&mut self, i: u64, x: u64, w: u64) -> Sample {
        if self.0.len() == w as usize {
            self.0.pop_front();
        }
        self.0.push_back((i, x));
        self.peek().unwrap()
    }
    fn peek(&self) -> Option<Sample> {
        self.0.iter().min_by_key(|&&(i, x)| (x, i)).copied()
    }
}

struct Heap(BinaryHeap<Reverse<(u64, u64)>>);
impl Model for Heap {
    const CANDIDATES: bool = false;
    fn new(_: usize, len: usize) -> Self {
        Self(BinaryHeap::with_capacity(len))
    }
    fn reset(&mut self) {
        self.0.clear();
    }
    fn push(&mut self, i: u64, x: u64, w: u64) -> Sample {
        self.0.push(Reverse((x, i)));
        while i - self.peek().unwrap().0 >= w {
            self.0.pop();
        }
        self.peek().unwrap()
    }
    fn peek(&self) -> Option<Sample> {
        self.0.peek().map(|&Reverse((x, i))| (i, x))
    }
}

fn answer(min: Option<Sample>) -> Answer {
    min.map_or((1, 0, 0), |(i, v)| (0, i, v))
}
fn consume(sink: &mut Sink, (s, j, x): Answer) {
    sink.take(s.into());
    sink.take(j);
    sink.take(x);
}
fn pushed(sink: &mut Sink, (s, h, n, next, j, x): Push, metadata: bool) {
    if metadata {
        sink.take(h);
        sink.take(n);
        sink.take(next);
    }
    consume(sink, (s, j, x));
}
fn reset_result(sink: &mut Sink, (s, h, n, i): (u16, u64, u64, u64)) {
    sink.take(s.into());
    sink.take(h);
    sink.take(n);
    sink.take(i);
}
fn pair_at(bytes: &[u8], slot: usize) -> Sample {
    let start = slot * 16;
    let read = |k: usize| u64::from_le_bytes(bytes[k..k + 8].try_into().unwrap());
    (read(start), read(start + 8))
}
fn final_state(sink: &mut Sink, len: usize, at: impl Fn(usize) -> Sample) {
    for k in 0..len {
        let (j, x) = at(k);
        sink.take(j);
        sink.take(x);
    }
}

fn stream<M: Model>(
    input: &Input,
    side: Side,
    reps: usize,
    trace: bool,
    pattern: Pattern,
    (w, c): (u64, u64),
) -> Outcome {
    let values: Vec<_> = input
        .values
        .iter()
        .enumerate()
        .map(|(i, &r)| match pattern {
            Pattern::Random => r,
            Pattern::Rising => i as u64,
            Pattern::Falling => u64::MAX - i as u64,
            Pattern::Equal => 7,
            Pattern::Alternate => {
                if i % 2 == 0 {
                    0
                } else {
                    u64::MAX
                }
            }
        })
        .collect();
    if side == Side::Trame {
        let mut bytes = vec![0; c as usize * 16];
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut vm = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = vm.base(0).unwrap();
        let mut out = batch(reps, trace, |sink| {
            let reset = monotone_queue::v_reset(&mut vm, c, w).unwrap();
            reset_result(sink, reset);
            let (_, mut h, mut n, mut next) = reset;
            consume(
                sink,
                monotone_queue::v_peek(&mut vm, p, c, w, h, n, next).unwrap(),
            );
            for &value in &values {
                let r = monotone_queue::v_push(&mut vm, p, c, w, h, n, next, value).unwrap();
                (h, n, next) = (r.1, r.2, r.3);
                pushed(sink, r, M::CANDIDATES);
            }
            consume(
                sink,
                monotone_queue::v_peek(&mut vm, p, c, w, h, n, next).unwrap(),
            );
            if M::CANDIDATES {
                let storage = vm.bytes(0).unwrap();
                final_state(sink, n as usize, |k| {
                    let j = h as usize + k;
                    pair_at(storage, if j >= c as usize { j - c as usize } else { j })
                });
            }
        });
        out.ticks = vm.ticks();
        out
    } else {
        let mut q = M::new(c as usize, input.n);
        batch(reps, trace, |sink| {
            q.reset();
            reset_result(sink, (0, 0, 0, 0));
            consume(sink, answer(q.peek()));
            for (i, &value) in values.iter().enumerate() {
                let (j, x) = q.push(i as u64, value, w);
                let (h, n) = q.state();
                pushed(
                    sink,
                    (0, h as u64, n as u64, i as u64 + 1, j, x),
                    M::CANDIDATES,
                );
            }
            consume(sink, answer(q.peek()));
            if M::CANDIDATES {
                final_state(sink, q.state().1, |k| q.at(k));
            }
        })
    }
}

// One independent prefilled state per repetition. Refilling in the timed
// loop would average away the latency of the one long tail walk.
fn collapse<M: Model>(input: &Input, side: Side, reps: usize, trace: bool) -> Outcome {
    let w = input.n as u64;
    let seed: Vec<_> = (0..w).map(|i| (i, i + 1)).collect();
    if side == Side::Trame {
        let stride = input.n * 16;
        let mut bytes = vec![0; stride * reps];
        for window in bytes.chunks_exact_mut(stride) {
            for (pair, &(i, x)) in window.as_chunks_mut::<16>().0.iter_mut().zip(&seed) {
                pair[..8].copy_from_slice(&i.to_le_bytes());
                pair[8..].copy_from_slice(&x.to_le_bytes());
            }
        }
        let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
        let mut vm = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let base = vm.base(0).unwrap();
        let pointers: Vec<_> = (0..reps)
            .map(|k| vm.off(base, (stride * k) as i128).unwrap())
            .collect();
        let mut it = pointers.into_iter();
        let mut out = batch(reps, trace, |sink| {
            let p = it.next().unwrap();
            let r = monotone_queue::v_push(&mut vm, p, w, w, 0, w, w, 0).unwrap();
            pushed(sink, r, true);
        });
        out.ticks = vm.ticks();
        for window in vm.bytes(0).unwrap().chunks_exact(stride) {
            assert_eq!(pair_at(window, 1 % input.n), (w, 0));
        }
        out
    } else {
        let mut queues: Vec<_> = (0..reps)
            .map(|_| {
                let mut q = M::new(input.n, input.n);
                for &(i, x) in &seed {
                    q.push(i, x, w);
                }
                q
            })
            .collect();
        let mut it = queues.iter_mut();
        let out = batch(reps, trace, |sink| {
            let q = it.next().unwrap();
            let (j, x) = q.push(w, 0, w);
            let (h, n) = q.state();
            pushed(sink, (0, h as u64, n as u64, w + 1, j, x), true);
        });
        for q in &queues {
            assert_eq!(q.state(), (1 % input.n, 1));
            assert_eq!(q.at(0), (w, 0));
        }
        out
    }
}
