# V03 · Memory and loop boundaries

Public source-machine fixtures, not a lowering, PE, performance measurement
or execution authority. Pin this directory by its Git tree. Use the independent
[P04 oracle](../P04/README.md) at `80fd185e927f59a52f8aacfedc00b8a29cd28c5b`
(including its sealed contracts and fault order). Decode compact transport 1
strictly. Check the original [module](loop.trame) and all sites, operands,
types and edges, then derive observations from [inputs](inputs.trc) alone
before opening [expected observations](vectors.trc). Require exact fields,
unique IDs, complete coverage and ordered agreement. Do not feed candidate
facts into either derivation.

## Invocation

One actor, sufficient frame and cell space, no services. GatherBody permits
only the indicated ordinary loads and stores, returns the remaining count
including any sentinel, restores grants and frames all other state. No
allocation inside the loop. Each row `[id src dst P Q N D E]` calls run with
source pointer at byte P, destination pointer at Q, count N and signed
decimal byte strides D then E. After i completed back edges:

* n = N − i, q = Q + i, p = P for i = 0 else P + D + (i − 1)E, in the
  original allocations. d = D initially, E thereafter; e = E throughout.
  Each back edge decreases n. No precomputation of unused addresses.
* Objects are templates `[hex markDigits alignment]` (ro = initialized,
  read-only). Use fresh disjoint live allocations 0 and 1 even for
  `equal`; `self` means just 0 with one shared byte and mark state.
  Full byte shares, generation 1, distinct aligned backing, no other grants.
  Guard bytes outside each loan remain untouched. Override p's ordinal in
  `foreign` and q's in `lost` to 2. Invalid accesses and operands are
  private diagnostic injections, never valid host requests.
* Expand tails to tail0 … tail33. For N > 0 use P = Q = 0, D = E = 2,
  allocation 0 exactly N initialized pairs of bytes (i,128+i) for
  0 ≤ i < N, alignment 2. Allocation 1 is N unmarked cc bytes, alignment 1.
  For zero use the N = 1 buffers with both pointers one past and count 0.
  This covers every residue for 2, 4, 8 and 16 lanes, including two full
  groups and the next element. No vector padding is granted.

## Compare the entire prefix

Rows are `[id guard t code terminal result reads writes]`. Terminal names
the failing site or the completed return. Result is one u8 in hex or null
(no result). Reads and writes concatenate **completed** little-endian bytes
in order. Tail expectations: guard ok (zero for tail0), t = 13N + 3, code
0, done, result 00, reads the first 2N source bytes, writes 1 through N.

Expand `cycle` in run, 13 sites per back edge. At zero remaining use
`more test done` instead (false test). Otherwise test is true and leave
is false except on feff, where leave is true and done immediately follows.
Use the first t sites only. Include P04 kinds, ticks, transfers and values
from the module. In cycle i, read at 13i+3 takes two bytes at p; write
at 13i+9 replaces one byte at q and sets just that mark. Apply in order
to obtain every intermediate and final state. E.g. edge writes offset 3,
changing the next read from 3040 to 3011 without changing its low byte;
touch starts at 4 and must not. In fill the first write closes the only
hole; miss leaves byte 3 unreadable. Even the last advance can fault
**after** a store. Neither wrap of the u16 increment nor truncation to its
low byte licenses wrapping pointer arithmetic.

For each of 67 invocations run both trace modes at every B = 0 … t+1 and
100000000000 (16,526 comparisons). At B < t or B = t with code nonzero,
expect limit 2, B events committed logically, no attempt, result or fuel
left. Retain the next site. Otherwise expect the row, fuel B − t. No event
or debit for failure. E.g. max/22 stops before advance; max/23 faults 6
there with one left. Both keep destination 1131cc marked 110 privately.
Require P04 trace correspondence, not an invented stream in off mode.

## Guard and identity controls

For a reproducible dispatch test use this conservative predicate, **not**
guest fault priority or a mandated implementation. Record the first miss:

1. zero if N = 0; identity if either ordinal is absent; stride unless
   D = E = 2.
2. range unless [P,P+2N) and [Q,Q+N) fit their respective objects using
   mathematical ends; align unless the source grant and P allow u16;
   rights unless readable and destination writable; marks unless every
   source byte in range is initialized.
3. overlap if the two ranges intersect in the same live allocation.
   Otherwise ok, changed to budget if B < 13N + 3.

For each miss compare fallback from untouched entry against direct scalar
execution; for ok require both routes agree. No added ticks or effects.
A conservative miss is not a guest fault: early succeeds despite range,
and turn changes direction on the second advance. Require independent
access evidence as well as event equality; an unreported speculative
overread can leave all logical results unchanged. Reject ungranted
footprints even if mapped. Missing access evidence cannot clear timing.

`loans` rows are separate **pre-entry** tests [base change decision].
Start with backing addresses 4096 and 8192; generation 0 previously
retired at the same addresses. No retained leases. Apply one change:

* reuse takes the current descriptors as is. stalePointer uses generation
  0 for p; staleGrant uses its retired read permission instead of the live
  one. expired ends the current loan before entry. Check before reducing
  identities to ordinal/offset; never synthesize a guest fault for refusal.
* adjacent starts allocation 1 at 4100; collide at 4099 (one byte shared).
  duplicate gives fill a second descriptor over the same backing for q
  instead of deriving the alias. Reject overlapping host loans.
* sharedRead or sharedWrite leaves half of each source or destination byte
  share respectively with a passive holder. Read requires positive shares,
  store requires one. Accepted cases keep the base observations with the
  corresponding grants restored. Rejected cases have no execution.

## Negative replay

Each `reject` row changes one field of a traced observation at [id B].
Require rejection before timing. Use the selected guard label including
budget. Replace a terminal field, result or attempted site (absent on limit),
allow publication of faulted state, omit a tick, replace [tick kind],
[tick generation], a complete [tick kind object offset width hex] memory
event, or one final [object offset value] byte or mark. `extra` adds an
unreported physical read [object offset width] at entry with **no** trace
change. Test those against the grant, not just the event list. Reject all
35 changes separately, including fallback-only differences and silent
overreads. These are oracle controls, not evidence about a native candidate.
