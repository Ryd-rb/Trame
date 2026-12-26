# Byte spans

Two [independently selectable](../SELECTION.md) UM-S modules. No imports, allocation, alignment above one, trailing terminator, word-sized overread or text assumptions. Addresses are `ptr`. Lengths, offsets, capacities and counts are `u64` in bytes. Byte values `x` are `u8`. All intervals are half-open. Supply ordinary live allocations, readable initialized source bytes and exclusive destination write rights. A length parameter cannot prove ownership or extent.

For planning alignment, sizes and index ranges before access, see [layouts and views](LAYOUT.md).

## [Storage](bytes.trame)

| Call → u16 status | Action |
|---|---|
| `fill_bytes(p,c,i,len,x)` | Fill `[i,i+len)` with x |
| `copy_bytes(dst,c,i,src,n,j,len)` | From `src[j,j+len)` to `dst[i,i+len)`; the intervals **must be disjoint** |
| `move_bytes(p,c,i,j,len)` | From `[j,j+len)` to `[i,i+len)` within one buffer, **overlap allowed** |

Status **3** for an offset past its bound, then **1** for a short source, **2** for a short destination. Use `n` as the source bound for copy and `c` for move. Refusals access no storage. Check differences from the bounds, not unchecked offset sums. Status **0** succeeds. Zero bytes at either legal end require no access. An equal-offset move also makes no accesses after validation.

Writes touch only the stated destination. Fill and disjoint copy need no destination read grant. A move has snapshot semantics without a temporary buffer: write from low to high when the destination begins earlier; otherwise work backward. In either direction no write can change a future source byte. For example, moving four bytes from 0 to 1 in `abcde` yields `aabcd`.

## [Search and comparison](../bytes/search.trame)

* `find_byte(p,n,i,x)` and `rfind_byte(p,n,i,x)` return `(status:u16, position:u64)` of the first or last match in `[i,n)`. The **absolute index n** means not found, including on an empty range.
* `count_byte(p,n,i,x)` returns `(status:u16, count:u64)` over the same interval. These three return `(3,0)` for `i > n`, otherwise status 0.
* `compare_bytes(a,n,b,m) → (order:i64, common_prefix:u64)` compares unsigned bytes lexicographically. Order is −1, 0 or +1. A proper prefix sorts first. The second result is the first mismatch or the shorter length. Either input may be empty; sharing for reads is allowed. This is **not** a constant-time equality check.

All operations use constant extra space and linear worst-case work. Searches stop at the first hit in the requested direction. Comparison stops at the first difference. For scalar text semantics use [UTF-8](../text/README.md) instead of interpreting byte offsets as character counts.

Run `library_cases library-ranges stdlib` for [independent development controls](../../bootstrap/recovery/trame/library_control_main.trame). The [native record test](../../bootstrap/verify/cases/ranges.trame) uses selected search operations, overlapping transfer and chunk offsets. No control grants storage access to an application.
