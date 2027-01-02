# Memory | !s1

A `ptr` is an allocation identity plus a byte offset, not an integer
address. It carries no length or permission. Copying a pointer does
not copy the right to access bytes. Require live storage and grants
from the caller; a declared capacity alone proves neither.

From `examples/put.trame`: insert these blocks inside a function
with inputs `[ptr u64 u8]` and outputs `[u16]`. Preconditions: p is
the base of a live initialized 2048-byte buffer, exclusively granted.

```text
[start [[p ptr] [i u64] [x u8]] [
  [check [[inside bool]] [lt] [i [u64 '2048']]]
] [choose if inside [yes [p i x]] [no []]]]
[yes [[p ptr] [i u64] [x u8]] [
  [distance [[d i128]] [cast i128] [i]]
  [locate [[q ptr]] [off] [p d]]
  [write [] [store u8] [q x]]
] [success ret [[u16 '0']]]]
[no [] [] [invalid ret [[u16 '1']]]]
```

1. Guard before accessing. `off` adds a signed i128 byte displacement.
   The result may be at the end but not beyond. `[pos]` yields the
   u64 offset, not remaining capacity. For width w check w <= remaining
   before testing offset <= remaining - w; avoid overflowing offset + w.
   Scale element indices to bytes with checked arithmetic.
2. Load with e.g. `[read [[x u8]] [load u8] [q]]`. Check the **whole**
   interval: initialized valid bytes and positive shares for reads,
   exclusive rights for writes. Stores initialize exactly what they
   touch. Integers are little-endian, naturally aligned to width in
   bytes. Boolean storage is one byte, 0 or 1. No overlapping ordinary
   and atomic access. Never export pointers to expired frames.
3. Respect aliases. For overlapping moves within one buffer use
   `move_bytes`, not `copy_bytes` (library). A task, channel end or device
   ticket must be moved exactly once per path where supported. A pointer
   alone cannot transfer ownership.

Replay the complete fixture: offsets 0 and 2047 write once at tick 5
then return 0 at tick 6. Offsets 2048 and max u64 must leave all bytes
unchanged and return 1 at tick 3. Replacing `lt` by `le` would let
2048 form a valid one-past pointer but the store would fault.
This is a UM-S fixture, not a Windows console entry. See systems, effects.
