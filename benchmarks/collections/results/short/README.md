# Paired collection measurements

Trame had the lower median paired time in 0 of 52 comparisons across 19 named structures and interfaces. Each row uses 20 alternating pairs. Timings are median nanoseconds per operation, with the middle 50% in parentheses. A ratio above 1 means Trame took longer. Ratios are computed within pairs before taking the median.

Graph operations include validation and a complete traversal for CSR, a complete shortest-path or topological run for weighted CSR and construction, closure and edge count for dense graphs. Sparse-table builds include one complete construction and consuming the table. Other rows average the operations in the indicated workload. See the [method](../../README.md) and [raw samples](samples.trc).

| Trame | Rust equivalent | Size | Trame ns | Rust ns | Trame / Rust | Ticks per op |
|---|---|---:|---:|---:|---:|---:|
| `bitset` | `packed Vec<u64>` | 32 | 3.82 (3.56–4.20) | 0.98 (0.85–1.01) | 3.90× | 31.0 |
| `bitset` | `packed Vec<u64>` | 512 | 3.77 (3.29–4.18) | 1.05 (0.95–1.18) | 3.50× | 31.0 |
| `chain_map` | `HashMap<u64,u64>` | 32 | 47.96 (45.15–49.11) | 8.85 (8.22–9.52) | 5.34× | 105.1 |
| `chain_map` | `HashMap<u64,u64>` | 512 | 44.70 (43.36–47.99) | 8.67 (8.01–10.05) | 5.41× | 104.0 |
| `csr` | `validated CSR slices` | 32 | 1434.47 (1366.37–1613.09) | 190.48 (164.17–215.44) | 7.92× | 6018.0 |
| `csr` | `validated CSR slices` | 512 | 23809.28 (23291.99–25459.86) | 2876.76 (2636.91–3961.52) | 8.48× | 95778.0 |
| `dense_graph` | `u64 bit rows` | 16 | 1583.59 (1478.06–1639.92) | 166.62 (139.72–213.22) | 8.78× | 8127.0 |
| `dense_graph` | `u64 bit rows` | 64 | 24998.63 (23586.82–26066.89) | 1404.30 (1336.91–1914.36) | 17.48× | 105046.0 |
| `deque` | `VecDeque<u64>` | 32 | 11.57 (11.21–12.33) | 1.00 (0.95–1.23) | 11.78× | 27.8 |
| `deque` | `VecDeque<u64>` | 512 | 11.75 (11.43–12.63) | 1.10 (0.96–1.39) | 10.75× | 27.8 |
| `fenwick` | `Fenwick Vec<u64>` | 32 | 33.05 (30.29–34.10) | 2.25 (1.86–2.73) | 13.79× | 94.7 |
| `fenwick` | `Fenwick Vec<u64>` | 512 | 60.58 (58.38–61.75) | 3.42 (2.90–4.16) | 17.53× | 144.9 |
| `fifo` | `VecDeque<u64>` | 32 | 16.55 (15.18–17.62) | 1.11 (1.06–1.71) | 14.02× | 27.5 |
| `fifo` | `VecDeque<u64>` | 512 | 14.83 (14.41–15.84) | 1.18 (1.08–1.26) | 12.84× | 27.5 |
| `hash_map` | `HashMap<u64,u64>` | 32 | 40.12 (38.20–42.74) | 8.92 (7.97–10.11) | 4.46× | 90.0 |
| `hash_map` | `HashMap<u64,u64>` | 512 | 45.48 (43.02–49.74) | 9.56 (8.63–11.58) | 4.65× | 83.4 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 32 | 18.12 (16.52–21.06) | 6.01 (5.67–6.77) | 3.00× | 94.8 |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 512 | 32.01 (27.38–41.63) | 12.08 (11.58–13.00) | 2.50× | 176.3 |
| `ordered_map` | `BTreeMap<u64,u64>` | 32 | 188.52 (183.40–209.52) | 13.37 (12.37–14.84) | 14.31× | 299.8 |
| `ordered_map` | `BTreeMap<u64,u64>` | 512 | 1440.10 (1391.00–1471.55) | 20.58 (18.26–22.68) | 74.27× | 3243.1 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 32 | 172.38 (161.71–179.47) | 12.46 (12.13–13.13) | 13.26× | 299.8 |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 512 | 1495.90 (1479.97–1551.73) | 31.74 (29.15–43.81) | 47.91× | 3243.1 |
| `ordered_set` | `BTreeSet<u64>` | 32 | 140.65 (125.77–146.21) | 9.72 (8.13–12.08) | 13.40× | 219.1 |
| `ordered_set` | `BTreeSet<u64>` | 512 | 966.71 (911.48–1053.62) | 14.08 (12.24–21.09) | 63.51× | 1882.4 |
| `ordered_set` | `sorted Vec<u64>` | 32 | 130.27 (126.07–133.49) | 13.50 (12.04–16.13) | 9.62× | 219.1 |
| `ordered_set` | `sorted Vec<u64>` | 512 | 914.63 (890.17–947.13) | 24.72 (23.27–27.58) | 37.12× | 1882.4 |
| `radix_prefix` | `trie insertion` | 32 | 476.17 (464.29–494.95) | 28.01 (23.60–30.89) | 17.31× | 1292.9 |
| `radix_prefix` | `trie insertion` | 512 | 522.54 (490.81–549.05) | 39.74 (35.30–44.52) | 13.58× | 1264.6 |
| `radix_prefix` | `trie lookup` | 32 | 249.35 (230.12–256.63) | 31.21 (27.54–35.74) | 8.17× | 497.9 |
| `radix_prefix` | `trie lookup` | 512 | 265.43 (251.34–280.41) | 34.63 (29.08–41.60) | 8.18× | 593.6 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 32 | 22.19 (21.31–24.08) | 4.77 (4.25–6.20) | 4.52× | 144.0 |
| `segment_tree` | `iterative segment tree Vec<u64>` | 512 | 72.42 (66.03–77.73) | 7.48 (7.02–8.93) | 9.32× | 247.5 |
| `sparse_min` | `resident argmin` | 32 | 64.47 (61.21–68.41) | 2.57 (2.39–2.99) | 25.39× | 125.5 |
| `sparse_min` | `resident argmin` | 512 | 83.48 (81.19–85.54) | 2.61 (2.16–2.98) | 32.29× | 167.1 |
| `sparse_min` | `sparse table build` | 32 | 2544.29 (2398.29–2624.76) | 270.48 (242.15–321.56) | 9.12× | 6163.0 |
| `sparse_min` | `sparse table build` | 512 | 81087.89 (75576.56–84713.67) | 8506.64 (7501.17–9296.88) | 9.51× | 204055.0 |
| `stack` | `Vec<u64>` | 32 | 3.06 (2.71–3.47) | 0.67 (0.53–0.78) | 5.04× | 18.0 |
| `stack` | `Vec<u64>` | 512 | 2.92 (2.79–3.40) | 0.69 (0.59–0.79) | 4.56× | 18.0 |
| `treap` | `BTreeMap<u64,u64>` | 32 | 246.35 (236.32–261.45) | 11.29 (9.98–13.55) | 21.46× | 516.1 |
| `treap` | `BTreeMap<u64,u64>` | 512 | 377.26 (369.33–396.66) | 19.64 (15.70–27.17) | 18.80× | 810.2 |
| `treap` | `indexed treap Vec<Node>` | 32 | 258.80 (250.64–269.46) | 18.76 (17.06–22.72) | 13.70× | 516.1 |
| `treap` | `indexed treap Vec<Node>` | 512 | 384.06 (366.57–395.79) | 43.89 (39.40–50.55) | 8.87× | 810.2 |
| `union_find` | `weighted disjoint-set forest` | 32 | 60.89 (57.63–65.13) | 2.51 (2.48–2.79) | 23.68× | 101.3 |
| `union_find` | `weighted disjoint-set forest` | 512 | 66.60 (64.50–67.87) | 2.16 (2.03–3.15) | 30.01× | 114.8 |
| `vector` | `Vec<u64>` | 32 | 5.66 (5.04–6.30) | 1.14 (1.01–1.36) | 4.80× | 19.5 |
| `vector` | `Vec<u64>` | 512 | 3.90 (3.60–4.30) | 0.89 (0.80–1.01) | 4.52× | 19.5 |
| `weighted_csr` | `Kahn FIFO, DAG` | 16 | 1875.78 (1686.02–1917.71) | 155.34 (137.54–179.13) | 11.49× | 3495.0 |
| `weighted_csr` | `Kahn FIFO, DAG` | 256 | 30944.34 (26954.49–34075.68) | 2510.74 (2117.38–3843.85) | 11.75× | 57495.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 16 | 1411.37 (1364.54–1555.85) | 103.77 (80.55–148.75) | 14.29× | 2888.0 |
| `weighted_csr` | `Kahn FIFO, cycle` | 256 | 20673.10 (20051.03–21634.72) | 1672.12 (1346.04–1948.29) | 13.38× | 46088.0 |
| `weighted_csr` | `weighted CSR slices` | 16 | 3908.02 (3679.53–4149.24) | 261.99 (245.25–299.05) | 14.27× | 7379.0 |
| `weighted_csr` | `weighted CSR slices` | 256 | 484506.25 (415848.44–504837.50) | 22168.75 (18528.12–31703.12) | 19.89× | 943781.0 |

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

The executable SHA-256 is `23d7dc975a043c97b4fb76975e92cc131af215d01248f92010f874d2b9225f48`. Built with `rustc 1.98.1 (48a229cea 2026-09-01)` for `x86_64-pc-windows-msvc`.
