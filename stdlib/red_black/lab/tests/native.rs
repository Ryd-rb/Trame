#![forbid(unsafe_code)]
extern crate subject;
#[path = "../../checks/tests/common/mod.rs"]
mod common;
use common::*;
use std::collections::BTreeSet;
use trame_native_bootstrap::{Fault, Machine, Observed, Region, Site, red_black as rb};
use trame_systems_ir_provisional::{
    Module,
    ir::{Decl, Term},
    machine::Effect,
};

fn invoke<const T: bool>(
    q: Call,
    m: &mut Machine<'_, '_, T>,
    offset: usize,
) -> Result<Vec<u64>, Fault> {
    let p = m.off(m.base(0)?, offset as i128)?;
    let Call {
        op,
        c,
        n,
        root,
        key: k,
    } = q;
    if q.edit() {
        let (s, len, top, flag) = if op == "insert" {
            rb::v_insert(m, p, c, n, root, k)?
        } else {
            rb::v_remove(m, p, c, n, root, k)?
        };
        Ok(vec![s.into(), len, top, flag])
    } else {
        let (s, v) = match op {
            "first" => rb::v_first(m, p, c, n, root)?,
            "last" => rb::v_last(m, p, c, n, root)?,
            "lower_bound" => rb::v_lower_bound(m, p, c, n, root, k)?,
            "contains" => rb::v_contains(m, p, c, n, root, k)?,
            _ => panic!("unknown operation"),
        };
        Ok(vec![s.into(), v])
    }
}
#[derive(Debug)]
struct Run {
    answer: Result<Vec<u64>, Fault>,
    ticks: u64,
    sites: Vec<Site>,
    failed: Option<Site>,
    bytes: Vec<u8>,
    marks: Vec<bool>,
}
fn native<const T: bool>(q: Call, b: &[u8], a: Access) -> Run {
    let mut bytes = b.to_vec();
    let mut marks = vec![a.init; b.len()];
    let span = OFFSET..b.len() - OFFSET;
    let r = if !a.init {
        Region::uninitialized(&mut bytes, &mut marks, 8)
    } else if !a.write {
        Region::input(&bytes, 8)
    } else {
        Region::owned(&mut bytes, 8)
    }
    .unwrap()
    .restrict(
        if a.read { span.clone() } else { 0..0 },
        if a.write { span } else { 0..0 },
    )
    .unwrap();
    let mut regions = [r];
    let mut m = Machine::<T>::new(&mut regions, a.fuel).unwrap();
    let answer = invoke(q, &mut m, a.offset);
    Run {
        answer,
        ticks: m.ticks(),
        sites: m.trace().to_vec(),
        failed: m.failed_site(),
        bytes,
        marks,
    }
}
fn compare(src: &Interpreter, q: Call, b: &[u8], a: Access) -> Run {
    let (vm, source_result) = src.run(q, b, a);
    let observed = native::<true>(q, b, a);
    let plain = native::<false>(q, b, a);
    assert!(plain.sites.is_empty());
    assert_eq!(plain.failed, None);
    assert_eq!(observed.answer, plain.answer);
    assert_eq!(observed.ticks, plain.ticks);
    assert_eq!(observed.bytes, plain.bytes);
    assert_eq!(observed.marks, plain.marks);
    assert_eq!(observed.bytes, vm.allocation(1).unwrap().bytes(), "{q:?}");
    match source_result {
        Ok(()) => {
            assert_eq!(observed.answer, Ok(result(&vm)));
            assert_eq!(observed.failed, None);
        }
        Err(error) => {
            let fault = match error.as_str() {
                "contract.effect" | "memory.bounds" => Fault::Access,
                "memory.uninitialized" => Fault::Uninitialized,
                "memory.alignment" => Fault::Alignment,
                "unresolved.step-budget" => Fault::Limit,
                _ => panic!("unexpected source fault {error}"),
            };
            assert_eq!(observed.answer, Err(fault));
            assert_eq!(observed.failed.is_some(), fault != Fault::Limit);
            if let Some(site) = observed.failed {
                assert_eq!(site.observed, Observed::Step);
            }
        }
    };
    assert_eq!(observed.ticks, vm.tick());
    assert_eq!(observed.sites.len(), vm.trace().len());
    for (i, (a, b)) in observed.sites.iter().zip(vm.trace()).enumerate() {
        let word = |bytes: &[u8]| u128::from(u64::from_le_bytes(bytes.try_into().unwrap()));
        let event = match &b.effect {
            Effect::Branch(x) => Observed::Branch(*x),
            Effect::Load(p, v) => {
                Observed::Load(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::Store(p, v) => {
                Observed::Store(p.allocation as usize - 1, p.offset, v.len(), word(v))
            }
            Effect::Call(_) | Effect::Return(_) | Effect::Exit(_) | Effect::None => Observed::Step,
            _ => panic!("outside the closed subset"),
        };
        assert_eq!(
            (a.function, a.site, a.observed),
            (b.function.as_str(), b.site.as_str(), event),
            "{q:?} step {i}"
        );
    }
    observed
}

#[test]
fn exact_replay() {
    let src = Interpreter::new();
    let run = |q: Call, b: &mut [u8]| {
        let obs = compare(&src, q, b, Access::normal(q));
        b.copy_from_slice(&obs.bytes);
        obs.answer.unwrap()
    };
    let mut state = State::new(8);
    for k in [10, 0, u64::MAX, 6, 8, 7, 9, 5, 8, 3] {
        state.change(true, k, run)
    }
    for k in [3, 6, 10, 5, 9, 7, 0, u64::MAX, 8] {
        state.change(false, k, run)
    }
    state.change(true, u64::MAX, run);
    malformed(|q, b| {
        let obs = compare(
            &src,
            q,
            b,
            Access {
                read: false,
                write: false,
                init: false,
                ..Access::normal(q)
            },
        );
        assert!(
            !obs.sites
                .iter()
                .any(|e| matches!(e.observed, Observed::Load(..) | Observed::Store(..)))
        );
        obs.answer.unwrap()
    });
}

#[test]
fn negative_access_and_fuel() {
    let src = Interpreter::new();
    let q = Call {
        op: "insert",
        c: 2,
        n: 0,
        root: 0,
        key: 37,
    };
    let a = Access {
        init: false,
        read: false,
        ..Access::normal(q)
    };
    let b = [0xa5; 96];
    let first = compare(&src, q, &b, a);
    assert_eq!(first.answer, Ok(vec![0, 1, 1, 1]));
    assert!(
        first
            .marks
            .iter()
            .enumerate()
            .all(|(i, &m)| m == (8..48).contains(&i))
    );
    for (access, err) in [
        (Access { write: false, ..a }, Fault::Access),
        (Access { offset: 9, ..a }, Fault::Alignment),
    ] {
        let obs = compare(&src, q, &b, access);
        assert_eq!(obs.answer, Err(err));
        let site = obs.failed.unwrap();
        assert_eq!(
            (site.function, site.site, site.observed),
            ("put", "write_store1", Observed::Step)
        );
    }
    for fuel in [0, 1, first.ticks / 2, first.ticks - 1, first.ticks] {
        let obs = compare(&src, q, &b, Access { fuel, ..a });
        assert_eq!(obs.answer.is_ok(), fuel == first.ticks);
    }
    let query = Call {
        op: "contains",
        n: 1,
        root: 1,
        ..q
    };
    let r = Access::normal(query);
    for (access, err) in [
        (Access { read: false, ..r }, Fault::Access),
        (Access { init: false, ..r }, Fault::Uninitialized),
        (Access { offset: 9, ..r }, Fault::Alignment),
    ] {
        let obs = compare(&src, query, &first.bytes, access);
        assert_eq!(obs.answer, Err(err));
        let site = obs.failed.unwrap();
        assert_eq!(
            (site.function, site.site, site.observed),
            ("get", "read_x", Observed::Step)
        );
    }
    let full = Call {
        op: "first",
        c: CAP_MAX,
        n: 0,
        root: 0,
        key: 0,
    };
    assert_eq!(
        compare(&src, full, &b, Access::normal(full)).answer,
        Ok(vec![1, 0])
    );
}

// Fast untraced calls for the permutation cross product and long histories.
fn fast(q: Call, b: &mut [u8]) -> Vec<u64> {
    let span = OFFSET..b.len() - OFFSET;
    let region = if q.edit() {
        Region::owned(b, 8).unwrap().restrict(span.clone(), span)
    } else {
        Region::input(b, 8).unwrap().restrict(span, 0..0)
    }
    .unwrap();
    let mut regions = [region];
    let mut m = Machine::<false>::new(&mut regions, LIMIT).unwrap();
    invoke(q, &mut m, OFFSET).unwrap()
}

#[test]
fn all_tiny_orders() {
    fn permute(k: &mut [u64], start: usize, out: &mut Vec<Vec<u64>>) {
        if start == k.len() {
            out.push(k.to_vec());
            return;
        }
        for i in start..k.len() {
            k.swap(start, i);
            permute(k, start + 1, out);
            k.swap(start, i)
        }
    }
    let mut permutations = Vec::new();
    permute(&mut [0, 2, 7, 11, u64::MAX], 0, &mut permutations);
    assert_eq!(permutations.len(), 120);
    for ins in &permutations {
        for del in &permutations {
            let mut s = State::new(5);
            for &k in ins {
                s.change(true, k, fast)
            }
            for &k in del {
                s.change(false, k, fast)
            }
        }
    }
}

#[test]
fn histories_and_reuse() {
    for mut x in [1337u64, 0xdd98, 0xdb42, 0x5617] {
        let mut s = State::new(63);
        for _ in 0..2048 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let k = match x % 99 {
                0 => 0,
                1 => u64::MAX,
                j => j * 3,
            };
            s.change(x >> 63 != 0, k, fast);
        }
        while s.root != 0 {
            let k = record(&s.bytes, s.root)[0];
            s.change(false, k, fast);
        }
        for k in 0..63 {
            s.change(true, k, fast)
        }
        for k in (0..63).rev() {
            s.change(false, k, fast)
        }
    }
}

// A side witness comes from the parent's real sibling-field load. When it
// reads the right field (2), the deficit is on the left (1), and conversely.
#[derive(Default)]
struct Coverage {
    edges: BTreeSet<(&'static str, &'static str, bool)>,
    cases: BTreeSet<(u64, &'static str)>,
    kinds: BTreeSet<&'static str>,
    counts: [u64; 8],
}
impl Coverage {
    fn call(&mut self, q: Call, b: &mut [u8]) -> Vec<u64> {
        let obs = native::<true>(q, b, Access::normal(q));
        let out = obs.answer.unwrap();
        let mut next_sibling = false;
        let mut side = 0;
        let mut rotations = 0;
        let mut copy = false;
        for site in obs.sites {
            let Site {
                function: f,
                site: s,
                observed: e,
            } = site;
            if let Observed::Branch(bit) = e {
                self.edges.insert((f, s, bit));
            }
            if (f, s) == ("repair", "deficit_sib") {
                next_sibling = true
            }
            if next_sibling && let Observed::Load(_, pos, 8, _) = e {
                let field = ((pos - OFFSET as u64) % 40) / 8;
                assert!((1..=2).contains(&field));
                side = 3 - field;
                next_sibling = false;
            }
            if f == "repair"
                && let Observed::Branch(bit) = e
            {
                let case = match (s, bit) {
                    ("deficit_end", true) => Some("red sibling"),
                    ("inspect_end", true) => Some("far red"),
                    ("near_end", true) => Some("near only"),
                    ("near_end", false) => Some("two black"),
                    _ => None,
                };
                if let Some(name) = case {
                    assert_ne!(side, 0);
                    self.cases.insert((side, name));
                }
            }
            if (f, s) == ("turn", "pivot_high") {
                rotations += 1
            }
            if (f, s) == ("compact", "move_key") {
                copy = true
            }
            if q.edit() {
                self.counts[0] += 1;
                self.counts[1] += u64::from(matches!(e, Observed::Load(..)));
                self.counts[2] += u64::from(matches!(e, Observed::Store(..)));
                self.counts[3] += u64::from(f == "address");
                self.counts[4] += u64::from(f == "turn");
                self.counts[5] += u64::from(f == "compact");
            }
        }
        assert!(rotations <= if q.op == "remove" { 3 } else { 2 });
        self.counts[6] += rotations;
        self.counts[7] += u64::from(copy);
        if q.op == "remove" && out[0] == 0 {
            let id = (1..=q.n).find(|&i| record(b, i)[0] == q.key).unwrap();
            let [_, l, r, up, color] = record(b, id);
            let kind = match (l, r) {
                (0, 0) if color == 1 => "red leaf",
                (0, 0) if up != 0 => "black leaf",
                (0, 0) => "singleton",
                (0, _) | (_, 0) if up == 0 => "root with child",
                (0, _) | (_, 0) => "one child",
                _ if record(b, r)[1] == 0 => "adjacent",
                _ => "deep successor",
            };
            self.kinds.insert(kind);
            if q.root == q.n
                && id != q.root
                && out[2] == id
                && record(&obs.bytes, id)[0] == record(b, q.root)[0]
            {
                self.kinds.insert("moved root");
            }
        }
        b.copy_from_slice(&obs.bytes);
        out
    }
}

#[test]
fn branch_witnesses_and_profile() {
    let mut cov = Coverage::default();
    malformed(|q, b| cov.call(q, b));
    for (a, d) in [
        (vec![1, 3, 2], vec![1, 2, 3]),
        (vec![8, 4, 12, 10, 14, 9, 11], vec![8, 10, 9, 4, 11, 12, 14]),
        (vec![3, 1, 2], vec![2, 3, 1]),
        (vec![1, 2, 4, 3], vec![1, 2, 4, 3]),
        (vec![4, 3, 1, 2], vec![4, 3, 1, 2]),
    ] {
        let mut state = State::new(a.len());
        for &k in &a {
            state.change(true, k, |q, b| cov.call(q, b))
        }
        state.change(true, a[0], |q, b| cov.call(q, b));
        state.change(true, 99, |q, b| cov.call(q, b));
        state.change(false, 99, |q, b| cov.call(q, b));
        for k in d {
            state.change(false, k, |q, b| cov.call(q, b))
        }
    }
    for rev in [false, true] {
        let mut s = State::new(32);
        for add in [true, false] {
            for i in 0..32 {
                s.change(add, if rev { 31 - i } else { i }, |q, b| cov.call(q, b))
            }
        }
    }
    let mut x = 417u64;
    for _ in 0..6 {
        let mut s = State::new(23);
        let mut keys: Vec<u64> = (0..23).collect();
        for add in [true, false] {
            for j in (1..keys.len()).rev() {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
                keys.swap(j, (x >> 32) as usize % (j + 1));
            }
            for &k in &keys {
                s.change(add, k, |q, b| cov.call(q, b))
            }
        }
    }
    println!(
        "outcomes={} cases={:?} forms={:?} edit counts={:?}",
        cov.edges.len(),
        cov.cases,
        cov.kinds,
        cov.counts
    );
    for side in [1, 2] {
        for case in ["red sibling", "two black", "near only", "far red"] {
            assert!(cov.cases.contains(&(side, case)), "{side} {case}")
        }
    }
    for kind in [
        "red leaf",
        "black leaf",
        "root with child",
        "adjacent",
        "deep successor",
        "moved root",
    ] {
        assert!(cov.kinds.contains(kind), "{kind}")
    }
    let mut missing = Vec::new();
    for d in Module::decode(subject::source("red_black")).unwrap().decls {
        if let Decl::Function(f) = d {
            for block in f.blocks {
                if matches!(block.term, Term::If(..)) {
                    for bit in [true, false] {
                        if !cov.edges.iter().any(|&(name, site, out)| {
                            name == f.name && site == block.site && out == bit
                        }) {
                            missing.push((f.name.clone(), block.site.clone(), bit))
                        }
                    }
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}
