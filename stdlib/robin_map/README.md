# Bounded Robin Hood map

[robin_map.trame](robin_map.trame) is a closed compact UM-S module. The default
entry is `put`. The caller lends a single buffer. There is no allocation, resizing,
recursion, import, I/O, retained pointer, tombstone or reserved key. Use this
deterministic map with trusted keys. Multiples of the capacity can force a
single cluster. There is no adversarial resistance.

## Public contract

Give a live pointer `p` and a logical capacity `c` in entries. Status is u16.
Every other scalar is u64. Both zero and MAX are data.

| Call | Successful return | Other statuses |
| --- | --- | --- |
| `clear(p,c)` | `0` after zeroing only occupancy words | 3 |
| `put(p,c,key,value)` | `(0,1,0)` on insert or `(0,0,previous)` on replacement | 2, 3 |
| `get(p,c,key)` | `(0,value)` | 1, 3 |
| `remove(p,c,key)` | `(0,removed_value)` | 1, 3 |

Status 1 means absent, 2 means a new key cannot fit, and 3 means the scalar
capacity exceeds `floor((2^64-1)/32) = 576460752303423487`. All nonzero returns
have zero data and perform no stores. An existing key can always be replaced,
even at capacity. For zero capacity no instruction accesses the buffer. Clear
succeeds, get and remove report absence, and put reports full. The capacity
check precedes any address calculation or access. Remainder runs only for
positive capacity. Any positive capacity within the bound works.

Use exactly `4*c` consecutive little-endian u64 words starting at an eight-byte
aligned offset. At slot `i` they are occupancy (0 or 1), key, value and distance.
Clear before first use. Empty payloads may be stale or uninitialized. This is
logical deletion, without erasure of old contents. Keep the same buffer and
capacity and preserve the representation between calls.

The caller supplies actual addressability from the offset, live allocation
identity, alignment, initialized bytes for every read, positive shares for
reads, exclusive full shares for stores and matching separate effect ranges.
Grant only reads to get, only writes to clear, and both to put and remove.
A live entry's entire payload and every occupancy flag are initialized. No
overlapping mutable loans or concurrent mutation are permitted. An invalid
pointer, missing right, uninitialized read or exhausted budget is a machine
fault outside the status contract. Isolate the call and discard its partial
state on fault. Scalar checks cannot authorize or validate that storage.

## Why the search works

The home bucket is `key % c`. For a live slot its distance is the forward
cyclic distance from home, in `0..c` with the upper limit excluded. Live keys
are unique. At each earlier step `t` along a key's path the slot must be live
with resident distance at least `t`. Thus an empty bucket or a strictly
smaller resident distance proves absence. This is a per-key condition.
Distances need not be globally sorted. A full table may require all `c`
probes. These invariants follow from the public operations and are required
on entry. The module does not diagnose arbitrary corruption.

* `slot(p,i)` requires a valid slot index. Its byte displacement is `32*i`,
  widened to i128. The last field ends at most at the exclusive bound
  `32*i+32 <= 32*c <= MAX`. The caller still owes room relative to the real
  pointer. `next(i,c)` requires `i<c`, increments once and maps equality with
  `c` to zero. No arithmetic wraps implicitly.
* `seek` checks the capacity and returns a private triple. Code 0 carries
  the index and old value. Codes 1 (gap) and 4 (first shorter resident)
  carry the index and search distance. Code 2 means exhausted or zero
  capacity and 3 means invalid capacity. `lookup` maps every valid miss to
  public status 1 and zeroes both auxiliary fields. Only live slots supply
  key, value or distance.
* Put changes only the value on a hit. For code 4, `gap_after` requires the
  occupied candidate and its search distance `d<c`. It reads only flags in
  the remaining `c-d-1` positions and returns a positive advance count to
  the first empty slot or zero on failure. The two searches together
  inspect at most `c` buckets before any store.
* `place` requires a proved gap exactly `left` advances away and a live
  intervening run, with `d+left<c`. At zero it fills the gap and publishes
  occupancy last. Otherwise it saves all three resident fields before
  replacing a strictly shorter resident. Ties stay put. The next carried
  distance is at most the prior carried distance plus one, and `left`
  decreases. The carried item crosses only slots with sufficient distance.
  Items left in place never lose a required predecessor. `payload` needs
  three writable fields at a valid slot and leaves the flag unchanged.
* Remove keeps one logical hole whose occupancy word is still 1. Each
  positive-distance successor can move back one slot without crossing
  home. Its reduced distance still supports searches crossing that slot
  since those searches are also one step earlier. Empty and home successors
  end the dependency. At most `c-1` successors exist, including when every
  slot was live. Only the last hole gets a zero flag.

Clear costs O(c). Queries, insertion and removal cost O(c) worst case and
use O(1) auxiliary words with bounded call depth. The movement pass revisits
only the proven live suffix. No claim is made about average cost for a
specific input population. See [CHECKS.md](CHECKS.md) for reproduction,
measurements and remaining obligations.
