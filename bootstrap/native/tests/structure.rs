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
    let Some(groups) = layout(edges) else {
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
    assert!(!verify(&[]));
    let chain: Vec<_> = (0..128).map(|i| vec![(i + 1) % 128]).collect();
    assert!(verify(&chain));
    assert!(!verify(&vec![vec![0]; 129]));
}

#[test]
fn all_small_graphs_bind_every_transfer_once_or_fall_back() {
    // All directed graphs on four blocks, including self loops.
    for pattern in 0u32..=65535 {
        let edges = (0..4)
            .map(|i| {
                (0..4)
                    .filter(|&j| pattern & (1 << (4 * i + j)) != 0)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        verify(&edges);
    }
}
