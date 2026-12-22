# Indexed d-ary min heap

This provisional UM-S module stores one live priority per reusable unsigned ID.
It compares pairs `(priority, id)` in ascending order. Inserting ID 8 with
priority 7 and then ID 3 with priority 7 puts ID 3 first. Decreasing ID 8 to 0
makes it the next item to pop. The pop clears its inverse position so the caller
can reinsert it. Zero and `u64::MAX` are ordinary priorities.

## Calls

Call `init(pos,m)` on the inverse table and start with n = 0. Keep one d
throughout the lifetime of the heap. Each other call takes
`(h,pos,keys,c,m,n,d)` before any extra arguments. Retain the returned size
from each mutating operation. The three buffer arguments are pointers. Status
is u16 and all other scalar inputs and outputs are u64. The module entry is
`insert`. Use the seven public functions below. The other functions rely on
internal preconditions and are not checked entry points.

| Function | Extra arguments | Results in order | Behavior |
|---|---|---|---|
| `init(pos,m)` | — | status | Zero all m positions without reading them. Leaves h and keys to the caller. |
| `insert` | id, key | status, new_n | Require a valid absent ID and a free slot. |
| `decrease` | id, key | status, new_n, old_key | Require a present ID and a nonincreasing priority. Equal is a successful read-only operation. |
| `peek` | — | status, id, key | Return the first pair without mutation. |
| `pop` | — | status, new_n, id, key | Delete the first pair. |
| `remove` | id | status, new_n, key | Delete that ID wherever it is in the heap. |
| `contains` | id | status, present | A live ID returns (0,1). An absent or invalid ID returns (1,0). |

Check the status first. On any nonzero status all bytes and n are preserved
and other payloads are zero. Status checks take the following precedence.

1. Status 3 for m above 2,305,843,009,213,693,951. Other than init, reject
   n > c, c > m or d outside 2 through 16 before accessing memory.
2. Status 1 for an ID outside [0,m), a duplicate insertion, an absent ID in
   contains, remove or decrease, a requested increase, or an empty pop or peek.
3. Status 2 for inserting a valid absent ID when n = c. This applies even
   when c = 0 and m > 0.
4. Status 0 for success.

## Ownership and arithmetic

Provide three live, mutually disjoint, eight-byte aligned little-endian word
arrays with valid starting pointers, even for empty logical ranges. The heap h
has c slots, pos has m, and keys has m. Use a valid dummy allocation if a
development host cannot represent zero bytes. Supply initialized h[0..n),
all of pos after init, and keys[id] only for live IDs. Inactive slots may
retain old bytes. A deletion makes no erasure guarantee for inactive data.

| Operation | Required reads | Possible writes |
|---|---|---|
| init | none | pos |
| contains | pos | none |
| peek | h and keys | none |
| insert and decrease | pos, active h and live keys as needed | h, pos and target key |
| pop and remove | h and keys, plus pos for remove | h and pos |

Give positive read shares and full exclusive write shares with explicit effect
ranges. Capacity checks cannot verify physical extent, alignment, initialization,
independence, grants or fuel. Keep execution private and discard the whole run
on an evaluator fault. There is no transactional rollback promise on a fault.
No guest imports, allocation, recursion or retained references are involved.

The caller preserves distinct active IDs, pos[h[i]] = i+1, zero for every
other inverse entry, and parent order. External edits to live keys or a change
of d can invalidate those obligations. The module does not rescan for corruption.

* `slot` computes an eight-byte displacement after bounding the word count.
  For i > 0 the parent is (i−1)/d using integer division. For n ≥ 2 only
  i ≤ (n−2)/d can have children. This guard proves d·i+1 < n **before**
  multiplication. The scan starts there and adds min(d, n−first) to get its
  exclusive end. The last group can contain one child.
* `place` writes an ID and repairs its one-based position at every move.
  The displaced item is held in scalar locals while the hole moves. A strict
  decrease can break only the parent edge. For deletion, clear the removed
  inverse entry and shrink the range. If the last slot was removed, stop.
  Otherwise compare the last pair with the removed pair. A smaller replacement
  is already below every old child in sort order, so only a rise can be needed.
  A larger replacement respects the old parent and may need to descend. The
  scan considers only the shortened range and moves the least child first.
* Each rise strictly reduces the slot index. Each descent increases it while
  staying below n. Each child scan advances by one. Initialization writes
  exactly m words. Queries cost O(1). Insertion and decrease cost
  O(1 + log_d(n+1)). Pop and arbitrary removal cost O(1 + d log_d(n+1)).
  Space is c + 2m caller words and constant auxiliary scalar storage. Logical
  ticks depend on the exact executed path.

See [CHECKS.md](CHECKS.md) for executable checks, the paired workload and
limitations. The ID tie break is compatible with the weighted CSR frontier
scan. This module makes no graph or shared registry changes.
