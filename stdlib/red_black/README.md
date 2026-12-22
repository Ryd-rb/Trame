# Ordered u64 set

`red_black.trame` is a closed compact UM-S module. Call `insert` first on an empty arena, then carry forward **both** the length and root returned by each mutation. An empty set needs no build pass.

| Operation | Arguments | Result after u16 status |
|---|---|---|
| `insert` | p, c, n, root, key | new_n, new_root, inserted |
| `remove` | p, c, n, root, key | new_n, new_root, removed |
| `contains` | p, c, n, root, key | present |
| `lower_bound` | p, c, n, root, key | smallest key ≥ key |
| `first`, `last` | p, c, n, root | minimum, maximum respectively |

All integer fields other than status are u64. The pointer p addresses the first byte of record 1. Keys span the entire unsigned range, including zero and MAX. Flags are 0 or 1.

- **3** precedes any memory access if `c > 461168601842738790` (floor of MAX/40), `n > c`, `root > n` or exactly one of n and root is zero.
- **1** means absent membership, key to remove, bound or extremum. Query failures return payload 0.
- **2** applies only to inserting an absent key at capacity. A duplicate succeeds even at capacity with inserted = 0 and no writes.
- **0** means success. A new key or successful removal sets the corresponding flag to 1. Membership success returns 1.

Every nonzero status leaves all bytes intact. Failed mutations return the original n, root and a zero flag. A machine fault is outside this status protocol. Keep changes private until success and discard faulting runs, which can include a prefix of stores.

## Caller obligations

Supply a live eight-byte aligned region of 5c little-endian u64 words at p. A nonzero aligned offset is fine. Begin with n = root = 0. Active IDs are 1 through n. For a live ID i, word j is at byte offset `40*(i-1) + 8*j` from p. For 0 ≤ j < 5 the end of that word is at most 40c. The caller must also establish that adding the offset to p fits and stays inside its allocation.

| j | 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| Field | key | left ID | right ID | parent ID | color (0 black, 1 red) |

ID zero is a black null and has no record. Every live record must be initialized and reachable once from the root, in strict search order with reciprocal links. The root is black with parent zero. Red nodes have black children. All paths to null from any given node have equal black counts. Scalar checks assume these structural facts. They do not diagnose arbitrary corruption.

Grant read effects and positive shares for bytes read, write effects and exclusive shares for bytes written. Queries need reads only. An initial insertion needs just the five writes, and insertion into a populated tree initializes a fresh record before any use. Retired bytes stay stale. A later insertion overwrites them. Treat all IDs as private since even an unrelated deletion can renumber a live node. No grant survives a call.

## Balancing and progress

The edge index is 1 for left and 2 for right, so the opposite edge is 3 minus that index. A rotation reconnects the incoming edge or root, transfers the middle subtree and repairs parents. An ID is dereferenced only when nonzero by a test or a structural precondition.

1. Search descends a strict subtree at each step. An absent key leaves the insertion edge and nearest larger candidate. Extrema and successor selection follow a single direction. No separate cache needs relocation.
2. A new red leaf preserves black height. With a red parent, a red uncle allows recoloring and promotion of the conflict by two levels. Otherwise rotate the inner child up if needed, then promote the outer pivot and recolor. A conflict at the root terminates by blackening it.
3. For two children, copy only the successor key and unlink the successor. Its left edge is null. Removing a red leaf changes no black count. A single child of a removed black node is red and absorbs the missing black. For a black leaf remember the old parent and edge **before** replacing the link with zero.
4. The deficient side is one black short. Its sibling has positive black height above null, so it exists. Rotate a red sibling up first to expose a black one. If both nephews are black, redden the sibling. Either blacken a red parent, stop at the root or transfer the deficit to the parent's incoming edge. A red near nephew with a black far nephew first rotates into the far case. With a red far nephew, transfer the parent color to the sibling, blacken the parent and far nephew and rotate to finish. Both sides use this same logic.
5. After fixup, move record n into the detached slot if different. Reread links from the balanced tree, redirect the incoming edge (or root) and repair both children's parent IDs. The last slot then falls outside the live prefix. No suffix clearing or scan is required.

Each descent or upward propagation traverses at most the established tree height, bounded by twice log₂(n+1) for a nonempty red-black tree. Local rotations terminate or advance to a different case. Insertion needs at most two rotations, deletion at most three. Compaction copies exactly five fields when necessary. Operations take O(1 + log(n+1)) time and O(1) additional scalar space. The helper call graph is acyclic. There are no imports, retained state, recursion, scratch allocation or hidden stack.

See [CHECKS.md](CHECKS.md) for executable evidence, reproduction and limits. Helper contracts are internal. The development signature registry establishes types only.
