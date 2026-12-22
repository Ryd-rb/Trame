# Paired collection measurements

Trame had the lower median paired time in 0 of 38 comparisons across 16 named structures and interfaces. Each row uses 20 alternating pairs. Timings are median nanoseconds per operation, with the middle 50% in parentheses. A ratio above 1 means Trame took longer. Ratios are computed within pairs before taking the median.

A CSR operation includes validation and a complete breadth-first search. A dense graph operation includes building the graph, computing its transitive closure and counting edges. All other rows average the operations in the indicated workload. See the [method](../../README.md) and [raw samples](samples.trc).

| Trame | Rust equivalent | Size | Trame ns | Rust ns | Trame / Rust | Ticks per op |
|---|---|---:|---:|---:|---:|---:|
| `bitset` | `packed Vec<u64>` | 32 | 6.37 (5.60–7.06) | 1.70 (1.42–2.06) | 3.89× | 31.0 |
| `bitset` | `packed Vec<u64>` | 512 | 5.91 (5.13–7.90) | 1.85 (1.49–2.60) | 3.19× | 31.0 |
| `chain_map` | `HashMap<u64,u64>` | 32 | 51.25 (47.90–55.19) | 11.31 (10.50–13.02) | 4.53× | 105.1 |
| `chain_map` | `HashMap<u64,u64>` | 512 | 55.95 (52.18–57.05) | 8.82 (8.04–10.50) | 6.13× | 104.0 |
| `csr` | `validated CSR slices` | 32 | 1572.49 (1417.57–1707.96) | 188.71 (170.70–234.75) | 7.77× | 6018.0 |
| `csr` | `validated CSR slices` | 512 | 28256.74 (26717.29–30168.85) | 3944.63 (2905.47–4655.18) | 7.54× | 95778.0 |
| `dense_graph` | `u64 bit rows` | 16 | 2340.41 (2229.59–2683.57) | 271.79 (178.63–336.11) | 9.76× | 8127.0 |
| `dense_graph` | `u64 bit rows` | 64 | 41638.28 (37720.90–43730.37) | 2985.16 (2326.17–3376.95) | 13.96× | 105046.0 |
| `deque` | `VecDeque<u64>` | 32 | 13.05 (11.82–14.32) | 1.19 (1.03–1.28) | 11.41× | 27.8 |
| `deque` | `VecDeque<u64>` | 512 | 11.61 (11.18–11.97) | 1.15 (1.01–1.47) | 10.36× | 27.8 |
| `fenwick` | `Fenwick Vec<u64>` | 32 | 45.46 (42.19–49.75) | 3.20 (2.59–3.79) | 13.59× | 94.7 |
| `fenwick` | `Fenwick Vec<u64>` | 512 | 64.69 (62.31–66.42) | 3.06 (2.77–3.91) | 20.89× | 144.9 |
| `fifo` | `VecDeque<u64>` | 32 | 14.72 (14.40–15.79) | 1.12 (1.06–1.25) | 13.09× | 27.5 |
| `fifo` | `VecDeque<u64>` | 512 | 14.82 (14.49–15.28) | 1.23 (1.19–1.41) | 11.93× | 27.5 |
| `hash_map` | `HashMap<u64,u64>` | 32 | 60.10 (56.41–72.42) | 13.06 (11.99–17.00) | 4.83× | 90.0 |
| `hash_map` | `HashMap<u64,u64>` | 512 | 54.69 (51.20–61.57) | 13.83 (12.02–15.51) | 4.00× | 83.4 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 32 | 22.21 (19.15–26.88) | 6.37 (6.23–6.72) | 3.45× | 94.8 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 512 | 41.97 (36.68–51.21) | 12.09 (9.47–19.23) | 3.10× | 176.3 |
| `ordered_map` | `BTreeMap<u64,u64>` | 32 | 186.70 (180.33–205.09) | 14.46 (9.65–17.39) | 15.53× | 299.8 |
| `ordered_map` | `BTreeMap<u64,u64>` | 512 | 2067.05 (1930.20–2190.73) | 27.70 (23.51–37.99) | 77.92× | 3243.1 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 32 | 180.98 (171.83–190.98) | 13.60 (12.07–16.22) | 13.38× | 299.8 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 512 | 1610.52 (1594.34–1693.88) | 33.88 (30.62–38.28) | 48.00× | 3243.1 |
| `ordered_set` | `BTreeSet<u64>` | 32 | 133.07 (126.35–141.45) | 9.03 (8.16–10.42) | 14.34× | 219.1 |
| `ordered_set` | `BTreeSet<u64>` | 512 | 939.35 (896.46–957.76) | 15.51 (13.49–19.47) | 59.16× | 1882.4 |
| `ordered_set` | `sorted Vec<u64>` | 32 | 144.47 (131.87–153.81) | 12.58 (11.54–13.14) | 11.65× | 219.1 |
| `ordered_set` | `sorted Vec<u64>` | 512 | 932.41 (906.48–957.96) | 27.03 (24.27–31.65) | 33.61× | 1882.4 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 32 | 24.68 (21.66–27.84) | 4.31 (4.12–4.67) | 5.27× | 144.0 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 512 | 89.31 (82.85–96.24) | 9.75 (7.69–12.32) | 8.93× | 247.5 |
| `stack` | `Vec<u64>` | 32 | 12.87 (12.02–13.51) | 0.71 (0.59–0.86) | 18.48× | 18.0 |
| `stack` | `Vec<u64>` | 512 | 11.98 (11.39–12.51) | 0.82 (0.75–0.95) | 14.62× | 18.0 |
| `treap` | `BTreeMap<u64,u64>` | 32 | 438.37 (380.26–512.06) | 20.86 (19.95–32.14) | 19.47× | 516.1 |
| `treap` | `BTreeMap<u64,u64>` | 512 | 350.14 (335.62–382.60) | 18.88 (15.06–23.45) | 19.27× | 810.2 |
| `treap` | `indexed treap Vec<Node>` | 32 | 288.64 (267.96–303.30) | 20.88 (18.78–25.99) | 13.70× | 516.1 |
| `treap` | `indexed treap Vec<Node>` | 512 | 396.93 (388.63–413.30) | 52.02 (36.88–60.98) | 7.65× | 810.2 |
| `union_find` | `weighted disjoint-set forest` | 32 | 88.91 (82.72–93.68) | 3.08 (3.04–3.73) | 27.15× | 101.3 |
| `union_find` | `weighted disjoint-set forest` | 512 | 98.94 (93.96–106.80) | 3.48 (2.73–4.05) | 29.59× | 114.8 |
| `vector` | `Vec<u64>` | 32 | 9.71 (9.49–10.26) | 0.80 (0.70–0.87) | 12.74× | 19.5 |
| `vector` | `Vec<u64>` | 512 | 9.57 (9.48–10.07) | 0.88 (0.78–0.97) | 10.97× | 19.5 |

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

The executable SHA-256 is `604316c9bdb07e740a3463b91df7f69b109c3a208ffa33cf4cfc8c05ea6f21f7`. Built with `rustc 1.98.1 (48a229cea 2026-09-01)` for `x86_64-pc-windows-msvc`.
