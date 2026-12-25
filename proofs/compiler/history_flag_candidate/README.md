# Universal history-tag candidate construction (P102)

Untrusted Trame !s2 constructor for the public P59/P75 history contract,
compiler base `6080ea2d874b780df47a1633ca994de011b37029`. Only this folder
was edited. No build, test, controls, generation or kernel replay was run by
this writer. No .trame-build process was started. Only public INTERFACE.md
contracts and reusable production/data helpers were read; no independent
generator/checker implementation was inspected.

P101's final public seven-shard formulas are now relayed. This revision
reconciles free Word8 domains, Boolean eq iff laws, right-associated combined
decidability and closed tuple witnesses. No selected artifact bytes or replay
were provided/run here; exact integration remains independently pending.
No alternate input goals or privately generated artifacts are checked in.

## Supervisor diagnostic and source-only correction

Supervisor reported both builds stopping with host error 23, module 17,
byte 9573 in the prior 12,346-byte generate.trame. The outer tag theorem
specialization and the nested representation-equation loop both declared
`instance`. They now use distinct `tag_instance` and `field_instance` names.
The local source review also separated join-branch versus union-negation
bindings, random-control versus final-attempt ownership names, and named the
initial equation/prefix-bound proof distinctly from primitive operators.
Owned declarations/calls were reviewed for arity and enclosing-scope shadowing;
no proof formulas, premises, rule arities, caps or statement matching changed.
This is not a successful build/check/replay report. Supervisor rebuilds of
both commands and all affected checks remain pending.

## Commands and binding

```text
history_flag_candidate PROBLEM GOALS NEW_DIRECTORY
history_flag_candidate_controls PROBLEM GOALS
```

Library r_sc_package(c,problemRaw,goalsRaw) borrows immutable inputs and
returns separately owned [problem,goals,derivation] buffers. Drop once using
r_sc_package_drop (nil allowed). Shared scalar records/data factories are
reused read-only, not scalar proof generation. Original problem/goals bytes,
legal spelling, whitespace and final LF are copied unchanged. The actual
problem is bound into a canonical complete trame.derivation/1 with no final
LF. IDs/order and exact root sequents are retained, not rewritten or selected.
A single unsupported root refuses the WHOLE package before output.

The local quoted-path manifest is NOT installed host wiring. No checker,
proof evaluator, inference oracle or new kernel rule is selected/implemented.
Constructors only emit candidates for independent replay. CLI construction
precedes fresh-directory creation; original identities/bytes are checked
before/after writes and all three outputs are read back. Require successful
complete flushed receipt; partial/complete output after failure is unusable.
Use private quiescent paths; privileged path replacement is not covered.
Exit 4 invalid input/binding, 5 unsupported/resource/internal, 6 I/O.

## Tag profile: no lost simultaneous terminal states

Tag is Word8. F(t)=or(eq(t,word8(1)),eq(t,word8(3))) and
H(t)=or(eq(t,word8(2)),eq(t,word8(3))). Terminal is or(F(t),H(t)).
Tag 1 is fault only, 2 halt only, 3 BOTH, and every other tag is neither.
P59 has separate Bool fault/halt fields and does not exclude both; no priority
or mutual-exclusion premise is inserted. These are mathematical representation
predicates, NOT claims about native/interpreter/runtime status encodings.

Let N(P)=imp(P,false), Dec(P)=or(P,N(P)),
Pair00=and(N(F),N(H)), Pair10=and(F,N(H)),
Pair01=and(N(F),H), Pair11=and(F,H).

Three selected arbitrary-tag templates have D=[[Word 8]], H=[], t=v0:

0. `history-flag-tag-pair-status`: balanced conjunction
   and(and(eq(Pair00,N(M)),eq(Pair10,t=1)),
       and(eq(Pair01,t=2),eq(Pair11,t=3))),
   with M=or(t=1,or(t=2,t=3)). These iff laws are Boolean eq, NOT Same.
1. `history-flag-tag-terminal`: eq(or(F,H),M).
2. `history-flag-tag-decidability`:
   and(Dec(F),and(Dec(H),Dec(or(F,H)))). No premises.

For each template the constructor first proves its universal Word8 closure
STANDALONE in empty D/H: exactly 256 ascending closed eval premises followed
by enum. It then lifts that closed theorem into the selected free Word8 D and
uses allE at t. Every unsigned byte value is present; none is sampled.
History proofs reuse ONLY the closed combined-decidability theorem, lifted
through their actual D/H and allE-specialized at an arbitrary raw map read;
two andR nodes extract terminal decidability. Expanded histories are never
copied into any of the 256 closed instances. No map/history enumeration or
arbitrary Bool split is introduced.

3. `history-flag-four-witnesses`: D=[],H=[]; one closed eval proves the exact
balanced conjunction of four tuple equalities
(F(word8(k)),H(word8(k)))=(false,false),(true,false),(false,true),(true,true),
for k=0,1,2,3 in order. These are closed equalities, NOT existential goals or
execution witnesses. They show support for all four mathematical flag pairs.
Old provisional universal-root/Same-iff/existential shapes are now refused.

## 4. history-flag-original-h4

D is exactly P59's 17-sort D extended by RX,RY : Map Nat Word8. Original
horizon, maps and Event=[Tuple Nat Nat Int Bool Bool Nat] are preserved.
In a Nat binder: n=v0, h=v19, X=v15,Y=v14,RX=v2,RY=v1,
DS=v7,DT=v6. Nat comparisons use toZ, never ill-typed direct Int order.

H has ONLY these four universally guarded Bool equations, in order:
X.fault=F(RX[n]), X.halt=H(RX[n]), Y.fault=F(RY[n]), Y.halt=H(RY[n]);
each is all Nat (imp(n<h,equation)). No per-side flag equality, initial/update
law, flag decidability or actual-execution premise is added to this root.

B is exactly the lifted original H4 form:
all Nat (imp(n<h,and(Dec(or(get(X[n],3),get(X[n],4))),
                       Dec(or(get(Y[n],3),get(Y[n],4)))))).

Each side instantiates the closed combined-decidability theorem and extracts
terminal decidability at its arbitrary raw read;
allE/impE recover the guarded original field equations. Explicit reverse
Bool equality substitution transports tag-predicate decidability to the ACTUAL
original fields, then andI/impI/allI close H4. No field is replaced in the
selected statement, and no success is claimed outside the stated interval.

## 5/6. history-flag-source-done-prefix / history-flag-target-done-prefix

Each exact supported goal has the SAME D and six original hypotheses:
[originalInitial, correspondingFullSideLaw, theFourRepresentations]. B is
all Nat (imp(le(toZ(n),toZ(h)),Dec(read(DS_or_DT,n)))).
This is inclusive at the arbitrary horizon, including the initial prefix.

The initial conjunction must contain eq(done[0],false). The corresponding
full per-side law must be all Nat (imp(n<h,balancedClauses)) and contain the
EXACT original update eq(done[succ(n)],or(done[n],terminal(X_or_Y[n]))).
Conjunction association and unrelated clauses are preserved: constructors
select the needed facts without changing H. The adapter does not authenticate
that these received H0/H1 bytes are the independent author's original P59
clauses; that exact-source/selection check remains mandatory. It can also
prove a synthetic mathematical sequent with those same sufficient facts,
without granting it source authority.

A genuine Nat ind proves P(k)=imp(k<=h,Dec(done[k])):

* Base: closed Dec(false), transported through the original initial Bool
  equation, then discharge the bound. No equality is inferred from orders.
* Successor: lift all ORIGINAL H under the fresh Nat, append ONLY P(k), then
  assume succ(k)<=h. Checked lin candidates with coefficient one/slacks 1
  and 0 derive k<=h and k<h respectively. The IH supplies Dec(done[k]);
  the standalone tag theorem plus original guarded representations supply
  Dec(terminal[k]). Actual Dec premises are eliminated with orE to derive
  Dec(or(done[k],terminal[k])). The full per-side update transports this to
  done[succ(k)]. Local LT and successor-bound assumptions are discharged;
  ind closes every prefix, not a sampled horizon or assumed induction result.

No decisiveness premise appears in the root H. No flag equality across sides
or actual-run state is assumed. The proof does not establish updates or
representations for a concrete executable. In particular P59 H3 alignment,
family coverage, state relation, histories, chronology, grants, provenance,
actual runtime encodings and global safety/refinement/release remain OPEN.
Nonvacuity of the full selected initial/update/representation context also
needs the independent history model; tag witnesses alone do not prove it.

## Supervisor build, pins and replay

Follow ../generator/README.md's private scratch-tree procedure: freeze/copy
exact selected relative sources, place this manifest at
scratch/bootstrap/host/tools.trc, and freeze startup/settings. Do not edit
shared host wiring. Keep the separately trusted checker outside this closure.

```text
START build history_flag_candidate NEW_EXECUTABLE
START check history_flag_candidate NEW_EXECUTABLE INPUT_PIN
START build history_flag_candidate_controls NEW_CONTROLS
START check history_flag_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc
NEW_EXECUTABLE SELECTED/problem.trc SELECTED/goals.trc NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

Obtain independent program-specific INPUT_PIN and CONTROL_INPUT_PIN from
build receipts and bind each to its frozen manifest/selected closure. Neither
HEAD, source-base pin, executable digest nor the other program's pin substitutes;
no pre-build pin is fabricated. Startup/compiler/host/OS remain trust inputs.
First require P101's independent original-history/source/representation and
problem-selection checks, then replay exit 0 with format
trame.derivation-result/1, status checked, released ~. No construction receipt
substitutes. Large aggregate selections may require independent rebinding
into shards; this tool does not filter or reshard selected inputs.

## Controls, refusals and limits

Unrun controls cover the seven final template families, deterministic separately owned
buffers, exact original byte/problem binding and no final LF. Synthetic done
fixtures use just their explicit sufficient initial/update facts; they are
NOT P59 source evidence. Negative cases cover missing representation fields,
extra assumed done-decidability, unsupported universal predicates, malformed
transport and missing goals binding. Sixteen seeded pseudorandom IDs exercise
independent rebinding and stale bytes. These controls construct candidates,
not proof verdicts or an evaluator. Host harness still owes existing-output,
missing/changed originals, write/read/close/flush, stdout, interruption,
full-history nonvacuity and exact final-artifact regressions.

Independent negative: copy a universal tag-pair derivation to scratch and
mutate its closed tag-3 status instance so the Pair11 iff comparison uses
tag 2 instead of tag 3, keeping that local empty context. Replay must reject
the false eval with proof.eval. Also omit
one ascending enum premise: reject proof.enum. Appending a byte to goals
without rebinding must reject exact binding, not budget exhaustion.

Inherited limits: 1..512 ordered unique goals, 32768 proof nodes, 2000000
charged work units, 128-container nesting, 4 MiB each input AND complete
wrapped output; arena/parser limits also remain. Registered package/CLI state
is cleaned on ordinary failure. Transient numeric/data/control exceptions
have no proved strong recoverable-OOM guarantee: resource failure is fatal
for the attempt; discard process/outputs. No allocator, lifetime, timing,
actual execution or release theorem is claimed. No checks were run here.
