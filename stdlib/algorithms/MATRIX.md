# Strided matrices over caller storage

[Matrix operations](matrix.trame) use a rank-two, read-only view over ordinary aligned `u64` words. No layout object, heap allocation, transpose buffer or hidden scratch. Compare [C++23 layout_stride](https://timsong-cpp.github.io/cppwp/n4950/mdspan.layout.stride) and [NumPy strides](https://numpy.org/doc/stable/reference/generated/numpy.ndarray.strides.html). Here **strides count words**, not bytes. Negative strides reverse an axis. A zero stride broadcasts an input; no API writes through a potentially overlapping view.

## Six shape arguments

`c,b,rows,cols,dr,dc` mean capacity in words, start index, dimensions and two signed `i64` strides. Except for pointers, strides and the initial status `s:u16`, all inputs and outputs are `u64`. Position `(i,j)` is at word `b + i*dr + j*dc`.

Require `c`, every other capacity, each dimension and the mathematical product `rows*cols` to be at most 2⁶¹−1. For an empty view require only `b ≤ c` in addition; otherwise require **every** position inside the span. No access to holes, skipped cells or uninitialized tail is required. A nonempty rectangle has independent minimum and maximum contributions of each axis at its two endpoints. Add the smaller contributions to find the lowest index, the larger to find the highest. Checking only the first and last logical cells would miss opposite stride directions. Signed 128-bit intermediates suffice because each contribution has magnitude below 2¹²⁴.

| Operation | Contract |
| --- | --- |
| `matrix_span(c,b,rows,cols,dr,dc) → s, first, end, count` | Smallest enclosing half-open word interval and logical cell count. Empty means `[b,b)`. Repeated positions count repeatedly. O(1). |
| `matrix_index(c,b,rows,cols,dr,dc,i,j) → s, index` | Physical word index for one logical position. Check shape before point bounds. O(1). |
| `matrix_copy_u64(p,c,b,rows,cols,dr,dc,q,a) → s, need` | Write the logical rows consecutively at `q` of capacity `a`. Report the cell count on success and short output. Zero count requires no access. O(1 + count). |
| `matrix_vector_u64(p,c,b,rows,cols,dr,dc,v,d,q,a,budget) → s, done` | Multiply by a dense vector at `v` of capacity `d ≥ cols`. Require room for `rows` at `q`, and budget at least `rows*cols + rows`. The latter counts multiply-accumulates plus output rows, not CPU instructions. A zero-column row yields zero. O(1 + count + rows). |

Output is dense, aligned, disjoint from inputs and need not be initialized. Constant auxiliary space. Status 0 succeeds. Metadata errors (3) precede point errors (1) or output capacity (2), then budget (5), all before access. Zero refusal payloads except for short copy's `need` and the following **prefix** result.

Multiply and add in increasing column order. Each product and each running sum must fit in `u64`. Before each step the sum fits, so even the maximum word product plus that sum fits a `u128` check. On overflow (4), stop at the offending term. Only the `done` complete rows have been written; the current and later outputs retain their original contents. On success `done = rows`. An ungranted or uninitialized access remains a fault, not a status.

Example: store `[1,2,3,_,4,5,6]`. The hole need not be initialized. Shape `(7,2,2,3,4,-1)` gives rows `[3,2,1]` and `[6,5,4]`. With vector `[10,2,1]` and budget 8, the product is `[35,74]`. Shape `(7,0,3,2,1,4)` instead transposes the original logical matrix without copying; materializing it yields `[1,4,2,5,3,6]`.

[Native caller](../../bootstrap/verify/cases/matrix.trame) · [independent controls](../../bootstrap/recovery/trame/library_matrix_controls.trame) (`library-matrix stdlib`).
