# P04 · Independent observation oracle v1

Public **source-machine** tests for the closed scalar Windows x64 development
target. Not PE entry points, checker output, live trials or performance data.
Use [UM-S §§1–4](../../../design/spec/03-systems.md), [site and type rules](../../../design/spec/13-systems-format.md)
with [compact transport](../../../progress/0001-compact.md), [refinement §4](../../../design/spec/15-lowering.md)
and [Win64 v1](../../../progress/provisional/self-host/compiler-01/work/TARGET.md)
(Closed program through File operations). Pin these at the revision in
`seal.trc`. Derive expectations before looking at a submission. Do not use a
producer map, code, trace, verdict or another generation to supply missing facts.

## Compare one fresh invocation

1. Bind exact original bytes, partitions, contract bindings, entry, ordered
   typed arguments, grants, schedule, environment, adapter and limits. Check
   all definitions, edges and cold sites. Reject malformed or mistyped input
   before executing; no invented guest trace. Identify a site by original
   module identity, function and site, retaining byte span, declaration,
   block and instruction ordinals. Check expansion, linkage and origin maps
   independently. For structured CPU input charge the specified expanded
   primitives and terms, not surface statements. No implicit services.
2. Start at tick 0. Check remaining fuel **before** attempting each site,
   then applicable frame/cell capacity, then operation guards. First failure
   ends execution. On completion alone debit one, increment time and record
   the event. Calls commit on entry even if the callee fails; returns each
   cost one, resumption zero. Snapshot all arguments before simultaneous
   rebinding. Retain the selected edge even for equal destinations. No tick
   for entry bookkeeping, guards, copies, spills, tracing or failed sites.
   Zero remaining after a root return is success. No synthetic return on
   failure, no lookahead that changes the prefix.
3. Compare every completed event in order: tick, actor, original site and
   kind (0 ordinary including call/return, 1 true, 2 false, 3 load, 4 store).
   Also compare branch destination and transfer values, call arguments,
   results, and for memory the live allocation/generation, byte offset,
   width, direction and exact little-endian bytes. Reconstruct facts absent
   on the wire from the original semantics and independently bound target
   state. Do not drop repeated reads, overwritten stores or same-value
   effects. No wider ungranted access. Compare full final bytes and marks
   including guards, grants, typed tuple in declaration order, status,
   completed ticks, fuel left and terminal reason. A returned error status
   is an ordinary result; enforce its own effect and disposition contract.
4. Keep failure diagnosis separate from events. A source fault has an
   attempted site but no transfer, result, mark or tick of its own. A fuel
   stop has **no attempted site**; retain the next site for localization
   (the Win64 terminal word still identifies it). Preserve the exact private
   prefix for comparison, never publish faulted scratch or reuse it on
   retry. No inference of physical rollback of prior file effects. With
   tracing off require the same semantics, ticks, results, faults and
   memory, not a fabricated site stream. Require separate traced replay
   and correspondence for any untraced fast path. Fault probes demonstrate
   diagnosis, not permission to violate UM-S preconditions.

### Fault order and limits

Win64 numbers are not a priority sort. 1 image and 4 type are not substitutes
for catching bad inputs. At a valid site, 2 limit precedes 3 storage (256
frames including root, 65536 live register cells, 256 transfer cells;
guard nonempty destinations including identity transfers). Check callee
frame space before its argument window. A failed call setup does not commit.
No borrowing future credit to cross a fault or write.

* Resolve pointer identity first (5); copying a pointer creates no rights.
  Use mathematical signed displacement, require live position in [0,length]
  (6). For access, check nonwrapping end within length (8) **before**
  granted alignment and offset alignment (7), then writable descriptor for
  store (8) or every initialized byte for load (9); read-only inputs are
  initialized. Invalid loaded bool (not 0 or 1) is 12. Stores mark exactly
  the transferred bytes. Check target address and full permission separately:
  positive read shares, exclusive writes, live disjoint underlying loans,
  one common state for derived aliases. Never treat a declared effect as a
  grant or import another backend's subrange fault policy.
* Evaluate at declared width. Checked add/sub/mul or numeric cast out of
  range, zero divisor and unrepresentable quotient (even for rem) give 10.
  Divide toward zero; remainder is dividend minus quotient times divisor.
  Wrapping arithmetic reduces modulo 2^W; bits preserves equal-width bits.
  Count >= W gives 11, otherwise discard shifted-out bits; asr sign-fills,
  lsr zero-fills. No host traps, masked counts or lazy select.

## Replay [vectors.trc](vectors.trc)

First verify every byte length and SHA-256 against the separately retained
seal, e.g. `Get-FileHash -Algorithm SHA256 *.trame,vectors.trc,README.md`
in this directory. Reject missing, extra or duplicated fields/rows and
unbound versions. Use the same-stem `!s1` module for each section. Single
actor, no external transitions, fresh root frame, sufficient storage.
Contracts Run and PatchBody permit only the indicated ordinary reads and
writes within object 0 (full exclusive loan); ProbeBody reads only;
MathBody and DepthBody are pure. Pass rights to the helper once for the union, frame the
rest, restore on return. No allocation, escape or other effects. All
signatures are as declared; transitions and rows give exact postconditions.
Invalid grants/operands are deliberate diagnostic injections at the logical
boundary, not authorization to create an invalid host loan.

Check static admission separately from byte sealing. In six independent
copies replace one singleton Op array (`[off]`, `[add]`, `[div]`, `[rem]`,
`[shl]`, `[addw]`) with its bare tag. Each must fail validation before
tick zero, even with no fuel. A digest mismatch alone does not test this.

Read rows as `[id inputs... t code result]`. Code 0 denotes success;
result is a list of zero or one root tuples of exact-width little-endian
hex strings. The path gives completed function.site names through index
`t-1`; for nonzero code, index `t` fails. Start with kind 0, override
run.route from flag and memory events from `effects[id]` ordered as
`[tick kind object offset width hex]`. No other memory events. Site names
are function-local: patch.done and run.done are distinct.

* Patch inputs: object ordinal at offset 0, decimal displacement and flag.
  Only ordinal 0 exists. Initial backing, one mark digit per byte in address
  order and granted alignment are explicit. Only immutable substitutes
  initialized read-only storage (no mark array). The first store writes
  0x11223344; the second writes 0xaabb through a derived alias. After tick
  3 use state wide; from tick 4 use the row's named state. Earlier stops
  keep the input. The private state includes poison bytes for comparison
  only; poison never makes a byte readable.
* Probe inputs: backing, marks (ro = initialized read-only), alignment and
  offset in object 0. State never changes. Math inputs: one ordered list of
  decimal strings; no objects. Interpret signed integers in two's complement.
* Depth has no arguments or objects. Expand its path by repeating the list
  `repeat` times. The root occupies one frame; 255 recursive calls commit
  (kind 0, empty arguments). At fuel 255 the next call stops for limit;
  at 256 it attempts entry but fails the frame guard. Neither commits
  another call or any return. This tests failed setup separately from
  Patch, where a fault inside the helper preserves the call event.

For **each** row run both trace modes with each integer fuel B from 0
through t+1 and also 100000000000 (the actual Win64 root grant). Smaller
grants are logical cutoff tests, not a PE switch. For B<t, or B=t with a
nonzero code, expect limit 2 at tick B, no result, no attempt, and exactly
the first B events and corresponding state. Otherwise use the row unchanged.
Fuel left is B minus completed ticks. Thus odd/3 stops before narrow;
odd/4 faults there with one fuel left. Both retain just the first write.
Exact success overlap/8 includes both returns, the read sees the second
store, and no new check follows the root return.

Each `reject` row supplies **one wrong observation** for a traced replay:
`[id B field replacement]`. Replace a scalar, whole result, bytes or marks;
failed is the attempted site, publish allows faulted output. Site and kind
use [tick value]; effect replaces the memory row at its tick. Omit removes
the indicated tick; append adds a memory event. Suffix adds hex bytes after
the terminal; truncate removes that many final bytes. Require rejection
even when all other fields and the eventual value agree. These are logical
mutations, not alternative accepted traces.

## Adapter and recovery gates

Compare at the selected boundary, not by process exit alone. Console returns
low 32 bits or zero for void. File service transitions preserve requests,
arguments, replies, ordered I/O, exact counts, members and bytes including
empty outputs. Require fresh destinations, checked grants/marks, flush and
close as specified. Reset pure invocation marks, preserve immutable source
and sizes. Check status, part, length and ticks on success; distinguish
adapter misuse, guest fault (exit 5), host I/O (6), and ordinary status.
The pure stream has a little-endian qword per completion (kind high byte,
original-bound word index below), plus five qwords for memory: object,
offset, width, low, high. Require terminal kind 255 with fault code, ticks,
then all-ones, count 3 and three (type, low, high) triples with types
3, 6, 6 on success, or current word and count 0 on failure.
Check exact EOF. Record first mismatch and offset,
short read/write, truncation, suffix and transport error distinctly. The
test roots above do not use that compiler-specific three-result ABI.

Follow [recovery](../../../bootstrap/recovery/README.md#guarantees-and-limits-to-retain)
and [campaign](../../../bootstrap/verify/README.md) on any implementation
change. Freeze original input and tool closures outside candidate control.
Rebuild and independently verify complete words, sites, maps, PE, services,
imports, unwind, padding and all original bindings without executing candidate
code in the checker. Compare every event and terminal, not a checksum.
Require Controls, original-bound C0 through C3 and confirmed replays,
Programs and Install (installed self-build and replay against checked C3),
exact distinct directory inventories and all eleven members byte for byte
including manifest; revalidate originals at end. Reject stale or substituted
originals even with identical products. Preserve negative evidence; changed
inputs invalidate affected results. Missing support, evidence, resources or
independent review is unresolved. No monitor, concurrency, device, timing,
universal proof or release claim.
