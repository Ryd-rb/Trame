# Caller-owned graph structures in Trame

Thirteen public operations in three hand-maintained `!s1` UM-S modules. The
`.trame` files implement the algorithms; Rust supplies only concrete development
execution, independently written models, and the typed registry in
`checks/src/lib.rs`. There are no imports, hidden allocation, recursion, globals,
I/O or host algorithm substitutions. This is development source, with no
admission, proof, release or production authorization claim.

All scalar counts, vertices, indices and elements are u64. Status is u16:
0 success, 1 vertex outside the operation domain, 3 malformed scalar metadata
or detected malformed content. Every nonzero status preserves all bytes and
returns zero in every additional result. Capacity failures are status 3. No
failure clears a buffer. No operation retains a pointer or a resource grant.

## Storage and caller obligations

Every pointer names a live eight-byte-aligned caller-owned range, beginning at
its current position. Counts measure words, not bytes. General word counts must
be at most `floor(u64::MAX/8) = 2305843009213693951`. Each read requires initialized
bytes and positive permission shares; each write requires full exclusive shares.
The caller supplies actual allocation extent and declared effect ranges. Scalar
validation cannot discover allocation size, manufacture permission or initialize
unread data. False allocation, initialization or rights claims cause evaluator
rejection, not a library status. Empty buffers still use legal live pointers.

All separate buffers in an operation must be disjoint, including unused capacity.
Read-only entry points need no write grant. Every contract returns all incoming
grants. Internal helpers are implementation details whose callers establish their
bounds; they are not public APIs. The Rust registry binds exact signatures only;
its concrete grants do not constitute full proof contracts.

## Compressed sparse row directed graph: csr.trame

The immutable `o` buffer has n+1 initialized offsets; `e` has m initialized edge
vertices. Require `n < 2305843009213693951` and
`m <= 2305843009213693951`, so both byte extents are representable. Vertices are
0..n-1. Duplicate edges, self edges, cycles and empty adjacency rows are valid.
No sorted-neighbor precondition applies.

| Function | Inputs | Outputs |
| --- | --- | --- |
| validate | o,e,n,m | status |
| neighbors | o,e,n,m,v | status,start,end |
| bfs | o,e,n,m,start,d,q,c | status,reached |

`validate` first checks scalar bounds, then o[0]=0, all adjacent offsets
nondecreasing and <=m, o[n]=m, and every edge vertex <n. It checks each offset
before it can be used as an edge index. No derived pointer is constructed from
unvalidated graph content. The empty graph is exactly n=m=0 with o=[0].

`neighbors` validates the whole graph before checking v. On success, iterate
`e[start..end]` for v's neighbors. This full validation costs O(n+m); callers
who want repeated neighbor traversal can validate once and use the explicit CSR
representation directly under its established invariant.

`bfs` computes shortest unweighted directed path distances. Caller-owned d and q
each grant c words, with `n <= c <= 2305843009213693951`. Capacity is checked
first, graph validation second, start<n third; failures write nothing. On success
d[0..n] contains distances from start, with u64::MAX for unreachable vertices.
q[0..reached] contains each reached vertex exactly once in discovery order.
Neighbors are visited in stored edge order. q[reached..c] and d[n..c] retain
their initial bytes. No contents need be initialized in d or q on entry.

Marking distance before enqueue ensures at most n enqueues, even for duplicate
or cyclic edges. A reached distance is at most n-1; the next-distance calculation
fits u64. Loops use monotonically increasing, bounded indices. Runtime O(n+m)
and auxiliary storage 2n caller words. Invalid start on an empty graph is 1.

Example: o=[0,3,4,4,4], e=[0,1,1,0], n=m=4, start=0 yields reached=2 and
d=[0,1,MAX,MAX]. This includes a self edge, duplicate edge, cycle and two isolated
vertices.

## Packed dense directed graph: dense_graph.trame

One initialized u64 row per vertex, bounded to `0 <= n <= 64`. Bit v in row u
represents u->v. This is a fixed-word bit matrix, not an arbitrary-size matrix.
The caller grants n words. Valid graph rows have zero bits at positions >=n;
init establishes this invariant and assign/closure preserve it. All non-init
operations read initialized rows. `edge_count` explicitly masks padding, so it
also accepts nonzero padding; `has` reads only the selected logical bit and
`assign` preserves padding. Closure requires the valid graph invariant.

| Function | Inputs | Outputs |
| --- | --- | --- |
| init | p,n | status |
| has | p,n,u,v | status,bit |
| assign | p,n,u,v,value:bool | status,old_bit |
| closure | p,n | status |
| edge_count | p,n | status,count |

`init` writes zero rows without reads. `assign` sets or clears an edge, returning
its previous 0/1 value; self edges are allowed. `closure` uses iterative bit-row
Warshall: for each pivot k, any row containing k is ORed with row k. It computes
positive-length reachability: a diagonal bit appears only for an existing self
edge or a cycle. It does not insert reflexive zero-length paths. Closure is
idempotent. Edge count is at most 4096. Shifts are guarded to 0..63, including
the n=64 mask special case. Empty init/closure/count succeed without access.
has/assign on empty graphs return 1. Access/assign O(1), init O(n), count
O(n+set bits), closure O(n squared) word operations with O(1) scalar scratch.

## Disjoint-set forest: union_find.trame

Two disjoint buffers `p` (parent) and `s` (size), each n words. The caller grants
`n <= 2305843009213693951`. Valid content is a forest of in-range parent indices,
each component ending in one self-parent root. Root size equals the number of
vertices in that component. Nonroot size slots contain stale values and are
not interpreted. init establishes the invariant; all operations preserve it.

| Function | Inputs | Outputs |
| --- | --- | --- |
| init | p,s,n | status |
| find | p,s,n,x | status,root |
| union | p,s,n,a,b | status,root,merged |
| same | p,s,n,a,b | status,connected |
| component_size | p,s,n,x | status,size |

`init` writes p[i]=i and s[i]=1, requiring no initialized input. `find`, `same`
and `component_size` perform iterative full path compression and therefore
require write permission to parent paths, even when logically querying. `union`
attaches the smaller component root to the larger; equal sizes retain the first
argument's current root. It returns merged=1 for a new union or 0 for an already
connected pair. Successful same returns connected as u64 0/1. All paths used by
a successful operation are compressed before union's final root link. Root size
of the winning component is updated; losing size slots retain stale values.

Each root search is read-only, checks the initial index, checks every next parent
before access, and stops after at most n parent loads. Cycles, out-of-range
parents and root sizes outside 1..n return 3. Both union/same searches finish
before either path is mutated. Union also checks `size_b <= n-size_a` before
adding different components. Thus detected malformed content and invalid second
arguments preserve the first path too. These defenses do not validate the whole
forest or count component members: exact root sizes and unvisited content remain
caller preconditions. Detecting a particular corrupt path does not imply all
corruption is detected. No recursion or unbounded stack is involved.

Under the forest/size invariant, union by size and compression have the usual
amortized inverse-Ackermann cost; any individual bounded walk is O(n) defensively.
No allocated auxiliary storage. Empty init succeeds; all empty queries fail 1.

## Paired performance workloads

[Measured comparisons](../../benchmarks/collections/results/avl/README.md) and [the measurement method](../../benchmarks/collections/README.md) document the actual workloads and results. The following table records the original workload proposals.

| Structure | Small / larger workload | Paired Rust equivalent and setup |
| --- | --- | --- |
| CSR graph | 16 / 256 vertices; deterministic sparse rows with self edges, duplicates, disconnected vertices and cycles; BFS from matched start vertices | Explicit CSR `Vec<usize>` offsets/edges and `VecDeque` BFS or preallocated index queue; preallocate distances/queue outside timing, retain full CSR validation in both timed calls |
| Dense bit matrix | 8 / 64 vertices; deterministic sparse and dense packed rows; closure and edge-count checksum | Explicit Rust `Vec<u64>` bit-row Warshall and count_ones; clone matched initialized inputs outside timed call; same positive-length semantics |
| Union-find | 16 / 1024 vertices; deterministic unions interleaved with find/same/component-size, including ties and repeats | Explicit preallocated Rust parent/size vectors with bounded root walks, union by size (first-root tie), full compression and matching guards |

Use the native bootstrap's translation of these exact `.trame` bytes, and verify
outputs, final memory and logical traces before timing. The Rust algorithms must
be written independently, with matched representations and failure checks called
out. Setup, allocation and reset policy must match. Consume all results and
compare final checksums after measurement. Interleave repeated paired execution
orders and report integer times, sample dispersion and source identities, keeping
poor results. Physical energy and peak-memory claims need separate measurements.
