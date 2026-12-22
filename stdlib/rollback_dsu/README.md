# Rollback disjoint sets

`rollback_dsu.trame` is a closed compact UM-S module. The entry is `init`.
Use it when the caller can discard a suffix of successful merges. A token
names a position in the **current** history. The caller owns all state.
There is no compression, recursion, import, static object, allocation,
retained address or hidden release operation. The existing compressing graph
module remains separate. These are provisional development contracts.

## Calls

Status is u16. All other numbers, including flags, are u64. Vertices are
zero-based with `x < n`. Replace the caller's depth with the returned depth
after a changing call. Start at depth zero after successful initialization.

| Public call | Successful result | Access needed on success |
|---|---|---|
| `init(p,s,n)` | 0 | Write both columns, no reads |
| `find(p,s,n,x)` | 0, root | Read parent path and root size |
| `same(p,s,n,a,b)` | 0, connected (0 or 1) | Read both paths and root sizes |
| `component_size(p,s,n,x)` | 0, cardinality | Read parent path and root size |
| `snapshot(t)` | 0, t | None |
| `union(p,s,h,n,c,t,a,b)` | 0, new depth, merged (0 or 1) | Read paths and root sizes. A merge writes one fresh record, one parent and one size |
| `rollback(p,s,h,n,c,t,token)` | 0, token, t − token | Read the discarded suffix and affected parent/size cells. Write only the restored parent and size cells |

The helpers `slot`, `read`, `write`, `shape`, `root`, `record` and `valid` rely
on internal bounds. They are outside the public interface. The typed registry
supplies signatures. It does not prove grants or the data invariant.

**Example.** With four vertices and room for three records, merge (1,0) and
save 1. Merge (2,3) and (3,0). The tie at the second two-element merge
keeps root 2. Vertex 0 still reaches 2 through 1 even after a find. Rolling
back to 1 returns (0,1,2), leaving {1,0}, {2}, {3}. Merge (3,0) now and
depth 2 denotes {1,0,3}, {2}. The old token 2 cannot recover {1,0}, {2,3}.
Discard tokens from the removed suffix on every rollback and all old tokens
on initialization. A snapshot neither copies storage nor identifies a generation.

## Caller invariant

* Provide live, pairwise disjoint, eight-byte aligned extents from the
  supplied pointer positions. The two columns have n little-endian u64 words
  each and h has 4c words. Require `n <= 2305843009213693951`,
  `c <= 576460752303423487` and `t <= c`. Empty logical ranges still have
  legal pointers. No call borrows an address beyond its return.
* The forest starts with p[i] = i and s[i] = 1. Every path terminates in a
  self-parent with its exact component size. A child keeps the size it had
  when attached. All p and s words after init and all active h records are
  initialized. No value or initialization is required in unused h storage.
  A retired record stays stale until a later merge overwrites all four words.
* History holds exactly the successful merges along this prefix. Record r
  starts at word 4r and contains loser, winner, previous winner size and
  previous loser parent. The last field equals the loser because both
  endpoints were roots. Only one writer may change the state. Keep the
  history fixed throughout both rollback passes. The log cannot authenticate
  a substituted prefix, repeated records or externally forged state.
* Grant positive shares, initialized bytes and explicit read effects for
  loads. Grant full exclusive shares and write effects for stores. Queries
  require no write effect. Appending needs no history read. Undo needs no
  history write. Extent, alignment, initialization, grant or budget faults
  belong to the evaluator. Discard its private run on failure, even if an
  earlier instruction stored a value. Scalar checks confer no permission.

## Order and failure atomicity

A returned nonzero status preserves all bytes. Calls returning depth preserve
t and set the flag/count to zero. Other extra fields are zero.

1. Check scalar bounds first (3). Snapshot can check only that t fits the
   maximum possible c. A query checks n before its vertex. An invalid
   vertex is 1. Search the first argument fully before the second. Reject
   an out-of-range parent, a path exceeding the n-load allowance, or a root
   size outside 1..n with 3. No search writes.
2. Equal roots succeed unchanged even at full capacity. Otherwise require
   `size_b <= n - size_a` (3) before checking for room (2). The smaller
   root becomes a child. Ties keep the first argument's current root.
   All ordinary error exits precede all stores.
3. Reject a future token with 1. The current token succeeds without a load.
   Scan records t−1 down to token, validating both indices, distinctness,
   self-parent backup and an old winner size below n before indexed reads.
   Require p[loser] = winner, 1 ≤ s[loser] ≤ old size, and
   old size + s[loser] ≤ s[winner] ≤ n. The newest winner must still be a
   root with the exact sum. An older winner may have grown or become a child.
   Any failed test returns 3 without a store. Only the selected suffix is
   inspected. Repeat the same descending traversal to restore both cells
   from each validated record. The disjoint immutable log makes rereading
   those indices safe. This is a local consistency check, not a reconstruction
   of arbitrary history.

## Bounds and correctness argument

Init advances i from zero to n. A step extends the initialized singleton
prefix by one. A union links distinct roots, so cannot form a cycle. The
cardinality of the winning root becomes the sum of two disjoint components.
Each time a vertex gains an ancestor its component at least doubles, so a
valid path has at most floor(log2 n) edges for n > 0. Undo restores an earlier
forest with the same bound. On a malformed walk, the first vertex is checked
and every next vertex is checked before dereference. The remaining counter
starts at n, is positive on loop entry and decreases on each non-root load.
Thus even a cycle causes at most n parent loads.

Without compression a loser keeps its outgoing edge and size until its
merge is undone. The winner's stored size can only grow before it too loses.
These facts justify preflight against the current columns. In reverse order
the later changes have already been undone. Exactly the two cells changed by
the next merge are restored, establishing the preceding prefix by induction.
Each pass decreases i−token. The maximum word offsets fit because
`8n` and `32c` fit u64. The checked union sum is at most n. During preflight
the summands are individually below n before addition, so even corrupt
entries cannot wrap. Transfer arguments bind simultaneously.

Init costs O(n), find/size/same/union O(1 + log n) for valid nonempty
forests, snapshot O(1), and rollback O(1 + t − token). The three caller
regions need 16n + 32c bytes in total, considered mathematically. Peak
active records are bounded by min(c, max(n−1,0)). Auxiliary guest storage
is constant. See [CHECKS.md](CHECKS.md) for executable checks and limits.
