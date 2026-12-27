# Layouts and views without allocation

Choose a [layout](layout.trame), [span](span.trame) or [signed slice](../algorithms/slice.trame) operation [independently](../SELECTION.md). These are constant-work calculations. No pointers, imports, heap, hidden arena cursor or permission changes. A successful calculation does **not** make a buffer live, aligned, initialized or accessible. Use offsets only with the same base and bounds, while the actual grant remains valid.

All calls return `status:u16` then the listed payloads. Unless noted otherwise, inputs and payloads are u64. Zero status succeeds. A refusal sets **all** payloads to zero. An empty view can succeed.

## Place a record or reserve a region

All alignments are nonzero powers of two up to 2⁶³. Start with a suitably aligned base. Invalid alignment or `used > cap` gives 3 before arithmetic. Required values outside a word give 4 before the capacity check (2). Zero-size fields still participate in alignment.

| Call | Success payloads |
|---|---|
| `layout_pad(size,a)` | Least multiple of a ≥ size |
| `layout_extend(size,a,field,b)` | Aligned offset for a field of size `field` and alignment b, new **unpadded** size, combined alignment max(a,b) |
| `layout_repeat(size,a,count)` | Padded stride even for count zero, total bytes including the last element's padding |
| `reserve_bytes(cap,used,size,a)` | Aligned offset ≥ used, new cursor after size bytes. Commit the cursor only on success. |

Start with size 0 and alignment 1. Append three bytes at alignment 1, then five bytes at alignment 4. The second call `layout_extend(3,1,5,4)` returns `(0,4,9,4)`. Repeating twice needs 24 bytes, not 18. Like [Rust Layout](https://doc.rust-lang.org/stable/std/alloc/struct.Layout.html#method.extend), extending and tail padding are separate. Unlike a host layout these are u64 offsets, not a platform ABI. Unlike [C++ align](https://eel.is/c++draft/ptr.align), the reservation plans from an aligned base, returning **after** the requested region without mutating state.

For a power of two a, add a−1 then clear the low bits. If the addition wraps, the residue is below a−1: masking gives zero, strictly below the original size. The field end uses a separate carry check; a product of two u64 quantities fits u128 before narrowing. For arbitrary positive multiples use [align_up](../numbers/README.md) instead.

For both ends of a buffer, arbitrary base residues, guarded rewind and prefix checks, see [span and scratch planning](ARENA.md).

## Bounded byte spans

* `stride_span(n,at,width,count,step) → end` validates the entire view of non-overlapping elements. A start past n, zero width or step below width gives 3 even with zero count. An empty view ends at `at`. Otherwise the exclusive end is `at + (count−1) × step + width`. No padding is required after the last element. An extent beyond n (even beyond u64) gives 2.
* `stride_element(n,at,width,count,step,k) → start,end` validates that same view first, then gives 1 if k ≥ count. The kth element begins at `at + k × step` and has width bytes. In the example above, a 21-byte buffer suffices to read the two 9-byte records at stride 12. It is not a full padded array.
* `span_intersection(n,a,x,b,y) → start,size` compares two ranges `[a,a+x)`, `[b,b+y)` of the **same** n-byte buffer. A start past n gives 3, then a short buffer gives 2. Start is max(a,b), even when size is zero. Touching and empty ranges do not overlap.

Compare [C++ subspan](https://eel.is/c++draft/views.span) and [strided layouts](https://eel.is/c++draft/mdspan.layout.stride). A nonempty span's relative end is at most `count × step`, so it fits u128. Check against `n − at` before adding the base. Every admitted element ends no later than that bound.

## Signed slicing

`slice_indices(n,has_start:bool,start:i64,has_stop:bool,stop:i64,step:i64) → first,count` accepts [Python-style slicing](https://docs.python.org/3.15/reference/datamodel.html#slice.indices) with fixed-width endpoints. Step zero gives 3. Use false for an omitted endpoint; its numeric value is ignored. Add n once to explicit negative endpoints, then clip:

| Step | Start and exclusive stop defaults | Inclusive clipping bounds |
|---|---|---|
| Positive | 0 and n | 0 to n |
| Negative | n−1 and **before the first element** | −1 to n−1 |

The empty result is `(0,0,0)`. `slice_index` takes the same arguments followed by a zero-based k and returns the original index, or status 1 if k ≥ count. For n=5, `[::-2]` visits 4,2,0; `[:-1:-2]` is empty because explicit −1 means index 4. These are element indices, not Unicode character boundaries.

Internally a reverse boundary is shifted up by one, so both directions clip to [0,n]. Compute endpoints in i128 to handle an unsigned length and a signed minimum together. For positive distance d the count is `1 + floor((d−1)/|step|)`. Thus the last selected point lies strictly before the stop in the direction of travel. Form an element index only after checking k.

[Native composition](../../bootstrap/verify/cases/layout.trame) · [independent controls](../../bootstrap/recovery/trame/library_layout_controls.trame) (`library-layout stdlib`).
