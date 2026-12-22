# Ryzen 9 7945HX collection measurements

The [latest Trame versus Rust table](checked.md#trame-versus-rust) compares all 512 workloads, the 238 closest controls and each of the ten new collections. Trame took 5.04× and 4.95× as long as Rust at the median across those 238 controls in the two current loop runs.

## Initial measurements

Every paired median in this first set favored Rust. Earlier and later binaries trade places on individual workloads. All six timed processes replayed successfully on both machines with their original executables.

- The two runs of the word-access change improved the 512-entry hash map ratio from 2.76× in both baseline runs to 2.18× and 2.28×. The Trame hash is deterministic for trusted data. Rust's standard HashMap uses a keyed hash. This is an interface comparison only.
- The stack regressed in both comparisons. At 512 entries it went from 4.15 and 4.14 ns per operation to 11.55 and 11.66. The 512-bit set and the heap also regressed.
- Counting bit lengths in the compiler brought the 512-entry sparse-table query down to 42.20 ns from 126.31 and 146.09. Rust measured 5.15 ns in the same process. This single process gives a direction to retest. Sparse-table construction and unrelated workloads varied considerably.

The [checked loop results](checked.md) include all 512 workloads, separate scan controls, the later profile-guided builds and exact schedule checks.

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

## Round 2, read-only loops

Rust had the lower paired median in all 58 comparisons in each of five processes. The ratio is paired Trame time divided by Rust time. Two local builds of the compiler stages are each repeated with the same executable under Rust 1.98.1. The middle column uses Rust 1.99.1 on the measurement machine. Its 21 native checks passed in both profiles and four optimized harness tests passed. The same 58-case answer and logical-cost digest above matched on both machines. Every raw record replayed successfully with its own executable on both machines.

- The second compiler stage specializes read-only loops over validated slices. A declined specialization starts the original path with the original budget and storage. Traced code stays scalar.
- On the 256-vertex weighted shortest path workload the ratio fell from 7.60× and 8.87× to 2.60× and 2.58×. The 512-entry hash map moved from 2.26× and 2.24× to 1.65× and 1.64×, with the same hashing caveat as in the first round.
- Median paired ratios improved in 46 of 58 comparisons in the first pass and 48 in the repeat. This includes changes in code layout and measurement noise. The 512-entry heap remained around 7.4–7.9× slower than Rust. The 32-entry AVL against BTreeMap regressed in both comparisons. The sorted-vector ordered-set baseline varied considerably.
- Elapsed time across runs drifted. For example, the 512-bit set took 4.12 ns then 6.93 ns with the exact same new executable. Its paired Rust times moved from 2.13 ns to 3.49 ns. Use the paired data to assess changes.

[Five unmodified records](round-02.zip), 54,073 bytes. ZIP SHA-256 `19d6d1556ad493b65b22e0336049e9f4b93b7b07062c71ebf95b67379c7006a5`. Intervals below are UTC on 2026-12-22. Build flags, replay procedure, background work and limitations are as above.

| Raw record | Source | Interval | Executable SHA-256 | Record SHA-256 |
|---|---|---|---|---|
| `inlinewords.trc` | [`ca0d817325`](https://github.com/Ryd-rb/Trame/commit/ca0d817325ffdd45630e56077b23d1a823d3aea6) | 08:45:04–08:45:22 | `324b1d56f2bd828fd3fa52cb4dafaec42c88d0c0b854514a92360335e62c6316` | `fd2ecb36e83dd42c602e093c3e21b237ca4147e3a18cf3ba05cd650d5272bc33` |
| `reads.trc` | [`c2ce157e61`](https://github.com/Ryd-rb/Trame/commit/c2ce157e615f7a99818716f0cd61b85c0eb38922) | 08:55:15–08:55:31 | `3fc8ca74b02d552c078b1eceb852a8caffa67d9f9d1b8f1c705aa2f912b8901e` | `9c2ce06d49b318b4530d4541b4fd249ccc1121df542dee375d58a7098ea906ce` |
| `reads199.trc` | [`c2ce157e61`](https://github.com/Ryd-rb/Trame/commit/c2ce157e615f7a99818716f0cd61b85c0eb38922) | 09:01:00–09:01:18 | `7921c6b4b33ed3fe00a998859c7af32e1b6565a5ed4dcf710419b345bddde610` | `22c3acbc1b3b671ae164072441d33c9b912368f02f7dce80088adcfd1da1237d` |
| `inlinewords2.trc` | [`ca0d817325`](https://github.com/Ryd-rb/Trame/commit/ca0d817325ffdd45630e56077b23d1a823d3aea6) | 09:01:40–09:01:58 | `324b1d56f2bd828fd3fa52cb4dafaec42c88d0c0b854514a92360335e62c6316` | `8dd2d3dc9b13e259d1f7f61714efc1fa4cea0b8cdf214a2968037a931c437f73` |
| `reads2.trc` | [`c2ce157e61`](https://github.com/Ryd-rb/Trame/commit/c2ce157e615f7a99818716f0cd61b85c0eb38922) | 09:02:21–09:02:36 | `3fc8ca74b02d552c078b1eceb852a8caffa67d9f9d1b8f1c705aa2f912b8901e` | `fd2d3ceea5157f316365ad917c3c108302a3a42bd513a90943d9672d7c5d6713` |

| Structure | Rust baseline | Size | inlinewords | reads | reads199 | inlinewords2 | reads2 |
|---|---|---:|---:|---:|---:|---:|---:|
| `avl` | `BTreeMap<u64,u64>` | 32 | 23.15× | 27.09× | 26.82× | 25.12× | 28.66× |
| `avl` | `BTreeMap<u64,u64>` | 512 | 28.14× | 20.97× | 22.70× | 28.53× | 22.89× |
| `avl` | `indexed AVL Vec<Node>` | 32 | 12.85× | 11.09× | 11.44× | 11.34× | 11.98× |
| `avl` | `indexed AVL Vec<Node>` | 512 | 11.60× | 10.09× | 10.45× | 10.60× | 9.55× |
| `avl` | `resident indexed AVL` | 32 | 9.83× | 10.79× | 10.75× | 10.85× | 10.82× |
| `avl` | `resident indexed AVL` | 512 | 8.05× | 8.04× | 7.90× | 8.37× | 8.05× |
| `bitset` | `packed Vec<u64>` | 32 | 2.15× | 2.13× | 1.98× | 2.21× | 2.13× |
| `bitset` | `packed Vec<u64>` | 512 | 2.05× | 1.94× | 2.08× | 1.94× | 2.03× |
| `chain_map` | `HashMap<u64,u64>` | 32 | 3.17× | 2.37× | 2.43× | 3.10× | 2.31× |
| `chain_map` | `HashMap<u64,u64>` | 512 | 3.06× | 2.20× | 2.28× | 3.00× | 2.23× |
| `csr` | `validated CSR slices` | 32 | 7.36× | 6.05× | 5.93× | 7.47× | 6.12× |
| `csr` | `validated CSR slices` | 512 | 7.46× | 6.28× | 5.72× | 7.45× | 6.11× |
| `dense_graph` | `u64 bit rows` | 16 | 8.70× | 8.72× | 8.96× | 8.59× | 8.56× |
| `dense_graph` | `u64 bit rows` | 64 | 10.23× | 8.44× | 9.72× | 9.31× | 8.51× |
| `deque` | `VecDeque<u64>` | 32 | 6.11× | 5.10× | 6.09× | 5.44× | 4.81× |
| `deque` | `VecDeque<u64>` | 512 | 6.15× | 5.99× | 6.05× | 5.53× | 4.87× |
| `fenwick` | `Fenwick Vec<u64>` | 32 | 8.99× | 6.26× | 6.04× | 9.59× | 5.92× |
| `fenwick` | `Fenwick Vec<u64>` | 512 | 7.60× | 5.31× | 5.45× | 7.07× | 5.32× |
| `fifo` | `VecDeque<u64>` | 32 | 8.14× | 7.64× | 7.85× | 7.84× | 7.73× |
| `fifo` | `VecDeque<u64>` | 512 | 8.17× | 6.44× | 7.66× | 7.71× | 7.83× |
| `hash_map` | `HashMap<u64,u64>` | 32 | 2.53× | 1.69× | 1.56× | 2.46× | 1.57× |
| `hash_map` | `HashMap<u64,u64>` | 512 | 2.26× | 1.65× | 1.48× | 2.24× | 1.64× |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 32 | 6.30× | 6.27× | 6.61× | 6.34× | 6.25× |
| `min_heap` | `BinaryHeap<Reverse<u64>>` | 512 | 7.42× | 7.83× | 7.90× | 7.82× | 7.79× |
| `ordered_map` | `BTreeMap<u64,u64>` | 32 | 4.03× | 2.74× | 2.86× | 4.04× | 2.73× |
| `ordered_map` | `BTreeMap<u64,u64>` | 512 | 4.62× | 2.82× | 3.04× | 4.34× | 2.96× |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 32 | 5.44× | 3.71× | 2.84× | 3.85× | 2.53× |
| `ordered_map` | `sorted Vec<(u64,u64)>` | 512 | 2.89× | 2.05× | 1.64× | 2.55× | 1.62× |
| `ordered_set` | `BTreeSet<u64>` | 32 | 4.63× | 3.12× | 3.00× | 4.70× | 3.10× |
| `ordered_set` | `BTreeSet<u64>` | 512 | 4.62× | 2.65× | 2.50× | 4.27× | 2.70× |
| `ordered_set` | `sorted Vec<u64>` | 32 | 5.42× | 4.11× | 4.04× | 5.82× | 4.09× |
| `ordered_set` | `sorted Vec<u64>` | 512 | 3.38× | 1.61× | 2.42× | 2.75× | 2.48× |
| `radix_prefix` | `trie insertion` | 32 | 10.61× | 11.18× | 10.62× | 10.27× | 10.08× |
| `radix_prefix` | `trie insertion` | 512 | 9.56× | 8.86× | 8.53× | 8.47× | 8.36× |
| `radix_prefix` | `trie lookup` | 32 | 5.72× | 5.18× | 5.95× | 5.16× | 5.21× |
| `radix_prefix` | `trie lookup` | 512 | 5.36× | 5.11× | 5.50× | 5.26× | 4.77× |
| `segment_tree` | `iterative segment tree Vec<u64>` | 32 | 6.17× | 4.93× | 5.18× | 6.33× | 4.94× |
| `segment_tree` | `iterative segment tree Vec<u64>` | 512 | 5.48× | 3.67× | 3.78× | 4.82× | 3.70× |
| `sparse_min` | `resident argmin` | 32 | 6.90× | 7.25× | 7.23× | 7.45× | 7.24× |
| `sparse_min` | `resident argmin` | 512 | 6.80× | 7.41× | 7.54× | 7.32× | 7.18× |
| `sparse_min` | `sparse table build` | 32 | 5.76× | 5.14× | 5.68× | 5.12× | 5.74× |
| `sparse_min` | `sparse table build` | 512 | 6.08× | 5.31× | 6.06× | 6.29× | 5.34× |
| `stack` | `Vec<u64>` | 32 | 1.86× | 1.87× | 1.67× | 1.97× | 1.82× |
| `stack` | `Vec<u64>` | 512 | 1.88× | 1.81× | 1.61× | 1.96× | 1.79× |
| `treap` | `BTreeMap<u64,u64>` | 32 | 12.56× | 15.83× | 14.54× | 13.47× | 14.48× |
| `treap` | `BTreeMap<u64,u64>` | 512 | 12.72× | 13.37× | 13.12× | 12.60× | 12.25× |
| `treap` | `indexed treap Vec<Node>` | 32 | 10.03× | 7.57× | 9.86× | 8.21× | 9.59× |
| `treap` | `indexed treap Vec<Node>` | 512 | 7.37× | 6.50× | 6.15× | 6.39× | 6.60× |
| `union_find` | `weighted disjoint-set forest` | 32 | 13.23× | 8.63× | 10.35× | 10.25× | 8.71× |
| `union_find` | `weighted disjoint-set forest` | 512 | 13.30× | 10.39× | 10.88× | 12.07× | 10.51× |
| `vector` | `Vec<u64>` | 32 | 1.92× | 1.96× | 1.67× | 1.94× | 1.95× |
| `vector` | `Vec<u64>` | 512 | 1.91× | 1.93× | 1.49× | 1.93× | 1.92× |
| `weighted_csr` | `Kahn FIFO, DAG` | 16 | 6.60× | 6.55× | 5.78× | 7.08× | 6.39× |
| `weighted_csr` | `Kahn FIFO, DAG` | 256 | 6.70× | 6.44× | 5.62× | 6.69× | 6.39× |
| `weighted_csr` | `Kahn FIFO, cycle` | 16 | 7.57× | 5.74× | 6.20× | 7.41× | 6.11× |
| `weighted_csr` | `Kahn FIFO, cycle` | 256 | 8.12× | 6.06× | 6.39× | 7.94× | 5.91× |
| `weighted_csr` | `weighted CSR slices` | 16 | 7.22× | 4.48× | 4.11× | 7.41× | 4.44× |
| `weighted_csr` | `weighted CSR slices` | 256 | 7.60× | 2.60× | 2.62× | 8.87× | 2.58× |

## Round 3, writes and faults

The `frontend` runs precede the terminal write optimization. The `terminal` runs apply it to eligible checked updates. The `clock` runs also separate failed instructions from completed steps. Unsuffixed names use Rust 1.98.1. Names ending in `199` use Rust 1.99.1. All six executables reproduced the original 58 controls and replayed their own timing records on both machines. Rust won all 58 paired medians in every process.

For 512 entries in `chain_map`, median Trame time fell from 52.39 to 32.32 ns on the first toolchain and from 61.83 to 32.46 ns on the second. With the clock correction those times were 31.87 and 32.10 ns. Rust still finished in 19.16 and 19.00 ns in the corrected runs. The 512-entry `hash_map` illustrates the effect of host variation. On 1.98.1 both times rose after the terminal change, from 31.69 to 40.41 ns for Trame and 19.50 to 30.17 ns for Rust. The paired ratio improved even as the measured times got worse. Both map comparisons use different hash policies.

The table covers the affected maps, the stack regression from round 1 and the dense graph inner loop. Ratios divide Trame time by Rust time within pairs. The [complete raw records](round-03.zip) include all 348 rows in 65,769 bytes, SHA-256 `37b39a42af42ae3a9c14ba4b30b4bf23671e577ccc6b9828a1992f2865fdfd6a`.

| Structure | Rust baseline | Size | frontend | frontend199 | terminal | terminal199 | clock | clock199 |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `chain_map` | `HashMap<u64,u64>` | 32 | 2.34× | 2.25× | 1.77× | 1.40× | 1.75× | 1.40× |
| `chain_map` | `HashMap<u64,u64>` | 512 | 2.21× | 2.10× | 1.73× | 1.59× | 1.66× | 1.69× |
| `dense_graph` | `u64 bit rows` | 16 | 8.52× | 8.67× | 7.85× | 8.66× | 9.04× | 8.18× |
| `dense_graph` | `u64 bit rows` | 64 | 8.39× | 9.74× | 7.79× | 8.54× | 9.95× | 7.99× |
| `hash_map` | `HashMap<u64,u64>` | 32 | 1.69× | 1.70× | 1.40× | 1.63× | 1.71× | 1.71× |
| `hash_map` | `HashMap<u64,u64>` | 512 | 1.64× | 1.52× | 1.36× | 1.63× | 1.65× | 1.65× |
| `stack` | `Vec<u64>` | 32 | 1.89× | 1.67× | 1.97× | 1.52× | 1.92× | 1.75× |
| `stack` | `Vec<u64>` | 512 | 1.89× | 1.60× | 2.01× | 1.38× | 1.93× | 1.67× |

| Raw record | Source | Interval | Executable SHA-256 | Record SHA-256 |
|---|---|---|---|---|
| `frontend.trc` | [`0b82d640d0`](https://github.com/Ryd-rb/Trame/commit/0b82d640d0edc82d960650c3b549714c9efa5f8a) | 09:10:52–09:11:08 | `e8bb9e579e5a5d6af00e95478654eaf3617981fc4a012f7824a8ed6f92a96425` | `e3b7fda89dda31af8db5062d925c8d712f3da94633fa8c61e27d00831b7ce8dc` |
| `frontend199.trc` | [`0b82d640d0`](https://github.com/Ryd-rb/Trame/commit/0b82d640d0edc82d960650c3b549714c9efa5f8a) | 09:17:01–09:17:18 | `71da5b83da289a6d9df6c90657de4b21718dc193a6a0baad90ecbc0e122eee98` | `8624921433a465dc8b83a7ab0747197660945cfb0fd540c99c30764e8653e331` |
| `terminal.trc` | [`ed48ac462d`](https://github.com/Ryd-rb/Trame/commit/ed48ac462dd8f479191ca557ae7bbc1480161d31) | 09:35:34–09:35:49 | `c1dc951b06e7f46335834fa019b980bc5446d69e2ec37859e2b703d91a7b3def` | `5044186ed1d0fba29c42f42e497917b90112372f43f73f285dc123bbc1581371` |
| `terminal199.trc` | [`ed48ac462d`](https://github.com/Ryd-rb/Trame/commit/ed48ac462dd8f479191ca557ae7bbc1480161d31) | 09:41:42–09:41:58 | `8cc446e06a3304a2bd327a3808099388056ffbdfcbb45c261162034512ff8eff` | `05465e35660b953629064b3a4bc0f1b5f2a94f06af306d6b7501eed1737d6343` |
| `clock.trc` | [`9a3c027894`](https://github.com/Ryd-rb/Trame/commit/9a3c027894ae3d80590b09809e30525e6d4c1323) | 09:43:07–09:43:22 | `ffd806c19f886312cb31cb7111d0d6794de172f50074a61ec78dd240c0f2d121` | `9393358a5a7daa1fc42cb42f940fd28cb33b5fc9402a89e62428c68cc2060fed` |
| `clock199.trc` | [`9a3c027894`](https://github.com/Ryd-rb/Trame/commit/9a3c027894ae3d80590b09809e30525e6d4c1323) | 09:50:48–09:51:04 | `7518613d58098b21af3304d8a38c776873fdf8732376a1067e91e8712f8e6500` | `671846eecad545ac2a5ece2181dcc733188565bc2b77a705a18ecdf2514879c4` |

## Ten new collections

[Four raw records](vola.zip) (SHA-256 `3403f23b2f83b821be278ef9e3a2e5092961709f711ac111a4415a974221f0d7`) contain all 512 rows per executable, including 454 new rows. Each row has three warmups and 20 alternating pairs. Each process calibrated a common repeat count for its two sides. A lower ratio favors Trame. The table gives the median of the row medians within each Rust comparison family. Both toolchains compiled both sides, with overflow checks enabled. All four processes ran on the same Ryzen 9 7945HX.

The first two columns of results use the standalone integration revision. The last two include the compiler's declaration index. The locally built executables used Rust 1.98.1. The executables built on the measurement host used Rust 1.99.1. All four reproduced the two-round output and tick fingerprint `1982a9b0bbd81d73aba07f9a733057a424e20e09b5590d1b9ccad534fb0547e9`. The worker submissions reported one Windows CPU model in common. Their development environments should not be counted as ten independent hardware targets.

| Structure | Closest Rust control | All rows | Selected rows | Standalone 1.98 | Standalone 1.99 | Linked 1.98 | Linked 1.99 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [`robin_map`](../../../../stdlib/robin_map/) | Robin Hood table | 120 | 60 | 9.39× | 9.35× | 9.39× | 9.20× |
| [`bplus`](../../../../stdlib/bplus/) | Fixed B+ pages | 24 | 12 | 7.77× | 7.59× | 7.75× | 7.54× |
| [`red_black`](../../../../stdlib/red_black/) | Dense red-black arena | 16 | 8 | 10.78× | 10.14× | 10.24× | 10.27× |
| [`indexed_heap`](../../../../stdlib/indexed_heap/) | Indexed d-ary heap | 64 | 40 | 4.76× | 4.68× | 4.84× | 4.61× |
| [`patricia`](../../../../stdlib/patricia/) | Binary trie | 60 | 30 | 4.14× | 4.21× | 4.08× | 4.27× |
| [`rollback_dsu`](../../../../stdlib/rollback_dsu/) | Union by size with log | 12 | 10 | 5.70× | 5.98× | 5.83× | 5.87× |
| [`adjacency`](../../../../stdlib/adjacency/) | Adjacency pool | 38 | 14 | 6.99× | 6.64× | 6.83× | 6.90× |
| [`rank_select`](../../../../stdlib/rank_select/) | Packed bits | 34 | 30 | 7.05× | 7.11× | 6.99× | 7.10× |
| [`interval_tree`](../../../../stdlib/interval_tree/) | AVL interval arena | 50 | 18 | 10.50× | 9.56× | 10.22× | 9.44× |
| [`monotone_queue`](../../../../stdlib/monotone_queue/) | Ring buffer | 36 | 16 | 6.91× | 6.97× | 6.96× | 6.96× |

Rust had the lower paired median in all 238 selected rows in every process. These controls match the structures or their underlying algorithms as closely as the harness allows. Source-level representations, primitives and implementation details still differ. The raw records also include standard-library and simpler controls. Rank/select beat the additional naive bit scan for 511 and 8,191 bits in every pair of all four runs. One standalone 1.98.1 interval-tree row beat a simple BTreeMap cluster scan at size 512 (0.905×, 17/20). That result did not repeat. These are elapsed times on one processor. They establish no energy, peak memory or other target claims.

All records passed the original executable's strict replay on both machines. A separate local test repeated the union of the recorded schedules (803 combinations of structure, control, size and repeat count). It checked workload identity, operation counts, Trame/Rust result digests and exact Trame ticks. In 19 churn cases with differing calibration lengths, ticks per round varied. The arena is initialized once and removal and reinsertion can change later work. Compare totals at identical repeat counts. The raw files retain every sample.

| File | Source | UTC on 2026-12-22 | Executable SHA-256 | Record SHA-256 |
| --- | --- | --- | --- | --- |
| `vola.trc` | [`15423d8d26`](https://github.com/Ryd-rb/Trame/commit/15423d8d267604c3874ff665abfbedfe48d45102) | 10:05:44–10:09:04 | `bac904d8e9ebe10fee02a928c2764f5986283f5d9511db551ef57c63f3d243b9` | `1abea4c0fa713337452e2d921c72e91e50c18412a8d5390306c39022d0767581` |
| `vola199.trc` | [`15423d8d26`](https://github.com/Ryd-rb/Trame/commit/15423d8d267604c3874ff665abfbedfe48d45102) | 10:01:08–10:04:34 | `815a98c18c33dc5f2673f44be383cd002e8262dc50a363d2483400edcaec0625` | `eb326852ac23f89e5881e5466a028219f21b4e512f8db4a58c8f7d68edd652c3` |
| `linked.trc` | [`16eeccca29`](https://github.com/Ryd-rb/Trame/commit/16eeccca297fe8ce93742bc2bc1562dfbc1abb06) | 10:23:58–10:27:22 | `3be87d902cbf1b77ddc2665f1572f4473c3d1d38dc06d7faf95a9501dccd9976` | `a704e3f76e19be248f6638688083c943a373421a472c476ebc5581a8c9d5f2fc` |
| `linked199.trc` | [`16eeccca29`](https://github.com/Ryd-rb/Trame/commit/16eeccca297fe8ce93742bc2bc1562dfbc1abb06) | 10:19:10–10:22:36 | `7bb13db5959b9c2e9890d6fdb08601422ef42571a5a70002092ca9d9a65a6a78` | `2cb8c3832ea6fa9220595671423c4192b677075e33687ab92c18c4006a11f5d0` |
