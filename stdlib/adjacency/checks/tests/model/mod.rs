//! Independent ordered rows and a separate reachability relation.
use std::collections::{BTreeSet, VecDeque};

pub fn words(bytes: &[u8]) -> Vec<u64> {
    assert!(bytes.len().is_multiple_of(8));
    bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|w| u64::from_le_bytes(*w))
        .collect()
}

pub struct Model {
    rows: Vec<Vec<usize>>,
    pairs: BTreeSet<(usize, usize)>,
    cap: usize,
}

impl Model {
    pub fn new(n: usize, cap: usize) -> Self {
        Self {
            rows: vec![vec![]; n],
            pairs: BTreeSet::new(),
            cap,
        }
    }

    pub fn update(&mut self, add: bool, u: usize, v: usize) -> (u16, u64) {
        if u >= self.rows.len() || v >= self.rows.len() {
            return (1, 0);
        }
        let row = &mut self.rows[u];
        if add {
            if row.contains(&v) {
                return (0, 0);
            }
            if self.pairs.len() == self.cap {
                return (2, 0);
            }
            row.insert(0, v);
            assert!(self.pairs.insert((u, v)));
        } else if let Some(i) = row.iter().position(|&x| x == v) {
            row.remove(i);
            assert!(self.pairs.remove(&(u, v)));
        } else {
            return (1, 0);
        }
        (0, 1)
    }

    pub fn partition(&self, graph: &[u64]) {
        let n = self.rows.len();
        assert_eq!(graph.len(), 2 + n + 2 * self.cap);
        assert_eq!(graph[1], self.pairs.len() as u64);
        let mut used = vec![false; self.cap + 1];
        for (u, row) in self.rows.iter().enumerate() {
            let mut id = graph[u + 2] as usize;
            let mut neighbors = BTreeSet::new();
            for &v in row {
                assert!((1..=self.cap).contains(&id) && !used[id]);
                used[id] = true;
                let dst = graph[n + 2 * id];
                assert_eq!(dst, v as u64);
                assert!(v < n && neighbors.insert(v) && self.pairs.contains(&(u, v)));
                id = graph[n + 2 * id + 1] as usize;
            }
            assert_eq!(id, 0);
        }
        let mut free = graph[0] as usize;
        for _ in self.pairs.len()..self.cap {
            assert!((1..=self.cap).contains(&free) && !used[free]);
            used[free] = true;
            free = graph[n + 2 * free + 1] as usize;
        }
        assert_eq!(free, 0);
        assert!(used[1..].iter().all(|&x| x));
    }

    pub fn traversal(
        &self,
        start: usize,
        got: (u16, u64),
        d: &[u64],
        q: &[u64],
        old: (&[u64], &[u64]),
    ) {
        let n = self.rows.len();
        let mut dist = vec![u64::MAX; n];
        dist[start] = 0;
        let mut todo = VecDeque::from([start]);
        let mut order = vec![];
        while let Some(u) = todo.pop_front() {
            order.push(u as u64);
            for &v in &self.rows[u] {
                if dist[v] == u64::MAX {
                    dist[v] = dist[u] + 1;
                    todo.push_back(v);
                }
            }
        }
        // Fixed point on unordered pairs, with no row iteration or FIFO.
        let mut reached = BTreeSet::from([start]);
        loop {
            let count = reached.len();
            for &(u, v) in &self.pairs {
                if reached.contains(&u) {
                    reached.insert(v);
                }
            }
            if reached.len() == count {
                break;
            }
        }
        assert_eq!(got, (0, order.len() as u64));
        assert_eq!(&d[..n], dist);
        assert_eq!(&q[..order.len()], order);
        assert_eq!(&d[n..], &old.0[n..]);
        assert_eq!(&q[order.len()..], &old.1[order.len()..]);
        assert_eq!(
            reached,
            q[..order.len()].iter().map(|&v| v as usize).collect()
        );
    }
}
