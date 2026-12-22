// Independent Rust comparison. Keep the 512-byte stride and the same column
// offsets. On overflow assemble at most 17 entries on the Rust stack.
type Page = [u64; 64];
struct Pages {
    pool: Vec<Page>,
    root: u64,
    free: u64,
    live: u64,
    len: u64,
}
impl std::ops::Index<u64> for Pages {
    type Output = Page;
    fn index(&self, id: u64) -> &Page {
        &self.pool[id as usize - 1]
    }
}
impl std::ops::IndexMut<u64> for Pages {
    fn index_mut(&mut self, id: u64) -> &mut Page {
        &mut self.pool[id as usize - 1]
    }
}
impl Pages {
    fn new(c: usize) -> Self {
        Self {
            pool: vec![[0; 64]; c],
            root: 0,
            free: 0,
            live: 0,
            len: 0,
        }
    }
    fn clear(&mut self) {
        self.root = 0;
        self.live = 0;
        self.len = 0;
        self.free = 0;
        for id in (1..=self.pool.len() as u64).rev() {
            let next = self.free;
            self[id][..4].copy_from_slice(&[0, 0, 0, next]);
            self.free = id;
        }
    }
    fn alloc(&mut self, kind: u64, parent: u64) -> u64 {
        let x = self.free;
        self.free = self[x][3];
        self.live += 1;
        self[x][..4].copy_from_slice(&[kind, 0, parent, 0]);
        x
    }
    fn retire(&mut self, x: u64) {
        let head = self.free;
        self[x][..4].copy_from_slice(&[0, 0, 0, head]);
        self.free = x;
        self.live -= 1;
    }
    fn keys(&self, x: u64) -> &[u64] {
        &self[x][4..4 + self[x][1] as usize]
    }
    fn seek(&self, k: u64) -> (u64, usize) {
        let mut x = self.root;
        if x == 0 {
            return (0, 0);
        }
        while self[x][0] == 2 {
            let i = self.keys(x).partition_point(|&v| v <= k);
            x = self[x][19 + i];
        }
        (x, self.keys(x).partition_point(|&v| v < k))
    }
    fn pos(&self, p: u64, x: u64) -> usize {
        self[p][19..20 + self[p][1] as usize]
            .iter()
            .position(|&id| id == x)
            .unwrap()
    }
    fn lookup(&self, k: u64) -> Option<u64> {
        let (x, i) = self.seek(k);
        (x != 0 && self.keys(x).get(i) == Some(&k)).then(|| self[x][19 + i])
    }
    fn scan(&self, lo: u64, hi: u64, keys: &mut [u64], values: &mut [u64]) -> (u16, u64) {
        if lo > hi {
            return (1, 0);
        }
        let (start, begin) = self.seek(lo);
        let (mut x, mut i, mut n) = (start, begin, 0);
        while x != 0 {
            let ks = self.keys(x);
            let take = ks[i..].partition_point(|&k| k <= hi);
            n += take;
            if i + take < ks.len() {
                break;
            }
            x = self[x][3];
            i = 0;
        }
        if n > keys.len() {
            return (2, 0);
        }
        x = start;
        i = begin;
        let mut j = 0;
        while j < n {
            let take = (self.keys(x).len() - i).min(n - j);
            keys[j..j + take].copy_from_slice(&self[x][4 + i..4 + i + take]);
            values[j..j + take].copy_from_slice(&self[x][19 + i..19 + i + take]);
            j += take;
            x = self[x][3];
            i = 0;
        }
        (0, n as u64)
    }
    fn insert(&mut self, k: u64, v: u64) -> (u16, u64, u64) {
        let (mut x, mut i) = self.seek(k);
        if x != 0 && self.keys(x).get(i) == Some(&k) {
            return (0, 0, std::mem::replace(&mut self[x][19 + i], v));
        }
        let mut top = x;
        let mut need = 0;
        while top != 0 && self[top][1] == 15 {
            need += 1;
            top = self[top][2];
        }
        need += u64::from(top == 0);
        if self.live + need > self.pool.len() as u64 {
            return (2, 0, 0);
        }
        if x == 0 {
            x = self.alloc(1, 0);
            self.root = x;
        }
        self.len += 1;
        let (mut key, mut item) = (k, v);
        loop {
            let kind = self[x][0];
            let d = (kind - 1) as usize;
            let n = self[x][1] as usize;
            if n < 15 {
                let b = &mut self[x];
                b.copy_within(4 + i..4 + n, 5 + i);
                b.copy_within(19 + d + i..19 + d + n, 20 + d + i);
                b[4 + i] = key;
                b[19 + d + i] = item;
                b[1] += 1;
                return (0, 1, 0);
            }
            let parent = self[x][2];
            let y = self.alloc(kind, parent);
            let mut keys = [0; 16];
            let mut items = [0; 17];
            keys[..i].copy_from_slice(&self.keys(x)[..i]);
            keys[i] = key;
            keys[i + 1..].copy_from_slice(&self.keys(x)[i..]);
            let j = i + d;
            items[..j].copy_from_slice(&self[x][19..19 + j]);
            items[j] = item;
            items[j + 1..16 + d].copy_from_slice(&self[x][19 + j..34 + d]);
            self[x][1] = (8 - d) as u64;
            self[y][1] = 8;
            self[x][4..12 - d].copy_from_slice(&keys[..8 - d]);
            self[y][4..12].copy_from_slice(&keys[8..]);
            self[x][19..27].copy_from_slice(&items[..8]);
            self[y][19..27 + d].copy_from_slice(&items[8..16 + d]);
            if d == 0 {
                self[y][3] = self[x][3];
                self[x][3] = y;
            } else {
                for &child in &items[8..] {
                    self[child][2] = y;
                }
            }
            key = keys[8 - d];
            item = y;
            if parent == 0 {
                let r = self.alloc(2, 0);
                self[r][1] = 1;
                self[r][4] = key;
                self[r][19] = x;
                self[r][20] = y;
                self[x][2] = r;
                self[y][2] = r;
                self.root = r;
                return (0, 1, 0);
            }
            i = self.pos(parent, x);
            x = parent;
        }
    }
    fn take(&mut self, k: u64) -> Option<u64> {
        let (mut x, i) = self.seek(k);
        if x == 0 || self.keys(x).get(i) != Some(&k) {
            return None;
        }
        let old = self[x][19 + i];
        let n = self.keys(x).len();
        self[x].copy_within(5 + i..4 + n, 4 + i);
        self[x].copy_within(20 + i..19 + n, 19 + i);
        self[x][1] -= 1;
        self.len -= 1;
        if i == 0 && n > 1 {
            let mut sub = x;
            while self[sub][2] != 0 {
                let p = self[sub][2];
                let j = self.pos(p, sub);
                if j != 0 {
                    self[p][3 + j] = self[x][4];
                    break;
                }
                sub = p;
            }
        }
        loop {
            let p = self[x][2];
            let d = (self[x][0] - 1) as usize;
            if p == 0 {
                if self[x][1] == 0 {
                    self.root = if d == 0 { 0 } else { self[x][19] };
                    if self.root != 0 {
                        let r = self.root;
                        self[r][2] = 0;
                    }
                    self.retire(x);
                }
                break;
            }
            if self[x][1] as usize + d >= 8 {
                break;
            }
            let j = self.pos(p, x);
            let last = self.keys(p).len();
            let use_left = j > 0 && (j == last || self[self[p][18 + j]][1] as usize + d > 8);
            let s = j - usize::from(use_left);
            let l = self[p][19 + s];
            let r = self[p][20 + s];
            let a = self.keys(l).len();
            let b = self.keys(r).len();
            let sep = self[p][4 + s];
            if a + d > 8 {
                let child = self[l][18 + a + d];
                self[r].copy_within(4..4 + b, 5);
                self[r].copy_within(19..19 + b + d, 20);
                self[r][19] = child;
                self[r][4] = if d == 1 {
                    self[child][2] = r;
                    sep
                } else {
                    self[l][3 + a]
                };
                self[p][4 + s] = self[l][3 + a];
                self[l][1] -= 1;
                self[r][1] += 1;
                break;
            }
            if b + d > 8 {
                let child = self[r][19];
                self[l][19 + a + d] = child;
                self[l][4 + a] = if d == 1 {
                    self[child][2] = l;
                    sep
                } else {
                    self[r][4]
                };
                self[p][4 + s] = self[r][5 - d];
                self[r].copy_within(5..4 + b, 4);
                self[r].copy_within(20..19 + b + d, 19);
                self[l][1] += 1;
                self[r][1] -= 1;
                break;
            }
            if d == 1 {
                self[l][4 + a] = sep;
            } else {
                self[l][3] = self[r][3];
            }
            for h in 0..b {
                self[l][4 + a + d + h] = self[r][4 + h];
            }
            for h in 0..b + d {
                let child = self[r][19 + h];
                self[l][19 + a + d + h] = child;
                if d == 1 {
                    self[child][2] = l;
                }
            }
            self[l][1] += (b + d) as u64;
            self[p].copy_within(5 + s..4 + last, 4 + s);
            self[p].copy_within(21 + s..20 + last, 20 + s);
            self[p][1] -= 1;
            self.retire(r);
            x = p;
        }
        Some(old)
    }
}
