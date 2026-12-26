# P126: operational PC and continuation alignment

Source-only independent obligations. All original P59/P75/P94/P101/P111/P33
components remain unchanged and are linked read-only. No proof producer,
derivation, build, test, private input, new kernel rule/evaluator or release
result is supplied. The author performed static source review only.

## Owner commands and library entry

Copy the selected closure and this local tools.trc into private scratch, with
the copied manifest at bootstrap/host/tools.trc. Do not replace the original.
Build and separately admit both programs using independent source-input pins:

```text
start build history_pc_obligations NEW.exe
start check history_pc_obligations NEW.exe PC_INPUT_PIN
start build history_pc_cases NEW_cases.exe
start check history_pc_cases NEW_cases.exe CASES_INPUT_PIN
```

Run from the original frozen source root, with absent dependency/output paths:

```text
NEW.exe dependencies NEW_DEPS.trc
NEW.exe generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc NEW_DIRECTORY
NEW.exe compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc DIRECTORY
NEW_cases.exe
```

Do not obtain input pins from candidate/product digests. The complete original
compiler.trc SHA256 must be
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
No current count or class list is hardcoded. hp_bundle(c,frozen,actualCode,
checkedDependencies,toolBytes) is the standalone library entry; callers must
apply the CLI authentication gates. Inputs remain caller-owned.

r_read_frozen retains original manifest, complete original bytes and positive
part boundaries, independently types the graph and checks all original pins.
P59 si_bundle/si_inventory requires exact actual CODE equality to independent
reconstruction and separately decodes all actual function/block headers,
operands, results, qualifiers, literal/local identities and terminal payloads
through the final sentinel and exact EOF, including cold sites. hp_model then
independently walks typed source entries and actual word positions again.
It records FIRST INSTRUCTION positions, not header addresses, for branch/call
entry; instruction first/past words and both header positions remain separate.
No native image or reconstruction-only success mode substitutes for actual CODE.

## Actual finite tables and concrete uses

N is the independently collected instruction/terminal count. Source PC is the
global original site ordinal p, legal iff toZ(p)<toZ(N). Target PC is an actual
complete CODE word IP, not a renumbered site ordinal. A(p) is the corresponding
actual first instruction word. Source and target entry PCs are independently
resolved from their respective original/actual entry identifiers.

The P111 paired class table is collected and deduplicated in encounter order,
with every concrete use retained. Its size k is derived. Ls(t) and Lt(t) are the
unchanged P111 balanced numeric-interval lookup expressions, constructed
separately from source and target opcode fields. K(p):Word8 records the class
index. The local table law REQUIRES uint(K(p))<k at every legal p: tags beyond
the actual table cannot alias its last leaf. This is a finite table profile,
not an event-opcode agreement or a reached-PC alignment assumption.

For C=ceil(N/4096), pc-cells-i.trc and pc-instances-i.trc cover exactly
[4096*i,min(N,4096*(i+1))), in ascending global site order, i=0..C-1. Each new
record is capped at 4 MiB; overflow refuses rather than drops or truncates rows.
No class-specific generated outputs belong in Git.

A cells row is [site info cells target-edge-ids target-condition
[target-true-args target-false-args] source-args target-args]. Unavailable
argument/condition payloads are explicit empty lists. The two-slot edge-ID
vector uses zero for unused slots and is interpreted ONLY for GO/IF. info is
a vector of 16 unsigned fields:

```text
site function-local-ordinal block-local-index instruction-local-index
source-op target-op source-qualifier target-qualifier
actual-first-word actual-past-word function-header-word block-header-word
actual-function-id actual-block-id original-global-block-ordinal target-destination
```

cells is a vector of 18 unsigned fields:

```text
actual-IP class source-op target-op
fall-source fall-target go-source go-target
true-source true-target false-source false-target
call-entry-source call-entry-target caller-source caller-target dest-source dest-target
```

Only opcode-applicable entries are interpreted; other numeric slots are zero,
not asserted edges. Source GO/IF targets resolve from independently typed edge
identities. Actual GO/IF targets resolve from the selected raw payload IDs.
True/false order is preserved even when both targets coincide. CALL records
both callee entries, saved resume PCs, caller IDs and result destinations.
RET output operands, CALL result types and all original source spans/definitions
remain available in the unchanged P59 sites artifact; both argument encodings
are also retained in cells rows. No dead/cold or uncalled-function exemptions.

An instances row is [site [D H B]], with empty D/H and the balanced conjunction
of concrete class bounds, independently extracted opcode equality, applicable
successor legality/mapping equalities and CALL entry/caller/destination facts.
These are local arithmetic candidate obligations, NOT proof derivations or
already replayed roots. They avoid repeating a 28-way lookup per site. The
class index and actual paired class table bind that omitted expansion exactly.
Even checking every such row would not by itself establish interpretation of
an arbitrary logical map: finite-map interpretation/composition stays OPEN.

## Exact operational D/H/B

All terms below are macros for the literal expanded chapter-12 syntax emitted
by terms.trame. Nat inequalities use toZ and Int lt/le. Not(P)=imp(P,-),
Dec(P)=or(P,Not(P)); conjunction lists use P59 si_join's midpoint-balanced tree.
Nothing here adds a rule. D is oldest to newest; top-level v index is 28-i for
entry i, incremented under every binder.

```text
i    variable / sort
0    h : Nat
1    A : Map Nat Nat
2    K : Map Nat Word8
3,4  OS,OT : Map Nat Nat
5,6  FS,FT : Map Nat Nat                  nonterminal fallthrough/resume
7,8  GS,GT : Map Nat Nat                  GO
9,10 TS,TT : Map Nat Nat                  IF true
11,12 ES,ET : Map Nat Nat                 IF false
13,14 CS,CT : Map Nat Nat                 CALL entry
15,16 US,UT : Map Nat Nat                 caller function ID
17,18 VS,VT : Map Nat Nat                 result destination
19,20 PS,PT : Map Nat State               operational histories
21,22 BS,BT : Map Nat Word8               IF decision tags
23,24 RS,RT : Map Nat Word8               terminal event profile tags
25,26 QS,QT : Map Nat Nat                 return-output tokens
27,28 JS,JT : Map Nat Nat                 separately supplied pop depths

Frame = Tuple Nat Nat Nat                resume PC, caller ID, result destination
State = Tuple Nat Nat (Map Nat Frame) Bool (Tuple Bool Bool Bool) Nat
              (Tuple Nat Nat) Nat
        PC, depth, stack, done, (fault,halt,outer-return), output-token,
        restored(caller,destination), tick
```

The P101 representation is retained exactly:
F(t)=(t=word8(1) or t=word8(3)), H(t)=(t=word8(2) or t=word8(3)).
Tag 3 permits BOTH flags, and every tag other than 1/2/3 permits NEITHER.
There is no invalid-code exclusion, lossy priority or assumed decidability.
Branch selection is bs(n)=word8(1); every other branch tag selects FALSE.
These are mathematical profiles, not claims about physical runtime encodings.

For side z at n, let s=Pz[n], op=Oz[s.pc], raw=Rz[n].
Outer=(op=3 and s.depth=0); Returning=(not F(raw) and Outer).
Terminal=F(raw) or (H(raw) or Returning). Side transition Nextz(n) is:

* If s.done, return the ENTIRE s unchanged, including tick and stack.
* Otherwise if Terminal, retain PC/depth/stack/restored fields, set done=true,
  exit=(F(raw), H(raw) or Returning, Returning), tick=succ(s.tick), and output
  to Qz[n] only if Returning (otherwise retain s.output).
* Otherwise clear done/exit, retain output, and increment tick. RET reads frame
  s.stack[Jz[n]], resumes its PC, restores its caller/destination, sets depth
  to Jz[n], and leaves the total stack map unchanged. CALL jumps to Cz[s.pc],
  pushes (Fz[s.pc],Uz[s.pc],Vz[s.pc]) at the OLD depth and increments depth.
  GO jumps to Gz[s.pc]. IF chooses Tz/Ez in original polarity. Other opcodes
  use Fz[s.pc]. Non-return branches preserve restored fields. Selection order
  is RET, CALL, GO, IF, ordinary; terminal handling is separate and earlier.

The invariant I(n), in exact conjunction order, contains:

1. legal(PS[n].pc).
2. PT[n].pc=A(PS[n].pc).
3. Side equalities for fields 1,3,4,5,6,7, in that order (NOT full stack equality).
4. Dec(PS[n].done), then Dec(PT[n].done).
5. all j:Nat. j<PS[n].depth -> balanced AND of: source saved resume is legal;
   target saved resume equals A(source saved resume); saved callers equal;
   saved destinations equal. Under this inner binder every outer term is lifted.

H has EXACTLY eight premises, in this order; no helper result is a premise:

0. Initial PS[0], then PT[0] fields: PC equals independently extracted entry;
   depth=0, done=false, exit=(false,false,false), output=0, restored=(0,0),
   tick=0. Initial total stack maps are unconstrained.
1. A(sourceEntry)=targetEntry. Entry legality is a concrete numeric fact, not an
   assumed whole initial invariant.
2. all p:Nat. legal(p) -> the balanced conjunction of these EIGHT table clauses:
   uint(K[p])<k; OS[p]=Ls(K[p]); OT[A[p]]=Lt(K[p]);
   if op!=3 and op!=4 and op!=5, FS[p] legal and A[FS[p]]=FT[A[p]];
   if op=4, GS[p] legal and A[GS[p]]=GT[A[p]];
   if op=5, TS[p] legal and A[TS[p]]=TT[A[p]];
   if op=5, ES[p] legal and A[ES[p]]=ET[A[p]];
   if op=33, CS[p] legal and A[CS[p]]=CT[A[p]], AND
     US[p]=UT[A[p]] and VS[p]=VT[A[p]]. Here op is OS[p].
3. all n. n<h -> PS[succ n]=NextS(n).
4. all n. n<h -> PT[succ n]=NextT(n). Each recurrence uses its own PC/opcodes,
   branch/status tags, tables, stack and pop-depth history independently.
5. Source, then in premise 6 target: all n. n<h AND not done AND not Terminal
   AND op=3 AND depth!=0 -> succ(Jz[n])=depth. No cross-side pop equality.
7. all n. n<h AND (I(n) AND not PS[n].done) -> balanced conjunction:
   F(RS[n])=F(RT[n]); H(RS[n])=H(RT[n]);
   if OS[PS[n].pc]=5 then (BS[n]=word8(1))=(BT[n]=word8(1));
   if ReturningS(n), QS[n]=QT[n].

Thus branch/terminal/output DATA COUPLING is retained explicitly and only under
current-Inv activation; no arbitrary Bool split or global coverage premise is
smuggled in. No assumption states current or next cross-PC alignment, agreeing
event opcodes, a paired live stack invariant, or the whole successor conclusion.
The static commuting TABLE law is intentionally distinct from runtime reachability.

## Six mandatory singleton theorem shards

For each i=0..5 emit goals-i.trc = !1 [[id [D H B]]] and its companion
problem-i.trc. Exact IDs/order:

0. history-pc-nat-trichotomy: D=[], H=[]; B=all m:Nat. all n:Nat.
   m<n or (m=n or n<m).
1. history-pc-successor-injective: D=[Nat Nat], H=[succ(v1)=succ(v0)]; B=v1=v0.
2. history-pc-byte-decisions: D=[Word8], H=[]; B=and(Dec(t=word8(1)),
   and(Dec(F(t)),Dec(H(t)))).
3. history-pc-lookup-agreement: D=[Word8], H=[]; B=eq(Ls(v0),Lt(v0)).
   Sides are independently constructed, not copied from one expression.
4. history-pc-local-preservation: the exact 29-domain/eight-premise context above;
   B=all n. n<h -> (I(n) -> I(succ n)).
5. history-pc-prefix-alignment: identical D/H; B is AND of
   all n. n<=h -> I(n), and
   all n. (n<h AND not PS[n].done) -> AND of
   OS[PS[n].pc]=Ls(K[PS[n].pc]) and OT[PT[n].pc]=Lt(K[PS[n].pc]).

Roots 4/5 do not assume roots 0..3, local preservation or any previous replay.
Any small cuts must be composed mechanically in the final checked DAG. Source
construction is not evidence that these goals fit the proof-DAG budget or have
been replayed. Feasibility risks include Nat predecessor uniqueness (successor
equality cannot simply be inverted by lin), map-update frame preservation,
proper binder lifting and large repeated root contexts. Nested Nat induction,
guarded finite decisions and reusable small cuts are intended possibilities,
not supplied proof derivations. No unrestricted Boolean case rule is added.

## Explicit OPEN application to P111/P59

p111-prefix-goals.trc is the EXACT P111 prefix goal regenerated with the actual
paired table through the unchanged public constructor. Its own D/H/B and the
P59 originals remain separate, not superseded or asserted as corollaries.
To apply this operational cut to P111, independent semantic work must connect
its clock-indexed K[n] to K(PS[n].pc), source/target event opcode fields to
OS(PS[n].pc)/OT(PT[n].pc), and done/horizon/invariant fields to these histories.
The new alignment theorem does not assume these current-event equations as its
own H and does not claim that just matching counts or the class table proves them.

Physical interpretation of all static maps as the bound finite cells, entry
and successor execution including call-stack storage, legal actual word IP,
branch polarity/results, fault/status encodings, output tokens versus actual
ordered typed output values, caller/resume restoration, ownership, failure and
observation semantics remain OPEN. The finite per-site facts do not close this
runtime gate. No unconditional reachability, totality, global P59 H3 alignment,
whole-function/compiler correctness or operational acceptance is claimed.

## Binding, controls and resource limits

The dependency CLI computes trame.history-pc-sources/1 with ordered module rows
[path byte-count sha256]. It rereads/hashes all local-manifest-selected files,
linked public interfaces/manifests and normative references; generate/compare
regenerate that descriptor byte-for-byte, not merely trust supplied hashes.
The running executable is separately captured. Host admission, compiler/OS,
installed proof kernel, source semantics and their revisions remain trust gates.

All original P59 bundle bytes are retained. The copied P59 family goals have
local kernel role p59-family-goals (path goals.trc). The inherited family problem
has local kernel role p59-family-problem (path problem.trc). Both inherited byte
strings and the original role table remain unchanged. The P59 manifest has local role
p59-manifest at DISTINCT path p59-manifest.trc, with its original bytes unchanged.
The new outer manifest alone uses manifest.trc. Other original roles and paths
retain their names. Additional roles, in order,
are p111-prefix-goals, pc-class-table, each paired cells/instances shard, pc-link,
pc-roles, then alternating goals-i/problem-i. The external final manifest pins
all of these complete byte counts and SHA256s; it never includes itself.

Let M=20+2*C. Each new problem pins the first M artifacts in that order, then
EXACT generated goals-i bytes under role goals LAST. Role identifiers are not
paths; pc-roles.trc separately pins the local role/path mapping. The six other
goal/problem files are not assumptions or opaque proof results. P59 original
schema, both expanded history goals, all original source/CODE/site bytes,
dependencies, generator and every concrete table use are directly bound.
The link pins exact P59 schema/history goals and the separate P111 goal, names
all roots, and explicitly lists unresolved composition/application gates.

Only new generated compact records are canonical/no-final-LF. Original source,
manifest, CODE and dependency/tool inputs retain submitted bytes. Compare rejects
missing/extra output files, changed dependency bytes and any artifact mismatch.
Generation requires a fresh directory; no overwrite/adoption route is provided.
Before returning a bundle or creating any output directory/file, independent
preflight maps reject duplicate roles AND duplicate actual paths, unsafe names,
and unfinished bytes. Roles are 1..96 lowercase ASCII letters/digits/hyphens,
with alphanumeric endpoints. Exact reserved roles derivation, verdict and problem
are forbidden for these artifacts/prior problem references; filenames such as
problem.trc remain permitted. Actual paths are flat lowercase role-style stems
with one .trc/.bin suffix, at most 100 bytes, not Windows reserved device stems
(con/prn/aux/nul/com1..9/lpt1..9); traversal, absolute paths, case aliases and
trailing-dot/space aliases are excluded. Both manifests are included in this
preflight. This prevents deterministic naming failures before writes; it does
not promise rollback if an OS/filesystem failure occurs during later writes.

Unrun controls include a six-site, two-function synthetic CALL/RET, fallthrough,
identical IF arms, distinct true/false targets and cold GO; first-instruction versus header positions;
independent eight-clause table expansion and literal tag profile; exact entry,
transition/pop guards and full-state stutter; local/prefix scopes; all six singleton
IDs/order; EVERY descriptor role/count/digest; canonical local outputs; changed
target class and complete-CODE refusal; every retained P59 artifact's exact
bytes/role/path; complete local role table and external manifest pins; positive
preflight and independent duplicate-role, reserved-role (all three), duplicate-path,
unsafe/alias/device path and unfinished-byte refusals. They are owner-run tests, not reported
passes. The author ran only quote/escape-aware read-only source inspection.

Caps: collected sites <=131072, paired classes <=256, artifacts <=128; new data
chunks/roots <=4 MiB, 4096 rows/chunk, parser nesting <=128. Original P59 retained
opaque inventory artifacts keep their existing bounds. Intermediate allocations
are not all reclaimed; use a bounded process lifetime. No measured memory,
proof-construction time, DAG byte/node/sort capacity or end-to-end replay result
is asserted. Refuse on cap/allocation failure, never strengthen premises or
weaken goals to obtain a result without renewed authorization.
