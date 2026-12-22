# A fixed-page B+ map for unsigned 64-bit keys

`bplus.trame` is a closed compact UM-S module. The default entry is `put`.
The caller owns one in-memory page pool. The six public calls keep no pointers,
allocate no memory and return all grants. No serialization, persistence, WAL,
parallel access, recovery or concurrency protocol is provided.

## Calls

Status is `u16`. Pointers are `ptr`. Other inputs and results are `u64`.
Store the map in `p` across calls and always supply its original capacity `c`.

| Call | Returns on success |
| --- | --- |
| `init(p,c)` | `0`. Reset to an empty map with all pages free. |
| `put(p,c,key,value)` | `(0,1,0)` for a new key, `(0,0,old_value)` for replacement. |
| `get(p,c,key)` | `(0,value)` for an exact match. |
| `remove(p,c,key)` | `(0,old_value)` after deletion and any repairs. |
| `lower_bound(p,c,key)` | `(0,k,v)` for the first key at least as large as the query. |
| `range(p,c,low,high,out_keys,out_values,out_capacity)` | `(0,n)` after writing exactly `n` matching pairs in increasing key order. Both endpoints are included. |

Zero and MAX are ordinary keys and values. A valid interval with no hits succeeds.
A reversed interval returns 1. Missing keys or a missing lower bound also return 1.
Status 2 means too few free pages for a new key or too few output slots.
Status 3 means invalid scalar capacity or detected header inconsistency. Failures
zero every result after status and preserve every buffer. An existing key always
admits replacement, including when no pages remain.

Example with three pages and keys 0 through 14 in ascending order. The first 15
inserts use only page 1. Inserting MAX splits it into two eight-entry leaves and
creates an internal root. With only two pages this last insert returns `(2,0,0)`
and the original leaf, header and free list stay unchanged. A query `[MAX,MAX]`
needs at most one slot.

## Representation and caller obligations

`p` covers `4 + 64*c` eight-byte words starting at the supplied pointer.
The header is `[root, free_head, live_pages, len]`. ID zero means null. Page
`x` in `1..=c` starts at word `4 + 64*(x-1)` and occupies 512 bytes.

| Word | Meaning |
| --- | --- |
| 0 | Kind 0 free, 1 leaf, 2 internal |
| 1 | Leaf pair count or internal separator count |
| 2 | Parent ID with zero at the root |
| 3 | Next free page or next leaf, zero at the end. Internal mutations may temporarily use this word. |
| 4–18 | Up to 15 ordered keys |
| 19–34 | Up to 15 leaf values or 16 internal child IDs |
| 35–63 | Reserved, untouched |

The scalar guards require `c <= 36028797018963967` and
`out_capacity <= 2305843009213693951` before reading any byte. These are the
largest values whose word ranges fit the byte bound `floor(MAX/8)` in words.
Capacity zero still needs the header. Except for `init`, check the header before
interval order or lookup. Root and free IDs and live count must be in bounds.
Zero root, zero live count and zero length coincide. Free head is zero exactly
when all pages are live. Nonzero heads differ. One page holds at most 15 keys.
Two live pages cannot form a valid tree. For `L >= 3` live pages, the `L-1`
edges require between `ceil((L-1)/16)` and `1+floor((L-3)/8)` internal pages.
The remaining leaves bound length using 8 and 15 keys each. No arithmetic on
untrusted live counts is performed until the count is bounded.

The caller establishes the full invariants. Each live page is reachable exactly
once from the root, has a correct parent and belongs to no free list. The free
list covers every other page exactly once. Leaves have equal depth, strict global
key order, exact total length and a next chain matching tree order. A nonempty
root leaf has 1–15 pairs, other leaves 8–15. An internal root has 2–16 children,
other internal pages 8–16. Each separator is exactly the minimum of the child to
its right. Empty means root zero. Header checks cannot authenticate those facts.

Supply disjoint live allocations or disjoint ranges for the map and both outputs,
aligned to eight and sufficiently large from their actual offsets. Supply matching
effects, positive read shares for initialized bytes read and exclusive shares for
writes. Initialization needs only writes. Point and bound queries need only map
reads. Range reads only the map and writes only the returned output prefixes.
Mutation needs read/write access to the map. Inactive slots may retain stale
data. Only active keys, payloads and used metadata are read. Internal word 3 is
initialized before use as a temporary separator. Reserved words need no grant
for an access. Discard a private faulting execution. Extent, alignment, rights,
uninitialized data or insufficient evaluator fuel are outside the status API.

## Maintenance and costs

Binary search routes equality right internally and chooses the first key at
least as large in a leaf. A bound beyond the leaf advances once. Range counts
from that cursor along the chain, checks the entire count, then traverses again
to emit exactly that many pairs. No endpoint increment is needed.

Initialization builds the free list in ascending order. Retirements push onto
its head. The insertion preflight climbs from the target leaf while pages are
full. Each such page needs one sibling. Reaching null needs one additional root,
including the empty case. Compare this total with `c-live_pages` before changing
any byte. The first nonfull ancestor absorbs the promotion. Inserting at a new
minimum only changes the leftmost path, which has no separator on its left.

A movement unit is a key and payload in a leaf or a minimum and child ID in an
internal page. The latter uses a bias of one. Child zero's minimum is normally
implicit. When moving the first child of a right sibling, materialize its
minimum in word 3 from the parent bridge or the copied split suffix. Promote or
restore that separator and clear the temporary word before returning. Splitting
copies a suffix starting at index 7 for an insertion before index 8, otherwise
at 8. Insert into the resulting room. This yields 8/8 leaf pairs or 8/9
children without an overflow slot. Preserve the left ID, splice the new right
leaf into the chain and update moved children's parent IDs.

After removing a minimum, climb over leftmost edges and replace the first
applicable separator. An underfull node borrows one unit from its left sibling
if possible, then from its right. If neither lends, merge with the left for a
rightmost node and otherwise with the right. Always keep the left page. Repair
the leaf link or internal bridge, remove the right downlink and free the right
page. Only a merge can propagate underflow. Collapse a unary root into its only
child and free an empty root leaf. Deletion never allocates.

For height `h`, initialization takes O(c), point operations take O(h+1) and a
range with `r` matches takes O(h+1+r). Page searches, shifts and parent scans
are bounded by 16 slots. Tree walks follow strict levels, leaf walks follow the
finite chain, and the number of keys permitted by the page budget depends on
shape. The guest uses constant auxiliary scalar space and no recursion.
Helpers require established page and index bounds and are private to the algorithm.

See [CHECKS.md](CHECKS.md) for executable checks and the measurement protocol.
The standalone lab uses the pinned common build adapter. Shared registration,
review, proofs and acceptance remain with the lead.
