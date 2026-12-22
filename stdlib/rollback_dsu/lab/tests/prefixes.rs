//! Exhaust small histories against direct component labels. No parent walk
//! or undo log is used by this model. Every live depth owns a full partition.
#![forbid(unsafe_code)]
use trame_native_bootstrap::{Machine, Region, rollback_dsu as d};

#[derive(Clone, Copy, Debug)]
enum Action {
    Snap,
    Join(usize, usize),
    Back(usize),
}
use Action::*;

#[derive(Clone)]
struct State {
    n: usize,
    c: usize,
    bytes: [Vec<u8>; 3],
    versions: Vec<Vec<usize>>,
}
fn count(row: &[usize], class: usize) -> usize {
    row.iter().filter(|&&id| id == class).count()
}
fn word(bytes: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(bytes[8 * i..8 * i + 8].try_into().unwrap())
}
impl State {
    fn new(n: usize, c: usize) -> Self {
        let mut bytes = [
            vec![0xaa; 8 * n.max(1)],
            vec![0xbb; 8 * n.max(1)],
            vec![0xcc; 32 * c.max(1)],
        ];
        let [p, s, _] = &mut bytes;
        let mut regions = [
            Region::owned(p, 8)
                .unwrap()
                .restrict(0..0, 0..n * 8)
                .unwrap(),
            Region::owned(s, 8)
                .unwrap()
                .restrict(0..0, 0..n * 8)
                .unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut regions, 2_000).unwrap();
        let (p, s) = (m.base(0).unwrap(), m.base(1).unwrap());
        assert_eq!(d::v_init(&mut m, p, s, n as u64), Ok((0,)));
        Self {
            n,
            c,
            bytes,
            versions: vec![(0..n).collect()],
        }
    }
    fn observe(&self) {
        let n = self.n as u64;
        let labels = self.versions.last().unwrap();
        let mut regions = [
            Region::input(&self.bytes[0], 8).unwrap(),
            Region::input(&self.bytes[1], 8).unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut regions, 20_000).unwrap();
        let (p, s) = (m.base(0).unwrap(), m.base(1).unwrap());
        assert_eq!(d::v_find(&mut m, p, s, n, n), Ok((1, 0)));
        for i in 0..n {
            let r = labels[i as usize];
            assert_eq!(d::v_find(&mut m, p, s, n, i), Ok((0, r as u64)));
            assert_eq!(
                d::v_component_size(&mut m, p, s, n, i),
                Ok((0, count(labels, r) as u64))
            );
            for j in 0..n {
                assert_eq!(
                    d::v_same(&mut m, p, s, n, i, j),
                    Ok((0, u64::from(r == labels[j as usize])))
                );
            }
        }
    }
    fn act(&mut self, action: Action) {
        let t = self.versions.len() - 1;
        let n = self.n as u64;
        let c = self.c as u64;
        let depth = t as u64;
        let before = self.bytes.clone();
        let [p, s, h] = &mut self.bytes;
        let mut regions = [
            Region::owned(p, 8).unwrap(),
            Region::owned(s, 8).unwrap(),
            Region::owned(h, 8)
                .unwrap()
                .restrict(0..32 * t, 32 * t..32 * self.c)
                .unwrap(),
        ];
        let mut m = Machine::<false>::new(&mut regions, 3_000).unwrap();
        let (p, s, h) = (m.base(0).unwrap(), m.base(1).unwrap(), m.base(2).unwrap());
        let mut changed = false;
        match action {
            Snap => assert_eq!(d::v_snapshot(&mut m, depth), Ok((0, depth))),
            Back(k) => {
                let got = d::v_rollback(&mut m, p, s, h, n, c, depth, k as u64).unwrap();
                if k > t {
                    assert_eq!(got, (1, depth, 0));
                } else {
                    assert_eq!(got, (0, k as u64, (t - k) as u64));
                    self.versions.truncate(k + 1);
                    changed = k != t;
                }
                assert_eq!(self.bytes[2], before[2]);
            }
            Join(i, j) => {
                let got = d::v_union(&mut m, p, s, h, n, c, depth, i as u64, j as u64).unwrap();
                let row = &self.versions[t];
                let (x, y) = (row[i], row[j]);
                if x == y {
                    assert_eq!(got, (0, depth, 0));
                } else if t == self.c {
                    assert_eq!(got, (2, depth, 0));
                } else {
                    assert_eq!(got, (0, depth + 1, 1));
                    let (l, w) = if count(row, x) < count(row, y) {
                        (x, y)
                    } else {
                        (y, x)
                    };
                    let after = row.iter().map(|&id| if id == l { w } else { id }).collect();
                    let mut expected = before[2].clone();
                    for (k, v) in [l, w, count(row, w), l].into_iter().enumerate() {
                        let start = 32 * t + 8 * k;
                        expected[start..start + 8].copy_from_slice(&(v as u64).to_le_bytes());
                    }
                    assert_eq!(self.bytes[2], expected);
                    self.versions.push(after);
                    changed = true;
                }
            }
        }
        if !changed {
            assert_eq!(before, self.bytes);
        }
        self.observe();
    }
}

fn exhaust(state: &State, left: usize) -> usize {
    if left == 0 {
        return 1;
    }
    let mut nodes = 1;
    let n = state.n;
    let actions = std::iter::once(Snap)
        .chain((0..n).flat_map(|i| (0..n).map(move |j| Join(i, j))))
        .chain((0..=state.c + 1).map(Back));
    for action in actions {
        let mut next = state.clone();
        next.act(action);
        nodes += exhaust(&next, left - 1);
    }
    nodes
}

#[test]
fn all_prefixes() {
    for (n, c, depth) in [
        (0, 0, 4),
        (1, 0, 5),
        (2, 0, 4),
        (2, 1, 5),
        (3, 1, 4),
        (3, 2, 4),
    ] {
        let start = State::new(n, c);
        start.observe();
        let nodes = exhaust(&start, depth);
        let width = n * n + c + 3;
        assert_eq!(
            nodes,
            (0..=depth).map(|k| width.pow(k as u32)).sum::<usize>()
        );
        println!("n={n} c={c} depth={depth} prefixes={nodes}");
    }
}

#[test]
fn same_depth_after_a_fork() {
    let mut a = State::new(6, 5);
    for action in [
        Join(3, 2),
        Snap,
        Join(0, 1),
        Join(1, 2),
        Snap,
        Join(4, 5),
        Join(5, 2),
        Back(1),
        Join(5, 4),
        Join(2, 4),
        Back(3),
        Back(1),
        Join(1, 2),
        Back(0),
    ] {
        a.act(action);
    }
    for i in 0..6 {
        assert_eq!(word(&a.bytes[0], i), i as u64);
        assert_eq!(word(&a.bytes[1], i), 1);
    }
}

#[test]
fn only_written_history_bytes_become_readable() {
    let (mut p, mut s, mut h) = ([0; 24], [0; 24], [9; 64]);
    let mut marks = [true; 64];
    {
        let mut r = [
            Region::owned(&mut p, 8).unwrap(),
            Region::owned(&mut s, 8).unwrap(),
            Region::uninitialized(&mut h, &mut marks, 8).unwrap(),
        ];
        let mut g = Machine::<true>::new(&mut r, 2000).unwrap();
        let (p, s, h) = (g.base(0).unwrap(), g.base(1).unwrap(), g.base(2).unwrap());
        assert_eq!(d::v_init(&mut g, p, s, 3), Ok((0,)));
        assert_eq!(d::v_union(&mut g, p, s, h, 3, 2, 0, 0, 1), Ok((0, 1, 1)));
        assert_eq!(d::v_rollback(&mut g, p, s, h, 3, 2, 1, 0), Ok((0, 0, 1)));
    }
    assert!(marks[..32].iter().all(|&b| b));
    assert!(marks[32..].iter().all(|&b| !b));
    assert_eq!(&h[32..], &[9; 32]);
}
