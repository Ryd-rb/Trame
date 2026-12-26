# Binary fields

Four fixed-width and two variable-width procedures. Each file is a standalone UM-S library. [Select](../SELECTION.md) just the procedures an application needs. No native byte order, typed alignment, allocation, I/O, padding, implicit cursor state or hidden buffer. The [native record client](../../bootstrap/verify/cases/codecs.trame) combines a three-byte network field, a long varint and two [text fields](../text/README.md).

## Byte cursor contract (also used by text)

* `p:ptr` points into live ordinary memory. All bounds, offsets, widths, bases and unsigned numbers are `u64`. Read within `[0,n)`, write within `[0,c)`, relative to `p`. Supply a real span, initialized readable bytes for input, exclusive write rights for output. No read permission on the output is needed. A bad pointer, insufficient rights or a false capacity is **not** a recoverable parse error.
* Read returns `(status:u16, value, next:u64)`, write returns `(status:u16, next:u64)`. Start at offset `i`. On success (0), advance to the first unconsumed byte. Writes change only `[i,next)`. On refusal return the original `i`, zero read value and **no stores**. Pass the returned offset to the next call only after checking status.
* Check metadata first (3: start past bound, width/base out of range), then the value (4: invalid or out of range) before output space (2). On input, reject malformed available bytes (4); a still possible but incomplete prefix returns 1. Empty input at a legal offset is incomplete. Check remaining room by subtraction before forming end offsets. Bytes may be visited in reverse: not a volatile port or streaming I/O contract.

## [Fixed widths](endian.trame)

| Read | Write | Order |
|---|---|---|
| `read_le(p,n,i,w)` | `write_le(p,c,i,w,v)` | Low byte first in memory |
| `read_be(p,n,i,w)` | `write_be(p,c,i,w,v)` | High byte first in memory |

`1 ≤ w ≤ 8`. Unsigned, exactly `w` bytes; no truncation on overflow. Example: the 24-bit value 66051 is `03 02 01` little-endian, `01 02 03` big-endian. Reads fold from the high byte, writes peel from the low byte. Success uses exactly `w` byte loads or stores. The write limit is the all-ones word shifted right by `8 × (8 − w)`, never by 64.

## [Canonical unsigned LEB128](varint.trame)

`read_uvarint(p,n,i)` and `write_uvarint(p,c,i,v)`. Seven payload bits per byte, low group first, bit 7 indicates continuation. Zero is `00`; 300 is `ac 02`. No signed interpretation, padding or redundant groups. `80` alone is incomplete; `80 00` is malformed. The tenth byte can only be `01`. A further continuation or wider tenth payload fails immediately, without reading an eleventh byte.

Both paths take at most ten byte accesses and constant local storage. With room for fewer than ten bytes, a write requires at least one byte and a value below `2^(7 × room)`. This avoids a sizing pass and keeps the variable shift at most 63. The read shift advances by seven only while another group is legal.

See [library controls](../../bootstrap/recovery/trame/library_control_main.trame) (`library-codecs stdlib`) for independent models, malformed inputs, restricted grants and buffer checks. These are development tests, not universal proofs.
