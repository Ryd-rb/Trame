//! Recover single-entry loops without duplicating any guest block.
//! The bitset bounds build-time work. Larger or irreducible graphs retain
//! the total block dispatcher. Node 0 is the only function entry.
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
    if edges.is_empty() || edges.len() > u128::BITS as usize {
        return None;
    }
    let mut preds = vec![0u128; edges.len()];
    let mut succ = vec![0u128; edges.len()];
    for (i, dsts) in edges.iter().enumerate() {
        for &d in dsts {
            *preds.get_mut(d)? |= 1 << i;
            succ[i] |= 1 << d;
        }
    }
    let all = u128::MAX >> (128 - edges.len());
    let mut seen = 0u128;
    let mut pending = 1u128;
    while pending != 0 {
        let i = pending.trailing_zeros() as usize;
        seen |= 1 << i;
        pending = (pending | succ[i]) & !seen;
    }
    if seen != all {
        return None;
    }
    order(&succ, &preds, all)
}

fn order(succ: &[u128], preds: &[u128], scope: u128) -> Option<Vec<Group>> {
    // Transitive closure within this scope only. Back edges to surrounding
    // loop headers become continues, never paths between siblings.
    let mut paths = vec![0u128; succ.len()];
    for i in nodes(scope) {
        paths[i] = (succ[i] & scope) | (1 << i);
    }
    for k in nodes(scope) {
        for i in nodes(scope) {
            if paths[i] & (1 << k) != 0 {
                paths[i] |= paths[k];
            }
        }
    }
    let mut pending = scope;
    let mut groups = vec![];
    while pending != 0 {
        // Choose a source component of the remaining condensation DAG.
        let first = nodes(pending)
            .find(|&i| nodes(pending & !paths[i]).all(|j| paths[j] & (1 << i) == 0))?;
        let members = nodes(paths[first] & pending)
            .filter(|&j| paths[j] & (1 << first) != 0)
            .fold(0u128, |bits, j| bits | (1 << j));
        let mut entries = nodes(members).filter(|&i| i == 0 || preds[i] & !members != 0);
        let head = entries.next()?;
        if entries.next().is_some() {
            return None;
        }
        let mut body = Vec::new();
        if members.count_ones() > 1 || succ[head] & members != 0 {
            body.push(Group { head, body: vec![] });
            body.extend(order(succ, preds, members & !(1 << head))?);
        }
        groups.push(Group { head, body });
        pending &= !members;
    }
    Some(groups)
}
