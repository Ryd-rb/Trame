# Paired collection measurements

Trame had the lower median paired time in 0 of 58 comparisons across 20 named structures and interfaces. Each row uses 20 alternating pairs. Timings are median nanoseconds per operation, with the middle 50% in parentheses. A ratio above 1 means Trame took longer. Ratios are computed within pairs before taking the median.

Graph operations include validation and a complete traversal for CSR, a complete shortest-path or topological run for weighted CSR and construction, closure and edge count for dense graphs. Sparse-table builds include one complete construction and consuming the table. Other rows average the operations in the indicated workload. See the [method](../../README.md) and [raw samples](samples.trc).

| Trame | Rust equivalent | Size | Trame ns | Rust ns | Trame / Rust | Ticks per op |
|---|---|---:|---:|---:|---:|---:|
| `avl` | `BTreeMap<u64,u64>` | 32 | 293.31 (285.24–302.94) | 8.32 (7.83–10.12) | 34.38× | 798.6 |
| `avl` | `BTreeMap<u64,u64>` | 512 | 487.05 (483.77–498.99) | 14.43 (12.38–17.05) | 33.21× | 1427.8 |
| `avl` | `indexed AVL Vec<Node>` | 32 | 291.40 (282.89–310.67) | 20.81 (20.02–23.66) | 14.18× | 798.6 |
| `avl` | `indexed AVL Vec<Node>` | 512 | 524.32 (490.99–540.94) | 46.57 (41.77–50.67) | 11.16× | 1427.8 |
| `avl` | `resident indexed AVL` | 32 | 61.58 (59.89–72.48) | 7.89 (5.08–8.72) | 9.18× | 242.2 |
| `avl` | `resident indexed AVL` | 512 | 99.04 (96.98–105.34) | 14.93 (12.73–17.31) | 6.88× | 421.0 |
| `bitset` | `packed Vec<u64>` | 32 | 1.59 (1.57–1.68) | 0.98 (0.89–1.21) | 1.70× | 31.0 |
| `bitset` | `packed Vec<u64>` | 512 | 1.84 (1.70–2.06) | 1.04 (1.03–1.27) | 1.66× | 31.0 |
| `chain_map` | `HashMap<u64,u64>` | 32 | 31.56 (29.01–34.36) | 8.60 (7.90–9.99) | 3.64× | 105.1 |
| `chain_map` | `HashMap<u64,u64>` | 512 | 30.00 (28.88–34.53) | 7.93 (7.69–9.82) | 3.73× | 104.0 |
| `csr` | `validated CSR slices` | 32 | 628.14 (572.14–706.26) | 186.88 (159.30–283.82) | 3.28× | 6018.0 |
| `csr` | `validated CSR slices` | 512 | 8701.07 (8226.66–8965.14) | 2591.21 (2523.73–3185.25) | 3.18× | 95778.0 |
| `dense_graph` | `u64 bit rows` | 16 | 652.06 (580.91–769.40) | 136.13 (133.86–152.48) | 4.39× | 8127.0 |
| `dense_graph` | `u64 bit rows` | 64 | 8936.82 (7932.42–9895.31) | 1635.16 (1348.44–2211.04) | 5.34× | 105046.0 |
| `deque` | `VecDeque<u64>` | 32 | 8.98 (8.39–10.02) | 0.97 (0.91–1.00) | 9.55× | 27.8 |
| `deque` | `VecDeque<u64>` | 512 | 8.37 (7.95–10.55) | 1.03 (0.94–1.62) | 7.82× | 27.8 |
| `fenwick` | `Fenwick Vec<u64>` | 32 | 24.37 (24.00–25.46) | 1.78 (1.75–1.88) | 13.76× | 94.7 |
| `fenwick` | `Fenwick Vec<u64>` | 512 | 40.46 (38.50–42.61) | 2.51 (2.44–2.75) | 15.75× | 144.9 |
| `fifo` | `VecDeque<u64>` | 32 | 13.37 (12.55–14.94) | 1.22 (1.06–1.40) | 11.63× | 27.5 |
| `fifo` | `VecDeque<u64>` | 512 | 12.78 (12.09–14.70) | 1.12 (1.07–1.33) | 11.37× | 27.5 |
| `hash_map` | `HashMap<u64,u64>` | 32 | 28.30 (26.18–31.77) | 7.84 (7.78–9.85) | 3.36× | 90.0 |
| `hash_map` | `HashMap<u64,u64>` | 512 | 30.14 (26.64–32.94) | 7.98 (7.69–9.41) | 3.35× | 83.4 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 32 | 7.00 (6.86–7.54) | 5.52 (5.50–5.63) | 1.26× | 94.8 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 512 | 17.05 (13.28–18.55) | 12.81 (12.50–13.27) | 1.30× | 176.3 |
| `ordered_map` | `BTreeMap<u64,u64>` | 32 | 50.47 (47.22–54.76) | 8.85 (8.61–9.72) | 5.66× | 299.8 |
| `ordered_map` | `BTreeMap<u64,u64>` | 512 | 92.47 (85.60–102.81) | 18.14 (15.29–22.75) | 5.09× | 3243.1 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 32 | 46.89 (45.68–50.35) | 11.89 (11.49–14.59) | 3.89× | 299.8 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 512 | 93.93 (83.09–102.74) | 30.30 (28.91–33.79) | 2.94× | 3243.1 |
| `ordered_set` | `BTreeSet<u64>` | 32 | 46.49 (44.43–50.17) | 8.27 (7.76–9.24) | 5.59× | 219.1 |
| `ordered_set` | `BTreeSet<u64>` | 512 | 74.84 (71.13–82.90) | 13.41 (12.90–17.29) | 5.55× | 1882.4 |
| `ordered_set` | `sorted Vec<u64>` | 32 | 45.38 (43.42–51.64) | 11.22 (11.06–14.73) | 3.91× | 219.1 |
| `ordered_set` | `sorted Vec<u64>` | 512 | 77.98 (73.05–91.31) | 24.67 (23.61–26.79) | 3.34× | 1882.4 |
| `radix_prefix` | `trie insertion` | 32 | 392.99 (375.30–431.24) | 23.27 (20.68–25.95) | 17.40× | 1292.9 |
| `radix_prefix` | `trie insertion` | 512 | 415.76 (387.02–437.65) | 34.91 (29.72–42.43) | 11.90× | 1264.6 |
| `radix_prefix` | `trie lookup` | 32 | 138.62 (127.29–144.43) | 23.42 (22.24–28.92) | 5.66× | 497.9 |
| `radix_prefix` | `trie lookup` | 512 | 184.94 (172.99–201.45) | 29.25 (27.84–38.54) | 5.75× | 593.6 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 32 | 10.47 (10.29–11.05) | 4.20 (3.90–5.55) | 2.53× | 144.0 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 512 | 19.95 (18.06–22.64) | 7.27 (6.68–8.76) | 2.69× | 247.5 |
| `sparse_min` | `resident argmin` | 32 | 38.98 (37.06–40.09) | 2.26 (2.10–3.59) | 16.12× | 125.5 |
| `sparse_min` | `resident argmin` | 512 | 43.89 (41.52–46.25) | 2.09 (2.08–2.23) | 20.10× | 167.1 |
| `sparse_min` | `sparse table build` | 32 | 2562.26 (2487.85–2739.81) | 242.52 (238.89–294.07) | 9.96× | 6163.0 |
| `sparse_min` | `sparse table build` | 512 | 85817.19 (79637.11–88798.83) | 7681.25 (7419.53–9970.31) | 10.07× | 204055.0 |
| `stack` | `Vec<u64>` | 32 | 1.08 (1.07–1.32) | 0.62 (0.55–0.99) | 1.92× | 18.0 |
| `stack` | `Vec<u64>` | 512 | 1.19 (1.10–1.60) | 0.67 (0.64–0.71) | 1.76× | 18.0 |
| `treap` | `BTreeMap<u64,u64>` | 32 | 160.78 (152.57–166.56) | 10.15 (8.74–12.79) | 15.62× | 516.1 |
| `treap` | `BTreeMap<u64,u64>` | 512 | 232.37 (224.23–247.28) | 15.85 (14.49–21.27) | 14.21× | 810.2 |
| `treap` | `indexed treap Vec<Node>` | 32 | 157.00 (151.11–165.17) | 17.20 (16.23–21.00) | 9.07× | 516.1 |
| `treap` | `indexed treap Vec<Node>` | 512 | 228.54 (219.01–240.79) | 33.48 (31.86–38.10) | 6.70× | 810.2 |
| `union_find` | `weighted disjoint-set forest` | 32 | 32.94 (31.67–34.86) | 2.59 (2.52–2.75) | 12.41× | 101.3 |
| `union_find` | `weighted disjoint-set forest` | 512 | 41.36 (39.35–44.09) | 1.99 (1.89–2.33) | 19.53× | 114.8 |
| `vector` | `Vec<u64>` | 32 | 1.60 (1.57–1.63) | 0.85 (0.83–1.02) | 1.85× | 19.5 |
| `vector` | `Vec<u64>` | 512 | 1.36 (1.30–1.53) | 0.77 (0.77–0.78) | 1.73× | 19.5 |
| `weighted_csr` | `Kahn FIFO, DAG` | 16 | 1112.66 (1059.03–1160.12) | 104.19 (99.84–130.61) | 10.64× | 3495.0 |
| `weighted_csr` | `Kahn FIFO, DAG` | 256 | 17466.41 (16558.64–18516.75) | 1835.50 (1783.74–2003.42) | 9.18× | 57495.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 16 | 880.78 (851.07–914.76) | 74.61 (72.77–78.09) | 11.80× | 2888.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 256 | 14748.49 (13827.98–15716.60) | 1414.01 (1349.46–1595.75) | 10.25× | 46088.0 |
| `weighted_csr` | `weighted CSR slices` | 16 | 1848.79 (1821.57–2029.16) | 277.66 (269.62–283.29) | 6.86× | 7379.0 |
| `weighted_csr` | `weighted CSR slices` | 256 | 263689.06 (248550.00–279235.16) | 20785.94 (18470.31–27114.84) | 13.56× | 943781.0 |

## Workloads

- `avl` uses insert, replace, lookup, remove.
- `avl` uses resident lower bound, rank and select.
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
- `radix_prefix` uses initialize the root and insert or replace n prefixes.
- `radix_prefix` uses resident exact and longest-prefix queries.
- `segment_tree` uses reset, point assignment, range sum.
- `sparse_min` uses construct one complete rectangular argmin index.
- `sparse_min` uses half-open minimum and leftmost index over resident data.
- `stack` uses push and pop in reverse order.
- `treap` uses insert with priority, get, remove.
- `treap` uses insert, get, remove.
- `union_find` uses reset, shuffled union, find and size.
- `vector` uses push, shuffled get, replace, pop.
- `weighted_csr` uses cycle, processed prefix and residual indegrees.
- `weighted_csr` uses one full validated Dijkstra traversal and predecessor output.
- `weighted_csr` uses ordered acyclic graph, counts and complete order.

The executable SHA-256 is `e2112ab7e9d446853a41b01b7045a128f28c5033bea2fe63f0742a20cfdbc96a`. Built with `rustc 1.98.1 (48a229cea 2026-09-01)` for `x86_64-pc-windows-msvc`.
