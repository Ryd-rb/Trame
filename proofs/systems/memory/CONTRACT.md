# Guarded-store semantics and proof boundary

## Scope and trust

The installed independent checker decodes actual original typed source and
registered contract/caller inputs, constructs symbolic facts, and generates
all obligations before reading a derivation. Stock kernel rules are unchanged.
The trusted implementation includes the scalar interval/affine interpreter,
finite single-object resource abstraction, exact source transition model,
registered put contract semantics and independent UM-S VM. Proof checking does
not itself prove the correctness of these implementations or authenticate the
human's objective, host compiler, startup, OS or physical hardware.

No new general permission inference is smuggled into trame.derivation/1. The
precise operational facts used to generate contexts are below. Numeric facts,
transfer/conservation roots and heap/init read/update lemmas are checked by
existing eval/lin/and, refl/hyp and lookup rules. Boolean-true scalar roots
inherited from the arithmetic library are only coverage/event markers, not
proofs of total operation semantics.

## Domain and abstract interpretation

The mathematical domain is the full normative contract, independent of the
selected job's concrete i/x/initial byte contents: one distinguished live,
ordinary initialized buffer R of extent2048 and exclusive full shares, pointer
at offset0, any u64 i and u8 x, no external actors/services/events. Other state
is framed out: only the supplied pointer can originate a pointer; off/pos and
scalar operations cannot manufacture another object identity. The actual job
establishes an instance of those caller premises and stock root handoffs.

Each path tracks mathematical scalar intervals, pointer object R plus interval
offset, global entry-variable boxes and exact affine expressions in i/x.
Affine addition/subtraction and multiplication by literals preserve exact
coefficients; checked cast preserves mathematical value when representable.
Unknown nonlinear/wrapping/bitwise origins remain unknown, not guessed.
The stock scalar interval rules prove arithmetic/cast/shift safety. Pointer
off additionally requires0<=offset<=2048 (one-past may form); a u8 store requires
0<=offset<2048 and alignment1. Only u8 stores are admitted; no loads occur.

For each branch, clone the old environment, apply necessary lt/le/eq interval
refinements, and update entry-variable domains only for exact unit aliases.
Recompute other affine ranges conservatively and intersect. Transfer all edge
arguments simultaneously. Clear all comparison metadata carrying old local
indices at the fresh destination; entry affine facts have stable names and
are copied separately. Thus alias propagation never rebinds an old predicate
onto an unrelated new local. Unknown comparisons add paths; empty necessary
boxes may suppress a path but never exempt an unexecuted source branch.

Every source function/declaration/site is typed and statically screened; this
initial registered contract admits only its one function. Acyclic traversal
covers all admitted prefixes. Every terminal path must lie wholly in i<2048
or i>=2048; otherwise leave open. At every return verify exact status, completed
source ticks and store count; success also has store tick5 and exact source
origins offset=i, byte=x. Coefficients are reconstructed from actual operations,
not caller-supplied equalities. Exact coefficient roots bind those origins;
u8 representation is injective on0..255, so equal mathematical bytes give the
same Word8. No favorable concrete input can replace these universal checks.

## Heap and initialization frame

Let M be an arbitrary total logical map Int→Word8 extending the live buffer.
There is no constraint on initial initialized byte values. A legal single
store at i of x has successor put(M,i,x); no-store has successor M. This exact
heap update is installed UM-S store semantics, not an assumed candidate model.

Generate roots for arbitrary M/i/x and arbitrary distinct j:

* read(put(M,i,x),i)=x, by key reflexivity then lookup;
* under i!=j, read(put(M,i,x),j)=read(M,j), by disequality hypothesis then lookup;
* no-store read(M,j)=read(M,j), by reflexivity.

Key sort is Int, value sort Word8. Bounds0<=i,j<2048 are explicit in contexts;
the context itself is universally interpreted. No quantifier search or byte
sampling is required. The actual stored index/value are bound by the source
origin and legality goals above. Other objects/metadata cannot be affected by
any admitted operation; pointer object identity is never changed by off.

Initialization is a separate arbitrary map A:Int→Bool, with read(A,j) for an
arbitrary initially valid j as an explicit contract hypothesis. Store gives
put(A,i,true). Generate lookup roots showing true at i and unchanged read(A,j)
for i!=j; false arm directly preserves read(A,j) by hyp. This establishes that
all initially initialized bytes remain initialized. A write does not require
a data load, and restoring an unchanged byte still counts as a store.

## Caller-derived ledger and symbolic transfer

The checker parses shareIn/shareOut and their exponents from the exact selected
registered contract, and derives extent, initialized byte count, alignment,
object count, other model counts, effect mask, pointer base/identity from the
actual job. It validates regular initial-object metadata, no faults/private
flags, one full ordinary object, all2048 marks true, no other initial holders,
empty services/channels/ports/schedule/root TAKE/GIVE, allowed mask2 and fuel6.
Those actual values generate closed caller-fact/storage/initialization/share
compatibility goals; they are not four hardcoded literal identity placeholders.

Initial objects are created by stock r_s_create alive, external owner0 with a
full per-byte share. The stock root r_s_enter hands the entire initial range to
frame0 even with empty TAKE/GIVE. The selected ordinary job has no permission
policy capable of creating another holder; source screening rejects calls,
tasks, channels, atomics, disposal, allocation/free or imported operations.
Pointer copies/aliases do not copy any holding: all aliases refer to the same
single per-byte ledger, which remains owned by the one frame during the body.
Scalar/off/pos/store operations preserve liveness and the permission ledger;
store changes only the validated byte/init maps. The final root rule verifies
and restores full rights to the external owner. Disposal/lifetime metadata is
unchanged. These are explicit installed UM-S operational transitions.

For a generic byte generate three-holder symbolic transfer roots. D=[Int Int
Int] denotes E external,F frame,O all other holdings (newest O). Six inclusive
bounds give entry E=q,F=0,O=0, q the actual full shareIn at common exponent0.
Successor expressions E'=E-q,F'=F+q,O'=O must be nonnegative and equal0,q,0;
prove sum(E',F',O')=sum(E,F,O)=q via both linear directions. Return root starts
E=0,F=q,O=0 with actual shareOut, and proves E'=E+q,F'=F-q,O'=O has q,0,0 and
conserves the same total. A separate exact share/exponent compatibility root
connects incoming/outgoing units. Liveness is a symbolic live-flag preservation
root under its constructor premise a=1; source screening prohibits retirement.
The initialization-map roots above complete the state preservation obligations.
All linear transition contexts/conclusions come from these fixed reviewed
operational rules and actual validated inputs; no candidate supplies a ledger.

## Concrete independence and nonvacuity

Separately run the unchanged full independent UM-S machine on the exact
selected JOB, then checker-owned variants changing only admitted i/x. Preserve
all caller object bytes, marks, registered contract identity and policy fields.
Use i=0,1,2047,2048,2049,MAX and x=0,255. These are witnesses, not exhaustive or
universal proof. They validate the original source, not a candidate executable.

Observe every original completed site, branch outcome and full root transfer
trace. Every abstract leaf must match an actual successful trace and every
source site/both if outcomes must execute. Verify returned u16/time, exactly
one required byte write or no write, correct object/offset/width/data/store
tick, only the precise root grant restoration effect, all2048 final bytes,
all initialization marks, live ordinary object metadata/alignment and complete
external full-share recovery. Scope distinguishes target-original package
binding, selected/boundary witnesses and generated universal obligations.

Only an actual valid-caller original-VM fault (recognized memory/arithmetic
fault) or observed status/time/effect/frame violation yields REFUTED. Invalid
caller states/proof bytes are rejected, not refutations. VM resource failures,
unknown faults, missing witnesses, unsupported features and possible abstract
faults remain UNRESOLVED; fuel exhaustion alone is never a counterexample.
Fresh check independently reconstructs/replays and compares the entire scope.

Bounds: source/contract/job/artifacts each4MiB; one function,16 blocks/depth,
32 locals/block,64 terminal paths,128 branch prefixes,512 roots. Stock VM has
exact selected fuel6 per case and bounded resources; at most13 concrete cases
(selected plus12 boundaries). All jobs are joined in-process before reporting;
no cache skips input revalidation. Larger ownership/lifecycle/concurrency and
loop/induction claims need a separate future profile, not stronger labels here.
