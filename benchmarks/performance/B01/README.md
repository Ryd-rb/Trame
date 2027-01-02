# B01 · workload matrix 1

This is a distribution lock, not a timed run or a confirmation seal. Read
[matrix.trc](matrix.trc) with [P02](../P02/README.md),
[P03](../P03/README.md) and [P04](../P04/README.md). No historical request
or timing is an admissible new sample. The old driver and some request
bytes are not published; the new full-result boundary below deliberately
replaces its checksum-only boundary. Preserve the client, mode, size,
operation unit and structural distribution, not the old round counts.

Expand every row to its ID (resident) and ID + `-cold`, each against Rust
and independent LLVM. 110 workloads, 220 IDs, 440 opponent cells, 17,600
pairs before any additional control variants. Do not pool IDs. For
`full8` and `late8`, the historic suffix identifies the packed-control
lane, not a different result or a requirement to use eight-byte loads.
Keep those lanes and the scalar-named lanes separate with fresh work;
neither obliges any opponent to forgo a faster valid lowering. Freeze
controls on development evidence per P02; add distinct IDs for any
additional comparisons. No support or performance credit by construction.

## Common request and result

A request contains actual operands, in round/operation order, not a seed
or expected answer. Use little-endian u64 words except bytes for prefix
and u16 pixels/records for compute/file. Counts, dimensions, shape and
alignment must be bound to the request as well as payload; B04 supplies
the common outer transport. No in-band answers, salts used as useful
operands, implicit zero padding for loads, or producer-generated test
data in a timed client. Immutable inputs and output/scratch grants are
disjoint and sized exactly to their logical arrays; record initial marks.
Ordinary word arrays start at offset 0 mod 32, extras at the manifest
residue (file is raw bytes). Reestablish the same initialized bytes and
abstract state for all legs. Put collection backing in caller-owned
aligned memory (not timed only on one side); reset metadata and run
required clears within timing. Scratch bounds and rights must agree
between legs; controls may choose internal representations within that
budget, not omit required operations.

For a round, return semantic statuses and values in order, not just
a count or digest. Do not expose host pointers or private allocator or
tree IDs; replay the Trame representation, sites, ticks, rights, marks,
ordered effects and faults separately under P04. Resident and cold both
charge request ingestion, generation of results, delivery, reset and
cleanup under P02. Independent inspection follows the common stop.
Each round starts from the specified initial state. B04 fixes rounds per
cell and boundary before sealing, with disjoint warmup and no cache or
answer reuse within or across blocks. Counts below are per round. Reject
invalid shape, alignment, range or insufficient storage at its relevant
contract boundary; never run unchecked on malformed inputs. P04 tests
short budgets and real faults outside timing. Only x86-64-v3 on the P02
host and OS vector state is admitted; absence is unsupported, not a
silent downgrade. For valid lengths and natural alignment without a
proved vector-width access, use an equivalent checked scalar or safe
unaligned path and a bounded tail. If that path is missing or unverified,
the affected cell is unsupported. No suffix overread, read of
uninitialized bytes, or weakening of observable Trame effects or fuel.

## Legacy row semantics

In each round use fresh operand values. For collections use positive
distinct keys `b+1..b+n` for uniform `b` in 0..2^20-1, and retain the
original directional patterns. In the deque and heap the keys are the
values. Empty initial state; capacity n, except hash capacity n+1.
For the deque the initial head is n-1 (wrap); the heap is a min-heap.

| Client | Ordered work and results |
| --- | --- |
| deque | Push all in ascending order at back, then pop all at front. Return insert/pop status, resulting length and value. |
| heap | Push all in descending order; repeat peek then pop n times, both yielding the minimum before removal. Return status, resulting length and value. |
| hash_map | One clear; insert descending with value k²; for each key ascending replace value by k, then get, remove, get-miss. Return statuses, added bit and old value for put, value or zero for get/remove. |
| avl | Insert descending with value k+100; ascending by key replace by k, get, rank, select at zero-based rank, lower bound at the key. Then remove all descending. Return statuses, length changes, old/removed values and exact query results (rank counts strictly smaller keys). |

Use arrays of n u64 for deque/heap, 3(n+1) words for hash, 7n for AVL.
Hash backing can follow the existing folded multiplicative hash,
wraparound linear probing and tombstones; no promise of absence of
collisions. All starts use zero-filled backing and the specified empty
metadata. Operations are from the
[collection clients](../../../progress/provisional/self-host/compiler-01/work/cases/library)
and [library](../../../stdlib), not calibration or simulation inside
the timed workload.

* **Words** (`mix`): for input index mod 8 of 0, 1, 2 use zero, a uniform
  one-hot word, a low mask of uniform length 0..64 respectively; otherwise
  use a uniform u64. Apply the specified u64 popcount, trailing zeros
  (64 at zero), bit width (0 at zero), reverse all 64 bits, or reverse
  the eight bytes. Return each word result widened to u64. **Count**
  (`words`): uniform u64 words; one exact sum of their popcounts, n work
  units. No wrap at the admitted sizes.
* **Find**: one n-word array and q keys, q=32 for n≤512 else 4.
  Return (0,n,first index) or (1,n,n), zero based. For distinct modes
  generate n different uniform u64s. `hits` chooses indices uniformly;
  `absent` samples keys outside the set; `edges` alternates first/last
  starting with first. In `ties` each word is uniform 0..15 and the keys
  are uniform 0..31; require at least one key with multiple matches.
* **Choose**: q as for find, one distance and state array of n words
  per query. Test state==1; return (1,lowest index among minimum
  distances,min distance), or (0,0,0). Distances uniform u64 except
  `ties`, where every distance is the same uniform u64 per query.
  `empty` draws states 0/2 equally, `sparse` chooses exactly n/16
  positions without replacement, `dense` chooses every position, and
  `ties` chooses n/2 positions without replacement; unchosen are 0
  except in empty. Independent frontiers replace the old repeated query
  of the same input without changing q or its distribution class.
* **Prefix**: search from index 0 for the first byte other than 9 or 32,
  or return n at EOF. `full*` is all horizontal space; `late*` stops
  at n-3; `immediate` stops at 0. Draw horizontal bytes uniformly from
  {9,32}, the stop byte uniformly from the other 254 values, and any
  suffix uniformly from all bytes. One query per round.
* **Page**: one 68-word object with keys at word 8, other words zero
  (only this bounded search window is read, not a live-tree API).
  Sorted keys occur in adjacent pairs (last unpaired when n is odd),
  `b + 3*floor(i/2)` for the same base domain as collections. Use 128
  (key,mode) queries, uniform key from b..b+2n-1, 64 of each mode in
  shuffled order. Return the number of keys < key for mode 0, ≤ key for
  mode 1. Include the endpoint and duplicate-key tests in preflight.

The collection and read-only widths are fixed by the row. Preserve
work done on no-match and empty-frontier inputs. Even where all valid
outputs are equal (e.g. all-space or empty), bytes evaluated by the
contract must vary; changing an unread suffix, unchosen distance, seed
label or file name alone does not count.

## Extra distributions

For each extra choose one odd n uniformly from the inclusive manifest
range per confirmation seal, common across its boundaries and opponents.
Ranges are public coverage requirements, not revealed confirmation sizes.
Do not tune on any member of those ranges for that client; use disjoint
size proxies with the same tail/alignment classes. In particular no
overlap with legacy sizes for that client. Fix n before exposure both to
runners and to any output analysis. The last manifest field is the byte
offset mod 32 of each payload array base, excluding file data on disk.
Physical padding is inaccessible. The preceding common result rules
apply; add element/address bounds for every tail and stride.

* **x-deque**: capacity n, empty head n-1. Push floor(n/2) values. For n
  steps, pop then push one. Drain the initial occupancy. Push values are
  uniform u64. Total 2floor(n/2)+2n operations, no underflow.
* **x-heap**: capacity n, push n priorities uniform 0..255; then n times
  peek, pop, push a fresh priority; drain n by pop. Total 5n, ties return
  their u64 priority (no hidden secondary payload).
* **x-hash / x-avl**: capacity n+1 (hash) or n (AVL); start empty, clear
  once for hash. Choose m=floor(3n/4) distinct keys uniformly from u64
  and insert in draw order with uniform u64 values. Keep a live set and
  fix the first ceil(m/4) keys as hot. For n epochs, get one hot key
  uniformly, replace its value (fresh u64), query a fresh absent key
  (get for hash, rank then lower bound for AVL), remove one uniformly
  chosen non-hot live key, insert a never-used key with fresh value.
  Sizes stay m at epoch boundaries. Return missing/status and zero
  payload where applicable. Counts m+5n+1 (hash) and m+6n (AVL).
* **x-count**: n words drawn by the scalar-word mix; one sum of
  popcounts, n work units. Odd length forces a tail.
* **x-find**: n uniform words in 0..1023, shuffle four queries: first
  element, last element, uniformly drawn repeated key (condition on
  existence), and a uniform absent key in 1024..2047. Four work units.
* **x-choose**: four distinct queries, shuffling one frontier from each
  of empty/sparse/dense/ties. As above, except round chosen counts
  down for sparse/ties. Four work units.
* **x-prefix**: four n-byte inputs in shuffled order: immediate, short
  indent (uniform stop 1..15), tail (uniform stop n-15..n-1) and full.
  Byte draws as above. Four work units.
* **x-page**: page semantics as above for held-out size n; 128 queries
  with duplicate separator values and natural word but not SIMD alignment.
* **file**: one end-to-end file client per round. Take one immutable input
  file of n u16 values (independent uniform draws). Open, read exactly
  through EOF, validate an even length ≤2·65567 and close input; create
  a fresh output and write every square as a little-endian u32 in input
  order, flush and close. Count n records and validate the entire 4n-byte
  destination and completion status. Empty is valid; odd and overlong
  return invalid before creating output. Host I/O failure is not invalid
  input or guest fault: do not report success, close opened handles and
  disclose any incomplete output. No partial result counts as delivered.
  Preflight short transfers, failed flush and existing destination; retries
  for partial successful transfers must finish and are charged. Fixture
  production/after-stop inspection are external; measured open/read,
  validation, conversion, create/write/flush/close and cleanup may not be
  excluded on warm runs.
* **compute**: 17 rows of n unsigned 16-bit pixels, row-major, no row
  padding; each input pixel uniform u16. Write a separate u16 image of
  the same shape. For each pixel let N,S,E,W be the immediate neighbours
  (replicate the nearest boundary pixel at an edge), C the center.
  Output floor((4C+N+S+E+W+4)/8), using u32 intermediates. Each of the
  17n pixels is one work unit. Validate every pixel including corners
  and tail; immutable input, no scratch halo read beyond the grant.

## Independent custody and checks

Use a different qualified custodian with access control outside the
checkout; this task neither takes custody nor creates a private seal.
Public [vectors](vectors.trc) are synthetic controls only, never
confirmation data. If actual custody or oracle independence cannot
be established, no confirmation or parity claim. The generator,
oracle, measuring process, and tuning role are separately identified.
The oracle author gets contracts and public vectors, not producer code
or verdicts. The custodian executes an audited generator and obtains
expected complete observations from the independent oracle *before*
any timed output is seen. Verify against original requests and output
bytes independently, not against another timed implementation alone.

Before drawing the sealed schedule freeze the exact generator, oracle,
schemas, candidate, controls, block sizes, proxies, calibration and
acceptance rules. Give each pair (seal, ID, opponent, ordinal) its own
fresh 256-bit seed from an OS CSPRNG, with private, separate seed
streams for sizes, schedule, warmup and timing inputs. Use deterministic
pinned expansion and unbiased bounded draws (rejection sampling); log
all generation settings and conditional rejections privately. Do not
derive confirmation from any published or tuning seed. Register exactly
40 pairs per cell/opponent, shuffle 20 per run order, randomize cell
order, and prebind the realized schedule. Give both legs the same
request bytes but independent deliveries and resets. A late rerun is a
new seal with new draws, never a substitution.

F01 binds the public matrix/protocol and through the custodian a
length-delimited, salted commitment (SHA-256, secret independent 256-bit
nonce) to the exact private bundle: scope, roles and ACL/transfer
evidence, generator and oracle artifacts, sizes, layout, schedules,
rounds, reset, seeds/inputs, expectations, and replay receipts. Bind and
compare exact original bytes; public digests are commitments, not
evidence of semantic correctness. Retain raw seeds, payloads, nonce,
full outputs, private expected records and attempt history under custody.
Tuning receives only public shape and admissible development data;
runner gets only the current request and immutable controls, not seeds,
expected values or future work. Do not publish raw rejected fixtures
or performance feedback that would reveal them. On a leak, invalidate
the entire affected seal, retain failure and consume its error budget.

Before measurement, reject missing/aliased IDs, moved sizes, altered
modes/counts, unbound fields, missing tails/alignment or a dropped
cold/opponent class. In private compare against the cumulative tuning,
warmup, confirmation and invalid-seal ledgers. Reject seed reuse
(including across opponents), identical useful round operands inside a
block, or duplicate useful blocks across pairs, not just duplicate
serialized packets. The useful projection is the ordered operands the
contract evaluates (omit metadata, padding, prefix suffixes, distances
where state!=1 and the unread find suffix for each query). Preserve
different values even when a fixed predicate has equal outcomes.
Duplicate operands within a query (e.g. ties) are not repeated rounds.
Check request domain, shape/marks, operation counts and reset on each
leg. Match full outcomes and exact file bytes to independently bound
expectations, including failures, status and ordered effects. Reject
fabricated output even when count, digest or exit agrees. Reconcile
every scheduled pair once; reject repeated sides, absent work, unexpected
effects, or unconsumed results. Retain attempts rather than trimming.

### Replaying the public controls

Project the matrix's legacy rows from P03's `id,client,mode,n,ops_per_round`
in inventory order. Independently enumerate the extra coverage requirements
in this document and cross-check each extra and its alignment/range. Expand
all boundaries and opponents before running the coverage mutations. In
the fixture records numbers and byte strings are literal; toy sizes are
semantic checks, not registered cells. Evaluate oracle examples from the
contract. For receipts, accept `original` and `fresh` together; replace
`fresh` with each of the four other receipts, one at a time. Compare
prefix operands through the first non-horizontal byte inclusive, and
give only the original/fresh pair to the synthetic confirmation role.
The fabricated image has the same pixel sum as the genuine image; the
truncated file has the same claimed record count. Both must fail exact
comparison. These are policy/semantic controls, not evidence that private
ACLs, a generator, a candidate, or any native replay have passed.
