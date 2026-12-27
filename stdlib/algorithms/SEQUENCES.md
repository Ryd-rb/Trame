# Match sequences and budget comparisons

Choose [subsequence and partition](subsequence.trame) for linear scans or [distance](distance.trame) for pairwise comparisons. They are separate modules with no imports. [Select a root](../SELECTION.md) to leave unused code behind. For example, `subsequence_u64` has no reachable write operation; asking for witness indices explicitly adds stores.

For A = [0,5,4,5,9] and B = [5,5,7], the earliest matched positions are **[1,3]**. B does not match in full. The longest common subsequence has length 2, the longest common contiguous run has length 1, and the edit distance is 3 (drop 0 and 4, change 9 to 7). The three numbers answer different questions.

To locate an exact contiguous needle rather than a gapped witness or a longest common run, see [word patterns](OCCURRENCES.md).

## Storage and refusals

`p,n` and `b,m` denote initialized readable arrays and their lengths in u64 words. Read-only inputs may overlap, including exact identity. `q,d` is separate storage with capacity d in words. All arrays need natural alignment. Other numbers are u64 except s:u16 and found:bool. Use the root name plus `_contract` for each import. Success is 0. Check in this order:

1. Any length or capacity above 2⁶¹−1: **3**.
2. Insufficient capacity: **2**.
3. Pairwise comparison budget too small: **5**.

All refusals return zero/false payloads **before access**, including on identical inputs. Physical access faults are not refusals.

## Linear scans

* `subsequence_u64(p,n,b,m) → (s,found,matched,end)` searches for B in A, allowing gaps. Take the earliest available position for each successive word. Each greedy choice leaves at least as much room for the rest as any later choice. Thus matched is the longest prefix length of B that can be embedded in A. found iff matched=m. end is one past the **last match**, not the position where search stopped; zero for no match. Stop at completion or exhaustion. Empty B matches. If either is empty read neither.
* `subsequence_indices_u64(p,n,b,m,q,d)` returns the same tuple and writes just those matched positions to q. Require d ≥ min(n,m), even if the actual prefix turns out shorter. The destination may be write-only.
* `stable_partition_copy_u64(p,n,pivot,q,d) → (s,boundary)` requires d ≥ n. Write values below pivot, then all others, in original order within each group. Count the first group in one scan; in a second scan, write to separate cursors starting at 0 and boundary. Each of the n output words is written once. For example with the A above and pivot 5, get [0,4,5,5,9] and boundary 2. Compare the [in-place unstable alternative](ORDERED.md#comparisons-and-partition).

All three need O(n) work and constant auxiliary space besides the output.

For a maximum edit cost and a compact working row, see [thresholded edit distance](BAND.md).

## Pairwise comparisons

Each takes `(p,n,b,m,q,d,limit) → (s,answer)`. Supply min(n,m) uninitialized read/write words in q; the used scratch prefix is unspecified afterwards. The **cell budget** limit must cover n×m; check the product in u128 without wrap. The budget counts positions in the comparison grid, not CPU cycles, elapsed time or interpreter steps. When either sequence is empty no memory is needed, even for the nonempty input.

| Root | Answer | Recurrence for nonempty prefixes |
|---|---|---|
| `lcs_length_u64` | Longest common subsequence length | On equality take diagonal + 1, otherwise max(left,above). |
| `common_run_u64` | Longest common contiguous length | On equality take diagonal + 1, otherwise 0. Keep the largest cell, not just the final one. |
| `edit_distance_u64` | Minimum unit insertions, deletions and substitutions | On equality take diagonal, otherwise 1 + min(diagonal,left,above). No primitive transposition. |

Empty boundaries are zero for the two lengths. For distance use the other prefix's length. Each row overwrites the previous one from left to right, saving the old diagonal. Symmetry permits using the shorter input as columns. O(nm) cell updates, O(min(n,m)) caller storage, constant additional space. These functions return lengths or costs, **not** an alignment or edit script.

[Native composition](../../bootstrap/verify/cases/sequences.trame) exercises the example, both column directions and a refused budget. [Independent controls](../../bootstrap/recovery/trame/library_sequences_controls.trame) check results, access and edge cases. These are development checks.
