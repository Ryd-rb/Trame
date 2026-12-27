# Deterministic work planning

[work.trame](work.trame) returns numbers, not threads or access rights. Plan contiguous ranges, distribute fixed chunks or build a reduction tree without any memory operations. A separate read-only procedure batches tasks by declared conflicts. No imports, task runtime, queue, implicit cancellation or waiting.

All numeric quantities are u64 except status s:u16. Success is zero. Refusals zero every payload. Ranges are half-open. The caller must enforce actual bounds, noninterference, dependencies, completion and memory visibility.

## Distribute indices

* `work_range(n,workers,w) → s,first,end` divides [0,n) into consecutive ranges. With q,r the quotient and remainder of n by workers, worker w starts at w × q + min(w,r). The first r workers get q+1 indices, the rest q. Empty ranges are valid.
* `work_owner(n,workers,i) → s,w,within` finds the worker and zero-based displacement of i. Refuse i ≥ n with 1. Invert the two constant-width parts separately. If q is zero, every valid index is in the first part, so the divisor is never zero.
* `work_chunk(n,workers,w,grain,turn) → s,first,end` assigns consecutive grain-sized pieces in round-robin order. Turn 0 is w's first piece. Only the final piece may be shorter. If w has no such turn, return 1. Compute the piece index in u128 and compare against the rounded-up count **before** multiplying by grain. Compare [OpenMP static scheduling with a chunk size](https://www.openmp.org/spec-html/5.1/openmpsu48.html).

Zero workers or grain give 3 before lookup. Nonexistent workers (w ≥ workers) give 1. All three are constant work. Example: n=11 with four workers gives [0,3), [3,6), [6,9), [9,11). Index 8 belongs to worker 2 at displacement 2. With a fixed grain of 2 the same worker's first piece is [4,6).

## Fix a reduction order

`work_pair(n,level,k) → s,first,mid,end` describes pair k on level 0 and above. Level 0 starts from individual leaves. For span S=2^level, first=2kS, mid=min(n,first+S) and end=min(n,first+2S). Return 1 when level ≥ 64, S ≥ n or first ≥ n. The last admissible k is floor(floor((n−1)/S)/2); no overflowing last-pair product needs to be evaluated.

At one level, combine the results for [first,mid) and [mid,end) in that order. If mid=end, carry the left result forward. Complete each level before starting the next. For five leaves the result is `((a⊗b)⊗(c⊗d))⊗e`. No pairing is needed for zero or one leaf; define the empty result separately. This fixes the tree, not the operator's rounding policy. It need not equal a left fold. Compare the ordering latitude of [C++ reduce](https://eel.is/c++draft/numeric.ops.reduce).

## Choose compatible work

`work_wave(reads,writes,n,ready,limit,busy_r,busy_w) → s,chosen,r,w`

There are at most 64 tasks and 64 abstract resources. Task bit i of ready names a task whose dependencies are satisfied. Entry i in each aligned, readable u64 array is a **resource** mask, not a task mask. Classify read-write resources as writers. The input arrays may alias. Omit initialization only for slots outside ready.

1. Refuse n > 64, ready bits outside n or intersecting busy masks with 3 before access. Visit just the ready entries in ascending task order. Within each task refuse any overlap between its own two masks with 4, even if the limit has already been reached.
2. Select at most limit tasks. Against busy and already chosen work, no read may overlap a write; a write may overlap neither reads nor writes. Read sharing is allowed. Skip a blocked task rather than discarding later candidates.
3. Return chosen task bits and the unions of **new** read and write claims only. No selections is a success, not proof of deadlock. Missing readable bytes still fault. No stores; O(n) work and constant extra space.

For ready=15, reads [1,1,0,8], writes [2,4,1,0], limit=3 and no busy resources, choose tasks 0,1,3 (mask 11). Task 2 would write resource 0 while 0 and 1 read it. Mark resources in use before starting a wave; release them only after actual completion. Recompute the read union when retiring shared readers. The greedy plan is deterministic, not a lock, an optimal packing or a fairness guarantee.

[Native caller](../../bootstrap/verify/cases/work.trame) · [independent controls](../../bootstrap/recovery/trame/library_work_controls.trame) (`library-work stdlib`).
