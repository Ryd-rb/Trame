use super::*;
use std::collections::VecDeque;
use trame_systems_ir_provisional::machine::Effect;

fn out(machine: &Machine) -> Vec<u64> {
    machine
        .result(0)
        .unwrap()
        .iter()
        .map(|value| match value {
            Data::Int(_, value) => value.to_string().parse().unwrap(),
            _ => panic!("integer result required"),
        })
        .collect()
}
fn words(machine: &Machine, id: u64) -> Vec<u64> {
    let bytes = machine.allocation(id).unwrap().bytes();
    bytes[8..bytes.len() - 8]
        .as_chunks::<8>()
        .0
        .iter()
        .map(|word| u64::from_le_bytes(*word))
        .collect()
}
fn shortest(o: &[u64], e: &[u64], w: &[u64], start: u64, capacity: usize) -> Machine {
    execute(
        "weighted_csr",
        "dijkstra",
        vec![
            pointer(1),
            pointer(2),
            pointer(3),
            uint(o.len() as u64 - 1),
            uint(e.len() as u64),
            uint(start),
            pointer(4),
            pointer(5),
            pointer(6),
            uint(capacity as u64),
        ],
        &[
            o.to_vec(),
            e.to_vec(),
            w.to_vec(),
            vec![123; capacity],
            vec![456; capacity],
            vec![789; capacity],
        ],
        true,
        true,
    )
    .unwrap()
}
fn topo(o: &[u64], e: &[u64], capacity: usize) -> Machine {
    execute(
        "weighted_csr",
        "topo",
        vec![
            pointer(1),
            pointer(2),
            uint(o.len() as u64 - 1),
            uint(e.len() as u64),
            pointer(3),
            pointer(4),
            uint(capacity as u64),
        ],
        &[
            o.to_vec(),
            e.to_vec(),
            vec![123; capacity],
            vec![456; capacity],
        ],
        true,
        true,
    )
    .unwrap()
}
fn rng(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed >> 17
}
// Repeated edge relaxation in u128 is independent of the Trame vertex-selection algorithm.
fn bellman(o: &[u64], e: &[u64], w: &[u64], start: usize) -> Vec<Option<u128>> {
    let n = o.len() - 1;
    let mut distance = vec![None; n];
    distance[start] = Some(0);
    for _ in 0..n {
        let before = distance.clone();
        for u in 0..n {
            if let Some(cost) = before[u] {
                for i in o[u] as usize..o[u + 1] as usize {
                    let v = e[i] as usize;
                    let candidate = cost + u128::from(w[i]);
                    if distance[v].is_none_or(|old| candidate < old) {
                        distance[v] = Some(candidate);
                    }
                }
            }
        }
        if distance == before {
            break;
        }
    }
    distance
}
fn check_shortest(o: &[u64], e: &[u64], w: &[u64], start: usize) {
    let n = o.len() - 1;
    let machine = shortest(o, e, w, start as u64, n + 2);
    for event in machine.trace() {
        if let Effect::Store(pointer, _) = &event.effect {
            assert!((4..=6).contains(&pointer.allocation));
        }
    }
    let expected = bellman(o, e, w, start);
    assert_eq!(out(&machine), [0, expected.iter().flatten().count() as u64]);
    let d = words(&machine, 4);
    let p = words(&machine, 5);
    let s = words(&machine, 6);
    for v in 0..n {
        assert_eq!(d[v], expected[v].map_or(u64::MAX, |value| value as u64));
        assert_eq!(s[v], if expected[v].is_some() { 2 } else { 0 });
        if expected[v].is_none() {
            assert_eq!(p[v], u64::MAX);
            continue;
        }
        // Every predecessor chain reaches the source in at most n-1 steps and has exact cost.
        let mut u = v;
        let mut steps = 0;
        let mut cost = 0u128;
        while u != start {
            assert!(steps < n);
            let prev = p[u] as usize;
            assert!(prev < n);
            let weight = (o[prev] as usize..o[prev + 1] as usize)
                .filter(|i| e[*i] as usize == u)
                .map(|i| w[i])
                .find(|weight| u128::from(d[prev]) + u128::from(*weight) == u128::from(d[u]))
                .unwrap();
            cost += u128::from(weight);
            u = prev;
            steps += 1;
        }
        assert_eq!(cost, expected[v].unwrap());
    }
    assert_eq!(&d[n..], &[123, 123]);
    assert_eq!(&p[n..], &[456, 456]);
    assert_eq!(&s[n..], &[789, 789]);
    assert_eq!(p[start], start as u64);
    for (id, original) in [(1, o), (2, e), (3, w)] {
        assert_eq!(words(&machine, id), original);
    }
}
#[test]
fn source_validates() {
    Module::decode(source("weighted_csr"))
        .unwrap()
        .validate(&contracts("weighted_csr"))
        .unwrap();
}

#[test]
fn shortest_against_independent_relaxation_and_path_costs() {
    for n in [1, 2, 7, 17] {
        for trial in 0..4 {
            let mut seed = 99 + trial;
            let mut o = vec![0];
            let mut e = vec![];
            let mut w = vec![];
            for u in 0..n {
                for _ in 0..n / 2 + 1 {
                    if trial == 0 && u == n - 1 {
                        continue;
                    }
                    e.push(rng(&mut seed) % n as u64);
                    w.push(rng(&mut seed) % 23);
                }
                o.push(e.len() as u64);
            }
            for start in 0..n {
                check_shortest(&o, &e, &w, start);
            }
        }
    }
    check_shortest(
        &[0, 4, 6, 6, 6],
        &[0, 1, 1, 2, 0, 2],
        &[0, 0, 3, 7, 0, 0],
        0,
    );
    check_shortest(&[0, 1, 2, 2], &[1, 2], &[u64::MAX, 0], 0);
    check_shortest(&[0, 1, 2, 2], &[1, 2], &[u64::MAX - 1, 1], 0);
}

#[test]
fn deterministic_ties_and_zero_cycles() {
    let machine = shortest(&[0, 2, 3, 4, 4], &[2, 1, 3, 3], &[0, 0, 1, 1], 0, 4);
    assert_eq!(words(&machine, 5), [0, 0, 0, 1]);
    let machine = shortest(&[0, 2, 4, 5], &[1, 2, 0, 2, 1], &[0; 5], 0, 3);
    assert_eq!(out(&machine), [0, 3]);
    assert_eq!(words(&machine, 5), [0, 0, 0]);
}

#[test]
fn overflow_is_explicit_with_documented_partial_scratch() {
    let machine = shortest(&[0, 1, 2, 2], &[1, 2], &[u64::MAX, 1], 0, 4);
    assert_eq!(out(&machine), [4, 2]);
    assert_eq!(words(&machine, 4), [0, u64::MAX, u64::MAX, 123]);
    assert_eq!(words(&machine, 5), [0, 0, u64::MAX, 456]);
    assert_eq!(words(&machine, 6), [2, 2, 0, 789]);
    assert_eq!(
        bellman(&[0, 1, 2, 2], &[1, 2], &[u64::MAX, 1], 0)[2],
        Some(u128::from(u64::MAX) + 1)
    );
    // Conservative failure also applies when another representable route exists.
    let machine = shortest(&[0, 2, 3, 3], &[1, 2, 2], &[1, 2, u64::MAX], 0, 3);
    assert_eq!(out(&machine), [4, 2]);
    assert_eq!(words(&machine, 4), [0, 1, 2]);
    assert_eq!(words(&machine, 6), [2, 2, 1]);
    assert_eq!(
        bellman(&[0, 2, 3, 3], &[1, 2, 2], &[1, 2, u64::MAX], 0)[2],
        Some(2)
    );
    // Settled self edges do not form arithmetic candidates.
    check_shortest(&[0, 1, 2], &[1, 1], &[u64::MAX, u64::MAX], 0);
}

fn check_topo(o: &[u64], e: &[u64]) {
    let n = o.len() - 1;
    // Independently materialize adjacency lists and FIFO Kahn order.
    let adjacency: Vec<Vec<usize>> = (0..n)
        .map(|u| {
            e[o[u] as usize..o[u + 1] as usize]
                .iter()
                .map(|v| *v as usize)
                .collect()
        })
        .collect();
    let mut degrees = vec![0; n];
    for v in e {
        degrees[*v as usize] += 1;
    }
    let mut queue: VecDeque<usize> = (0..n).filter(|v| degrees[*v] == 0).collect();
    let mut expected = vec![];
    while let Some(u) = queue.pop_front() {
        expected.push(u as u64);
        for v in &adjacency[u] {
            degrees[*v] -= 1;
            if degrees[*v] == 0 {
                queue.push_back(*v);
            }
        }
    }
    let machine = topo(o, e, n + 2);
    for event in machine.trace() {
        if let Effect::Store(pointer, _) = &event.effect {
            assert!((3..=4).contains(&pointer.allocation));
        }
    }
    let count = expected.len();
    let blocked = degrees.iter().position(|degree| *degree > 0);
    assert_eq!(
        out(&machine),
        [
            if count == n { 0 } else { 2 },
            count as u64,
            blocked.unwrap_or(0) as u64
        ]
    );
    assert_eq!(&words(&machine, 3)[..n], degrees);
    let actual = words(&machine, 4);
    assert_eq!(&actual[..count], expected);
    assert!(actual[count..].iter().all(|word| *word == 456));
    assert_eq!(&words(&machine, 3)[n..], &[123, 123]);
    if count == n {
        let mut rank = vec![0; n];
        for (i, u) in expected.iter().enumerate() {
            rank[*u as usize] = i;
        }
        for u in 0..n {
            for v in &adjacency[u] {
                assert!(rank[u] < rank[*v]);
            }
        }
    } else {
        // Nonempty residual graph has an incoming residual edge at every residual vertex.
        // Following incoming edges in this finite graph proves a cycle exists.
        for (v, degree) in degrees.iter().enumerate() {
            if *degree > 0 {
                assert!((0..n).any(|u| degrees[u] > 0 && adjacency[u].contains(&v)));
            }
        }
    }
}
#[test]
fn topo_orders_and_cycles_match_model() {
    check_topo(&[0], &[]);
    check_topo(&[0, 2, 3, 3, 3], &[1, 1, 2]);
    check_topo(&[0, 1, 2, 3, 3], &[1, 2, 0]);
    check_topo(&[0, 0, 1, 1], &[1]);
    let mut seed = 342;
    for n in [1, 2, 7, 17] {
        for dag in [false, true] {
            let mut o = vec![0];
            let mut e = vec![];
            for u in 0..n {
                for _ in 0..n / 2 + 1 {
                    let v = rng(&mut seed) % n as u64;
                    if !dag || v > u as u64 {
                        e.push(v);
                    }
                }
                o.push(e.len() as u64);
            }
            check_topo(&o, &e);
        }
    }
}

#[test]
fn malformed_metadata_capacity_and_invalid_start_preserve_all_output_bytes() {
    for (o, e) in [
        (vec![1], vec![]),
        (vec![0, 2, 1], vec![0, 0]),
        (vec![0, 2], vec![0]),
        (vec![0, 0], vec![0]),
        (vec![0, 1], vec![1]),
    ] {
        let machine = shortest(&o, &e, &vec![0; e.len()], 0, 4);
        assert_eq!(out(&machine), [3, 0]);
        for (id, value) in [(4, 123), (5, 456), (6, 789)] {
            assert_eq!(words(&machine, id), [value; 4]);
        }
        let machine = topo(&o, &e, 4);
        assert_eq!(out(&machine), [3, 0, 0]);
        assert_eq!(words(&machine, 3), [123; 4]);
        assert_eq!(words(&machine, 4), [456; 4]);
    }
    for (o, e, start, c, status) in [
        (&[0, 0, 0][..], &[][..], 0, 1, 3),
        (&[0][..], &[][..], 0, 0, 1),
        (&[0, 0][..], &[][..], 1, 2, 1),
    ] {
        let machine = shortest(o, e, &[], start, c);
        assert_eq!(out(&machine), [status, 0]);
        assert!(
            machine
                .trace()
                .iter()
                .all(|event| !matches!(event.effect, Effect::Store(..)))
        );
    }
    for (f, args) in [
        (
            "validate",
            vec![pointer(1), pointer(2), uint(u64::MAX), uint(0)],
        ),
        (
            "validate",
            vec![pointer(1), pointer(2), uint(0), uint(u64::MAX)],
        ),
        (
            "topo",
            vec![
                pointer(1),
                pointer(2),
                uint(0),
                uint(0),
                pointer(3),
                pointer(4),
                uint(u64::MAX),
            ],
        ),
        (
            "dijkstra",
            vec![
                pointer(1),
                pointer(2),
                pointer(3),
                uint(0),
                uint(0),
                uint(0),
                pointer(4),
                pointer(5),
                pointer(6),
                uint(u64::MAX),
            ],
        ),
    ] {
        let machine = execute("weighted_csr", f, args, &vec![vec![]; 6], false, false).unwrap();
        assert_eq!(out(&machine)[0], 3);
        assert!(
            machine
                .trace()
                .iter()
                .all(|event| !matches!(event.effect, Effect::Load(..) | Effect::Store(..)))
        );
    }
    let machine = topo(&[0, 0, 0], &[], 1);
    assert_eq!(out(&machine), [3, 0, 0]);
    assert!(
        machine
            .trace()
            .iter()
            .all(|event| !matches!(event.effect, Effect::Load(..) | Effect::Store(..)))
    );
}
