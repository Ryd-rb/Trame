# V04 · Collection boundary corpus

Public regression vectors for six unchanged caller-backed **UM-S** modules.
They are fresh cases for this task, not secret holdouts or timing inputs.
[Inputs](inputs.trc) and [observations](observations.trc) bind the exact
original sources and the input file at base `80fd185e927f`. Read the
[P04 observation contract](../P04/README.md) first. No compiler lowering,
checker, allocator, or timing change.

| Streams | Capacity | Boundary exercised |
| --- | ---: | --- |
| words3, words5, zeroBits | 3, 5, 0 words | 63/64, 127, 129, last/one-past, sparse masks, same-value write, disjoint RHS, exact alias, write-only clear |
| ring3, ring5 | 3, 5 | prewrapped live prefix, empty with nonzero head, wrap in both directions, identical elements with distinct positions, full refusal |
| tieHeap, shortHeap | 5, 2 | left versus right equal children, equal replacement, fill then drain, unsigned maximum |
| probe4 | 4 | five keys in last bucket, wrap through zero, failed insert, update at capacity, duplicate beyond tombstone, tombstone reuse |
| pool6 | 6 | seven keys in last bucket, free-list exhaustion, full duplicate update, middle-chain unlink, freed-node reuse |
| sort4, sort1 | 4, 1 | unsigned extrema, two-buffer shifts, full replacement, zero-valued entry, remove-miss, same-args lookup after mutation |

In pool6 call 9, `put(16,160)` on a full chain map returns `(2,0,0)`:
the pool head is zero, no write commits, and call 13 succeeds with the
same arguments after removing key 8. This is **bounded node allocation**
failure, not an OS allocation fault. With
`a = ((key xor (key >> 32)) * 11400714819323198485) mod 2^64`,
both hash fixtures choose `(a xor (a >> 32)) mod c = c-1` for their
listed insertion keys. Derive and check collisions without querying a
candidate. Capacities and requests here do not fit the historical timed
collection rows; none is permission to specialize by fixture or reuse output.

## Replay

1. Hash exact input bytes and each declared original module, then verify the
   base tree, names, unique rows, shape, types and bounds. Treat the record
   tags as versioned. Reject missing, extra, reordered, mistyped, malformed
   or unbound rows. Case row: `[id module capacity meta regions calls]`.
   `meta` is `[h n]` for deque, `[n]` for heap and ordered map, and
   `[]` otherwise. `p` and `q` refer to region 0 and 1; `c n h` refer
   to scalar metadata. A call row is the original function followed by
   its positional arguments. Use the original signature for every type.
   Unsigned quantities beyond signed 64-bit range are quoted decimal;
   `+` and `-` are true and false.
2. Reset at each case. Each region is separate and eight-byte aligned,
   with one initialized `0x5e08f217a448b965` guard word on each side.
   The pointer starts at byte 8. The grant is only the payload between
   guards, even when empty. Region words are u64 little-endian; `x` is
   physical `0xa719ead30e260cf5` with eight uninitialized byte marks.
   Use read-only grants for get/peek/test/count and for a disjoint
   bitset RHS, write-only grants for clear and otherwise exclusive
   read/write. Exact alias uses one common region. Preserve bytes, marks
   and returned metadata between calls; never preseed state from a
   later expected row. Start each call at tick 0 with 10,000 fuel,
   sufficient frame storage, one actor and no external transitions.
   Every call terminates by root return, including ordinary statuses
   1 (empty/miss) and 2 (capacity); fuel left is 10,000 minus ticks.
3. Observation row `[ticks tuple sites effects]` is for the corresponding
   case and call. `tuple` has the original ordered return types. `sites`
   has three lowercase hex digits per completion, left to right with
   no padding or skips: `8*siteOrdinal + kind`. Within each original
   module, enumerate functions in declaration order, blocks in block
   order, instructions then terminator, starting at zero. This encodes
   original sites, not backend positions. Kind is P04's 0–4. Event index
   plus one is its tick. Each effect is
   `[tick region offset width u64Value]`, with offset from physical
   region start, width 8, and exact little-endian bytes of the value.
   Compare **each** event and effect including repeated reads and
   unchanged stores. Independently derive transfer values, selected
   targets, bound spans and call/return data from the original semantics
   as in P04; the compact fixture does not duplicate that data.
4. Begin expected post-state from initial bytes and marks, apply each
   expected store in order and mark exactly the eight bytes. After each
   call compare complete observed regions including stale inactive
   slots, guards and marks. Do not repair candidate state with expected
   stores. Validate the returned tuple and terminal without extra
   events. Do not reduce a stream to its final state, exit code or digest.
   Separately model bit membership, deque order, heap multiset and
   physical heap/tie, map contents and representation invariants.
   Check exhaustion before timing; the contract does not allow silently
   substituting a status 3 invalid-metadata refusal for status 2.

## Refusals

[Mutations](mutations.trc) apply one change to an otherwise correct
observation, not to the expected record. Case call, store-list index,
tuple source call and argument positions are one-based; region IDs and
physical offsets are as above. `storeOffset` moves the heap's tie store
and changes the resulting physical array to match the opposite tie.
`omitStore` drops only the memory effect at the specified tick. In
words3 call 9, tick 67 stores `9223372036854775809` at region 0,
offset 16, over the same initialized word. Replay with and without
that store must produce identical bytes and marks; reject the missing
effect anyway. Call 3 tick 34 is not such a witness: it changes zero.
`swapStores` reorders two memory records without changing bytes or
marks; verify the stores are disjoint.
`reuseTuple` substitutes only the earlier tuple; `ticksDelta` changes
ticks and fuel left, not the logical event sequence. `tuple` substitutes
the entire tuple; `mark` changes the eight marks at the specified
word; `argument` substitutes the specified request argument;
`reuseTrace` substitutes the referenced site's sequence and effects.
Check each mutation's precondition before counting its refusal. Require
every mutant to differ and fail, including unchanged final bytes or
unchanged success status. Separately reject input/source pin changes.
For the stale read witness, sort4 calls 5 and 7 have the same scalar
request and return 50 and 51, respectively.

## Evidence boundary

Author replay: 11 streams, 110 calls and 8,220 completed sites on the
bound originals, checked against a separate contract model and state
reconstruction. Nine injected observations and two pin substitutions
were rejected; the old lost-write witness failed its precondition in
review and was replaced as described above. An initial local
evaluator attempt decoded bool inversion incorrectly and produced false
invalid-metadata results for the pool. That attempt is rejected; it is
not evidence against chain_map. The corrected replay is source-only:
no native candidate comparison, C0–C3, blind isolation, independent
acceptance, benchmark or release claim. For a subsequent native change,
use these records alongside independently derived full P04 replay
and separate unseen subjects, not in place of either.
