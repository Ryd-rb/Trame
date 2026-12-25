# P117: independently instantiated conversion event obligations

Frozen author slice: ordinary !s2 library, CLI and controls. No derivations,
new trusted rules, compiler edits or P103 edits. No build/test has been run by
the author. All packages and use links remain OPEN. This conversions-only
slice is disjoint from P103 arithmetic/comparison/SELECT. It does not claim
closure of P59 family0 or the other 4087 residual computation rows.

## Exact public goal inventory

Independently recover every original cast29/bits30, including cold sites, from
all manifest-selected original parts and complete separately supplied CODE.
Reuse P46 cv_walk, cv_supported and cv_sequent; no new interpreter or decoder.
Class order and identities are exactly P46 conversion-<k> in first-source-
encounter order, with the original full shape (including literal/local links).
Every supported class produces exactly these roots in this order:

```text
residual.conversion-<k>.success
residual.conversion-<k>.fault
```

Each goals-<k>.trc is one bare !1 [[id [D H B]] [id [D H B]]] shard, paired
with problem-<k>.trc. No class-count or numerical success claim is made before
owner generation. The original source, not a prior count, determines C classes
and exactly 2*C roots. Missing/extra/reordered/stale peer classes fail closed.

Let the input's source type t have width u and result type r width w. D lists
exactly eleven sorts, oldest first:

```text
[[Word u] [Word u] [Map Nat [Word w]] [Map Nat [Word w]]
 Nat Nat [Map Nat Nat] Nat Int Nat Nat]
```

Names and newest indices are X=10,Y=9,Fs=8,Ft=7,index=6,destination=5,
SiteMap=4,clock=3,faultSentinel=2,sourceSite=1,targetSite=0. Signed and unsigned
values have the same Word carrier; signed interpretation remains explicit.

Write eq for kernel equality, not mathematical le-pair equality. For CAST:
M(X)=sint(X) for signed input t, otherwise uint(X). Ds is
and(le(z(min(r)),M(X)),le(M(X),z(max(r)))); Dt uses Y independently. Bounds are
exact destination signed/unsigned bounds, including 128-bit values. Vs is
wrap(w,M(X)); Vt uses Y. For BITS: M=uint even for signed t, Ds=Dt=+, and
Vs=wrap(w,uint(X)), Vt=wrap(w,uint(Y)). BITS requires equal input/result widths.
Unsupported Bool/pointer/handle or other signature shapes remain explicit open.
There is no signed-range, overflow or Word-to-Int premise silently added.

H order is exactly P46 H lifted by five, then two new hypotheses:

```text
0: eq(X,Y)
   for a literal: eq(X,exact-original-Word), eq(Y,exact-decoded-Word)
   eq(Fs,Ft)
   eq(read(SiteMap,sourceSite),targetSite)
   SUCCESS: Ds
   FAULT: imp(Ds,-)
```

P46 itself decides whether literal constraints occur. Neither its B nor any
P103 H2/H3/H4 appears in these hypotheses. There is no named lemma assumption,
poststate equality assumption, safety premise or excluded-middle premise.
Original H order/guards are preserved verbatim modulo the explicit index lift.
Both branches are mandatory. BITS FAULT has literal imp(+,-), so it is explicitly
infeasible, not successful fault coverage. A static feasibility annotation also
marks CAST literal success/fault impossibility by exact signed magnitude and
destination range, and range-total local casts (including identity) as fault-
infeasible. Other local casts remain feasibility-open. These are unproved
metadata distinctions, not goal discharge or reachability evidence; ALL exact
branches and original H remain mandatory, including impossible branches.

Define Us=put(Fs,destination,Vs), Ut=put(Ft,destination,Vt),
Ps=ite(Ds,Us,Fs), Pt=ite(Dt,Ut,Ft). Independently compute each event:

```text
Es=tuple(n(sourceOpcode),sourceSite,ite(Ds,uint(Vs),faultSentinel),
         imp(Ds,-),-,succ(clock))
Et=tuple(n(sourceOpcode),targetSite,ite(Dt,uint(Vt),faultSentinel),
         imp(Dt,-),-,succ(clock))
```

Both actual opcodes are independently decoded and must match the reconstructed
whole stream; the scope row retains both opcodes. The result payload is the
exact unsigned result bit pattern, not the signed mathematical input. Sentinel
is an explicit common arbitrary Int; undefined operands gain no execution right.
Event is P59's exact [Tuple Nat Nat Int Bool Bool Nat]. Clock advances once,
fault is not halt, and fault retains the old typed frame.

Match is P59 si_event_relation: six equality clauses for event fields 0..5,
with ONLY source field1 mapped by read(SiteMap,get(Es,1)); other fields compare
directly. Balanced conjunction recursively splits floor(count/2).
B is the identical P103 constructor conclusion after the following substitution,
not a copy of P103's universally parameterized proof roots:

```text
P103 newest slot -> replacement
13 Ds     12 Dt     11 Vs      10 Vt
 9 Fs=v8   8 Ft=v7   7 destination=v5
 6 n(actual-source-opcode)     5 sourceSite=v1  4 targetSite=v0
 3 SiteMap=v4  2 clock=v3      1 faultSentinel=v2  0 index=v6

SUCCESS clauses, balanced in order:
Match(Es,Et)
eq(Ps,Pt)
eq(read(Ps,destination),Vs)
eq(read(Pt,destination),Vt)

FAULT clauses, balanced in order:
Match(Es,Et)
eq(Ps,Pt)
eq(Ps,Fs)
eq(Pt,Ft)
eq(read(Ps,index),read(Fs,index))
eq(read(Pt,index),read(Ft,index))
```

Thus the genuinely new obligations eliminate P103's abstract definedness,
value-consistency and conditional-put premises using actual conversion operand
correlations, literal constraints and typed result semantics. They are useful
local instantiations, not another assumed local-step theorem. A proof author
may independently derive P46 components then P103 lifting, or prove these roots
directly; no supplied peer proof/verdict/derivation is read or credited here.
The small syntactic adapter rejects binders and out-of-range kernel indices;
it is explicitly restricted to these first-order public contracts.

## Actual use links and exact peer protocol

FAMILY_PARENT/conversion must be the existing selected P46 bundle. Only that
family is loaded via read-only P71 cj_load/cj_problem, not all seven peers or
a regenerated P71 package. Check complete original bytes, partition, compiler
manifest and supplied CODE against that peer. Validate its closed flat roles,
unique physical identities, role order, external actual lengths/SHA256, roles
and every member; retain a pin receipt for every consumed file. Regenerate
ONLY the conversion census/shapes and selected conversion statement arrays
using the independent public P46 library, and compare exact original bytes.
Check every peer problem's ordered nine common roles plus exact goals last.
No peer derivation or verdict is consumed, and no existing peer internals are
rewritten. Peer source/dependency provenance and proof admission remain OPEN;
retain the original selected peer files alongside these compact receipts.

applications.trc rows are [conversion-class exact-P46-sequent
[[P103-newest-index replacement] ...] [success-root fault-root]
branch-feasibility-label]. Substitutions are explicit in increasing index order
0..13. schema.trc binds context lifting, P46 component paths and P59 Match path.

scope.trc has EVERY original typed instruction in source order, including cold
and complementary operations. Each row has sixteen fields:

```text
[ordinal module function block instruction original-name source-begin source-end
 opcode first-word destination status class success-root fault-root target-opcode]
```

Supported conversion status is conversion-instantiation-open. Exact class/root
links are recovered from the original shape and the actual decoded opcode.
sourceSite is ordinal (field0), targetSite is first-word (field9), as in P103's
P59 mapping convention. The actual SiteMap obligation and contextual application
are NOT discharged by recording those numbers. conversion-sites.trc additionally
retains precise original part/function boundaries, instruction/result/operand
spans, qualifiers, literal/local references and separately decoded target types
and values. Nonconversions have complement-explicit-open and four null links;
unsupported conversions have unsupported-conversion-open. OFF27 stays explicitly
complementary, not silently counted as conversion or P103 support. Shifts,
logic, division, pointer EQ/SELECT and all control/call/memory/codec obligations
receive no new proof credit. No reachability or cold-site waiver is used.

## Package, bindings and owner commands

Local tools.trc selects read-only Recovery, P33, P46, P59, P71 base/goals and P103
algorithmic helpers; no other proof component internals, generated artifacts or
proof producers. Library re_bundle(c,frozen,CODE,DEPS,tool,FAMILY_PARENT) returns
role/path/bytes rows. re_package is its no-I/O packaging stage, exposed for
synthetic controls only; CLI always checks frozen sources and exact peers first.

Build in isolated scratch using the copied local manifest as scratch
bootstrap/host/tools.trc; original bootstrap/host/tools.trc stays unchanged.
Paths are quoted and program/group identifiers use underscores.

```text
start build residual_events NEW.exe
start check residual_events NEW.exe RESIDUAL_EVENTS_INPUT_PIN
start build residual_events_cases NEW_cases.exe
start check residual_events_cases NEW_cases.exe RESIDUAL_EVENTS_CASES_INPUT_PIN
```

The check pins are distinct program+manifest input-packet pins independently
established by the owner, not executable hashes or another program's pin.
Admit exact products before execution. Run from the original source root:

```text
residual_events dependencies NEW_DEPS.trc
residual_events generate compiler.trc CODE NEW_DEPS.trc FAMILY_PARENT NEW_DIR
residual_events compare compiler.trc CODE NEW_DEPS.trc FAMILY_PARENT DIR
residual_events_cases
```

CODE is separately supplied COMPLETE raw TCODE01, not a fragment/native image.
r_read_frozen reads actual original files, verifies each manifest SHA256 and
positive part length, and retains bytes/partition. compiler.trc SHA256 must be
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
cv_walk first compares every CODE byte to the independently reconstructed full
stream, then decodes all signatures/blocks/operands/destinations/terminals/cold
instructions and exact EOF. No reconstruction substitutes for the supplied CODE.

Dependencies re-read/hash the actual local manifest, every selected source in
all groups, this guide and public P33/P46/P59/P71/P103 guides, UM-S, kernel and
compact specifications. Generate/compare regenerate that exact descriptor from
actual files and require byte equality with DEPS. The local trame.residual-event-sources/1 descriptor records each consumed file
as [path [actual-byte-count actual-SHA256]]; its full original bytes are also
byte-count and SHA256 bound in each problem. Actual generator executable is separately
captured. OS, host, startup compiler and kernel provenance remain trust gates.

Thirteen common roles, in exact order:
originals,partition,compiler-manifest,dependencies,generator,code,conversion-sites,
peer-pins,peer-statements,applications,schema,scope,roles.
Then goals-0,problem-0,...,goals-(C-1),problem-(C-1). manifest.trc pins every
preceding artifact's actual byte count/SHA256 and has status open. roles.trc
maps all preceding artifact IDs to flat paths (including its own and every
problem/goals pair); manifest itself is externally selected, not self-pinned.
Problem arrays bind the thirteen common roles followed by literal role goals,
never a filename, problem, manifest, proof or verdict. Actual class-specific
files stay outside Git. New compact records are canonical minimal quoting,
sorted record keys, one-space separators and no final LF. Inputs retain bytes.

generate requires an absent directory. compare regenerates from original
inputs/peer/CODE/DEPS/tool and checks every output byte and closed file count.
It is replay of one generator, not independent checking or release authority.
Limits fail closed: 4MiB compact inputs/goals/applications/schema/dependencies,
64MiB sites/scope/member bytes, 4MiB peer receipts, 32MiB executable, 8000
classes, 16384 package/peer entries, original parser depth128. Two small roots
per class and one immutable common problem prefix avoid repeated peer replay
and a giant combined heap; owner must measure actual execution memory/time.

## Controls and unresolved gates

Supplied but UNRUN controls cover signed/unsigned narrowing, concrete payload
wrap, both independently computed event flags/payloads, exact clock/site slots,
local/literal/128-bit/cold retention, BITS total and infeasible fault, exact H
order with no P103 assumptions, all paired shard root IDs, canonical arrays,
common role order/count/hash/path binding and goals-last, OFF27 complementary
retention, changed/malformed/empty peer statements, altered CODE, unsupported
binders, variable-lift overflow and mismatched source/target opcodes. Synthetic packaging uses labelled synthetic
pins and never admits an actual peer. Owner end-to-end refusals should mutate
copied peer sites/shapes/goals/problem/role paths, refresh only their external
pins and require rejection; also remove/duplicate/reorder shards, change a
cold target word or literal, and mutate/omit/add an output member for compare.
Never alter the original subjects or a verified bundle in place.

OPEN: every emitted proof; branch feasibility; P46 peer proofs; lifting and
substitution/application in exact per-use contexts; real source/target
interpretation; SiteMap establishment and event-position/paired-prestate
mapping; typed-bank encoding into actual frames; machine faults, first-fault
execution, progress, caller initialization and pointer/alias/codec rights;
Word/Int correspondence and native lowering; local-to-arbitrary R, TS/TT,
whole-H5/family0/global closure and release. A valid mathematical event bridge
is not an execution or compiler-correctness certificate. No prior count or
peer checker outcome closes any of these gates.
