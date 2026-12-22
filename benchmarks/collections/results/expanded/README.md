# Paired collection measurements

Trame had the lower median paired time in 0 of 52 comparisons across 19 named structures and interfaces. Each row uses 20 alternating pairs. Timings are median nanoseconds per operation, with the middle 50% in parentheses. A ratio above 1 means Trame took longer. Ratios are computed within pairs before taking the median.

Graph operations include validation and a complete traversal for CSR, a complete shortest-path or topological run for weighted CSR and construction, closure and edge count for dense graphs. Sparse-table builds include one complete construction and consuming the table. Other rows average the operations in the indicated workload. See the [method](../../README.md) and [raw samples](samples.trc).

| Trame | Rust equivalent | Size | Trame ns | Rust ns | Trame / Rust | Ticks per op |
|---|---|---:|---:|---:|---:|---:|
| `bitset` | `packed Vec<u64>` | 32 | 4.49 (3.99–4.92) | 0.87 (0.83–0.97) | 4.94× | 31.0 |
| `bitset` | `packed Vec<u64>` | 512 | 3.58 (3.20–4.12) | 1.26 (1.02–1.53) | 2.94× | 31.0 |
| `chain_map` | `HashMap<u64,u64>` | 32 | 49.04 (44.21–52.51) | 10.19 (8.26–13.20) | 4.76× | 105.1 |
| `chain_map` | `HashMap<u64,u64>` | 512 | 51.24 (45.93–61.95) | 10.17 (8.32–11.23) | 5.64× | 104.0 |
| `csr` | `validated CSR slices` | 32 | 1477.12 (1401.35–1582.48) | 184.69 (171.76–212.70) | 7.82× | 6018.0 |
| `csr` | `validated CSR slices` | 512 | 25837.21 (24362.99–28556.84) | 3851.17 (2911.62–4186.91) | 7.40× | 95778.0 |
| `dense_graph` | `u64 bit rows` | 16 | 1589.41 (1517.24–1682.49) | 190.08 (162.30–241.36) | 8.35× | 8127.0 |
| `dense_graph` | `u64 bit rows` | 64 | 25435.74 (24468.46–27126.66) | 2387.30 (1947.31–2798.83) | 10.42× | 105046.0 |
| `deque` | `VecDeque<u64>` | 32 | 12.76 (11.63–13.54) | 1.03 (0.88–1.56) | 12.10× | 27.8 |
| `deque` | `VecDeque<u64>` | 512 | 12.16 (10.95–12.91) | 0.92 (0.84–1.12) | 12.74× | 27.8 |
| `fenwick` | `Fenwick Vec<u64>` | 32 | 31.30 (29.31–33.16) | 2.10 (1.85–2.49) | 15.55× | 94.7 |
| `fenwick` | `Fenwick Vec<u64>` | 512 | 58.30 (55.97–62.24) | 3.51 (2.77–4.32) | 16.26× | 144.9 |
| `fifo` | `VecDeque<u64>` | 32 | 15.60 (15.41–16.18) | 1.21 (1.09–1.43) | 12.97× | 27.5 |
| `fifo` | `VecDeque<u64>` | 512 | 15.29 (14.49–15.75) | 1.17 (1.12–1.46) | 12.62× | 27.5 |
| `hash_map` | `HashMap<u64,u64>` | 32 | 48.31 (41.65–53.58) | 9.74 (8.02–11.15) | 4.71× | 90.0 |
| `hash_map` | `HashMap<u64,u64>` | 512 | 50.02 (45.02–53.89) | 10.86 (9.38–13.40) | 4.49× | 83.4 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 32 | 21.20 (18.86–22.45) | 7.20 (6.39–8.34) | 2.75× | 94.8 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 512 | 35.76 (33.37–40.62) | 12.62 (11.87–14.56) | 2.92× | 176.3 |
| `ordered_map` | `BTreeMap<u64,u64>` | 32 | 184.10 (179.44–195.62) | 14.89 (13.56–16.72) | 12.83× | 299.8 |
| `ordered_map` | `BTreeMap<u64,u64>` | 512 | 1646.05 (1559.70–1748.78) | 24.75 (21.88–41.85) | 60.78× | 3243.1 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 32 | 176.34 (170.66–182.38) | 13.17 (12.46–14.00) | 13.42× | 299.8 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 512 | 1602.42 (1555.43–1651.86) | 29.76 (29.06–32.55) | 53.33× | 3243.1 |
| `ordered_set` | `BTreeSet<u64>` | 32 | 138.71 (130.65–145.84) | 8.79 (7.82–11.20) | 15.19× | 219.1 |
| `ordered_set` | `BTreeSet<u64>` | 512 | 960.42 (929.46–1027.65) | 20.36 (17.67–22.40) | 50.12× | 1882.4 |
| `ordered_set` | `sorted Vec<u64>` | 32 | 145.68 (129.97–152.70) | 12.37 (11.78–13.45) | 11.21× | 219.1 |
| `ordered_set` | `sorted Vec<u64>` | 512 | 978.60 (957.77–1037.53) | 28.32 (24.74–32.56) | 35.99× | 1882.4 |
| `radix_prefix` | `trie insertion` | 32 | 478.59 (459.84–502.06) | 23.77 (21.18–27.92) | 20.20× | 1292.9 |
| `radix_prefix` | `trie insertion` | 512 | 517.97 (496.33–542.86) | 35.35 (31.03–40.80) | 14.66× | 1264.6 |
| `radix_prefix` | `trie lookup` | 32 | 225.13 (213.73–244.31) | 25.27 (22.61–32.66) | 8.73× | 497.9 |
| `radix_prefix` | `trie lookup` | 512 | 269.80 (264.24–280.35) | 37.03 (31.72–41.43) | 7.42× | 593.6 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 32 | 22.51 (21.25–23.91) | 4.22 (3.98–4.94) | 5.44× | 144.0 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 512 | 74.56 (72.34–79.37) | 8.34 (7.22–9.96) | 8.46× | 247.5 |
| `sparse_min` | `resident argmin` | 32 | 77.74 (72.70–81.21) | 3.18 (2.32–3.96) | 24.30× | 125.5 |
| `sparse_min` | `resident argmin` | 512 | 86.59 (84.49–87.83) | 2.41 (2.14–2.67) | 35.86× | 167.1 |
| `sparse_min` | `sparse table build` | 32 | 2796.51 (2654.20–2972.81) | 325.26 (257.84–359.40) | 9.10× | 6163.0 |
| `sparse_min` | `sparse table build` | 512 | 89185.94 (85270.31–97763.67) | 9076.17 (7751.17–11756.64) | 9.73× | 204055.0 |
| `stack` | `Vec<u64>` | 32 | 12.14 (11.48–13.44) | 0.64 (0.55–0.88) | 19.17× | 18.0 |
| `stack` | `Vec<u64>` | 512 | 12.14 (11.63–12.83) | 0.67 (0.58–0.81) | 18.15× | 18.0 |
| `treap` | `BTreeMap<u64,u64>` | 32 | 245.79 (234.57–258.69) | 11.82 (9.58–14.88) | 21.78× | 516.1 |
| `treap` | `BTreeMap<u64,u64>` | 512 | 375.84 (362.45–394.55) | 19.54 (16.72–25.12) | 19.08× | 810.2 |
| `treap` | `indexed treap Vec<Node>` | 32 | 233.45 (223.30–250.99) | 17.93 (16.77–19.93) | 13.46× | 516.1 |
| `treap` | `indexed treap Vec<Node>` | 512 | 344.99 (336.33–367.36) | 37.42 (35.38–47.71) | 9.32× | 810.2 |
| `union_find` | `weighted disjoint-set forest` | 32 | 71.01 (68.90–75.49) | 2.92 (2.75–3.09) | 24.63× | 101.3 |
| `union_find` | `weighted disjoint-set forest` | 512 | 79.02 (74.47–84.84) | 2.82 (2.31–3.38) | 27.47× | 114.8 |
| `vector` | `Vec<u64>` | 32 | 12.74 (11.67–13.26) | 0.89 (0.76–1.15) | 13.33× | 19.5 |
| `vector` | `Vec<u64>` | 512 | 9.71 (9.06–10.56) | 0.77 (0.70–0.86) | 12.69× | 19.5 |
| `weighted_csr` | `Kahn FIFO, DAG` | 16 | 1588.26 (1425.05–1827.70) | 101.03 (98.71–143.96) | 14.72× | 3495.0 |
| `weighted_csr` | `Kahn FIFO, DAG` | 256 | 26826.17 (25316.65–27844.14) | 2266.70 (2079.10–2687.06) | 11.23× | 57495.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 16 | 1484.24 (1424.22–1556.12) | 96.02 (76.28–129.09) | 15.45× | 2888.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 256 | 20759.57 (20052.54–23029.69) | 1564.31 (1414.79–1829.05) | 13.61× | 46088.0 |
| `weighted_csr` | `weighted CSR slices` | 16 | 3608.14 (3433.83–3824.10) | 282.28 (263.64–334.81) | 12.73× | 7379.0 |
| `weighted_csr` | `weighted CSR slices` | 256 | 481532.03 (443388.28–501464.84) | 26879.69 (19024.22–31889.84) | 18.06× | 943781.0 |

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

The executable SHA-256 is `bf6354063b72cffc0f80702f9d9a0021dfb2b2e5950932ed8efd2528d21f38fe`. Built with `rustc 1.98.1 (48a229cea 2026-09-01)` for `x86_64-pc-windows-msvc`.
