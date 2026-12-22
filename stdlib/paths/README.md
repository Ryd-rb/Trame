# Directed weighted CSR paths in Trame

`weighted_csr.trame` is hand-maintained `!s1` UM-S source. Its three public
operations validate a directed CSR graph, compute non-negative shortest paths
and produce a topological ordering with an explicit cycle result. The source
contains the algorithms. Rust supplies concrete development execution and
independent reference models in `checks/`. Admission, symbolic proofs, blind
review, physical measurements and production authorization remain outstanding.

## Representation and caller storage

Offsets `o` contains n+1 initialized u64 words. Edge destinations `e` and weights
`w` each contain m initialized u64 words. Edge i has destination e[i] and weight
w[i]. The words o[v] through o[v+1]-1 select vertex v's outgoing edges. Every
u64 weight, including zero and u64::MAX, is permitted. Duplicates, self edges,
cycles, disconnected vertices and empty rows are valid. Neighbor order is stored
order. There is no sorted-edge requirement.

All scalar vertices, counts, capacities, distances and indices use u64. Status
uses u16. Require `n < 2305843009213693951` and
`m <= 2305843009213693951`, so all byte offsets and the n+1 offset extent fit
u64. Each output capacity c satisfies `n <= c <= 2305843009213693951`.
Each pointer begins a live eight-byte-aligned caller-owned range at its current
position. Word counts measure words. Empty ranges still require legal live
pointers. Every buffer must be disjoint from every other buffer, including
unused capacity. No pointer or resource grant is retained.

The caller supplies actual allocation bounds, initialization and read/write
effects. Reading requires initialized bytes and positive shares. Writing
requires exclusive full shares. Outputs need no initialized entry contents.
Scalar metadata cannot establish allocation extent or grant permissions.
False memory/effect claims cause evaluator rejection. These are separate from
library status values. All incoming grants return to the caller. The typed Rust
registry binds exact signatures for development and supplies no proof contracts.

| Function | Inputs in exact order | Outputs |
| --- | --- | --- |
| validate | o:ptr,e:ptr,n:u64,m:u64 | status:u16 |
| dijkstra | o:ptr,e:ptr,w:ptr,n:u64,m:u64,start:u64,d:ptr,p:ptr,state:ptr,c:u64 | status:u16,settled:u64 |
| topo | o:ptr,e:ptr,n:u64,m:u64,indegree:ptr,q:ptr,c:u64 | status:u16,processed:u64,blocked:u64 |

`slot`, `read`, `write`, `choose` and `relax` are internal helpers whose callers
establish bounds. They are present in the registry for static validation and
native translation. They are not public entry points.

## Validation and status

`validate` checks scalar bounds first, then o[0]=0, all adjacent offsets
nondecreasing and <=m, o[n]=m, and every destination <n. It completes before
either algorithm writes. A malformed offset never constructs an edge pointer.
The empty graph has n=m=0 and o=[0]. Weights have no content restriction because
every representable u64 value is a valid non-negative weight.

| Status | Meaning and result/storage contract |
| --- | --- |
| 0 | Success with the results below |
| 1 | Dijkstra start outside 0..n-1, including empty graph. Settled=0 and no writes |
| 2 | Topo detected a cycle. Processed prefix and residual indegrees remain available |
| 3 | Malformed scalar metadata, graph content or insufficient capacity. All extra results zero and no writes |
| 4 | Dijkstra encountered an unrepresentable distance candidate. Settled count and partial scratch remain available |

Capacity checks precede graph validation. Dijkstra checks start after graph
validation. Failures 1 and 3 preserve every byte, including unused outputs.
Input graph buffers remain unchanged for every result. Successful operations
and statuses 2 and 4 preserve output slots beyond their documented written range.

## Shortest paths and deterministic predecessor chains

Dijkstra initializes d[0..n] and p[0..n] to u64::MAX, and state[0..n] to zero.
It seeds d[start]=0, p[start]=start and state[start]=1. State is 0 for unseen,
1 for discovered frontier and 2 for settled. This separate state permits an
exact reachable distance of u64::MAX. An unreachable distance has the same d
value and is distinguished by state=0.

Each selection scans vertices in increasing index order and retains the first
minimum frontier distance. Thus equal distances select the lowest vertex.
For a selected vertex, edges are traversed in stored order. Edges to settled
vertices are skipped. A first discovery or strictly smaller cost updates the
distance and predecessor. An equal candidate preserves the existing predecessor.
Every predecessor points to a vertex that was settled before its child. This
gives deterministic acyclic predecessor chains even with zero-weight cycles.
On success every reachable vertex is settled, and returned settled equals its
count. Unreachable p remains MAX. d[n..c], p[n..c] and state[n..c] retain their
entry bytes.

To reconstruct a successful path, inspect state[target]. If it equals 2,
follow p from target until start, then reverse the sequence. At most n-1 links
are needed. The chosen edges have exact total cost d[target]. Parallel edges
may share a predecessor vertex. The predecessor field records a parent vertex.
A concrete witness edge satisfies
`d[parent] + weight = d[child]` using mathematical integers.

Before adding an unsettled edge weight, `relax` checks
`weight <= u64::MAX - d[selected]`. A failed check returns 4 immediately.
This is conservative candidate overflow: it can fail even when some shorter
route would make that candidate irrelevant. The function never wraps, clamps,
silently discards an overflowing candidate or claims that a status 4 result is
a complete shortest-path answer. The current vertex has already been settled.
All n scratch slots are initialized. state=2 distances are exact, state=1
distances are tentative, and unscanned edges may still improve those tentative
values. Earlier relaxations and predecessor updates remain. The returned count
is the number of state=2 slots. No path answer should be consumed as complete
until status 0.

Example: o=[0,1,2,2], e=[1,2], w=[MAX,0] from start 0 succeeds with distances
[0,MAX,MAX] and state=[2,2,2]. Replacing the second weight by 1 yields status 4
with settled=2, state=[2,2,0] and p=[0,0,MAX].

Runtime including full validation is O(n squared + m), with 3n caller words
and bounded scalar scratch. At most n vertices are selected. Each outgoing
edge of a settled vertex is scanned once. All internal calls are nonrecursive.

## Topological order and cycle diagnostic

`topo` ignores weights. It initializes indegree[0..n] to zero and counts every
stored edge, including duplicates. Initial zero-indegree vertices enter q in
increasing vertex order. FIFO processing visits each row in stored edge order
and appends a vertex exactly when its residual indegree becomes zero.
No indegree exceeds m, so increments fit u64. Every decrement consumes a
previously counted incoming edge, so subtraction cannot underflow.

Status 0 returns processed=n and blocked=0. q[0..n] is a deterministic valid
topological ordering and indegree[0..n] is zero. Empty graphs succeed.

When the queue empties with processed<n, return status 2. q[0..processed] is
the maximal FIFO processed prefix. indegree stores residual incoming counts.
blocked is the lowest vertex with positive residual indegree. It can lie
downstream of a cycle. It does not purport to identify a cycle member.
The cycle diagnostic is supported by a concrete residual graph: each remaining
vertex has an incoming edge from another remaining vertex. Following incoming
edges within this finite nonempty graph must revisit a vertex, proving that
a directed cycle exists. A self edge is a cycle. Duplicate edges in a DAG
alone cannot cause status 2. q[processed..c] and indegree[n..c] retain entry bytes.

Runtime O(n+m), with 2n caller words and bounded scalar scratch. Queue length
never exceeds n. Offset, edge, initialization, root and queue cursors advance
within validated bounds. The diagnostic scan finds a positive indegree before
n under the stated residual-graph invariant.

## Paired performance workloads

[Measured comparisons](../../benchmarks/collections/results/avl/README.md) and [the measurement method](../../benchmarks/collections/README.md) document the actual workloads and results. The proposals below are retained for context.
Interpreter ticks establish no physical elapsed-time, memory or energy claim.

| Operation | Small and larger workload | Paired independent Rust equivalent |
| --- | --- | --- |
| Dijkstra | 16 and 256 vertices, deterministic sparse weighted rows with duplicates, zero weights and disconnected vertices, matched start | Explicit preallocated u64 CSR and three n-word arrays, full graph/capacity validation, stable O(n squared) minimum scan, checked candidate addition and strict predecessor updates |
| Topological order | 16 and 256 vertices, deterministic sparse forward DAG and cycle-injected variant | Explicit preallocated CSR, indegree and fixed FIFO arrays, full graph/capacity validation and identical residual diagnostic |

Use the native bootstrap translation of these exact source bytes. Match input
representations, preallocation, validation, setup and reset policies. Check
results, memory and ordered logical traces before timing. Consume results and
check final checksums after measurement. Interleave repeated paired orders and
retain integer times, dispersion, identities and poor results. An additional
Rust BinaryHeap Dijkstra comparison may document its different asymptotic
algorithm separately. Peak memory and physical energy require separate
measurements. The required handwritten-assembly and production gates remain open.
