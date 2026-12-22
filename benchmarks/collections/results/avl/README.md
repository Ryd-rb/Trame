# Paired collection measurements

Trame had the lower median paired time in 0 of 58 comparisons across 20 named structures and interfaces. Each row uses 20 alternating pairs. Timings are median nanoseconds per operation, with the middle 50% in parentheses. A ratio above 1 means Trame took longer. Ratios are computed within pairs before taking the median.

Graph operations include validation and a complete traversal for CSR, a complete shortest-path or topological run for weighted CSR and construction, closure and edge count for dense graphs. Sparse-table builds include one complete construction and consuming the table. Other rows average the operations in the indicated workload. See the [method](../../README.md) and [raw samples](samples.trc).

| Trame | Rust equivalent | Size | Trame ns | Rust ns | Trame / Rust | Ticks per op |
|---|---|---:|---:|---:|---:|---:|
| `avl` | `BTreeMap<u64,u64>` | 32 | 396.28 (382.82–402.53) | 11.83 (9.75–14.88) | 31.85× | 798.6 |
| `avl` | `BTreeMap<u64,u64>` | 512 | 648.03 (606.05–667.20) | 21.99 (14.90–30.85) | 31.14× | 1427.8 |
| `avl` | `indexed AVL Vec<Node>` | 32 | 383.35 (359.56–399.53) | 24.14 (22.26–26.46) | 15.37× | 798.6 |
| `avl` | `indexed AVL Vec<Node>` | 512 | 642.04 (589.15–661.24) | 49.58 (42.72–58.70) | 12.55× | 1427.8 |
| `avl` | `resident indexed AVL` | 32 | 105.73 (100.34–108.22) | 7.54 (5.64–9.53) | 15.11× | 242.2 |
| `avl` | `resident indexed AVL` | 512 | 194.84 (186.75–208.10) | 17.00 (13.51–21.79) | 11.99× | 421.0 |
| `bitset` | `packed Vec<u64>` | 32 | 3.94 (3.53–4.19) | 1.22 (0.90–1.31) | 3.45× | 31.0 |
| `bitset` | `packed Vec<u64>` | 512 | 3.92 (3.06–4.21) | 1.12 (0.99–1.28) | 3.32× | 31.0 |
| `chain_map` | `HashMap<u64,u64>` | 32 | 49.26 (46.12–55.28) | 8.68 (8.04–11.18) | 5.40× | 105.1 |
| `chain_map` | `HashMap<u64,u64>` | 512 | 48.60 (42.45–56.01) | 8.16 (8.02–8.56) | 6.04× | 104.0 |
| `csr` | `validated CSR slices` | 32 | 1411.60 (1311.36–1540.42) | 163.68 (159.25–227.36) | 7.93× | 6018.0 |
| `csr` | `validated CSR slices` | 512 | 25466.41 (23773.73–27824.80) | 3216.80 (2802.93–3564.06) | 8.13× | 95778.0 |
| `dense_graph` | `u64 bit rows` | 16 | 1633.78 (1461.82–1803.22) | 169.23 (141.68–196.91) | 9.75× | 8127.0 |
| `dense_graph` | `u64 bit rows` | 64 | 23848.19 (23378.08–24833.84) | 1677.54 (1350.10–1769.73) | 14.76× | 105046.0 |
| `deque` | `VecDeque<u64>` | 32 | 13.12 (12.07–13.77) | 1.26 (1.00–1.46) | 11.27× | 27.8 |
| `deque` | `VecDeque<u64>` | 512 | 12.22 (11.58–13.08) | 1.13 (1.01–1.63) | 10.34× | 27.8 |
| `fenwick` | `Fenwick Vec<u64>` | 32 | 32.06 (30.40–33.23) | 2.34 (1.98–2.69) | 13.50× | 94.7 |
| `fenwick` | `Fenwick Vec<u64>` | 512 | 56.37 (54.58–61.28) | 3.06 (2.54–3.48) | 19.77× | 144.9 |
| `fifo` | `VecDeque<u64>` | 32 | 14.44 (13.87–15.64) | 1.22 (1.09–1.52) | 11.89× | 27.5 |
| `fifo` | `VecDeque<u64>` | 512 | 15.20 (14.85–15.72) | 1.16 (1.12–1.55) | 13.42× | 27.5 |
| `hash_map` | `HashMap<u64,u64>` | 32 | 44.91 (39.33–49.88) | 8.40 (7.81–11.64) | 4.92× | 90.0 |
| `hash_map` | `HashMap<u64,u64>` | 512 | 43.71 (40.22–51.97) | 9.10 (8.05–13.14) | 4.79× | 83.4 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 32 | 21.17 (18.63–23.17) | 6.14 (5.69–6.93) | 3.21× | 94.8 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 512 | 34.47 (31.49–40.99) | 12.22 (11.22–13.24) | 2.72× | 176.3 |
| `ordered_map` | `BTreeMap<u64,u64>` | 32 | 169.63 (167.68–173.32) | 10.14 (9.65–12.91) | 16.86× | 299.8 |
| `ordered_map` | `BTreeMap<u64,u64>` | 512 | 1505.48 (1428.55–1597.46) | 16.28 (13.69–18.73) | 94.91× | 3243.1 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 32 | 182.60 (175.36–190.74) | 14.60 (12.75–16.00) | 11.91× | 299.8 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 512 | 1552.01 (1533.47–1573.74) | 34.31 (30.51–38.15) | 45.49× | 3243.1 |
| `ordered_set` | `BTreeSet<u64>` | 32 | 129.12 (125.27–137.80) | 9.33 (8.27–11.44) | 13.50× | 219.1 |
| `ordered_set` | `BTreeSet<u64>` | 512 | 920.86 (901.87–964.59) | 14.66 (13.00–19.08) | 63.10× | 1882.4 |
| `ordered_set` | `sorted Vec<u64>` | 32 | 138.16 (129.40–141.62) | 11.85 (11.33–14.74) | 11.35× | 219.1 |
| `ordered_set` | `sorted Vec<u64>` | 512 | 968.70 (911.96–996.79) | 26.53 (23.60–28.50) | 36.95× | 1882.4 |
| `radix_prefix` | `trie insertion` | 32 | 469.72 (453.38–486.28) | 25.08 (21.69–29.79) | 19.01× | 1292.9 |
| `radix_prefix` | `trie insertion` | 512 | 508.52 (489.34–526.47) | 34.98 (31.59–40.06) | 14.82× | 1264.6 |
| `radix_prefix` | `trie lookup` | 32 | 212.02 (206.28–216.09) | 25.83 (22.62–31.48) | 8.07× | 497.9 |
| `radix_prefix` | `trie lookup` | 512 | 274.32 (261.14–290.12) | 34.01 (29.81–37.98) | 8.51× | 593.6 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 32 | 21.01 (19.72–22.50) | 4.26 (3.99–5.27) | 4.67× | 144.0 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 512 | 67.88 (65.00–71.72) | 7.85 (7.08–8.69) | 8.51× | 247.5 |
| `sparse_min` | `resident argmin` | 32 | 59.99 (58.26–61.16) | 2.45 (2.13–2.78) | 24.65× | 125.5 |
| `sparse_min` | `resident argmin` | 512 | 82.00 (78.45–85.10) | 2.34 (2.11–2.70) | 35.00× | 167.1 |
| `sparse_min` | `sparse table build` | 32 | 2433.28 (2359.74–2519.15) | 280.77 (256.27–303.83) | 8.67× | 6163.0 |
| `sparse_min` | `sparse table build` | 512 | 75911.13 (72900.59–79113.48) | 8832.81 (7984.18–10654.10) | 8.53× | 204055.0 |
| `stack` | `Vec<u64>` | 32 | 3.63 (2.92–4.29) | 0.74 (0.58–0.82) | 5.18× | 18.0 |
| `stack` | `Vec<u64>` | 512 | 3.35 (3.02–3.83) | 0.61 (0.59–0.91) | 4.85× | 18.0 |
| `treap` | `BTreeMap<u64,u64>` | 32 | 235.03 (226.60–247.05) | 10.88 (9.63–14.65) | 22.44× | 516.1 |
| `treap` | `BTreeMap<u64,u64>` | 512 | 356.12 (345.34–367.12) | 17.59 (16.01–21.36) | 20.00× | 810.2 |
| `treap` | `indexed treap Vec<Node>` | 32 | 233.97 (228.66–243.22) | 19.37 (17.34–21.94) | 12.42× | 516.1 |
| `treap` | `indexed treap Vec<Node>` | 512 | 353.02 (333.91–388.49) | 40.59 (35.76–47.44) | 9.12× | 810.2 |
| `union_find` | `weighted disjoint-set forest` | 32 | 58.19 (54.98–62.20) | 2.67 (2.47–3.47) | 20.82× | 101.3 |
| `union_find` | `weighted disjoint-set forest` | 512 | 64.22 (63.01–67.16) | 2.29 (2.14–2.45) | 29.03× | 114.8 |
| `vector` | `Vec<u64>` | 32 | 4.16 (3.92–5.00) | 0.95 (0.88–1.06) | 4.50× | 19.5 |
| `vector` | `Vec<u64>` | 512 | 4.03 (3.47–4.81) | 0.91 (0.86–1.14) | 4.14× | 19.5 |
| `weighted_csr` | `Kahn FIFO, DAG` | 16 | 1613.33 (1561.95–1638.21) | 112.60 (103.61–139.37) | 13.80× | 3495.0 |
| `weighted_csr` | `Kahn FIFO, DAG` | 256 | 24439.84 (23692.58–26147.66) | 1895.80 (1768.36–2430.18) | 12.22× | 57495.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 16 | 1420.54 (1344.42–1522.26) | 95.18 (82.33–121.67) | 15.18× | 2888.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 256 | 20442.48 (19577.20–22009.96) | 1491.31 (1406.69–1819.19) | 13.47× | 46088.0 |
| `weighted_csr` | `weighted CSR slices` | 16 | 3444.62 (3321.20–3662.70) | 264.22 (256.77–272.75) | 12.77× | 7379.0 |
| `weighted_csr` | `weighted CSR slices` | 256 | 432268.75 (414532.81–501180.47) | 21858.59 (19981.25–27396.88) | 19.36× | 943781.0 |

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

The executable SHA-256 is `f5147731eb19f3bd0314d52e75f8bf5d8940008e91a4a667231d63ca2bc7f241`. Built with `rustc 1.98.1 (48a229cea 2026-09-01)` for `x86_64-pc-windows-msvc`.
