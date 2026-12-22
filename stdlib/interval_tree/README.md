# Half-open interval index

`interval_tree.trame` is a closed compact UM-S module. Call `put` to start with
`n = root = 0`, then carry both returned scalars forward. The same bytes back
the checked interpreter and standalone native lab. No heap, callbacks, hidden
scratch, OS clock or external tree module is involved.

## Calling convention

The common prefix is `p,c,n,root`. Pointers are `ptr`, status is `u16`, and all
other values, including the inserted flag, are `u64`. Only these entries make
up the library interface. Helpers assume their internal preconditions.

| Operation | Arguments after prefix | Return after status |
|---|---|---|
| put | low, high, id | new_n, new_root, inserted, old_high |
| remove | low, id | new_n, new_root, old_high |
| get | low, id | high |
| first_overlap | query_low, query_high | low, high, id |
| collect | query_low, query_high, out, out_capacity | count |

Stored intervals and query ranges are nonempty **[low, high)** with unsigned
endpoints. MAX is a valid exclusive end and a valid id. Never add one to an
endpoint. Keys sort lexicographically by (low, id). The same id may occur at
different lows. Identical endpoints may occur with different ids.

1. Status 3 takes precedence. Require `c <= 288230376151711743` (MAX / 64),
   `n <= c`, `root <= n` and `(root == 0) == (n == 0)`. For collect require
   `out_capacity <= 768614336404564650` (MAX / 24). These are byte limits.
   They are checked before any buffer access, even for empty queries.
2. Status 1 rejects low >= high on put or a range query. It also signals an
   absent get/remove or no first witness. A valid collect with no hits returns
   (0, 0). Removing or looking up a pair needs no upper endpoint.
3. Status 2 means a new key cannot fit or the output is too short. Replacement
   at capacity succeeds. All three status failures preserve every byte, return
   original n and root where applicable and zero all remaining payloads.
4. Status 0 succeeds. Insert returns (inserted, old_high) = (1, 0), replacement
   returns (0, previous high). Removal returns that key's previous high.
   The first witness minimizes (low, id). Collection writes exactly count triples
   [low, high, id] in the same order, leaving the tail alone.

## Caller storage and grants

Reserve `8*c` consecutive little-endian u64 words at p. Active slots are
1 through n, with null link 0 and word offset `8*(slot-1)`. Each row contains
`low high id left right parent height max_high`. The user id never serves
as a link. Root has parent 0. Child links and reverse links must agree,
each active slot occurs exactly once, all active fields are initialized and
keys increase strictly during in-order traversal. Null height and maximum are zero.
A non-null height is one plus the larger child height. Heights of siblings
differ by at most one. A maximum includes this high and both child maxima.
Every high is positive, so zero means an empty subtree.

Reserve a **separate disjoint** `3*out_capacity` word output extent for collect.
The caller must validate both actual extents from their respective offsets,
live identities, 8-byte alignment, initialized reads, positive read shares,
exclusive writes and matching effects. Distinct allocations suffice. The
caller can also establish disjoint subranges before dispatch. Scalar bounds
alone cannot verify aliasing, layout, grants or tree integrity. Read queries
only need read access to the tree. Output needs writes alone, and no output is
accessed for insufficient capacity. Mutations need reads of active records
and writes to affected slots, including the new slot. First insertion only
writes. Inactive slots may be uninitialized. Retired bytes may remain stale.
Keep all writes private until success. Discard a faulted run, which can have
partial writes. Faults and budget exhaustion are outside status handling.

## Maintenance and search

Lookup returns a slot or the insertion parent and child side. A new leaf starts
at height 1 with its own high as maximum. Fix affected ancestors bottom-up.
Rotate the inner child first only if it is taller than the outer one. A tie
on deletion uses a single rotation. Refresh the demoted node before its new
parent. A high-only update recomputes maxima until the first unchanged
maximum or the root. Heights and links stay fixed. Structural changes
continue to the root.

For a two-child deletion copy all three successor payload words, splice out the
successor and repair from the splice parent through the replacement site.
Then move the last live row into the hole if needed, redirect its incoming
link (or root) and repair both children's parent links. No subtree membership
changes during this last renumbering. This is why a copied maximum is valid
there. Slots may change identity and freed capacity is immediately reusable.

A subtree with maximum <= query_low contains no hit. Otherwise it contains
a first key with high > query_low. Search left if the left maximum qualifies,
then test this node, otherwise descend right. Once a candidate starts at or
after query_high all later keys are excluded. This gives the smallest witness
on one path. To continue, search a qualifying right subtree first. Ascend
past completed right edges and consider a parent when returning from its
left child. Never revisit a finished subtree. This realizes exactly
`low < query_high && query_low < high` and excludes touching endpoints.
Count before writing so even a one-triple shortfall is atomic.

Storage is `64*c` bytes plus `24*out_capacity` for collect. The maximum costs
8 bytes per slot and constant work per refreshed node. Exact operations and
first witness cost O(log(n+1)) for nonempty trees, constant on empty.
Collection costs O(1 + v + k) per pass for v tree nodes inspected and k hits,
O(n+1) worst case. Distinct paths to scattered hits can involve many
nonmatching ancestors. No general O(log n + k) claim is made. Bounded helper
call depth and parent links keep auxiliary space constant in n.

See [CHECKS.md](CHECKS.md) for reproduction, coverage and open limits.
