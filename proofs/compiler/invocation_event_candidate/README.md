# Invocation-event proof candidates (P123) — bounded authoring freeze

Source base: `6080ea2d874b780df47a1633ca994de011b37029`.
Untrusted `!s2` library, CLI and construction/lifecycle controls. No build,
execution, independent replay, five-cut completeness or release claim is made.
Only this directory is authored. No independent obligation producer, kernel
implementation, compiler reconstruction or inference oracle is imported/read.

## Exact-input boundary and present blocker

P122's precise public contract and actual public selected goal records0..73
are available; only these inert statements under the explicitly authorized
`.trame-build/proof-p122-06/Selected/` path are read. The coordinator reports
P123-01 replayed48/74 and passed lifecycle controls;25 roots exhausted the8M
arena and transport-0 reported a constructor/arity mismatch. Those are prior
coordinator observations, not results from this revised authoring freeze.

P123-03 replayed49/74 and passed lifecycle/expected controls per the coordinator;
all25 other roots reached the compact node cap. The current P123-04 authoring
revision is UNBUILT/UNRUN. P123-02 failure
profiles identified s0's remaining target-side put lookup: the source key used
ParentS.dst+0, but the unreduced target key used ParentT.dst+0. The source NE
certificate existed in exactly the same local context, and paired Parent.dst
is an actual input equality. The correction transports that derived NE through
the actual key equality, performs the target lookup too, then uses the existing
pointwise caller-prefix relation. It does NOT equate caller banks wholesale.

The previously implemented three-variable, empty-H readback cut remains intact.
P123-04 selects the explicitly pinned persistent data factory in this local
manifest ONLY, after the caller mutation audit below, with new ownership controls
and numeric packaging diagnostics. It does not modify that shared factory or
raise any cap/rule. No measured improvement, new replay or resource fit is
claimed. Actual regeneration, independent replay and controls remain required.

The supported exchange is the installed ordinary interface:

```text
GOALS   = !1 [[id [D H B]] ...]
PROBLEM = !1 [ordered Artifact references ... exact-goals-reference]
invocation_event_candidate PROBLEM GOALS NEW_DIRECTORY
invocation_event_candidate_controls PROBLEM GOALS
```

D uses oldest-first sorts and reverse/de Bruijn variables, exactly as received.
All H and B remain unchanged. No context is appended to a supplied root, no
root ID selects a theorem/verdict, and no goal is dropped, truncated or
rewritten to fit. A shard is nonempty, ordered and complete as received.
Independent mandatory singleton/short shards can factor large roots only at
P122's selection boundary; this program never splits inputs or updates their
problem identities. Source/CODE completeness and all cold and >16-operand
residual inventory are the independent producer/coordinator's obligation,
not something this proof-only tool can infer from a goals file.

## Received precise P122 statement (not a replacement for selected bytes)

V=[Tuple Nat [Word128] [Word64] Bool], K=Map Int V;
Frame=[Tuple Int Int Int Int K Int], M=Map Int Frame;
Event=[Tuple Nat Nat Int Bool Bool Nat]. In installed terms the word sorts are
`[Word 128]` and `[Word 64]`. Payload(k) is the nonempty tuple with Int arity
followed by k tagged `[Tuple Int V]` values. Even k=0 has `[Tuple Int]`.
Codec=Map Payload(k) Int, not a tuple-to-Int cast. k is independently selected
from actual site arity with >16 cases separately recorded as open.

Uniform D, oldest first (abbreviations expand before entry):

```text
0 MS:M,1 MT:M,2 BS:K,3 BT:K,4 RS:K,5 RT:K,6 CS:K,7 CT:K,
8 d:Int,9 dstS:Int,10 dstT:Int,11 callerS:Int,12 callerT:Int,
13 resumeS:Int,14 resumeT:Int,15 calleeS:Int,16 calleeT:Int,
17 entryS:Int,18 entryT:Int,19 expectedS:Int,20 expectedT:Int,
21 blockS:Int,22 blockT:Int,23 siteS:Nat,24 siteT:Nat,
25 SiteMap:Map Nat Nat,26 paidS:Nat,27 paidT:Nat,
28 clockS:Int,29 clockT:Int,30 OSS:Int,31 OST:Int,
32 doneS:Bool,33 doneT:Bool,34 firstS:Event,35 firstT:Event,
36 live:Int,37 regLimit:Int,38 frameLimit:Int,39 transferLimit:Int,
40 active:Int,41 faultOpcode:Nat,42 tags:Map Int Int,43 Codec:Codec,
44 frameQuery:Int,45 bankQuery:Int,46 preStatusS:Int,47 preStatusT:Int,
48 currentWordS:Int,49 currentWordT:Int,50 needS:Int,51 needT:Int
```

U(B,R,a,k) is ascending put at `add(a,z(j))` of `read(R,z(j))`, retaining
literal add-zero constructors. Save=put(M,d,tuple(caller,resume,dst,expected,B,
block)); Parent=read(M,d-1). The computed Cut orders depth/function/word/bank/
rawStack/status/completedClock/paid/OS/done/first. Modes0..4 respectively use:

| Mode | Depth; function/word | Bank; raw stack | Status; clock |
|---|---|---|---|
| CALL | d+1; callee/entry | U(C,R,0,k); Save | 0; clock+1 |
| nested RET | d-1; Parent.0/Parent.1 | U(Parent.4,R,Parent.2,k); M | 0; clock+1 |
| outer RET | d-1; caller/currentWord | B; M | 0; clock+1 |
| precommit refusal | d; caller/currentWord | B; M | 3; clock+0 |
| late RET arity fault | d-1; Parent.0/Parent.1 | Parent.4; M | 4; clock+1 |

Event=(opcode,site,payload,fault,halt,succ(paid)); op33 for CALL, op3 for RETURN
and late arity fault, faultOpcode for refusal. Fault is exactly modes3/4, halt
exactly mode2, terminal=fault OR halt. Cut's final fields are succ(paid), payload,
terminal, ite(terminal,Event,oldFirst). Successful payload is the shared Codec
lookup on exact arity/tags and ordered full V readbacks (mode2 reads R at literal
add(0,z(j))); fault payload is Int3/4. No successful values are fabricated on
failure. Source and target have separate computed expressions throughout.

H is the supplied ordered input cut: alternating not-done/preStatus0, paired
metadata/paid/clock/OS, mapped site, d/clock and profile nonnegativity, active<=
live<=regLimit, ordered evaluated operand relations for successful modes only,
frame bound, independently bound need and operand capacity, actual mode-specific
resource guard/refusal, profile caps regLimit<=65536/frameLimit<=256/transferLimit<=256,
outer d=0 or nested d>0, paired saved Parent metadata and
0<=Parent.dst<=live-active and expected-count equality/negation, then paired current words. In mode3 the actual
opcode alternatives and resource-refusal OR are premises, not arbitrary case
coverage. need gates are conditional there on k<=transferLimit. The constructor
does not substitute a desired event or final-state equality for these inputs.

B jointly gives constructed six-field event Match (site through SiteMap),
Cut fields0/1/2/5/6/7/8/9 correspondence, payload/paid correspondence and guarded
first-terminal Match/OS/paid linkage, actual incremented completed clocks, per-
side computed save/readback and lower-frame preservation, ordered bank readback,
status/fault and done/terminal relations, and raw-slot preservation for modes1..4.
Modes2/3/4 explicitly project the untouched own bank/restored parent bank; CALL
retains its own saved caller bank. Finite updated banks preserve all queried
slots in [0,destination). CALL also proves live+k<=regLimit and d+2<=frameLimit
and conditionally transports already-related lower frames. Nested RETURN proves
(live-active)+k<=regLimit and conditionally transports an already-related caller
prefix. These relations are derived from the exact selected local input gates,
never adopted as extra root hypotheses. No whole arbitrary banks/stacks or
private saved frames are assumed equal.
Only independently selected expanded D/H/B bytes determine the exact clause
nesting and root inventory; this prose does not supply missing premises.

Sixth family, independently selected for each used k: D=[Payload(k),Payload(k),
Map Payload(k) Int,Map Int Payload(k)], oldest first a,b,C,Dc;
H=[Dc[C[a]]=a,Dc[C[b]]=b]; B=(C[a]=C[b] -> a=b).
Construction uses symmetry of the first roundtrip, map-read congruence under
the local encoded equality, the second roundtrip and transitivity, discharging
only the implication's equality. It never postulates global injectivity or a
realized decoder. No main-cut proof assumes this reverse conclusion as a fact.

## Actual construction

`r_iec_package(c,problemRaw,goalsRaw)` returns owned refs holding exact original
problem, exact original goals and compact `trame.derivation/1` bytes with no
final LF. Drop with shared `r_sel_package_drop` (nil accepted). c and inputs
are borrowed; no concurrent writable context sharing is supported.

The small event-specific strategy prioritizes **ordered constructor congruence**
for tuple, map reads/puts, succ, add/sub/mul, toZ, uint/sint, ite and Boolean constructors. Each
changed child gets a separately constructed equality. Reflexivity followed by
capture-safe typed `subst` transports one component at a time; it does not
evaluate symbolic arithmetic or assume codec injectivity. This avoids eagerly
trying to decide the two Boolean guards when matching component-wise Boolean
encoding expressions. An actual supplied component equality suffices for its
forward encoding equality, never the reverse.

Conjunction, implication and universal introduction are constructed with the
installed rules and correct local H/lifted binder contexts. Computed guards additionally use installed orL/orR and orE only on an actual
OR premise. Projected Boolean hypotheses can be reduced and used through an
explicit derived cut (impI/impE), not appended as root assumptions. One-step
lookup/projection/branch reduction composes capture-safe subst and equality
transitivity. Contextual equality bridges derive the two-roundtrip entailment;
retained add(0,z(j)) keys can be transported to exact operand hypotheses by a
closed eval equality, never a lin-as-equality shortcut or unchecked conversion.

The amendment's prefix/capacity inequalities use a bounded targeted linear
constructor: try zero-premise certificates, then orders derived from each
individual actual H entry, then an at-most32-order subset using the existing
linear factory. This prevents unrelated profile/metadata facts from exhausting
a global collection before a one-premise prefix/capacity certificate is tried.
No fact limit is raised. A sufficient subset proves the conclusion under the
entire original H, not a weaker or changed root context. Failure remains open;
this is not completeness for arbitrary order combinations. Lookup misses derive
strict key order, weaken it under a local key equality, use typed subst to
produce a strict self-order and discharge its linear contradiction with impI.

Remaining equalities,
computed stack projections, saved-frame lookup, ordered finite puts, lookup
misses under derived key separation, supplied guards, first-terminal selections,
linear certificates and exact Nat fallback reuse the author's prior P78 stack
constructor **read-only**, along with existing selector/transfer/scalar/memory/
native-fuel construction helpers and byte factories. This imports executable
proof construction, not peer theorem conclusions as facts. All selected roots
still have to replay independently from their own original premises.

The strategy does not sort, deduplicate or invert operand/update lists, assume
distinct payloads, or correlate arbitrary caller/private banks. Alias facts are
only transported from actual equalities, ordered readback or exact finite puts.
Read-after-put reduction takes precedence over whole-map congruence, so paired
readbacks need not speculate that arbitrary OLD banks agree. Lookup/projection
laws are constructed, not added as H. Arbitrary integer
partitions, tuple extensionality, unconditional projection through an undecided
ite, arbitrary ordered histories and kernel-theory completeness are not supplied.
An unsupported subgoal causes refusal of the **whole** shard; exhausted limits
are not impossibility evidence. Failed exploratory nodes are removed by shared
reachable-DAG packaging before serialization; independent replay remains required.

## Chronology and trust boundary

The candidate never identifies these distinct coordinates by fiat:

- completed/committed instruction clock;
- P59 paid-event ordinal, including an active fault event;
- mapped site and typed operand payload;
- status, OS/done and first-terminal cells.

The five intended P122 cuts remain separately guarded: successful CALL entry,
successful nested RETURN (not halt), successful outermost RETURN, pre-commit
resource refusal, and post-commit RETURN arity failure. In the last cut the
committed clock and decremented depth must already be reflected in the exact
computed goal; unchanged-state failure is not substituted. This tool is not an
independent interpreter and cannot authenticate those source interpretations.
It only constructs proofs of the actual supplied sequents.

The following residuals are separately OPEN, not facts created by a candidate:

1. **Observation reconstruction:** completed observations and terminal records
   reconstruct P59's paid events and mapped sites with their correct clocks.
2. **Forward codec interpretation:** actual observation payloads use the specified
   type/arity-aware four-component encoding, not an Int/tuple identification.
3. **Codec decoding/injectivity:** encoded equality implies typed-value equality
   only after a separately proved reverse bridge; no such inference is made here.
4. **Terminal mapping:** normal outer halt, nested opcode3 return and each first
   fault map to the appropriate distinct terminal observation and OS/done cells.
5. **Coverage and execution:** every original site including cold sites, explicit
   >16/unhandled cases, reachability, actual resource/operand/continuation binding,
   ISA/machine embedding, authority, P59 complete state/history instantiation,
   effects, recursion, progress and host/kernel/OS trust remain separately owed.

P72/P96 stack/value conclusions are not installed as assumptions. No callee
success, restored-state equality, final bank equality, desired event match,
terminal cut completeness or paid/committed clock identity is silently supplied.
No successful construction establishes native behavior or release authority.

## P123-04 sole factory selection and caller audit (UNRUN)

The local manifest replaces recovery/trame/proof_values.trame with the ONLY
proof-value implementation selected here:
`proofs/compiler/concrete_run_candidate/persistent_data.trame`, SHA256
`8164c4e290893ebf754e217bfe2848a7b1adc1cb93bd416070981eb0f33e88b4`.
The actual read-only file digest matches that pin. The module is not copied,
edited, privileged or imported into any protected wiring/other producer. Its
r_p_* signatures match the existing factory surface used in this source closure.
Fresh program-specific build pins MUST include this changed exact source closure.

Static caller audit covered local construction/I/O plus the selected byte,
selector, transfer, scalar-step, memory-step, native-fuel and stack helpers:

- r_p_push targets are fresh list/reference factories, owned accumulator roots,
  or explicitly r_p_copy'd containers before append. Borrowed D/H/claim/term
  children are read-only; transformations rebuild or copy before mutation.
- Reuse/weakening paths copy stored D/H before append. Appendable premise, fact,
  reference and argument vectors are owned roots, not borrowed published children.
- The only direct compact-node writes outside the selected factory create fresh
  string payloads/records or append fresh keys to an owned record. Records are
  intentionally NON-shareable in this factory, and copy through independent
  record maps. No direct write bypasses the published-list mutation guard.
- Same-arena list copies own distinct occurrence roots with frozen descendant
  spines. An owned root append uses the factory's copy-on-write preparation;
  mutating a borrowed published child is unsupported. Strings/payloads obtained
  from published nodes remain borrowed and read-only. Cross-arena copies take
  the recursive copying path. Drop still belongs to the owning arena once.

This is a static compatibility argument, not runtime validation or a guarantee
of recoverable OOM. r_iec_attempt now propagates arena/work/node/depth/fact-budget
failures and the persistent published-child mutation guard instead of treating
those as alternative proof-search failures. Shared emergency resource failures
already propagate. No proof search retries after those failures; stop the run
and retain its diagnostic. Numeric diagnostic-budget exhaustion alone can report
unavailable without changing a proof verdict; actual host allocation failure
propagates rather than resuming construction.

### Added ownership controls

Controls now exercise root/snapshot/snapshot-of-snapshot independence, owned-root
copy-on-write after publication, explicit copy-before-append of a nested child,
rejection of direct borrowed-child mutation, record-copy/map isolation,
cross-arena copying followed by source mutation and source drop, and retained
independent serialized buffers after both arenas are dropped. Escaped controls,
Unicode bytes, u64-maximum scalar, Bool/null and nested list/record data also
compare the numeric wire counter with the existing canonical serializer.
The prior malformed/binding/randomized/lifecycle/proof-coverage controls remain.
All added controls are UNRUN and are not an allocator-fault or proof verdict.

### Exact bounded numeric wire and packaging observations

`wire.trame` counts ordinary canonical syntax numerically, not by formatting
multi-megabyte diagnostic strings. It follows existing atom quoting/escaping,
unsigned decimal digits, delimiters and inter-child spaces. Record key ordering
does not change length; records remain validated/serialized by existing code.
DAG references contribute their FULL repeated wire length at each occurrence:
this is not a compressed format or a discount for sharing. Memo keys include
node identity AND depth, so reuse cannot bypass the128-container depth guard.

The observer uses at most65536 retained numeric memo entries and2M node/string
work units, with checked u64 sums and the existing depth128. Once its memo fills,
it can continue counting without caching; work/depth/overflow exhaustion reports
unavailable, never a partial/extrapolated exact size. These are separate bounded
observer resources, NOT larger proof/transport budgets or acceptance conditions.
The observer releases its keys, map and temporary storage after each count.

Short stderr packaging records mark before-prune, retained-body, wrapped-document,
serialized and failure stages, with actual arena/proof/work counters. Available
valueWireBytes excludes `!1 `; documentWireBytes adds3, and actualSerializedBytes
comes from the existing serializer's real buffer. These allow pruning/wrapping
arena deltas and exact retained/final syntax costs to be distinguished. If a
measured size exceeds4MiB, the original serializer still decides refusal under
its unchanged limit. The observer neither preapproves nor substitutes an output.

Failure profiles now use the same numeric size counter. Only terms up to4096
canonical bytes are formatted for bounded prefixes; larger terms retain exact
numeric size/ID when available and an omission marker, rather than a huge
formatted diagnostic buffer. Stdout receipts, exact input copies, proof rules,
all selected D/H/B and output record syntax are unchanged. Extra stderr profiling
is diagnostic only; no timing, peak-memory or success claim follows from it.

## Focused P123-03 inference changes (UNRUN)

### Paired key disequality

Before order search, the NE constructor looks for an actual H equality whose
side occurs in either key. It uses exact, capture-safe replacement to form the
alternative negative equality and searches for its already-derived certificate
in the SAME D/H (including speculative local guards). Ordered constructor
congruence proves the Boolean equality between that alternative NE and the
wanted NE using the original paired premise. Installed subst with the identity
Bool predicate transports the certificate. If none is available, the previous
strict-order/contradiction construction remains the fallback. No NE is assumed,
no whole map equality is added and no logical conclusion follows from failed
search. In s0 the source-side NE is reused for the other actual destination;
each read(put(...),query) receives its OWN lookup justification before pairing.

### Empty-H ordered readback cut

The recognizer admits only a real complete consecutive put spine0..k-1,
matching per-ordinal read(R,z(j)), a shared exact Int base and a query
add(base,z(j)). It requires the public finite k<=16 pattern and at least four
outer misses before the selected hit. This is a strategy threshold, not a goal
filter: unrecognized/smaller forms continue through the existing construction.
The original spine, payloads, base, query and ordinal constructors are retained.

Under D=[Bank M,Bank R,Int a], H=[], construct the exact generic ordered U and
prove read(U,add(a,z(j)))=read(R,z(j)) using the unchanged lookup/linear/projection
factory. M/R remain arbitrary total maps, and full Value aliases are unrestricted.
Generalize all three variables with allI; cache only that derived closed theorem.
Lift into the caller's ORIGINAL D, instantiate the exact own M/R/base by allE,
require the resulting equality to match the actual readback byte-for-byte, and
only then weaken through the original ordered H. No result or invariant is
installed as a premise. The proof, not an asserted peer result, remains inside
the ordinary rooted derivation and must independently replay.

The cut avoids repeatedly searching/decomposing each long bank spine in the
full52-variable, large-H caller context. It still pays real lifting, weakening,
substitution and final syntax costs; no improvement or4MiB fit is claimed.
Failure after construction begins propagates; no resource cap is raised and
there is no retry with weakened inputs. Trace phases20/21 distinguish generic
readback construction and application. Existing controls and I/O are unchanged.

## Retained bounded failure profiling (current revision UNRUN)

CLI, normal receipts, controls, selected goals, derivation format and proof limits
are unchanged. Normal execution stores a16-entry circular phase trace in1536
bytes of owned diagnostic metadata, replacing the prior24-byte phase scratch.
The first24 bytes retain their existing shared-helper meaning. Trace recording
only reads producer-owned counters and writes this separate scratch buffer; it
constructs no proof/term nodes, serializes nothing and emits nothing on success.
This adds bounded measurement overhead, not a larger arena or work allowance.

Only after an unrecovered goal failure, stderr prints:

- the existing exact goal ID and legacy phase/depth;
- root D/H counts and canonical D/H/B value sizes, actual arena count/limit,
  remaining proof-value work and actual cache-entry count;
- at most16 recent local entries: phase, depth, arena/proof counts, selector
  work left, term IDs and local D/H counts; the final entry also shows local
  D/H sizes and up to384 bytes of EACH equality operand/current term;
- at most4 last emitted rows (including possibly unrooted speculative rows):
  actual index/rule/premise count, row/D/H/B canonical value sizes and at most192
  bytes of each B.

Phase10=goal construction,11=one-step reduction,12=targeted linear search,
13=congruence,14=equality resolution,15=entry to the unchanged shared stack
 equality helper,16=entry to its goal helper. Legacy phases1..4 still describe
internal shared-helper stages; they may differ from the latest local entry.
Phases20/21 additionally mark generic ordered readback proof/application in the
current revision. A jump from the final local boundary to the failure counters attributes growth
to the intervening uninstrumented shared call, not to an invented internal site.
Byte sizes exclude the standalone serializer's `!1 ` prefix. Root/row sizes are
actual canonical syntax sizes, not heap usage, times or proof minimality bounds.

The retained failure reporting is best-effort. In P123-04, large-value sizes use
the numeric counter above; short prefixes use existing bounded
canonical serialization without building diagnostic proof ASTs. Packaging emits
separate short numeric observations, including on successful construction. If reporting
itself refuses, an incomplete-profile line is printed and the original failure
is re-raised. Fatal output failure follows existing I/O behavior. Diagnostic
refusal is not a changed proof verdict. Arena8M, existing work/node/depth limits
and4MiB records remain unchanged. No host-private runtime counter is used.

Compare adjacent trace counts and the last shared-call boundary with the last
emitted row sizes. Large arena growth with few new nodes suggests investigating
reduction/normalization/substitution and speculative construction; it does not
by itself establish that row emission is the cause. P133's modest synthetic
emission measurements are not evidence for a blanket emission/storage rewrite.

### Remaining factoring path — NOT implemented by this revision

Beyond the implemented ordered-readback cut, use new failure profiles to identify
the remaining dominant construction.
If confirmed, derive small local lemmas in minimal contexts for computed tuple
projection, finite ordered put/readback and guarded terminal selection, then
instantiate/lift/weak those checked derivations into the EXACT original52-variable
root. Cache derived component equalities rather than repeatedly reconstructing
full cut/event trees in every exploratory subgoal. Preserve all free-variable,
binder, sort, guard, alias and source/target distinctions; no lemma conclusion
becomes a new H assumption or imported peer fact.

Only then assess retained canonical bytes. The inspected capacity-failing goal
records already range from roughly75KiB to2.27MiB; this is input statement size,
not measured derivation size. Repeated large conclusions may independently make
the final4MiB record impossible for a particular construction. If mandatory
component/profile factoring at the *statement-selection* boundary is needed,
it requires separate owner/independent-author approval, new exact bindings and
complete inventory verification. This producer must not split/rewrite a selected
root, raise caps or omit clauses to obtain a favorable result.

## I/O, controls and evidence

A complete candidate is constructed before creating the fresh output directory.
Only problem.trc, goals.trc and derivation.trc are written, read back and compared.
Original inputs are re-read before the receipt; stdout flush is checked. Exact
problem identity is bound in the derivation, and its final goals reference must
bind exact supplied goal bytes. Other input references are retained structurally,
not independently authenticated. A private quiescent parent is required;
snapshots do not defeat adversarial path replacement. Failed output can leave
unaccepted partial files in that newly created directory.

Controls operate on the received baseline shard, with no assumed root count:
repeated independent packages, byte determinism, distinct handles and storage,
mutation/drop isolation, exact original copies, no final LF, malformed/missing/
duplicate/unsupported goal controls (including reverse-codec inference without
roundtrips and paid/clock conflation), 32 deterministic randomized goal-byte binding
mutations, and successful reconstruction after refusal. A non-inference transport
probe compares emitted root count and ordered IDs against the received fragment
for the baseline and each repeat; it does not check inference or substitute for
kernel replay. Additional symbolic construction probes exercise the conditional two-roundtrip
entailment, forward component
encoding, distinct paired clocks and retaining an already selected terminal.
These probes are not P122 coverage or acceptance evidence, and have NOT been run.

Process-level missing-file, existing-output, short read/write, close/flush,
allocation-fault and stdout-failure injection remain independent integration
checks. Strong recoverable OOM cleanup is not proved by unchanged shared helpers;
abort after resource failure. Receipts say candidate or controls-passed and
released `~`, never checked/released proof approval.

Inherited budgets: 4MiB records, 4096 goals, D1024, H2048, construction depth64,
32768 selector proof nodes, transfer8192, bounded arenas/work, canonical depth128,
and up to32 order facts in the reused linear helper. No caps are raised here.
These limits are not measurements that all future singleton roots fit. Refusals
print exact supplied ID and diagnostic phase/depth before propagating failure;
phase10 is event strategy, phase11 its reduction, phase12 targeted linear
construction; phases1..4 belong to the reused stack construction.

## Isolated build, pins and independent replay

Stage the quoted-path local manifest and its exact source closure in a fresh
scratch tree; select it as that scratch tree's bootstrap/host/tools.trc only.
Do not replace protected or installed wiring. Every construction module remains
source authority; no runtime-private access or expanded host privilege is used.

```powershell
& $Start build invocation_event_candidate $Candidate
& $Start check invocation_event_candidate $Candidate $INVOCATION_EVENT_INPUT_PIN
& $Start build invocation_event_candidate_controls $Controls
& $Start check invocation_event_candidate_controls $Controls $INVOCATION_EVENT_CONTROLS_INPUT_PIN
& $Controls $Problem $Goals
& $Candidate $Problem $Goals $Out
& $Checker derivation "$Out/problem.trc" "$Out/goals.trc" "$Out/derivation.trc"
```

Derive **each program's own** INPUT_PIN from its build receipt and independently
verify it against the exact manifest/source closure/startup. Neither source-base
pin, HEAD, binary hash nor the other program's pin substitutes. Retain all exact
input/tool/product identities, settings, exits and failures. Require independent
exit0 and `!1 (format trame.derivation-result/1 released ~ status checked)` for
every mandatory selected shard; compare complete ordered inventory separately.

Required negative replay includes a used saved field/key premise, argument order,
alias readback, committed-versus-paid clock update, pre/post-commit fault state,
first-terminal preservation, omitted/reordered root and changed-goal bytes against
the unchanged problem. Mutate independently emitted inputs only with the proper
new binding where testing semantics, rather than confusing byte-binding rejection
with proof rejection. No build pin, control pass or replay outcome is claimed here.
