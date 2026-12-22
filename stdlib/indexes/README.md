# Caller-owned advanced indexes in Trame

Two readable `!s1` UM-S modules implement a binary radix prefix tree and a static
sparse-table range-minimum index. The `.trame` files are the implementation source
of truth. They use checked scalar operations, explicit pointer offsets, typed
loads and stores, nonrecursive calls and bounded block loops. They import no
allocator, I/O, host algorithm or service.

Counts, addresses, values, positions and node IDs are `u64`. Status is `u16`.
Zero and `u64::MAX` are valid stored values. Status 0 means success, 1 means
absent or invalid query range, 2 means insufficient capacity, and 3 means invalid
scalar metadata or a detected malformed traversed node/table index. Failure
returns zero value/index fields. Failed `put` preserves its incoming n. Failure
never writes bytes. Callers retain returned metadata.

## Storage and proof obligations

Every pointer grants its explicit live, eight-byte-aligned buffer from the
pointer's current position. Read bytes must be initialized and positively shared.
Writes need exclusive full shares. The caller supplies sufficient allocation
extent and returns all grants to itself after the call. Pointers are never
retained. A zero-length buffer still needs a legal live pointer.

Scalar validation does not establish pointer extent, rights or initialization.
The evaluator rejects accesses that violate these obligations. Content invariants
below remain caller obligations. Defensive checks on visited nodes and indices
provide bounded diagnostics. They do not authenticate an arbitrary corrupted
structure. Source and table buffers must be disjoint during sparse construction.
Internal helpers are available only with their stated caller-established bounds.

## Binary radix prefix tree: radix_prefix.trame

`p` grants c nodes, each four u64 words, in this order:

| Field | Meaning |
| --- | --- |
| 0 | Zero-bit child ID, or 0 for absent |
| 1 | One-bit child ID, or 0 for absent |
| 2 | Present value flag, exactly 0 or 1 |
| 3 | Value, initialized even when absent |

IDs start at 1. Node id occupies words `(id-1)*4` through `(id-1)*4+3`.
Root ID is 1. Require `1 <= n <= c <= 576460752303423487` after init.
The first n nodes are initialized and form the rooted binary prefix tree produced
by this module. Every child has `parent < child <= n`, each non-root node has
one parent, and depth is at most 32. Unused capacity may be uninitialized.
Callers must preserve these invariants and use the exact n returned by put.

| Function | Inputs | Outputs |
| --- | --- | --- |
| `init` | p,c | status,n |
| `put` | p,c,n,address,prefix_bits,value | status,new_n,old_value |
| `get` | p,c,n,address,prefix_bits | status,value,matched_bits |
| `longest` | p,c,n,address | status,value,matched_bits |

Addresses lie in `0..=4294967295`, prefix lengths in `0..=32`. Prefixes use the
most significant address bits. Lower host bits are ignored. Length zero is the
default route. These are numeric keys and involve no real network access.

Init checks capacity, initializes exactly the root's four words and returns n=1.
Zero capacity returns status 2 and n=0. Existing storage is replaced logically
by a new empty tree, with all trailing bytes preserved.

Put first follows the existing prefix path. At a missing edge it computes the
entire required suffix length and checks free capacity before writing. It then
initializes and appends exactly those nodes. A new prefix returns old_value=0.
Replacing an existing value returns the old value and succeeds at full capacity.
Distinguish a new zero-valued prefix by calling get before put when needed.
An existing structural node without a value can receive a value without growing n.
No delete or node reuse is provided.

Get requires the exact prefix to carry a value. Longest returns the most specific
present prefix along the address path. Absence returns `(1,0,0)`. A successful
default route returns `(0,value,0)`. Both preserve all storage. A traversed child
outside `(parent,n]` or visited flag above 1 returns status 3. All traversals have
at most 32 child steps. Put additionally initializes at most 32 nodes. Extra
scalar space is constant.

For example, insert `(0,0,9)`, `(2147483648,1,7)`, and `(2882400000,24,3)`.
Lookup `2882400015` returns value 3 and length 24. Lookup `2147483649` returns
value 7 and length 1. Lookup 0 returns value 9 and length 0.

## Static range minimum and argmin: sparse_min.trame

`p` contains n source values. `t` grants c table words. Require
`c <= 2305843009213693951` and `n <= 36028797018963967`. This deliberately bounded
n keeps every table-size multiplication, byte offset and span doubling in range.
For n>0 define `levels=floor(log2(n))+1`, otherwise levels=0. The table reserves
`needed=n*levels` words. Capacity must cover needed. Scalar validation and capacity
checks run before any data access.

| Function | Inputs | Outputs |
| --- | --- | --- |
| `build` | p,t,c,n | status,used_words |
| `query` | p,t,c,n,left,right | status,value,index |

Build writes argmin indices into rectangular rows. Cell `k*n+i` covers the span
`[i,i+2^k)`, and exists when `i+2^k<=n`. Every cell chooses the smallest source
value, breaking ties at the smallest source index. Invalid cells at each row's
end and all excess capacity remain unchanged. No source bytes change. Empty
construction succeeds with used_words=0 and performs no access. A single-element
build writes the index 0 and needs no source read.

Query accepts a nonempty half-open range `0 <= left < right <= n`. An empty,
reversed or out-of-range interval returns status 1. It compares two overlapping
power-of-two intervals and returns both the minimum and its leftmost absolute
source index. It checks both loaded table indices against n before source access.
The source values and built table must remain unchanged between construction and
query, with identical n. Every table cell the query reads must have been built.

Build uses O(n log n) work and O(n log n) caller storage. Query uses O(log n)
scalar work to compute the interval exponent, two table reads and three source
reads. It uses constant extra scalar space. There is no implicit logarithm table.
For source `[8,3,3,9]`, query `[0,4)` returns `(0,3,1)` and `[2,4)` returns
`(0,3,2)`.

## Development checks and performance workloads

The temporary `checks/` Rust crate exposes `source(module)` and
`contracts(module)` for both module IDs. Each declaration has its own
`<function>_contract` typed registry entry. The registry does not encode complete
proof predicates or immutable Artifact authority. Tests decode and execute exact
source bytes through the typed-02 Machine. See [CHECKS.md](CHECKS.md).

[Measured comparisons](../../benchmarks/collections/results/avl/README.md) and [the measurement method](../../benchmarks/collections/README.md) document the actual workloads and results. Proposed practical workloads are numeric routing-table
prefix updates and longest-prefix probes, plus immutable sampled-series range
minima. Use small and larger sets, mixed hit/miss probes and equal operation
counts, with construction and resident query time separately reported.

For radix, use a separately written Rust binary prefix tree with the same depth,
node representation, preallocation, capacity semantics and longest/exact APIs.
Also report any idiomatic alternative with representation differences explicit.
For sparse minima, use an independently written Rust sparse table with the same
leftmost tie rule and fixed source inputs. Document rectangular versus compact
rows and runtime logarithm calculation. Consume and compare every result before
and after measurement, record paired integer samples and identities, and retain
poor results. Interpreter ticks provide logical evidence only. No timing, energy,
peak-memory, production release or universal proof claim follows from these checks.
