#![forbid(unsafe_code)]
#[path = "../lower/structure.rs"]
mod structure;
use structure::{Group, layout};

fn check(scope: &[Group], edges: &[Vec<usize>], outer: &[usize], seen: &mut Vec<usize>) {
    for (i, g) in scope.iter().enumerate() {
        let mut bound = outer.to_vec();
        bound.extend(scope[i + 1..].iter().map(|next| next.head));
        if g.body.is_empty() {
            assert!(edges[g.head].iter().all(|d| bound.contains(d)));
            seen.push(g.head);
        } else {
            assert_eq!(g.body[0].head, g.head);
            bound.push(g.head);
            check(&g.body, edges, &bound, seen);
        }
    }
}

fn verify(edges: &[Vec<usize>]) -> bool {
    let result = layout(edges);
    assert_eq!(result, legacy::layout(edges), "edges: {edges:?}");
    let Some(groups) = result else {
        return false;
    };
    assert_eq!(groups[0].head, 0);
    let mut seen = vec![];
    check(&groups, edges, &[], &mut seen);
    seen.sort_unstable();
    assert_eq!(seen, (0..edges.len()).collect::<Vec<_>>());
    true
}

#[test]
fn nested_entries_diamonds_duplicate_successors_and_fallbacks() {
    assert!(verify(&[
        vec![1, 5],
        vec![2, 3],
        vec![1, 4],
        vec![4, 4],
        vec![0, 5],
        vec![]
    ]));
    assert!(verify(&[vec![2, 1], vec![1, 3], vec![3], vec![]]));
    assert!(verify(&[vec![0]]));
    assert!(!verify(&[vec![1, 2], vec![2], vec![1, 3], vec![]]));
    assert!(!verify(&[vec![], vec![]]));
    assert!(!verify(&[vec![1]]));
    assert!(!verify(&[vec![usize::MAX]]));
    assert!(!verify(&[vec![1], vec![], vec![3], vec![]]));
    // The full SCC has a single entry, but its interior has two.
    assert!(!verify(&[vec![1, 2], vec![2], vec![0, 1]]));
    assert!(!verify(&[]));
    let chain: Vec<_> = (0..128).map(|i| vec![(i + 1) % 128]).collect();
    assert!(verify(&chain));
    let forward: Vec<_> = (0..128)
        .map(|i| if i < 127 { vec![i + 1, i + 1] } else { vec![] })
        .collect();
    assert!(verify(&forward));
    let oversized: Vec<_> = (0..129).map(|i| vec![(i + 1) % 129]).collect();
    assert!(!verify(&oversized));
}

#[test]
fn nested_loops_reuse_scratch_without_losing_siblings() {
    let mut edges = vec![vec![]; 128];
    for i in 0..127 {
        edges[i].push(i + 1);
        edges[i + 1].push(i);
    }
    edges[127].push(127);
    assert!(verify(&edges));
    let groups = layout(&edges).unwrap();
    let mut group = &groups[0];
    for head in 0..128 {
        assert_eq!(group.head, head);
        assert_eq!(group.body[0].head, head);
        if head < 127 {
            group = &group.body[1];
        }
    }
}

#[test]
fn sibling_priority_uses_smallest_member_instead_of_header() {
    let mut edges = [vec![3, 2], vec![3], vec![4], vec![1, 4], vec![]];
    let groups = layout(&edges).unwrap();
    assert_eq!(
        groups.iter().map(|g| g.head).collect::<Vec<_>>(),
        [0, 3, 2, 4]
    );
    assert_eq!(groups[1].body[1].head, 1);
    edges[0].reverse();
    edges[3].reverse();
    assert_eq!(layout(&edges).unwrap(), groups);
    assert!(verify(&edges));
}

#[test]
fn all_small_graphs_bind_every_transfer_once_or_fall_back() {
    // All directed graphs on four blocks, including self loops.
    let mut structured = 0;
    for pattern in 0u32..=65535 {
        let edges = (0..4)
            .map(|i| {
                (0..4)
                    .filter(|&j| pattern & (1 << (4 * i + j)) != 0)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        structured += usize::from(verify(&edges));
    }
    // Also guard against dropping valid layouts into the dispatcher.
    assert_eq!(structured, 22_784);
}

// Each suffix is a single-entry SCC, including a self-loop at the last node.
fn nested(n: usize) -> Vec<Vec<usize>> {
    (0..n)
        .map(|i| {
            let mut row = vec![(i + 1).min(n - 1)];
            if i > 0 {
                row.push(i - 1);
            }
            row
        })
        .collect()
}

fn reverse_chain(n: usize) -> Vec<Vec<usize>> {
    let mut edges = vec![vec![n - 1], vec![]];
    edges.extend((2..n).map(|i| vec![i - 1]));
    edges
}

#[test]
fn nested_scopes_and_noncanonical_numbering_match_the_original_order() {
    // Both components are ready. The one containing block 1 wins even
    // though its header (4) has a larger number than the other header (2).
    assert!(verify(&[vec![2, 4], vec![4], vec![3], vec![2], vec![1]]));
    assert!(verify(&nested(128)));
    assert!(verify(&reverse_chain(128)));
    let mut irreducible = nested(128);
    irreducible[124].push(126);
    assert!(!verify(&irreducible));
    assert!(!verify(&[vec![], vec![usize::MAX]]));
    assert!(!verify(&vec![(0..128).collect(); 128]));
}

#[test]
fn mixed_control_flow_matches_the_original_planner() {
    // Always include a spanning path, then add forward or backward edges
    // and vary DFS order. Use the same input sequence on 32- and 64-bit hosts.
    let mut state = 0x1af4_7823u32;
    for n in 5..=32 {
        for _ in 0..64 {
            let mut edges = reverse_chain(n);
            for row in &mut edges {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                if state & 1 == 0 {
                    row.push((state >> 8) as usize % n);
                }
                if state & 2 == 0 {
                    row.reverse();
                }
            }
            verify(&edges);
        }
    }
}

#[test]
#[ignore = "local optimized timing comparison, no timing assertions"]
fn planner_timings() {
    use std::{hint::black_box, time::Instant};

    for (name, edges, reps) in [
        (
            "diamond",
            vec![vec![1, 2], vec![3], vec![3], vec![]],
            50_000,
        ),
        (
            "forward_chain_128",
            (0..128)
                .map(|i| if i == 127 { vec![] } else { vec![i + 1] })
                .collect(),
            500,
        ),
        ("reverse_chain_128", reverse_chain(128), 500),
        ("nested_128", nested(128), 20),
    ] {
        assert!(verify(&edges));
        let run = |plan: fn(&[Vec<usize>]) -> Option<Vec<Group>>| {
            let start = Instant::now();
            for _ in 0..reps {
                drop(black_box(plan(black_box(&edges))));
            }
            start.elapsed().as_nanos() / reps
        };
        let mut old = [0; 11];
        let mut new = [0; 11];
        for i in 0..old.len() {
            if i % 2 == 0 {
                old[i] = run(legacy::layout);
                new[i] = run(layout);
            } else {
                new[i] = run(layout);
                old[i] = run(legacy::layout);
            }
        }
        old.sort_unstable();
        new.sort_unstable();
        eprintln!(
            "{name} median ns per plan, original {}, proposed {}",
            old[5], new[5]
        );
    }
}

// The previous transitive-closure algorithm is a regression oracle only.
mod legacy {
    use super::Group;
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
}

#[test]
fn nested_headers_and_component_minimum_ties() {
    // At depth 128, each inner loop is reached by the next higher header.
    let nested: Vec<_> = (0usize..128)
        .map(|i| [i.saturating_sub(1), (i + 1).min(127)].to_vec())
        .collect();
    assert!(verify(&nested));
    assert!(!verify(&[vec![], vec![1, 1]]));
    let self_edges: Vec<_> = (0..128).map(|i| vec![i, (i + 1).min(127)]).collect();
    assert!(verify(&self_edges));
    // The SCC entered at 3 contains 1 and must precede the singleton 2.
    let edges = [vec![2, 3], vec![3], vec![], vec![1]];
    assert!(verify(&edges));
    assert_eq!(layout(&edges).unwrap()[1].head, 3);
}

#[test]
fn seeded_permutations_match_closure_and_rejections() {
    let mut seed = 0xa59c_b301_8796_1c25u64;
    let mut draw = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    for n in [5, 9, 17, 33, 65, 128] {
        for _ in 0..8 {
            let mut order: Vec<_> = (0..n).collect();
            for i in (2..n).rev() {
                order.swap(i, 1 + draw(i));
            }
            let mut edges = vec![vec![]; n];
            for pair in order.windows(2) {
                edges[pair[0]].push(pair[1]);
            }
            assert!(verify(&edges));
            for v in &mut edges {
                v.push(draw(n));
            }
            verify(&edges);
        }
    }
}
