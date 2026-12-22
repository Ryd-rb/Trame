# Static rank and select

A directory over an immutable, least-significant-bit-first bit vector. The UM-S entry is `build`. Use the same pointers, bit length and capacity for the lifetime of the index. Rebuild after changing either buffer. There are no updates, allocations, serialization protocol or validation of a corrupted directory.

| Public call | Result on status 0 |
|---|---|
| `build(p,q,nbits,index_capacity)` | Number of ones |
| `rank1(p,q,nbits,index_capacity,pos)` | Ones in [0,pos) |
| `rank0(p,q,nbits,index_capacity,pos)` | Zeros in [0,pos) |
| `select1(p,q,nbits,index_capacity,k)` | Position of the zero-based k-th one |
| `select0(p,q,nbits,index_capacity,k)` | Position of the zero-based k-th zero |

Both pointers have type ptr. All scalar arguments are u64. Results are (u16 status, u64 value). Status checks take precedence in this order.

1. **3** if a word extent would exceed floor(u64::MAX / 8). This can occur for index_capacity. All u64 bit lengths have representable minimum word extents.
2. **2** if the capacity in words is less than 2S+1.
3. **1** for pos > nbits or an absent occurrence. Rank at nbits is valid. k >= nbits is impossible even without the index. Smaller missing ordinals may require the total.

Each nonzero status returns value zero with both buffers unchanged. Scalar rejection needs no memory access. A bad grant, uninitialized read, misaligned access or exhausted machine budget faults separately. Discard the private invocation on a fault. A failed store need not roll back previously completed stores.

## Caller obligations and bytes

Let W = ceil(nbits/64) and S = ceil(nbits/512). Supply separate, disjoint, live, 8-byte aligned storage at p and q. Word i occupies bytes 8i through 8i+7 in little-endian order from the corresponding pointer. As in [bitset](../collections/README.md), position i means bit i%64 of p[i/64]. The whole W-word input is initialized and readable, including the final word whose unused high bits may have any values. The empty input needs no p access. A nonempty unused allocation can back the pointer on hosts that reject empty regions.

Grant build read access to p and exclusive write access to the first 2S+1 words of q. It never reads q and may start with uninitialized index storage. No access to excess capacity is needed. Grant queries read access only to p and the completed directory. The caller must supply a consistent build result and prevent mutation. A scalar capacity grants no authority.

For s < S, q[2s] counts ones before 512s. In q[2s+1], bits 9j through 9j+8 store the number of ones from the block start up to, but excluding, min(nbits,512s+64(j+1)) for j = 0..6. At most 448 fits in every field. Bit 63 is zero. Missing boundaries repeat the local total. q[2S] is the overall count. Empty input writes only q[0] = 0.

For example with 513 bits set only at 0, 63, 64 and 512, the two block starts are 0 and 3. The first seven fields are 2,3,3,3,3,3,3 and the second seven are all 1. The total is 4. rank1(64) = 2 and select1(2) = 64. select0(0) = 1.

## Bounds and costs

Both ceilings use quotient plus a remainder indicator. W <= 2^58, S <= 2^55, and 2S+1 <= 2^56+1. Byte scaling happens only after the extent checks. Block s < S has start 512s < nbits. Its first word is 8s. Only i < W can be loaded, so 64i fits even at MAX. Subtract the start from nbits to determine the remaining width. Do not round the bit length up in bits or compute 512S at the sentinel. Directory pairs end at 2S-1 and the sentinel is within the required capacity. A valid local and global prefix sum never exceeds the length of its interval.

* Build takes O(W+1) time. It reads each present word once and writes each directory word once. Storage is 16S+8 bytes, 25% of the bit payload for full blocks plus a final word. This fixed overhead grows linearly. It does not give n+o(n) bits.
* Rank takes O(1) time. Use the sentinel at the end, otherwise add the block start, any complete local prefix and a masked low fragment of at most one word. Subtraction from pos gives rank0.
* Select uses O(log(S+1)) directory probes plus at most eight word scans and bounded work inside a word. The search keeps a lower block whose chosen prefix is <= k and a higher boundary whose prefix is > k. Equality moves right, skipping blocks with no matches. At internal boundaries zeros equal 512s minus ones. At the sentinel use nbits minus ones. Invert before masking for zero scans. All operations use O(1) auxiliary words and bounded, nonrecursive call depth.

The population helper groups bits into pairs, nibbles and bytes. A pair's contribution is x minus its high bit shifted down, with no borrow across lanes. The next two sums fit their lanes. Only the horizontal byte sum uses explicit wrapping multiplication by 0x0101010101010101. Its high byte holds the sum (at most 64). In the selected word, clear the least significant match k times. With a nonempty remaining word x, the population of (x-1) AND (NOT x) is its lowest occupied position. The validated ordinal guarantees k < population(x) on entry. No intrinsic, unchecked arithmetic or CPU feature assumption is needed.

The scan carries the residual ordinal after each skipped word. The upper search boundary strictly exceeds the target and is at most one block past the lower boundary on exit. Thus the scan hits before leaving that block, including in the partial final block. This invariant depends on a valid immutable directory. Helpers are internal, with arguments established by their callers. Only the five listed operations form the public interface.

[Checks and measurements](CHECKS.md) describe the two development machines, Rust comparisons, budgets and open work.
