# Reachability, strong components and readiness

[Algorithms](dense.trame) on the existing [packed directed graph](../graphs/README.md#packed-dense-directed-graph-dense_graphtrame) · [native caller](../../bootstrap/verify/cases/dense.trame) · [select a subset](../SELECTION.md)

These procedures **read** an existing graph. They add no collection, index, hidden allocation or global state. They need no imports; in particular, using the graph does not require bundling its constructor. Supply n initialized u64 rows at p with bit v of row u set for an edge from u to v. Vertices are numbered from 0. Self-loops are valid, and padding bits must be zero. All masks, vertices, counts and capacities are u64. Status s is u16.

## Operations

* `dense_reach(p,n,seeds,reverse:bool) → (s,mask)` includes the seeds themselves, even when isolated. With reverse=false follow outgoing edges; with true, incoming edges. An empty seed mask reaches nothing.
* `dense_strong(p,n,v) → (s,mask)` returns exactly the vertices mutually reachable with v. For valid n but v ≥ n return status 1 before access.
* `dense_components(p,n) → (s,count,representatives)` chooses the smallest numbered vertex in each strong component. The representatives mask has exactly count bits. Query those vertices with `dense_strong` to enumerate each component once.
* `dense_ready(p,n,done) → (s,mask)` removes the vertices marked done, then finds all remaining vertices with zero incoming edges. The supplied set need not be a valid prior schedule. A self-loop blocks its own vertex.
* `dense_schedule(p,n,q,c) → (s,written,blocked)` repeatedly emits the **smallest currently ready** vertex and removes its outgoing edges. This breaks ties afresh after each emission rather than committing to an entire layer. A cycle is valid input: status 0 with a nonempty blocked mask. That mask can include downstream dependents as well as cycle members. Only the first written u64 words of q change.

Example: 0→1, 1→2, 2→1, 2→3, 4→3. Representatives are {0,1,3,4}. A schedule writes 0,4 then reports {1,2,3} blocked. Removing 2→1 permits the complete order 0,1,2,4,3. A blocked vertex is not by itself a cycle witness.

## Refusals and storage

Reject n > 64, any out-of-range seed/done bits, or c > 2^61−1 with 3. Then check vertex bounds or c < n (2 for a short schedule buffer), all before memory access. Always validate every row on an otherwise valid request, even with no seeds. Nonzero padding gives 3 before any output. Every nonzero status returns zero payloads and preserves memory. Empty graphs need no accesses. Rows must be aligned readable u64 words. The schedule needs a disjoint, aligned, write-only destination with capacity in **words**, even for cyclic graphs. Grants are separate from logical checks.

## Bounds

Forward search keeps a reached mask and a pending mask. Pop the lowest pending bit by clearing it in a copy and taking the XOR. Six fixed masks recover the six bits of its vertex number. Add only previously unseen neighbors to both masks: each reached row is expanded exactly once. Reverse search scans incoming neighbors one frontier at a time.

For a strong component, reverse search stays **inside the forward closure** of its representative. Every vertex on a path back from a forward-reachable vertex is itself forward-reachable. Restriction therefore loses no member, and every vertex admitted to this reverse search is in the component. Each nonempty reverse frontier consumes at least one distinct member. Across the entire partition there are at most n such frontiers, not n per vertex. Removing each whole component in turn leaves its smallest bit as the representative.

With 64-bit masks all operations use constant auxiliary space. Forward reach and readiness take O(n) including validation. Reverse reach, strong, the **entire** component partition and scheduling take at most O(n²). Readiness is recomputed by excluding the union of incoming targets from the remaining set. These are algorithmic bounds, not timing claims.
