# CPU | !k2 | Word buffers and guarded access

Use caller-provided storage. `a:r` is a read-only view of i32 words;
`a:m` is a read/write buffer and may also be lent as a view. No implicit
allocation, length field, pointer arithmetic, rebinding or pointer return.
The host must supply matching region grants and exact extents. A length
argument does not prove a grant.

The following are functions for `decls :`, not no-argument Windows
entries. Here n is the actual nonnegative length in **words**, and the
caller permits reading initialized words. The requested fallback for an
invalid index is zero:

```text
  fn readOrZero i a:r n k ::
    if and ge k 0 lt k n ::
      return a.k
    return 0
```

- `a.k` reads element k; `a.0` reads the first. For computed indices
  use `get a add k 1` after proving k+1 is representable and in range.
  Indexing already scales by four bytes. Do not multiply by four first.
- `select lt k n a.k 0` still reads a.k and misses negative k. Keep
  potentially faulting reads **inside** a guarded arm. Here both operands
  of `and` are safe comparisons.
- `put a k value` writes one word. A write through `a:r` is invalid.
  Request mutable storage only if the caller and contract allow it.

```text
  fn clearWords v a:m n ::
    for k 0 n ::
      put a k 0
    ret
```

For n writable words this writes only [0,n). The counter and its bounds
are word indices. Test n=0, n=1, first and last valid indices, -1 and n.
Check both the returned value and which words were touched. An
out-of-bounds CPU access faults; it's not an implicit zero read. Use the
full fault and logical tick rules when those observations matter.

Source: `bootstrap/kernel/README.md` (Semantics, Dense arrays on the CPU).
Example: `bootstrap/kernel/examples/stream/loops.trame`. See also `cpu`,
`loops`, `arithmetic`.
