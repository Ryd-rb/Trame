//! Recover single-entry loops without duplicating any guest block.
//! The bitset bounds build-time work. Larger or irreducible graphs retain
//! the total block dispatcher. Node 0 is the only function entry.
const LIMIT: usize = u128::BITS as usize;

#[derive(Debug, PartialEq, Eq)]
pub struct Group {
    pub head: usize,
    // Empty for a basic block. The first item of a loop is its own header.
    pub body: Vec<Group>,
}

fn nodes(mut mask: u128) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let i = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        Some(i)
    })
}

pub fn layout(edges: &[Vec<usize>]) -> Option<Vec<Group>> {
    let n = edges.len();
    if n == 0 || n > LIMIT {
        return None;
    }
    let all = u128::MAX >> (LIMIT - n);
    // Forward edges and single-block loops already have the required order.
    // A non-entry block needs an earlier predecessor even if it loops.
    let mut reached = 1u128;
    let mut loops = 0u128;
    if edges.iter().enumerate().all(|(i, dsts)| {
        dsts.iter().all(|&d| {
            if d < i || d >= n {
                return false;
            }
            if d == i {
                loops |= 1 << i;
            } else {
                reached |= 1 << d;
            }
            true
        })
    }) {
        return (reached == all).then(|| {
            (0..n)
                .map(|head| {
                    let body = if loops & (1 << head) != 0 {
                        vec![Group { head, body: vec![] }]
                    } else {
                        vec![]
                    };
                    Group { head, body }
                })
                .collect()
        });
    }
    let mut masks = vec![0u128; 2 * n];
    let (preds, members) = masks.split_at_mut(n);
    for (i, dsts) in edges.iter().enumerate() {
        for &d in dsts {
            *preds.get_mut(d)? |= 1 << i;
        }
    }
    let mut post = Vec::with_capacity(n);
    visit(edges, 0, &mut 0, &mut post);
    if post.len() != n {
        return None;
    }
    Planner {
        preds,
        post: &post,
        members,
        heads: [0; LIMIT],
    }
    .order(all, None)
}

// Every destination is validated before DFS. Its depth is bounded by LIMIT.
fn visit(edges: &[Vec<usize>], i: usize, seen: &mut u128, post: &mut Vec<u8>) {
    *seen |= 1 << i;
    for &d in &edges[i] {
        if *seen & (1 << d) == 0 {
            visit(edges, d, seen, post);
        }
    }
    post.push(i as u8);
}

struct Planner<'a> {
    preds: &'a [u128],
    post: &'a [u8],
    // Components are keyed by their lowest member, which need not be the head.
    members: &'a mut [u128],
    heads: [u8; LIMIT],
}

impl Planner<'_> {
    // Kosaraju's second pass. The first DFS order remains valid at every
    // nesting level: a single-entry component is first visited at its head.
    // An excursion outside it can only return to that already visited head.
    // Removing the head thus leaves a DFS forest for the induced scope.
    fn components(&mut self, mut pending: u128) -> Option<u128> {
        let mut keys = 0u128;
        for &root in self.post.iter().rev() {
            if pending & (1 << root) == 0 {
                continue;
            }
            // In reverse postorder no other remaining component can reach
            // this one. Following predecessors finds exactly its members.
            let mut work = 1u128 << root;
            let mut members = 0u128;
            while work != 0 {
                let i = work.trailing_zeros() as usize;
                members |= 1 << i;
                work = (work | self.preds[i]) & pending & !members;
            }
            let mut entries = nodes(members).filter(|&i| i == 0 || self.preds[i] & !members != 0);
            let head = entries.next()?;
            if entries.next().is_some() {
                return None;
            }
            let key = members.trailing_zeros() as usize;
            keys |= 1 << key;
            self.members[key] = members;
            self.heads[key] = head as u8;
            pending &= !members;
            if pending == 0 {
                break;
            }
        }
        Some(keys)
    }

    fn order(&mut self, mut scope: u128, parent: Option<usize>) -> Option<Vec<Group>> {
        let mut keys = self.components(scope)?;
        let mut groups =
            Vec::with_capacity(keys.count_ones() as usize + usize::from(parent.is_some()));
        if let Some(head) = parent {
            groups.push(Group { head, body: vec![] });
        }
        while keys != 0 {
            // Only a head can have incoming edges from another component.
            // Preserve the original smallest-member tie break among sources.
            let key = nodes(keys)
                .find(|&k| self.preds[self.heads[k] as usize] & scope & !self.members[k] == 0)?;
            let head = self.heads[key] as usize;
            let members = self.members[key];
            // Descendants can now reuse these slots. No pending sibling
            // has a key inside this component.
            keys &= !(1 << key);
            scope &= !members;
            let body = if self.preds[head] & members != 0 {
                self.order(members & !(1 << head), Some(head))?
            } else {
                vec![]
            };
            groups.push(Group { head, body });
        }
        Some(groups)
    }
}
