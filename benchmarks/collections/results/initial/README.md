# Paired collection measurements

Trame had the lower median paired time in 0 of 38 comparisons across 16 named structures and interfaces. Each row uses 20 alternating pairs. Timings are median nanoseconds per operation, with the middle 50% in parentheses. A ratio above 1 means Trame took longer. Ratios are computed within pairs before taking the median.

A CSR operation includes validation and a complete breadth-first search. A dense graph operation includes building the graph, computing its transitive closure and counting edges. All other rows average the operations in the indicated workload. See the [method](../../README.md) and [raw samples](samples.trc).

| Trame | Rust equivalent | Size | Trame ns | Rust ns | Trame / Rust | Ticks per op |
|---|---|---:|---:|---:|---:|---:|
| `bitset` | `packed Vec<u64>` | 32 | 14.60 (14.19–15.31) | 0.93 (0.90–1.06) | 15.55× | 31.0 |
| `bitset` | `packed Vec<u64>` | 512 | 14.01 (13.15–14.79) | 1.13 (1.03–1.43) | 12.15× | 31.0 |
| `chain_map` | `HashMap<u64,u64>` | 32 | 74.28 (68.40–78.53) | 8.52 (7.83–10.82) | 8.69× | 105.1 |
| `chain_map` | `HashMap<u64,u64>` | 512 | 71.33 (67.35–76.89) | 11.43 (8.74–13.78) | 6.25× | 104.0 |
| `csr` | `validated CSR slices` | 32 | 3671.45 (3593.37–3754.60) | 201.46 (179.29–227.18) | 18.37× | 6018.0 |
| `csr` | `validated CSR slices` | 512 | 62850.20 (59868.07–64652.25) | 3292.29 (2964.65–3773.63) | 19.38× | 95778.0 |
| `dense_graph` | `u64 bit rows` | 16 | 4743.42 (4626.67–4885.40) | 184.14 (150.67–231.79) | 26.68× | 8127.0 |
| `dense_graph` | `u64 bit rows` | 64 | 63937.21 (63030.86–68740.33) | 1736.62 (1432.52–2060.16) | 39.97× | 105046.0 |
| `deque` | `VecDeque<u64>` | 32 | 15.86 (15.04–17.08) | 1.22 (0.91–1.42) | 13.79× | 27.8 |
| `deque` | `VecDeque<u64>` | 512 | 15.53 (15.18–16.56) | 1.03 (0.95–1.51) | 15.50× | 27.8 |
| `fenwick` | `Fenwick Vec<u64>` | 32 | 37.61 (35.20–47.24) | 2.05 (1.92–3.13) | 17.98× | 94.7 |
| `fenwick` | `Fenwick Vec<u64>` | 512 | 73.82 (69.42–76.71) | 3.23 (2.75–4.51) | 23.45× | 144.9 |
| `fifo` | `VecDeque<u64>` | 32 | 17.53 (17.26–18.06) | 1.15 (1.08–1.35) | 15.46× | 27.5 |
| `fifo` | `VecDeque<u64>` | 512 | 18.02 (16.87–19.30) | 1.15 (1.10–1.41) | 14.82× | 27.5 |
| `hash_map` | `HashMap<u64,u64>` | 32 | 64.53 (60.07–66.36) | 9.42 (8.46–11.87) | 6.98× | 90.0 |
| `hash_map` | `HashMap<u64,u64>` | 512 | 61.53 (55.46–64.02) | 8.29 (8.04–11.09) | 6.81× | 83.4 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 32 | 47.35 (43.17–48.81) | 6.31 (5.76–7.07) | 7.28× | 94.8 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 512 | 86.04 (80.19–89.09) | 13.11 (12.46–15.56) | 6.49× | 176.3 |
| `ordered_map` | `BTreeMap<u64,u64>` | 32 | 269.12 (264.18–277.04) | 10.11 (9.20–11.73) | 26.54× | 299.8 |
| `ordered_map` | `BTreeMap<u64,u64>` | 512 | 2277.30 (2239.78–2354.50) | 18.55 (13.67–25.28) | 121.45× | 3243.1 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 32 | 277.05 (272.42–290.03) | 12.83 (12.15–15.17) | 21.80× | 299.8 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 512 | 2353.82 (2274.75–2407.96) | 33.21 (31.15–42.66) | 70.74× | 3243.1 |
| `ordered_set` | `BTreeSet<u64>` | 32 | 200.25 (196.93–208.42) | 10.14 (8.94–11.55) | 19.67× | 219.1 |
| `ordered_set` | `BTreeSet<u64>` | 512 | 1283.34 (1261.02–1309.07) | 14.99 (11.92–18.92) | 90.15× | 1882.4 |
| `ordered_set` | `sorted Vec<u64>` | 32 | 196.03 (185.36–203.86) | 12.72 (11.23–17.24) | 15.72× | 219.1 |
| `ordered_set` | `sorted Vec<u64>` | 512 | 1293.17 (1274.95–1338.55) | 28.79 (24.75–32.34) | 44.51× | 1882.4 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 32 | 66.18 (62.64–67.93) | 4.35 (4.00–5.44) | 14.92× | 144.0 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 512 | 150.18 (141.70–164.67) | 7.76 (7.30–10.14) | 18.31× | 247.5 |
| `stack` | `Vec<u64>` | 32 | 3.71 (3.29–4.00) | 0.71 (0.68–1.00) | 4.76× | 18.0 |
| `stack` | `Vec<u64>` | 512 | 3.50 (3.19–3.84) | 0.87 (0.77–1.01) | 4.04× | 18.0 |
| `treap` | `BTreeMap<u64,u64>` | 32 | 377.41 (368.43–388.61) | 10.32 (9.01–11.14) | 37.46× | 516.1 |
| `treap` | `BTreeMap<u64,u64>` | 512 | 560.13 (537.64–574.57) | 20.40 (14.46–22.67) | 28.48× | 810.2 |
| `treap` | `indexed treap Vec<Node>` | 32 | 373.34 (364.11–386.94) | 18.05 (17.37–21.70) | 20.32× | 516.1 |
| `treap` | `indexed treap Vec<Node>` | 512 | 545.47 (526.57–601.70) | 41.85 (38.63–49.22) | 13.21× | 810.2 |
| `union_find` | `weighted disjoint-set forest` | 32 | 79.20 (77.02–80.61) | 3.02 (2.60–3.51) | 26.39× | 101.3 |
| `union_find` | `weighted disjoint-set forest` | 512 | 89.79 (87.26–92.27) | 2.75 (2.05–3.63) | 32.08× | 114.8 |
| `vector` | `Vec<u64>` | 32 | 9.70 (9.22–11.12) | 0.82 (0.72–1.08) | 12.26× | 19.5 |
| `vector` | `Vec<u64>` | 512 | 9.25 (8.80–10.11) | 0.77 (0.72–0.90) | 12.09× | 19.5 |

## Workloads

- `bitset` uses set, test, toggle each bit in shuffled order.
- `chain_map` uses reset, put, update, lookup, remove at 50% load.
- `csr` uses one full validated BFS with 3 edges per vertex.
- `dense_graph` uses one full reset, edge build, transitive closure and count.
- `deque` uses alternating pushes and pops at both ends.
- `fenwick` uses reset, shuffled point add, range sum.
- `fifo` uses wrap with push_back and pop_front.
- `hash_map` uses reset, put, update, lookup, remove at 50% load.
- `min_heap` uses insert then pop minima.
- `ordered_map` uses put, lookup, remove.
- `ordered_set` uses insert, contains, remove.
- `segment_tree` uses reset, point assignment, range sum.
- `stack` uses push and pop in reverse order.
- `treap` uses insert with priority, get, remove.
- `treap` uses insert, get, remove.
- `union_find` uses reset, shuffled union, find and size.
- `vector` uses push, shuffled get, replace, pop.

The executable SHA-256 is `6a11a87eec58efefc30a7059fe574959fecee473643e16313c4a4acb3d897492`. Built with `rustc 1.98.1 (48a229cea 2026-09-01)` for `x86_64-pc-windows-msvc`.
