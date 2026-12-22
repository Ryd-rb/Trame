use crate::measure::{Case, Input, Outcome, Side, batch};
use trame_native_bootstrap::{Machine, Region, rollback_dsu};

#[derive(Clone, Copy)]
enum Op {
    Join(usize, usize),
    Find(usize),
    Size(usize),
    Same(usize, usize),
    Snap,
    Back(usize),
}
use Op::*;

const BALANCED: u8 = 0;
const QUERIES: u8 = 1;
const PRESSURE: u8 = 2;
const OFFLINE: u8 = 3;
const TINY: u8 = 4;

pub fn cases() -> Vec<Case> {
    vec![
        case::<BALANCED, false>(
            "size log / balanced",
            "pair equal spans, unwind levels",
            [16, 1024],
        ),
        case::<QUERIES, false>(
            "size log / queries",
            "build, then four query sweeps",
            [16, 1024],
        ),
        case::<PRESSURE, false>(
            "size log / pressure",
            "full history, retries and rejected merges",
            [16, 1024],
        ),
        case::<OFFLINE, false>(
            "size log / branches",
            "sixteen nested branch traversals",
            [32, 512],
        ),
        case::<TINY, false>(
            "size log / tiny",
            "tiny repeated branch traversals",
            [4, 16],
        ),
        case::<TINY, true>(
            "copied states / tiny alternative",
            "tiny repeated branch traversals",
            [4, 16],
        ),
    ]
}

fn case<const K: u8, const COPY: bool>(
    rust: &'static str,
    workload: &'static str,
    sizes: [usize; 2],
) -> Case {
    Case {
        structure: "rollback_dsu",
        rust,
        workload,
        sizes,
        ops: |n| 1 + plan::<K>(&Input::new(n)).1.len(),
        run: run::<K, COPY>,
    }
}

// Init is one timed public call. All other calls come from this same plan.
// Tokens below count known successful merges, independently of guest results.
fn plan<const K: u8>(input: &Input) -> (usize, Vec<Op>) {
    let n = input.n;
    let v = &input.indices;
    let mut ops = vec![Snap, Back(1), Find(n)];
    let cap = if K == PRESSURE { (n - 1) / 2 } else { n - 1 };
    match K {
        BALANCED => {
            let mut levels = vec![];
            let (mut width, mut depth) = (1, 0);
            while width < n {
                levels.push(depth);
                ops.push(Snap);
                for i in (0..n - width).step_by(2 * width) {
                    ops.push(Join(v[i], v[i + width]));
                    depth += 1;
                }
                width *= 2;
            }
            ops.extend([Same(v[0], v[n - 1]), Size(v[n - 1]), Join(v[n - 1], v[0])]);
            for depth in levels.into_iter().rev() {
                ops.extend([Back(depth), Find(v[n - 1])]);
            }
        }
        QUERIES => {
            for i in 1..n {
                ops.push(Join(v[i], v[i - 1]));
            }
            for offset in 1..=4 {
                for i in 0..n {
                    ops.extend([Find(v[i]), Size(v[i]), Same(v[i], v[(i + offset) % n])]);
                }
            }
        }
        PRESSURE => {
            for i in 1..=cap {
                ops.push(Join(v[0], v[i]));
            }
            for i in 0..n {
                ops.extend([
                    Join(v[i % (cap + 1)], v[0]),
                    Join(v[0], v[n - 1]),
                    Same(v[0], v[i]),
                ]);
            }
            ops.extend([Join(v[0], n), Back(cap), Back(0)]);
        }
        OFFLINE | TINY => {
            let trunk = (n - 1) / 4;
            let mid = (n - 1) / 2;
            for i in 1..=trunk {
                ops.push(Join(v[0], v[i]));
            }
            ops.push(Snap);
            for branch in 0..if K == TINY { 3 } else { 16 } {
                for i in trunk + 1..=mid {
                    ops.push(Join(v[i], v[i - 1]));
                }
                ops.push(Snap);
                for i in mid + 1..n {
                    let j = (branch + i / 2) % i;
                    ops.extend([Join(v[j], v[i]), Size(v[j]), Same(v[i], v[n - 1])]);
                }
                ops.extend([Join(v[0], v[n - 1]), Back(mid), Same(v[0], v[n - 1])]);
                for i in (mid + 1..n).rev() {
                    ops.extend([Join(v[i], v[0]), Find(v[i])]);
                }
                ops.extend([Back(trunk), Size(v[0])]);
            }
        }
        _ => unreachable!(),
    }
    (cap, ops)
}

// A bounded Rust walk, with no compression or allocation on the timed path.
// The alternative saves both columns before a successful merge. It has no
// history validation cost and reserves O(n*c) words instead of four per slot.
struct Rust<const COPY: bool> {
    p: Vec<u64>,
    s: Vec<u64>,
    saved: Vec<u64>,
    cap: usize,
}
impl<const COPY: bool> Rust<COPY> {
    fn new(n: usize, c: usize) -> Self {
        Self {
            p: vec![0; n],
            s: vec![0; n],
            saved: vec![0; c * if COPY { 2 * n } else { 4 }],
            cap: c,
        }
    }
    fn init(&mut self) {
        for (i, p) in self.p.iter_mut().enumerate() {
            *p = i as u64;
        }
        self.s.fill(1);
    }
    fn root(&self, mut x: usize) -> Result<usize, u16> {
        let n = self.p.len();
        if x >= n {
            return Err(1);
        }
        for _ in 0..n {
            let y = self.p[x];
            if y == x as u64 {
                return if (1..=n as u64).contains(&self.s[x]) {
                    Ok(x)
                } else {
                    Err(3)
                };
            }
            if y >= n as u64 {
                return Err(3);
            }
            x = y as usize;
        }
        Err(3)
    }
    fn join(&mut self, t: usize, a: usize, b: usize) -> Result<(usize, u64), u16> {
        let (mut w, mut l) = (self.root(a)?, self.root(b)?);
        if w == l {
            return Ok((t, 0));
        }
        let n = self.p.len();
        if self.s[l] > n as u64 - self.s[w] {
            return Err(3);
        }
        if t == self.cap {
            return Err(2);
        }
        if self.s[w] < self.s[l] {
            std::mem::swap(&mut l, &mut w)
        }
        if COPY {
            let start = 2 * n * t;
            self.saved[start..start + n].copy_from_slice(&self.p);
            self.saved[start + n..start + 2 * n].copy_from_slice(&self.s);
        } else {
            self.saved[4 * t..4 * t + 4]
                .copy_from_slice(&[l as u64, w as u64, self.s[w], self.p[l]]);
        }
        self.p[l] = w as u64;
        self.s[w] += self.s[l];
        Ok((t + 1, 1))
    }
    fn rollback(&mut self, t: usize, k: usize) -> Result<(usize, u64), u16> {
        if k > t {
            return Err(1);
        }
        if k == t {
            return Ok((t, 0));
        }
        let n = self.p.len();
        if COPY {
            let start = 2 * n * k;
            self.p.copy_from_slice(&self.saved[start..start + n]);
            self.s
                .copy_from_slice(&self.saved[start + n..start + 2 * n]);
        } else {
            let suffix = self.saved[4 * k..4 * t].as_chunks::<4>().0;
            for (i, r) in suffix.iter().rev().enumerate() {
                if r[0] >= n as u64
                    || r[1] >= n as u64
                    || r[0] == r[1]
                    || r[0] != r[3]
                    || r[2] >= n as u64
                {
                    return Err(3);
                }
                let (l, w) = (r[0] as usize, r[1] as usize);
                if self.p[l] != r[1] || self.s[l] == 0 || self.s[l] > r[2] || self.s[w] > n as u64 {
                    return Err(3);
                }
                let total = r[2] + self.s[l];
                if total > self.s[w] || (i == 0 && (self.p[w] != r[1] || self.s[w] != total)) {
                    return Err(3);
                }
            }
            for r in suffix.iter().rev() {
                self.p[r[0] as usize] = r[3];
                self.s[r[1] as usize] = r[2];
            }
        }
        Ok((k, (t - k) as u64))
    }
    fn query(&self, t: usize, op: Op) -> Result<u64, u16> {
        match op {
            Same(a, b) => Ok(u64::from(self.root(a)? == self.root(b)?)),
            Size(a) => Ok(self.s[self.root(a)?]),
            Find(a) => Ok(self.root(a)? as u64),
            Snap => Ok(t as u64),
            _ => unreachable!(),
        }
    }
}

fn run<const K: u8, const COPY: bool>(
    input: &Input,
    side: Side,
    reps: usize,
    verify: bool,
) -> Outcome {
    let (cap, ops) = plan::<K>(input);
    let len = input.n;
    let n = len as u64;
    let c = cap as u64;
    if side == Side::Trame {
        let mut parents = vec![0; 8 * len];
        let mut sizes = vec![0; 8 * len];
        let mut history = vec![0; (32 * cap).max(1)];
        let mut regions = [
            Region::owned(&mut parents, 8).unwrap(),
            Region::owned(&mut sizes, 8).unwrap(),
            Region::owned(&mut history, 8)
                .unwrap()
                .restrict(0..32 * cap, 0..32 * cap)
                .unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let (p, s, h) = (m.base(0).unwrap(), m.base(1).unwrap(), m.base(2).unwrap());
        let mut out = batch(reps, verify, |sink| {
            let mut t = 0;
            let (status,) = rollback_dsu::v_init(&mut m, p, s, n).unwrap();
            assert_eq!(status, 0);
            sink.take(status.into());
            for &op in &ops {
                let (status, value) = match op {
                    Snap => rollback_dsu::v_snapshot(&mut m, t).unwrap(),
                    Find(x) => rollback_dsu::v_find(&mut m, p, s, n, x as u64).unwrap(),
                    Size(x) => rollback_dsu::v_component_size(&mut m, p, s, n, x as u64).unwrap(),
                    Same(a, b) => {
                        rollback_dsu::v_same(&mut m, p, s, n, a as u64, b as u64).unwrap()
                    }
                    Join(..) | Back(_) => {
                        let (st, depth, flag) = match op {
                            Join(a, b) => {
                                rollback_dsu::v_union(&mut m, p, s, h, n, c, t, a as u64, b as u64)
                            }
                            Back(k) => rollback_dsu::v_rollback(&mut m, p, s, h, n, c, t, k as u64),
                            _ => unreachable!(),
                        }
                        .unwrap();
                        t = depth;
                        sink.take(st.into());
                        sink.take(t);
                        sink.take(flag);
                        continue;
                    }
                };
                sink.take(status.into());
                sink.take(value);
            }
            sink.take(t);
            for i in 0..if COPY { 2 } else { 3 } {
                let size = if i == 2 { 32 * t as usize } else { 8 * len };
                for &b in m.bytes(i).unwrap()[..size].as_chunks::<8>().0 {
                    sink.take(u64::from_le_bytes(b));
                }
            }
        });
        out.ticks = m.ticks();
        out
    } else {
        let mut r = Rust::<COPY>::new(len, cap);
        batch(reps, verify, |sink| {
            let mut t = 0;
            r.init();
            sink.take(0);
            for &op in &ops {
                let result = match op {
                    Join(a, b) => r.join(t, a, b),
                    Back(k) => r.rollback(t, k),
                    _ => {
                        let (code, x) = match r.query(t, op) {
                            Ok(v) => (0, v),
                            Err(e) => (e, 0),
                        };
                        sink.take(code.into());
                        sink.take(x);
                        continue;
                    }
                };
                let (code, depth, flag) = match result {
                    Ok((d, f)) => (0, d, f),
                    Err(e) => (e, t, 0),
                };
                t = depth;
                sink.take(code.into());
                sink.take(t as u64);
                sink.take(flag);
            }
            sink.take(t as u64);
            for &v in r.p.iter().chain(&r.s) {
                sink.take(v);
            }
            if !COPY {
                for &v in &r.saved[..4 * t] {
                    sink.take(v);
                }
            }
        })
    }
}
