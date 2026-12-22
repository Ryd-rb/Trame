use crate::measure::{Case, Input, Outcome, Side, batch};
use std::collections::{BTreeMap, HashMap};
use trame_native_bootstrap::{Machine, Ptr, Region, robin_map};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Task {
    Read,
    Fill,
    Churn,
}
use Task::*;

fn live(n: usize, load: usize) -> usize {
    (n * load / 100).max(1)
}

fn count(n: usize, load: usize, task: Task) -> usize {
    let len = live(n, load);
    match task {
        Read => 2 * len,
        Fill => 1 + 2 * len + usize::from(len == n),
        Churn => 3 * len,
    }
}

pub fn cases() -> Vec<Case> {
    let mut list = Vec::new();
    macro_rules! row {
        ($pct:literal, $dist:literal, $group:literal, $op:ident, $desc:literal, $label:literal, $matched:literal) => {
            list.push(Case {
                structure: "robin_map",
                rust: concat!(
                    $label,
                    " ",
                    $dist,
                    " ",
                    stringify!($pct),
                    "% ",
                    stringify!($op)
                ),
                workload: concat!($dist, " ", stringify!($pct), "% ", $desc),
                sizes: [40, 1280],
                ops: |n| count(n, $pct, $op),
                run: |i, side, reps, trace| {
                    let plan = Plan::new(i, $pct, $group, $op);
                    run(&plan, side, reps, trace, $matched)
                },
            })
        };
    }
    macro_rules! pair {
        ($pct:literal, $dist:literal, $group:literal, $op:ident, $desc:literal) => {
            row!($pct, $dist, $group, $op, $desc, "HashMap", false);
            row!($pct, $dist, $group, $op, $desc, "Robin Hood", true);
        };
    }
    macro_rules! workloads {
        ($pct:literal, $dist:literal, $group:literal) => {
            pair!($pct, $dist, $group, Read, "resident hit and miss");
            pair!(
                $pct,
                $dist,
                $group,
                Fill,
                "clear, insert, replace and reject at capacity"
            );
            pair!($pct, $dist, $group, Churn, "remove, miss and reinsert");
        };
    }
    macro_rules! loads {
        ($($pct:literal),+) => {$(
            workloads!($pct, "uniform", false);
            workloads!($pct, "colliding", true);
        )+};
    }
    loads!(25, 50, 80, 95, 100);
    list
}

struct Plan {
    n: usize,
    task: Task,
    // Existing key, value, absent key with exactly the same home.
    entries: Vec<(u64, u64, u64)>,
    order: Vec<usize>,
}
impl Plan {
    fn new(i: &Input, load: usize, grouped: bool, task: Task) -> Self {
        let c = i.n as u64;
        let len = live(i.n, load);
        let entries = (0..len)
            .map(|j| {
                let x = i.values[j];
                // Distinct quotients guarantee disjoint key sets even with identical homes.
                let home = if grouped {
                    (x % c.div_ceil(8)) * 8
                } else {
                    x % c
                };
                let key = j as u64 * c + home;
                (key, i.keys[j], key + c * c)
            })
            .collect();
        let order = i.indices.iter().copied().filter(|&j| j < len).collect();
        Self {
            n: i.n,
            task,
            entries,
            order,
        }
    }
    fn seed(&self, t: &mut impl Table) {
        assert_eq!(t.clear(), 0);
        if self.task != Fill {
            for &(k, v, _) in &self.entries {
                assert_eq!(t.put(k, v), [0, 1, 0]);
            }
        }
    }
}

trait Table {
    fn clear(&mut self) -> u64;
    fn get(&mut self, k: u64) -> [u64; 2];
    fn put(&mut self, k: u64, v: u64) -> [u64; 3];
    fn remove(&mut self, k: u64) -> [u64; 2];
    fn state(&self) -> BTreeMap<u64, u64>;
    fn ticks(&self) -> u64 {
        0
    }
}

fn timed(plan: &Plan, t: &mut impl Table, reps: usize, trace: bool) -> Outcome {
    let before = t.ticks();
    let mut out = batch(reps, trace, |sink| match plan.task {
        Read => {
            for &j in &plan.order {
                let (k, _, miss) = plan.entries[j];
                for key in [k, miss] {
                    for word in t.get(key) {
                        sink.take(word)
                    }
                }
            }
        }
        Fill => {
            sink.take(t.clear());
            for &(k, v, _) in &plan.entries {
                for word in t.put(k, v) {
                    sink.take(word)
                }
            }
            if plan.n == plan.entries.len() {
                for word in t.put(plan.entries[0].2, 0) {
                    sink.take(word)
                }
            }
            for &j in &plan.order {
                let (k, v, _) = plan.entries[j];
                for word in t.put(k, !v) {
                    sink.take(word)
                }
            }
        }
        Churn => {
            for &j in &plan.order {
                let (k, v, miss) = plan.entries[j];
                for word in t.remove(k) {
                    sink.take(word)
                }
                for word in t.remove(miss) {
                    sink.take(word)
                }
                for word in t.put(k, v) {
                    sink.take(word)
                }
            }
        }
    });
    out.ticks = t.ticks() - before;
    let expected = plan
        .entries
        .iter()
        .map(|&(k, v, _)| (k, if plan.task == Fill { !v } else { v }))
        .collect();
    assert_eq!(t.state(), expected);
    out
}

fn run(plan: &Plan, side: Side, reps: usize, trace: bool, matched: bool) -> Outcome {
    if side == Side::Trame {
        let mut bytes = vec![0; plan.n * 32];
        {
            let mut regions = [Region::owned(&mut bytes, 8).unwrap()];
            let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
            let p = m.base(0).unwrap();
            plan.seed(&mut Guest(&mut m, p, plan.n as u64));
        }
        let mut regions = [if plan.task == Read {
            Region::input(&bytes, 8).unwrap()
        } else {
            Region::owned(&mut bytes, 8).unwrap()
        }];
        let mut m = Machine::<false>::new(&mut regions, u64::MAX).unwrap();
        let p = m.base(0).unwrap();
        timed(plan, &mut Guest(&mut m, p, plan.n as u64), reps, trace)
    } else if matched {
        let mut t = Robin(vec![[0; 4]; plan.n]);
        plan.seed(&mut t);
        timed(plan, &mut t, reps, trace)
    } else {
        let mut t = Standard(HashMap::with_capacity(plan.n), plan.n);
        let reserved = t.0.capacity();
        plan.seed(&mut t);
        let out = timed(plan, &mut t, reps, trace);
        assert!(reserved >= plan.n);
        out
    }
}

fn snapshot(slots: impl Iterator<Item = [u64; 4]>) -> BTreeMap<u64, u64> {
    let mut state = BTreeMap::new();
    for [tag, k, v, _] in slots {
        assert!(tag <= 1);
        if tag == 1 {
            assert_eq!(state.insert(k, v), None);
        }
    }
    state
}

struct Guest<'a, 'b, 'c>(&'a mut Machine<'b, 'c, false>, Ptr, u64);
impl Table for Guest<'_, '_, '_> {
    fn clear(&mut self) -> u64 {
        robin_map::v_clear(self.0, self.1, self.2).unwrap().0.into()
    }
    fn get(&mut self, k: u64) -> [u64; 2] {
        let (s, v) = robin_map::v_get(self.0, self.1, self.2, k).unwrap();
        [s.into(), v]
    }
    fn put(&mut self, k: u64, v: u64) -> [u64; 3] {
        let (s, b, old) = robin_map::v_put(self.0, self.1, self.2, k, v).unwrap();
        [s.into(), b, old]
    }
    fn remove(&mut self, k: u64) -> [u64; 2] {
        let (s, v) = robin_map::v_remove(self.0, self.1, self.2, k).unwrap();
        [s.into(), v]
    }
    fn state(&self) -> BTreeMap<u64, u64> {
        let (slots, tail) = self.0.bytes(0).unwrap().as_chunks::<32>();
        assert!(tail.is_empty());
        snapshot(slots.iter().map(|slot| {
            std::array::from_fn(|i| u64::from_le_bytes(slot[i * 8..i * 8 + 8].try_into().unwrap()))
        }))
    }
    fn ticks(&self) -> u64 {
        self.0.ticks()
    }
}

struct Standard(HashMap<u64, u64>, usize);
impl Table for Standard {
    fn clear(&mut self) -> u64 {
        self.0.clear();
        0
    }
    fn get(&mut self, k: u64) -> [u64; 2] {
        self.0.get(&k).map_or([1, 0], |&v| [0, v])
    }
    fn put(&mut self, k: u64, v: u64) -> [u64; 3] {
        if self.0.len() == self.1 {
            return self
                .0
                .get_mut(&k)
                .map_or([2, 0, 0], |old| [0, 0, std::mem::replace(old, v)]);
        }
        self.0.insert(k, v).map_or([0, 1, 0], |old| [0, 0, old])
    }
    fn remove(&mut self, k: u64) -> [u64; 2] {
        self.0.remove(&k).map_or([1, 0], |v| [0, v])
    }
    fn state(&self) -> BTreeMap<u64, u64> {
        self.0.iter().map(|(&k, &v)| (k, v)).collect()
    }
}

// Independent safe Rust control. Exactly one four-word slot per logical entry.
// Reserve a vacancy before changing anything, then carry whole slots by swap.
struct Robin(Vec<[u64; 4]>);
impl Robin {
    fn next(&self, j: usize) -> usize {
        if j + 1 == self.0.len() { 0 } else { j + 1 }
    }
    fn find(&self, k: u64) -> Option<usize> {
        let c = self.0.len() as u64;
        let mut i = (k % c) as usize;
        for d in 0..c {
            let [tag, key, _, distance] = self.0[i];
            if tag == 0 || distance < d {
                break;
            }
            if key == k {
                return Some(i);
            }
            i = self.next(i);
        }
        None
    }
}
impl Table for Robin {
    fn clear(&mut self) -> u64 {
        for slot in &mut self.0 {
            slot[0] = 0
        }
        0
    }
    fn get(&mut self, k: u64) -> [u64; 2] {
        self.find(k).map_or([1, 0], |i| [0, self.0[i][2]])
    }
    fn put(&mut self, k: u64, v: u64) -> [u64; 3] {
        let c = self.0.len() as u64;
        let mut i = (k % c) as usize;
        let mut start = None;
        for d in 0..c {
            let [tag, key, old, distance] = self.0[i];
            if tag == 0 {
                let (mut j, initial) = start.unwrap_or((i, d));
                let mut carry = [1, k, v, initial];
                while j != i {
                    if self.0[j][3] < carry[3] {
                        std::mem::swap(&mut self.0[j], &mut carry)
                    }
                    carry[3] += 1;
                    j = self.next(j);
                }
                self.0[i] = carry;
                return [0, 1, 0];
            }
            if key == k {
                self.0[i][2] = v;
                return [0, 0, old];
            }
            if distance < d && start.is_none() {
                start = Some((i, d))
            }
            i = self.next(i);
        }
        [2, 0, 0]
    }
    fn remove(&mut self, k: u64) -> [u64; 2] {
        let Some(mut i) = self.find(k) else {
            return [1, 0];
        };
        let v = self.0[i][2];
        for _ in 1..self.0.len() {
            let j = self.next(i);
            let mut entry = self.0[j];
            if entry[0] == 0 || entry[3] == 0 {
                break;
            }
            entry[3] -= 1;
            self.0[i] = entry;
            i = j;
        }
        self.0[i][0] = 0;
        [0, v]
    }
    fn state(&self) -> BTreeMap<u64, u64> {
        snapshot(self.0.iter().copied())
    }
}
