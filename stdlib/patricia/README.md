# Patricia map for unsigned 64-bit keys

[`patricia.trame`](patricia.trame) is the implementation. This provisional, single-task UM-S module stores exact key/value pairs. It has no imports, allocation, recursion, implicit scratch buffer or prefix operations. [Checks and host commands](CHECKS.md) describe the development evidence.

## Call interface

The initial state is `n = root = 0`. Keep both metadata words from each update. All scalars except the u16 status are u64. The pointer is a live UM-S `ptr`.

| Call | Returned tuple on success |
|---|---|
| `put(p,c,n,root,key,value)` | `0,new_n,new_root,inserted,old_value` |
| `get(p,c,n,root,key)` | `0,value` |
| `remove(p,c,n,root,key)` | `0,new_n,new_root,value` |
| `first(p,c,n,root)` | `0,min_key,value` |
| `last(p,c,n,root)` | `0,max_key,value` |

A new key returns inserted 1 and old value 0. Replacement returns inserted 0 and the previous value, including at full capacity. Zero and 18446744073709551615 are ordinary keys and values. Status 1 means missing key or empty query, 2 means insufficient nodes for insertion, and 3 means invalid scalar metadata. Each nonzero status preserves all bytes, returns the incoming n and root where present, and zeros the remaining payload. A machine fault is separate. Use private storage and discard a faulting invocation.

Before any arena access the public calls require `c <= 329406144173384850` (floor of u64::MAX / 56), `n <= c`, `root <= n` and `(root == 0) == (n == 0)`. This leaves all positive IDs' offsets and the final byte in range relative to p. A distinct insertion checks space before writing. It needs one node in an empty map and two thereafter. For example, with c = 4 insert 0 and 1, using three slots. A third distinct key fails with 2. Overwriting 1 still succeeds.

## Caller obligations and layout

Grant an eight-byte-aligned live interval of 56c bytes starting at p, with representable positions and allocation extent. A legal pointer is required even for zero capacity. Grant positive read shares for every read and full exclusive shares for written bytes, with separate read and write effects. The three queries need only reads. Retain all grants through the call. The module retains no pointer. Empty slots may start uninitialized.

Nodes 1 through n occupy contiguous 56-byte records. The address of word f is `p + 56*(id-1) + 8*f`. Each field is a little-endian u64. Zero denotes a null ID. Active slots can move, so callers cannot retain IDs across updates.

| Word | Leaf | Branch |
|---|---|---|
| 0 | kind 0 | kind 1 |
| 1, 2 | initialized key, value | unused |
| 3, 4 | written as zero | nonzero left and right IDs |
| 5 | parent | parent |
| 6 | unused | tested bit, MSB 0 through LSB 63 |

Unused fields are never read and need no initialization. Retired slots may retain old data. This map performs no secure erasure. The caller supplies an established tree or starts empty. Every active ID is reachable exactly once, root.parent is 0, and every other parent points back to its child. Each branch tests the first bit at which its descendant keys differ. All earlier bits agree within that subtree, every left descendant has a zero there and every right descendant a one. Branch indices increase strictly down each path. Leaves have unique keys. Scalar checks do not certify arbitrary bytes, corrupted cycles or grants. Internal functions require these invariants and their call-site bounds.

## Operation costs and repairs

- A descent visits at most 64 branches and one leaf. Success requires full key equality for lookup, replacement and deletion. Sending zero or the all-ones key through the same descent chooses every left or right edge for the extrema. The common-prefix invariant gives unsigned order.
- A nonzero XOR identifies a distinct leaf. Six successive tests of high halves locate the first differing bit without shifting by 64. Climb parent links from the candidate while the parent tests a bit at or below the new split in the tree. Equivalently, splice immediately above the first node with bit index at least the split, treating leaves as past bit 63. No existing branch on that descent can test the first differing bit because the candidate followed the query. The old subtree shares the candidate's bit there. One fresh leaf and one fresh branch suffice.
- On deletion of a singleton return empty. Otherwise promote the sibling and repair its incoming link and parent first. Remove the larger of the two disconnected IDs first, using tail n, then the smaller using tail n-1. For a hole equal to the tail skip the move. Otherwise the first tail is live because the second hole is smaller. Each relocation reconstructs only meaningful fields, redirects the incoming edge or root and fixes child parents before the next tail is read. This also covers a relocated ancestor or a first move into slot n-1 that must move again.
- Each loop costs at most 64 branch steps. Distinct put can also climb at most 64 parents. Repair takes at most two moves. Scalar scratch is constant. A full binary tree with k positive leaves has k-1 branches, hence 2k-1 nodes or 112k-56 active bytes. Empty storage uses zero active bytes. Reserved storage is always 56c bytes.

The folder-local checker selects entries in the decoded module without changing its bytes. Contracts are typed signatures. Proof predicates, independent review, central registration and admission remain with the lead.
