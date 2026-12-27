# Traversal and positional choices

The [traversal module](iterate.trame) imports nothing. [Select](../SELECTION.md) the roots you need: using a range calculation never includes memory access. Import `NAME procedure NAME_contract`. All positions, lengths and numeric values are u64 unless marked. Status `s` is u16. A status of 0 means success.

For ordered choices without replacement, including direct access by rank, see [positional permutations](PERMUTE.md).

## Integer positions

* `take_after(n,skip,take) → (first,end)` returns [min(n,skip), min(n,skip+take)) with a mathematical sum. It never wraps a cursor.
* `chain_at(m,n,hi,lo) → (s,index,right:bool)` locates a position in two concatenated sequences. The index is relative to the chosen side.
* `product_at(rows,cols,hi,lo) → (s,row,col)` enumerates the Cartesian product left-major, column changing fastest.

Pass a position as high and low u64 words, most often (0,i). Even when both dimensions are u64::MAX the position fits. Out of range gives 1 and zero/false payloads, including any product with a zero dimension. These are positions, not byte offsets or allocation grants.

## Borrowed words

For bounded output segments, see [zip, unzip and selector copies](PAIRS.md). For consumption rules and gaps see the [iteration index](PORTING.md).

Arrays contain initialized, readable, naturally aligned u64 words. Read-only views may alias. An array length above 2⁶¹−1, or a run cursor past the end, gives 3 before access. Absence gives 1. Errors return zero payloads.

* `enumerate_u64(p,n,start,i) → (s,label,value)`: return start+i and p[i]. Check existence before label overflow (4); neither failure reads the array.
* `zip_longest_u64(p,m,q,n,i,fill) → (s,x,y,mask:u8)`: read only present words. Each missing side returns fill. Mask bits 1 (left) and 2 (right) distinguish actual values equal to fill. Neither present means absent.
* `run_u64(p,n,from) → (s,value,next)`: return the value and exclusive end of the maximal equal run starting at from. Return absence at n. Read only the run and its first mismatch, if any. Repeating from next groups **consecutive** equal values; no sorting or map.

## Combinations without a container

For random access or partitioning by ordinal use [combination ranks](CHOICES.md). Use a caller-owned array of k indices with capacity c words and an abstract population of size n. Use distinct positions even if the corresponding values compare equal. With `repeat:bool` false, choices increase strictly; with true they may stay equal.

1. `combination_first_u64(p,c,n,k,repeat) → s` writes 0,1,…,k−1 or k zeros, without reading p.
2. Consume the current choice. `combination_next_u64(p,c,n,k,repeat) → (s,advanced:bool)` validates every index before any write, then advances in lexicographic order. Stop on false: after the last choice the first is restored. For k=0 there is one empty choice; neither call accesses memory.
3. For n=3,k=2, iterate 01,02,12 or with repetition 00,01,02,11,12,22. These are positions; gather from your own data or keep them as a compact work queue.

Check in order: c above 2⁶¹−1 (3), impossible choices (1: k>n without replacement, or n=0<k with replacement), k>c (2). All before access. Invalid stored positions or order give 3 without writes. No refusal advances. Require write access to the first k words, plus initialized read access for next. The advance remembers the rightmost slot below its legal upper bound while validating the prefix, then replaces only the necessary suffix. Worst case O(k) time, constant auxiliary storage. Memory faults are not statuses.

[Compiled caller](../../bootstrap/verify/cases/traversal.trame) · [Custom projections and reductions](WALK.md)
