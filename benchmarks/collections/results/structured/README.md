# Paired collection measurements

Trame had the lower median paired time in 0 of 58 comparisons across 20 named structures and interfaces. Each row uses 20 alternating pairs. Timings are median nanoseconds per operation, with the middle 50% in parentheses. A ratio above 1 means Trame took longer. Ratios are computed within pairs before taking the median.

Graph operations include validation and a complete traversal for CSR, a complete shortest-path or topological run for weighted CSR and construction, closure and edge count for dense graphs. Sparse-table builds include one complete construction and consuming the table. Other rows average the operations in the indicated workload. See the [method](../../README.md) and [raw samples](samples.trc).

| Trame | Rust equivalent | Size | Trame ns | Rust ns | Trame / Rust | Ticks per op |
|---|---|---:|---:|---:|---:|---:|
| `avl` | `BTreeMap<u64,u64>` | 32 | 285.59 (269.91–304.54) | 8.05 (7.77–8.74) | 34.09× | 798.6 |
| `avl` | `BTreeMap<u64,u64>` | 512 | 514.96 (485.67–541.59) | 13.98 (13.19–17.08) | 35.54× | 1427.8 |
| `avl` | `indexed AVL Vec<Node>` | 32 | 293.94 (283.29–297.90) | 21.04 (20.56–25.09) | 13.69× | 798.6 |
| `avl` | `indexed AVL Vec<Node>` | 512 | 486.72 (461.92–505.47) | 43.14 (41.13–48.88) | 11.27× | 1427.8 |
| `avl` | `resident indexed AVL` | 32 | 56.30 (54.74–58.96) | 5.38 (5.07–6.04) | 10.66× | 242.2 |
| `avl` | `resident indexed AVL` | 512 | 103.95 (96.06–111.05) | 17.70 (15.53–35.25) | 5.78× | 421.0 |
| `bitset` | `packed Vec<u64>` | 32 | 1.68 (1.64–1.81) | 0.96 (0.91–1.14) | 1.80× | 31.0 |
| `bitset` | `packed Vec<u64>` | 512 | 1.92 (1.75–2.10) | 1.23 (1.04–1.49) | 1.65× | 31.0 |
| `chain_map` | `HashMap<u64,u64>` | 32 | 31.13 (29.71–34.27) | 8.46 (7.72–10.48) | 3.65× | 105.1 |
| `chain_map` | `HashMap<u64,u64>` | 512 | 32.89 (30.68–34.76) | 8.23 (7.72–10.18) | 3.80× | 104.0 |
| `csr` | `validated CSR slices` | 32 | 530.82 (503.28–574.92) | 158.72 (157.47–182.62) | 3.17× | 6018.0 |
| `csr` | `validated CSR slices` | 512 | 8667.29 (8143.65–9362.11) | 2760.64 (2537.79–3129.39) | 3.15× | 95778.0 |
| `dense_graph` | `u64 bit rows` | 16 | 593.16 (555.09–674.30) | 142.19 (136.30–155.11) | 4.06× | 8127.0 |
| `dense_graph` | `u64 bit rows` | 64 | 8549.61 (8267.19–9813.28) | 1413.87 (1363.28–1780.96) | 5.85× | 105046.0 |
| `deque` | `VecDeque<u64>` | 32 | 9.26 (8.55–10.09) | 1.07 (0.89–1.29) | 9.10× | 27.8 |
| `deque` | `VecDeque<u64>` | 512 | 8.59 (8.16–9.29) | 0.92 (0.89–1.02) | 8.98× | 27.8 |
| `fenwick` | `Fenwick Vec<u64>` | 32 | 25.85 (25.46–27.07) | 1.87 (1.80–2.26) | 13.52× | 94.7 |
| `fenwick` | `Fenwick Vec<u64>` | 512 | 40.10 (39.28–41.23) | 2.69 (2.51–3.40) | 14.49× | 144.9 |
| `fifo` | `VecDeque<u64>` | 32 | 12.71 (12.39–13.39) | 1.06 (1.05–1.18) | 11.83× | 27.5 |
| `fifo` | `VecDeque<u64>` | 512 | 12.62 (12.34–13.05) | 1.12 (1.08–1.32) | 11.17× | 27.5 |
| `hash_map` | `HashMap<u64,u64>` | 32 | 27.52 (26.25–31.74) | 7.72 (7.69–10.12) | 3.40× | 90.0 |
| `hash_map` | `HashMap<u64,u64>` | 512 | 28.24 (25.27–30.52) | 8.70 (7.76–10.49) | 3.24× | 83.4 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 32 | 7.54 (6.97–9.38) | 5.69 (5.61–5.84) | 1.32× | 94.8 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 512 | 18.34 (14.21–20.38) | 12.44 (11.54–12.67) | 1.43× | 176.3 |
| `ordered_map` | `BTreeMap<u64,u64>` | 32 | 108.87 (101.75–116.95) | 8.92 (8.81–9.75) | 11.58× | 299.8 |
| `ordered_map` | `BTreeMap<u64,u64>` | 512 | 1208.59 (1165.37–1273.28) | 17.37 (13.70–23.93) | 67.03× | 3243.1 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 32 | 107.51 (101.17–123.02) | 12.21 (11.95–12.53) | 8.56× | 299.8 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 512 | 1218.90 (1159.68–1307.05) | 29.34 (28.67–35.41) | 39.83× | 3243.1 |
| `ordered_set` | `BTreeSet<u64>` | 32 | 76.76 (74.83–84.14) | 7.70 (7.61–8.23) | 9.85× | 219.1 |
| `ordered_set` | `BTreeSet<u64>` | 512 | 647.25 (619.69–718.81) | 17.18 (15.11–23.20) | 38.19× | 1882.4 |
| `ordered_set` | `sorted Vec<u64>` | 32 | 86.20 (76.67–103.46) | 12.15 (11.71–14.19) | 6.89× | 219.1 |
| `ordered_set` | `sorted Vec<u64>` | 512 | 629.48 (606.70–670.52) | 23.80 (23.40–25.88) | 25.81× | 1882.4 |
| `radix_prefix` | `trie insertion` | 32 | 380.97 (370.65–397.40) | 20.77 (20.05–22.41) | 18.09× | 1292.9 |
| `radix_prefix` | `trie insertion` | 512 | 382.40 (370.04–410.52) | 30.31 (29.15–33.95) | 12.93× | 1264.6 |
| `radix_prefix` | `trie lookup` | 32 | 141.82 (131.22–146.01) | 22.99 (21.96–25.46) | 6.10× | 497.9 |
| `radix_prefix` | `trie lookup` | 512 | 155.92 (152.97–170.35) | 28.73 (27.71–32.18) | 5.51× | 593.6 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 32 | 11.62 (10.60–14.61) | 4.08 (3.91–5.73) | 2.69× | 144.0 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 512 | 19.61 (18.16–22.97) | 7.17 (6.79–7.53) | 2.71× | 247.5 |
| `sparse_min` | `resident argmin` | 32 | 32.62 (31.38–34.71) | 2.08 (2.07–2.15) | 15.28× | 125.5 |
| `sparse_min` | `resident argmin` | 512 | 43.00 (42.40–44.19) | 2.12 (2.09–2.38) | 20.23× | 167.1 |
| `sparse_min` | `sparse table build` | 32 | 2454.65 (2344.52–2584.22) | 240.33 (238.88–255.68) | 9.85× | 6163.0 |
| `sparse_min` | `sparse table build` | 512 | 80003.91 (76850.78–87233.20) | 7676.95 (7394.53–10912.11) | 9.71× | 204055.0 |
| `stack` | `Vec<u64>` | 32 | 1.34 (1.31–1.84) | 0.70 (0.65–0.78) | 2.04× | 18.0 |
| `stack` | `Vec<u64>` | 512 | 1.36 (1.33–1.42) | 0.73 (0.72–0.81) | 1.86× | 18.0 |
| `treap` | `BTreeMap<u64,u64>` | 32 | 159.01 (154.65–167.57) | 9.35 (8.93–10.49) | 16.70× | 516.1 |
| `treap` | `BTreeMap<u64,u64>` | 512 | 247.47 (231.33–273.38) | 16.28 (13.25–18.18) | 15.86× | 810.2 |
| `treap` | `indexed treap Vec<Node>` | 32 | 162.88 (155.35–169.71) | 16.79 (16.29–18.64) | 9.39× | 516.1 |
| `treap` | `indexed treap Vec<Node>` | 512 | 219.17 (211.24–255.52) | 35.76 (32.79–37.83) | 6.10× | 810.2 |
| `union_find` | `weighted disjoint-set forest` | 32 | 34.59 (33.37–35.87) | 2.72 (2.56–3.80) | 12.80× | 101.3 |
| `union_find` | `weighted disjoint-set forest` | 512 | 37.92 (36.83–40.32) | 2.48 (1.91–2.91) | 15.45× | 114.8 |
| `vector` | `Vec<u64>` | 32 | 3.48 (3.15–4.52) | 2.22 (1.89–2.39) | 1.68× | 19.5 |
| `vector` | `Vec<u64>` | 512 | 3.10 (2.52–3.77) | 1.82 (1.21–1.94) | 1.74× | 19.5 |
| `weighted_csr` | `Kahn FIFO, DAG` | 16 | 1183.36 (1120.53–1271.68) | 110.76 (99.32–128.44) | 10.41× | 3495.0 |
| `weighted_csr` | `Kahn FIFO, DAG` | 256 | 18946.24 (18320.36–19887.70) | 1854.15 (1773.10–2188.96) | 9.91× | 57495.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 16 | 950.90 (868.16–1056.85) | 83.76 (75.88–106.45) | 11.03× | 2888.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 256 | 14417.72 (13644.34–15405.62) | 1357.03 (1318.46–1783.20) | 10.27× | 46088.0 |
| `weighted_csr` | `weighted CSR slices` | 16 | 1970.26 (1866.74–2133.57) | 273.73 (269.90–281.23) | 7.11× | 7379.0 |
| `weighted_csr` | `weighted CSR slices` | 256 | 261403.12 (249574.22–282335.94) | 18787.50 (17711.72–22490.62) | 13.71× | 943781.0 |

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

The executable SHA-256 is `a4acdaa70110d0ad6cd0dadf41ab4a19bec8fbf6f93b370c575561f2d1cb5f48`. Built with `rustc 1.98.1 (48a229cea 2026-09-01)` for `x86_64-pc-windows-msvc`.
