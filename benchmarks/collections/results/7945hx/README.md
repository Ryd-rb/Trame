# Ryzen 9 7945HX collection measurements

Every paired median in this first set favored Rust. Earlier and later binaries trade places on individual workloads. All six timed processes replayed successfully on both machines with their original executables.

- The two runs of the word-access change improved the 512-entry hash map ratio from 2.76× in both baseline runs to 2.18× and 2.28×. The Trame hash is deterministic for trusted data. Rust's standard HashMap uses a keyed hash. This is an interface comparison only.
- The stack regressed in both comparisons. At 512 entries it went from 4.15 and 4.14 ns per operation to 11.55 and 11.66. The 512-bit set and the heap also regressed.
- Counting bit lengths in the compiler brought the 512-entry sparse-table query down to 42.20 ns from 126.31 and 146.09. Rust measured 5.15 ns in the same process. This single process gives a direction to retest. Sparse-table construction and unrelated workloads varied considerably.

## Conditions and reproducibility

These are development measurements of the checked native bootstrap on an AMD Ryzen 9 7945HX with 32 logical processors, Windows build 26300, little-endian 64-bit x86. The measurement machine ran the ordinary background recorder. No dedicated-core claim is made. Each workload used 20 alternating pairs from one executable under the [same build settings and timing protocol](../../README.md). Each column below represents a separate process. Dynamic frequency, scheduling, code layout and randomized Rust table keys can vary between processes. Use within-pair ratios when comparing. No timing here establishes a universal speed, peak memory or energy advantage.

The first five measurements used the original Windows binaries from Rust 1.98.1. The last used Rust 1.99.1 on the measurement machine with the same locked sources and emitted assembly enabled. This separate toolchain ran all 19 native tests in both profiles and four optimized harness tests. The controls on the two machines and two toolchains agreed on SHA-256 `1d62ad8e3b8fd05810efd061b0e85f5705104d36f4ee61b9361bdbade363b901` for the 58 untimed workloads. The binaries have different identities. The earlier shifts executable predated the probe option and was checked by exact replay.

The [six original compact timing records](round-01.zip) occupy 62723 bytes together. ZIP SHA-256 is `2fe47871512d9281588180da2df864f30cfa75eea236d38ee03351a80e51fb81`. Extract to a fresh directory. Pass a record to the corresponding executable with `--replay FILE`. An unrelated rebuild cannot vouch for a different executable. Use the Cargo example `summary` to read any of the rows without executing the measured binary. The original host retains the exact binary copies and run logs separately. The host clock times below are UTC on 2026-12-22.

| Raw record | Source | Interval | Executable SHA-256 | Record SHA-256 |
|---|---|---|---|---|
| `shifts.trc` | [`1aede7e2a9`](https://github.com/Ryd-rb/Trame/commit/1aede7e2a9732fa8999f34ceed10c153b2ec2702) | 08:29:36–08:29:56 | `e2112ab7e9d446853a41b01b7045a128f28c5033bea2fe63f0742a20cfdbc96a` | `2287a7d2101e5c79528696db51b1dcf001b96dad764b154ce81a9f1da430f2b2` |
| `words.trc` | [`4a2433e87a`](https://github.com/Ryd-rb/Trame/commit/4a2433e87accfca41327c4004cfba2d273309554) | 08:30:31–08:30:48 | `d5e06000ea5ef98d6b2872ef29352e921257ed6fcafea83993ec7ce7c91dde35` | `130e7b7121daf2ec5d16bd2e993ce09fb0a5e73931c50ccc42865b5936639ea0` |
| `words2.trc` | [`4a2433e87a`](https://github.com/Ryd-rb/Trame/commit/4a2433e87accfca41327c4004cfba2d273309554) | 08:31:50–08:32:09 | `d5e06000ea5ef98d6b2872ef29352e921257ed6fcafea83993ec7ce7c91dde35` | `8492d88e557007314f50aeb33da856d344f2bd2de97e8b67e277c2c0cd149f5b` |
| `shifts2.trc` | [`1aede7e2a9`](https://github.com/Ryd-rb/Trame/commit/1aede7e2a9732fa8999f34ceed10c153b2ec2702) | 08:32:44–08:33:02 | `e2112ab7e9d446853a41b01b7045a128f28c5033bea2fe63f0742a20cfdbc96a` | `c582f33cca1533cb9c15af029657cac195dd00feb1ea82282042ead31f1fd800` |
| `counted.trc` | [`47ab0b7fb0`](https://github.com/Ryd-rb/Trame/commit/47ab0b7fb0cee63bae4817c4311bef574f37486e) | 08:35:41–08:35:59 | `2df279dea86b43695246ca86245a5fdd7a8a6eaadcd5c9e4b35b18ed01277672` | `4a6ccbab54298d223357a0c878fbd70cfcf158bea4feea5c6dcf62d2fce11c84` |
| `counted199.trc` | [`47ab0b7fb0`](https://github.com/Ryd-rb/Trame/commit/47ab0b7fb0cee63bae4817c4311bef574f37486e) | 08:42:49–08:43:07 | `7152ccf92e882b72ef63895c1afd6765425427b90ffb5103f63ddbacd0ea2198` | `bcedb4c8a5100116626ea4c753952c8d7ce6bb39d4ef3a33302b2cf9c6c86e0c` |

## Median paired Trame time divided by Rust time

Each column has 58 rows. Below 1 is faster for Trame. Sizes and the Rust comparator are part of the workload identity. Logical step counts and operation counts were checked per round, including when calibration selected different numbers of rounds.

| Structure | Rust baseline | Size | shifts | words | words2 | shifts2 | counted | counted199 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `avl` | `BTreeMap<u64,u64>` | 32 | 24.32× | 21.84× | 21.82× | 24.53× | 22.49× | 22.43× |
| `avl` | `BTreeMap<u64,u64>` | 512 | 29.39× | 20.42× | 27.00× | 26.89× | 27.45× | 24.27× |
| `avl` | `indexed AVL Vec<Node>` | 32 | 13.18× | 12.21× | 12.33× | 10.88× | 12.19× | 12.16× |
| `avl` | `indexed AVL Vec<Node>` | 512 | 9.65× | 10.47× | 11.20× | 12.06× | 11.10× | 11.23× |
| `avl` | `resident indexed AVL` | 32 | 8.70× | 11.32× | 10.04× | 8.66× | 10.92× | 9.98× |
| `avl` | `resident indexed AVL` | 512 | 7.13× | 8.66× | 8.28× | 7.09× | 8.19× | 8.24× |
| `bitset` | `packed Vec<u64>` | 32 | 1.88× | 5.70× | 5.70× | 1.87× | 5.72× | 5.98× |
| `bitset` | `packed Vec<u64>` | 512 | 1.77× | 5.50× | 5.60× | 1.78× | 5.49× | 5.72× |
| `chain_map` | `HashMap<u64,u64>` | 32 | 3.35× | 2.85× | 2.86× | 3.34× | 2.86× | 2.87× |
| `chain_map` | `HashMap<u64,u64>` | 512 | 3.24× | 2.75× | 2.76× | 3.23× | 2.78× | 2.75× |
| `csr` | `validated CSR slices` | 32 | 3.17× | 6.38× | 6.38× | 3.14× | 6.38× | 6.32× |
| `csr` | `validated CSR slices` | 512 | 3.28× | 6.21× | 6.52× | 3.28× | 6.41× | 6.26× |
| `dense_graph` | `u64 bit rows` | 16 | 4.07× | 10.18× | 10.13× | 4.06× | 8.14× | 7.93× |
| `dense_graph` | `u64 bit rows` | 64 | 6.05× | 14.44× | 13.91× | 5.71× | 9.78× | 9.29× |
| `deque` | `VecDeque<u64>` | 32 | 7.16× | 5.52× | 5.61× | 7.05× | 6.16× | 6.07× |
| `deque` | `VecDeque<u64>` | 512 | 7.16× | 6.04× | 5.65× | 7.04× | 6.21× | 6.04× |
| `fenwick` | `Fenwick Vec<u64>` | 32 | 10.69× | 8.28× | 8.23× | 10.68× | 9.08× | 8.55× |
| `fenwick` | `Fenwick Vec<u64>` | 512 | 10.13× | 7.44× | 7.68× | 10.06× | 8.41× | 7.22× |
| `fifo` | `VecDeque<u64>` | 32 | 8.50× | 6.52× | 7.78× | 10.28× | 7.77× | 7.76× |
| `fifo` | `VecDeque<u64>` | 512 | 10.37× | 6.37× | 7.85× | 9.65× | 7.85× | 6.41× |
| `hash_map` | `HashMap<u64,u64>` | 32 | 3.00× | 2.37× | 2.47× | 3.00× | 2.47× | 2.49× |
| `hash_map` | `HashMap<u64,u64>` | 512 | 2.76× | 2.18× | 2.28× | 2.76× | 2.29× | 2.29× |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 32 | 2.37× | 3.60× | 3.58× | 2.37× | 5.42× | 5.32× |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 512 | 2.92× | 4.10× | 4.10× | 2.93× | 6.56× | 6.42× |
| `ordered_map` | `BTreeMap<u64,u64>` | 32 | 4.70× | 4.15× | 4.15× | 4.75× | 4.31× | 4.30× |
| `ordered_map` | `BTreeMap<u64,u64>` | 512 | 5.09× | 4.81× | 4.63× | 5.14× | 4.88× | 4.91× |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 32 | 6.20× | 5.58× | 5.60× | 6.30× | 3.92× | 3.98× |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 512 | 3.23× | 2.66× | 3.03× | 3.20× | 2.63× | 3.00× |
| `ordered_set` | `BTreeSet<u64>` | 32 | 5.37× | 4.84× | 4.82× | 5.35× | 4.75× | 4.92× |
| `ordered_set` | `BTreeSet<u64>` | 512 | 5.27× | 4.90× | 4.89× | 5.27× | 4.72× | 5.00× |
| `ordered_set` | `sorted Vec<u64>` | 32 | 6.16× | 3.69× | 5.47× | 6.61× | 5.45× | 5.49× |
| `ordered_set` | `sorted Vec<u64>` | 512 | 3.80× | 3.23× | 3.49× | 3.84× | 3.49× | 3.50× |
| `radix_prefix` | `trie insertion` | 32 | 10.30× | 9.80× | 9.57× | 10.29× | 9.79× | 9.46× |
| `radix_prefix` | `trie insertion` | 512 | 9.66× | 8.69× | 9.03× | 9.65× | 9.11× | 9.04× |
| `radix_prefix` | `trie lookup` | 32 | 5.19× | 5.34× | 5.34× | 5.18× | 5.38× | 5.83× |
| `radix_prefix` | `trie lookup` | 512 | 4.84× | 5.03× | 5.01× | 4.85× | 4.99× | 5.38× |
| `segment_tree` | `iterative segment tree Vec<u64>` | 32 | 2.59× | 6.55× | 6.06× | 2.59× | 5.76× | 6.19× |
| `segment_tree` | `iterative segment tree Vec<u64>` | 512 | 2.39× | 5.31× | 5.69× | 2.40× | 5.23× | 5.15× |
| `sparse_min` | `resident argmin` | 32 | 11.57× | 13.20× | 13.24× | 11.49× | 7.47× | 7.56× |
| `sparse_min` | `resident argmin` | 512 | 14.44× | 18.21× | 17.97× | 14.10× | 7.82× | 7.42× |
| `sparse_min` | `sparse table build` | 32 | 10.21× | 5.37× | 5.60× | 10.66× | 5.07× | 6.48× |
| `sparse_min` | `sparse table build` | 512 | 11.43× | 5.35× | 5.27× | 11.60× | 5.94× | 6.00× |
| `stack` | `Vec<u64>` | 32 | 1.78× | 5.01× | 5.23× | 1.77× | 5.42× | 6.39× |
| `stack` | `Vec<u64>` | 512 | 1.80× | 4.68× | 5.28× | 1.80× | 5.47× | 5.19× |
| `treap` | `BTreeMap<u64,u64>` | 32 | 13.72× | 13.07× | 14.40× | 13.78× | 13.03× | 13.19× |
| `treap` | `BTreeMap<u64,u64>` | 512 | 13.28× | 12.27× | 13.54× | 13.33× | 13.47× | 14.05× |
| `treap` | `indexed treap Vec<Node>` | 32 | 10.47× | 10.06× | 10.09× | 10.61× | 10.03× | 8.60× |
| `treap` | `indexed treap Vec<Node>` | 512 | 7.60× | 7.51× | 7.50× | 7.61× | 7.50× | 7.54× |
| `union_find` | `weighted disjoint-set forest` | 32 | 14.53× | 11.93× | 11.93× | 11.74× | 11.62× | 12.38× |
| `union_find` | `weighted disjoint-set forest` | 512 | 14.65× | 11.81× | 11.74× | 14.71× | 11.61× | 12.33× |
| `vector` | `Vec<u64>` | 32 | 2.05× | 5.79× | 5.72× | 2.06× | 5.18× | 5.76× |
| `vector` | `Vec<u64>` | 512 | 1.98× | 5.53× | 5.71× | 2.08× | 5.23× | 5.69× |
| `weighted_csr` | `Kahn FIFO, DAG` | 16 | 11.16× | 6.68× | 6.67× | 11.51× | 6.24× | 6.54× |
| `weighted_csr` | `Kahn FIFO, DAG` | 256 | 11.16× | 6.54× | 7.05× | 11.69× | 6.59× | 6.82× |
| `weighted_csr` | `Kahn FIFO, cycle` | 16 | 11.06× | 6.48× | 6.42× | 11.29× | 5.95× | 6.81× |
| `weighted_csr` | `Kahn FIFO, cycle` | 256 | 11.53× | 6.55× | 6.30× | 11.97× | 6.45× | 7.15× |
| `weighted_csr` | `weighted CSR slices` | 16 | 9.73× | 6.69× | 6.69× | 9.67× | 6.67× | 6.81× |
| `weighted_csr` | `weighted CSR slices` | 256 | 11.31× | 6.53× | 6.56× | 9.04× | 8.84× | 6.76× |

## Profile follow-up

LLVM profiling used the counted source with a separate instrumented executable. The regular uninstrumented assembly for the stack sequence grew from 523 to 855 non-directive instruction lines and from 80 to 176 jump instructions between shifts and counted. It now contains two scalar fallback calls. For the bitset workload those counts went from 545 to 1,392 and from 86 to 328, with five scalar fallback calls. These are static counts over the complete workload functions, including both comparison paths. They motivated a test of retaining the fallback in the caller and keeping immutable slice reads local to checked loops.

The 1.98.1 replay profile has SHA-256 `e73a1c043a2c588867c9e2702a5ef9a7ed6ccc7dfcc09588bb9fef101dded2d0`. The companion ordinary assembly has SHA-256 `38dcb5161052388a732d4c4f9ac56bf05477bd8aa4502b474f43f169615c5364`. Both passed the workload controls.
