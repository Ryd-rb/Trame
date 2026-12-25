# P72 stack-state proof-author interface (authoring; unbuilt/untested)

P27/P57 remain frozen. No constructor/checker internals are read. Only P59's
public INTERFACE.md is used, and it is bound as an actual input. No derivations,
new trusted rules, native-stack claim, callee-success fact or release authority.

## Model to coordinate before proof authoring

A frame is `[Tuple Int Int Int Int Bank Int]`: caller function, resume word,
result destination, result count, OWN caller bank, caller block. Value is
`[Tuple Nat [Word 128] [Word 64] Bool]`: opaque logical allocation identity,
scalar bits, offset, Boolean. Bank is `[Map Int Value]`; Stack is `[Map Int Frame]`.
This retains pointer identities/offsets and scalar/alias correlations as opaque
full values, not an address encoding. P27/P57 typed-value embedding remains OPEN.

Depth d counts suspended callers: d=0 is an outermost RUNNING frame, actual
interpreter depth is d+1; d=-1 is halted/no active frame. A pop changes the active
extent, NOT the total map. Consumed raw slots remain stale/inactive, never erased.
The independently bound recovery profile permits frame limit <=256, register
limit <=65536, transfer limit <=256. These are abstract profile parameters, NOT
assertions about native hardware or the producer's execution. Fuel/progress and
actual profile instantiation are separate gates, never inferred from these bounds.

The uniform D (oldest first) is fixed; Frame/Bank/Stack abbreviations expand
acyclically before kernel entry:

```
0 S:Stack,1 T:Stack,2 B:Bank,3 C:Bank,4 R:Bank,5 Q:Bank,
6 d:Int,7 j:Int,8 x:Int,9 fs:Int,10 ft:Int,11 ps:Int,12 pt:Int,
13 ds:Int,14 dt:Int,15 k:Int,16 cs:Int,17 ct:Int,18 L:Int,
19 live:Int,20 argc:Int,21 reglim:Int,22 transferlim:Int,
23 bs:Int,24 bt:Int,25 Gs:Frame,26 Gt:Frame,
27 Ws:[Map Nat Bank],28 Wt:[Map Nat Bank],29 N:Nat,
30 preS:Int,31 preT:Int,32 entryS:Int,33 entryT:Int,
34 calleeS:Int,35 calleeT:Int,36 others:Int,37 Os:Bank,38 Ot:Bank,
39 callWordS:Int,40 callWordT:Int
```

F_s=tuple(fs,ps,ds,k,B,bs), F_t analogously. Save_s=put(S,d,F_s).
Lookup/project this computed saved state; **do not introduce a restored-equal
hypothesis**. Pair metadata equalities are checked by actual summary binding;
initial banks/stacks are otherwise arbitrary. Prefix preservation is proved per
side and transports any pre-existing equality as an implication, not by assuming
whole maps equal. Gs/Gt are arbitrary private callee/saved-parent frame values.
Outcome cs=ct is an explicit OPEN callee-step relation; neither cs=0 nor success
is silently assumed. Success/failure clauses use the actual integer zero/nonzero
guard, not an unrestricted Boolean split. Failure retains the saved continuation
and does NOT fabricate unwinding or caller restoration. Result relations are
conditional on success and the ordered result-index range.

Goal families and exact emitted sequents will be listed in relation.trc. They
cover save/project/restore, arbitrary lower frame preservation and inactive slot
fate, two nested LIFO saves/restores, one ordered result-bank update plus alias
and non-target preservation, guarded call-entry/refusal, conditional callee
success/failure propagation, outer-vs-nested return and terminal stutter, and
Nat-indexed ordered-result history. History premises specify ONLY the initial
bank and per-index put recurrence, never the final copied bank or invariant.
Zero-result history is real N=0, not a dropped obligation. No metadata binding
alone proves P59's history-instantiation or transition-family join; those remain
OPEN. P59 distinguishes opcode3 nested returns from whole-run halt; so do we.

Only actual complete separately selected CODE and original frozen compiler.trc
are admitted. Every original site is matched; summaries include every CALL and
RETURN including cold, void and no-arg sites. Resume is the NEXT decoded
instruction boundary, not callWord+1. Source and target fields are decoded and
checked separately. Summary rows reference shared families, never thousands of
identical problems or a second typed-value catalog. Full originals, exact part
boundaries, target bytes, all used code, profile and P59 interface are bound.

## Exact common H and B construction

There are 27 common hypotheses, in this order (all arithmetic is mathematical
Int, comparisons on Nat use toZ). Equalities: fs=ft, ps=pt, ds=dt, cs=ct,
bs=bt, preS=preT, entryS=entryT, calleeS=calleeT, callWordS=callWordT.
Then -1<=d; 0<=preS; imp(0<=d,d+1<=L). Then nonnegativity in order for
ds,k,cs,L,live,argc,reglim,transferlim; then k<=256,L<=256,reglim<=65536,
transferlim<=256,live<=reglim,0<=others,others<=reglim. These are explicit
well-formed logical-profile/initial-relation gates, NOT a proven actual-state
invariant. Metadata equality premises are discharged by the independent static
summary; live counters and embedding still require P59 instantiation.

Each family 0..7 additionally appends Running=(0<=d AND preS=0), then d+1<=L.
Guard G=Running AND d+1<L AND argc<=transferlim AND argc<=reglim-live.
The resource result is code3 only for these bound failures; other faults and
fuel refusal are outside this microstep and remain explicit gates.

State(z,F,M,e,h,O) is the six-tuple: suspended depth, active continuation,
raw frame map, fault code, normal-halt flag, outer output bank. Let F_call use
callWord instead of resumeWord; F_resume uses ps/pt. Define per side:

```
Before = State(d,F_call,M,pre,d=-1,O)
EnterFrame = tuple(callee,entry,dst,k,get(Gprivate,4),0)
Enter = State(d+1,EnterFrame,Save,0,false,O)
Refuse = State(d,F_call,M,3,false,O)
Call = ite(G,Enter,Refuse)
Finish = ite(calleeStatus=0,
             State(d,F_resume,Save,0,false,O),
             State(d+1,Gprivate,Save,calleeStatus,false,O))
ReturnMeta = State(d-1,ite(d=0,F_call,read(M,d-1)),M,0,d=0,
                   ite(d=0,Results,O))
```

Finish is the continuation-restoration stage BEFORE result-bank commit, not a
claim that the pre-call bank is the final returned bank. Ordered write/history
roots supply the bank commit. After n copied results its active prefix count is
dst+toZ(n), at N it is dst+k. That is a logical composition coordinate; actual
counter/state encoding still needs the bound profile bridge. These algebraic
microsteps introduce no extra observable trace events or implied termination.

B is the balanced conjunction of these ordered component clauses:

0. Append G to H. For each side project all six fields of read(Save,d) and
   compare to F_resume; compare its saved-bank lookup at arbitrary x to own
   original-bank lookup. Finally compare source/target saved resume projections.
1. Append G. For each side, x in [0,d) implies saved-map[x]=original-map[x];
   raw saved-map[d]=F_resume even when that slot is outside the popped extent.
   If lower original frame values agree, their saved-map values agree. No clear.
2. Append d+2<L. Write Gprivate at d+1 above Save. Read d=F_resume, read d+1=
   Gprivate, and read d's saved bank=own original bank, both sides. These two
   abstract saves require actual second-call payload/budget instantiation, not
   a claim that every possible nested call is legal from this depth check alone.
3. Append 0<=j<k, cs=0, k<=transferlim, k<=reglim-others, R[j]=Q[j] and ds<=others. The written index is proved
   below reglim.
   Write put(B,dst+j,Results[j]) on each side. Readback equals own Results[j]
   including all four Value projections. x!=dst+j preserves own B[x]. An alias
   Results[j]=Results[x] remains equal at the written slot. Finally paired
   written slots agree. No equality of whole resulting banks is assumed.
4. Append not G. The guarded write leaves each original raw map unchanged;
   Call's fault code is3, depth stays d, active current word stays callWord.
5. Append G. Prove live+argc<=reglim and actual new depth d+2<=L. Call
   has suspended depth d+1 and the actual callee/entry word.
6. Append G, NOT success. cs=0 implies Finish's caller-bank snapshot is own B;
   cs!=0 implies no pop (depth d+1) and propagation of that side's exact code.
   The saved continuation still holds own B in either branch. Fault codes agree
   using explicit cs=ct. No normal-return result or frame restoration on failure.
7. Append cs=0, k<=transferlim, k<=reglim-others and the conditional result
   payload equality for j in [0,k). d=0 implies suspended depth -1, normal halt,
   own outer Results output and paired output at valid j. d>0 implies restoring
   read(M,d-1), no normal halt, and its own saved bank. Any paired pre-pop frame
   field equality is transported to the restored fields (as an implication).
8. No Running hypothesis. Append (d=-1 OR preS!=0), a typed terminal guard.
   ite(Running,Call,Before)=Before on each side, including output preservation.
   No fresh arbitrary Bool split is assumed.
9. No Running hypothesis. Append toZ(N)=k, cs=0, k<=transferlim and
   k<=reglim-others and ds<=others; per side append W[0]=B and
   all Nat n (toZ(n)<toZ(N) -> W[succ(n)] =
       put(W[n],dst+toZ(n),Results[toZ(n)])).
   Append j in [0,k) -> R[j]=Q[j]. B is all Nat n, n<=N implying:
   valid j<n reads the exact own result; indices outside [dst,dst+toZ(n))
   retain own B[x]; aliases among result indices j,x<n remain aliases; paired
   valid result slots agree; source/target prefix extents agree and at n=N equal
   dst+k. The two step laws define this ordered-copy relation, not the desired
   final-bank equality or the induction invariant. N=0 retains its real base.

All notation is expanded into installed terms; no named recursive definition,
new trusted rule or supplied derivation appears. The goals files are the exact
D/H/B authority. If installed proof search cannot discharge a family, it stays
unresolved; its statement must not be weakened.

`relation.trc` also contains the actual Bool term `stack_relation` and its D.
It is all Int i in [0,d): the suspended source/target frames agree at metadata
fields 0,1,2,3,5, AND all Int j in [0,sourceFrame.dst) their saved caller banks
agree on full Value at j. Unused/inactive raw map cells are unconstrained. This
is a continuation relation, not P59's complete state R: active values, status,
observations/clocks, actual depth/fuel encoding, branch completeness and history
instantiation must be supplied separately. Own lower-map preservation allows
transporting this relation without assuming restored states are already equal.

## Summary layout (no duplicate argument-transport catalog)

Function rows, ordered by actual function ordinal, are:

```
[fiS fiT name contract part begin end headerS headerT entryWordS entryWordT
 inputTypesS inputTypesT outputTypesS outputTypesT]
```

Each CALL/RETURN begins with ten fields:

```
[callerS callerT relativeBlockS relativeBlockT site part begin end wordS wordT]
```

CALL appends, in order (29 total fields): resumeS,resumeT,calleeS,calleeT,
calleeEntryS,calleeEntryT,destinationS,destinationT,countS,countT,
resultTypesS,resultTypesT,argcS,argcT,calleeInputTypesS,calleeInputTypesT,
originalBinding,encodedGlobalBlockS,encodedGlobalBlockT. Binding is the checked
original fn/import declaration with its span. Function table lookup supplies
callee name, contract and headers without repeating them at every use.
RETURN appends countS,countT,returnTypesS,returnTypesT,encodedGlobalBlockS,
encodedGlobalBlockT (16 total). Relative block indices and encoded global block
IDs are distinct: the abstract profile's block selector is relative; its word
cursor is obtained by mapping that selector/step index through actual boundaries.
No native return address is fabricated from these indices.

Summary entry is `[fiS fiT headerS headerT entryWordS entryWordT]`. Counts are
`[all-sites calls returns unused-zero other-sites pre-sharding-zero]`. All other
instruction classes are checked/counted but semantically open. CALLs and RETURNs
are each contiguous indexed tables. Empty argument/result type tuples are real
records. Header arithmetic is checked against the actual encoded header word;
resume is checked against the next source AND independently decoded target site.
A missing site, stale destination, reordered arity/sort, bad header or any full
CODE byte mismatch refuses the entire package before acceptance.

## Package, commands and remaining validation

From the original source root, copy only this local tools.trc into the owner's
scratch bootstrap/host/tools.trc and select the listed actual sources. The real
host manifest, design, P27/P57 and P59 remain untouched. Host paths are single
quoted and programs/groups use underscores. Build/check the two programs with
SEPARATE independently bound input pins, not product digests:

```
start build stack_step_obligations NEW.exe
start check stack_step_obligations NEW.exe STACK_INPUT_PIN
start build stack_step_cases NEW_cases.exe
start check stack_step_cases NEW_cases.exe STACK_CASES_INPUT_PIN
```

Only the supervisor runs builds and controls. After independent tool admission:

```
stack_step_cases
stack_step_obligations selected compiler.trc COMPLETE-TCODE01 NEWDIR
stack_step_obligations check_selected compiler.trc COMPLETE-TCODE01 NEWDIR
recovery derivation NEWDIR/problem-N.trc NEWDIR/goals-N.trc DERIVATION-N
```

Use EVERY exact pair listed in shards.trc. Selected/check_selected only; no
reconstruction fallback receives producer-match credit. Compiler manifest SHA256:
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
Actual original files, full manifest, concatenation and positive part boundaries
are preserved by the read-only P27/P57 helpers; all selected CODE bytes are first
compared against independent r_source_words, then decoded and matched to EOF.

Files: stack-summary.trc with stack-functions-N.trc, stack-calls-N.trc and
stack-returns-N.trc; relation.trc; dependencies.trc; code-index.trc,
code-manifest.trc and code-part-N.trame; stack-profile.trame, p59-interface.md,
stack-interface.md; original source/part/target files and module indexes;
roles.trc, shards.trc, package.trc, goals-N.trc, problem-N.trc. Summaries reference
shared family IDs rather than copying the same stack proof per call.

P27's unchanged bounded indexed package helpers are invoked with row limit 1:
exactly ten paired shards, goals-0.trc/problem-0.trc through
goals-9.trc/problem-9.trc, each containing exactly ONE original root, in unchanged
family/goal order 0..9. No formulas, IDs, assumptions or roots are omitted or
changed. Production checks ten roots and ten contiguous singleton descriptors;
controls compare each emitted singleton against its exact original ordered row.
The generic shards index retains P27's max_goals=16 ceiling; each actual range
has count=1. All ten roots remain required; an unsupported history case stays
unresolved, not dropped, and nine discharged roots are not completion.
The helpers retain the 64KiB soft target, 4MiB hard records/source/CODE, 64MiB
package, 4096 indexed
members, original 1024-module and installed kernel context/depth/work caps. A
large indivisible goal stays whole or unresolved. Goal files are bare
`!1 [[id [D H B]] ...]`; problems are bare ordered Artifact lists ending exact
role goals. Their nine common records bind original-manifest, original-sources,
original-parts, modules, target-selected, coverage (stack-summary.trc),
dependencies, shards and roles. Dependencies pin relation and the actual selected
code, independent profile and two interfaces. Indexes pin every subordinate
member; role IDs are distinct lowercase letters/digits/hyphens, not paths. Counts
and SHA256 are computed/verified from actual files and immutable snapshots,
common references reused without hashing once per proof. No cyclic problem hashes.
Code/original identities and bytes are revalidated before and after generation or
whole-package check. Disk code snapshots do NOT by themselves attest the running
binary; separate admitted tool/build/kernel/OS bindings remain required.

Generated compact records have no BOM, normalization, trailing whitespace or
final LF. Exact original input copies retain their bytes. Stdout LF is framing.
The root catalog and every named shard are compared in one regenerated pass;
unknown unconsumed directory files confer no credit and are not deleted.

Supplied UNRUN controls cover authored complete void/no-arg target bytes,
actual resume != callWord+1, ten distinct pure family labels, schema completeness and kernel typing, cold calls
and all returns, truncation and stale destinations, nested LIFO, lower frames,
retained inactive slots, distinct private/caller banks, aliases and ordered
placements, the exact cap boundary and register/transfer refusal, zero depth,
outer normal halt versus nested return, fault no-unwind, and concrete positive /
negative nonvacuity witnesses. Witness frame tokens333/444 denote distinct legal
Frame tuples (caller1/resume17/dst2/count2/own bank and a distinct private frame);
value tokens denote distinct full Value tuples, with default-zero total maps
outside the shown keys. They are test encodings, NOT machine pointer identities
or a universal proof. N=0 admits the constant base history; N=2 witnesses two
ordered writes, not an assumption that all prefixes already satisfy an invariant.

No author builds/tests, proof search or replay results are claimed. Supervisor
must build/check both fresh pins, run all controls, generate and check the exact
full input package, inspect every summary and goal, verify deterministic output
and rejection of mutated summaries/IDs/profile/code/roles/shards, independently
prove/replay ALL roots and review every open embedding/instantiation gate. Prior
P27/P57 roots do not close this abstract stack link automatically. No resource
bound refusal, missing proof or absent physical measurement establishes
impossibility, termination, native-stack correctness or release authority.

### Concrete parameter binding and composition boundary

For each CALL row, uniform D9/10 bind columns0/1; D11/12 bind columns10/11;
D13/14 bind16/17; D15 binds18 after checking19; D20 binds22 after checking23;
D23/24 bind relative blocks2/3; D32/33 bind14/15; D34/35 bind12/13; D39/40
bind8/9. Corresponding source/target sorts are recorded independently, even for
empty tuples. RETURN binds active function9/10 from0/1, current word39/40 from8/9,
result count15 from10 after checking11, and relative blocks23/24 from2/3.
Nested caller identity/resume/destination come from the suspended frame relation,
NOT by treating the returning function as its caller. Unused schema coordinates
are irrelevant logical parameters, not assertions about missing runtime fields.

Shared d, resource configuration and live tallies in paired expressions are
coordinates of the proposed INPUT relation. Actual source/target counters must
be shown to inhabit those coordinates by the OPEN profile/snapshot bridge; the
common parameters do not prove counter matching. In particular ds<=others in
copy roots states that the surviving caller prefix fits the other live frames.
Profile code permits the stated bound checks; this does not assert a native
producer uses that budget, ABI or layout. Native behavior is outside this slice.

The frame tuple is a continuation snapshot, not an entire working-register
machine state. Complete abstract return finishing composes ReturnMeta/Finish,
the legal ordered-bank history and active prefix dst+k. That composition has
separately named premises; neither an equality of final banks nor a callee's
semantic success is hidden in the stack-preservation statement. P59's existing
state/transition/event chronology and history-instantiation goals remain OPEN.
The compact relation is usable as its stack conjunct, not as a substitute for
its complete state R or its explicit finite case-coverage hypothesis.

The abstract Recovery interpreter edition is additionally fail-closed pinned to
SHA256 207a706259b686b8274912d6349c07c2ece3a7c0a7571c255ae499c0e008790f.
A changed profile needs a separately reviewed successor, not a silent budget
refresh. Its already computed Artifact digest is reused for this check.
