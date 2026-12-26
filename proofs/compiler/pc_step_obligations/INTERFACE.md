# P138: independent current-transition PC factors

Source-only !s2 library and CLI. No derivation, evaluator, new rule, native
execution, checker modification or release authority. The author has not run
builds or tests. P126 `history-pc-local-preservation` (s4) and
`history-pc-prefix-alignment` (s5) remain OPEN. Replaying a different P138 root
does not identify it with either original root or close their composition.

## Owner reproduction

Copy the selected closure and local tools.trc to fresh private scratch, with
that copied manifest at scratch bootstrap/host/tools.trc. Original sources and
original manifest stay unchanged. Every manifest source path is single quoted.

```text
start build pc_step_obligations NEW.exe
start check pc_step_obligations NEW.exe STEP_INPUT_PIN
start build pc_step_cases NEW_cases.exe
start check pc_step_cases NEW_cases.exe CASES_INPUT_PIN
```

The two input pins are distinct program-specific independently computed source
pins, not candidate/product hashes. Run admitted tools at the original root:

```text
NEW_cases.exe
NEW.exe dependencies NEW_DEPS.trc
NEW.exe generate compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P126_DIRECTORY NEW_DIRECTORY
NEW.exe compare compiler.trc ACTUAL_COMPLETE_CODE NEW_DEPS.trc P126_DIRECTORY DIRECTORY
```

P126_DIRECTORY must be the exact original closed P126 output, including
generator.bin and dependencies.trc, not a proof-candidate directory. No proof,
verdict, derivation or new admission is read. P126 generator bytes are inert
retained evidence, not executed or trusted for semantics. Its independent
source/tool admission remains the owner's responsibility. Authentication here
comes from fresh regeneration, not an asserted origin or supplied digest.

`ps_read_p126` regenerates hp_dependencies at the original source root, compares
the received dependency bytes, runs read-only hp_bundle with actual originals,
actual CODE and retained P126 tool bytes, then compares every expected file and
the exact directory cardinality. A changed/omitted/same-count substituted file
refuses. An internally rehashed fabricated bundle cannot supply semantics:
every content artifact must equal the independent regeneration. Every retained
subject and P126 record keeps its exact original bytes, including any permitted
alternate input spelling. No reconstruction-only command is provided.

`r_read_frozen` independently parses and types all complete original parts and
positive partition boundaries; compiler.trc must have actual computed SHA256
1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff.
P126/P59 first compare all selected CODE bytes to independently reconstructed
words, then separately decode through the final sentinel and exact EOF. All
cold rows, aliases, operands, both directed IF arms, CALL/RET and terminals are
retained. Nothing filters by reachability. Native execution is not established.

Standalone library: `ps_bundle(c,frozen,code,regeneratedP126,deps,toolBytes)`.
As with P126, library callers must apply the CLI's frozen-manifest, dependency,
complete-CODE and incoming-directory gates first. No returned bundle is proof
acceptance. This profile covers one mathematical transition, not full runtime.

## Bound data and packaging

All incoming artifacts are retained under distinct `p126-` roles and prefixed
paths, in P126's original order. Original references inside those retained
records are not rewritten; the retained P126 roles table resolves that namespace.
Own dependencies and executing tool bytes follow. `step-cells-i.trc` contains
exactly ascending rows in [4096*i,min(N,4096*(i+1))), for derived N, with shape:

```text
[sourceSite actualFirstWord sourceCell targetCell]
Cell = [opcode fall GO true false callEntry caller destination]
```

The vectors project regenerated actual P126 `cells` at source indices
[2 4 6 8 10 12 14 16] and target indices [3 5 7 9 11 13 15 17]. Site/word and all
original identities/spans/arguments/conditions are retained in the P126 data.
Unused cells remain profile zeros, never credited as edges. This is projection
data, not a P136 finite-map theorem or a proof of interpreting arbitrary maps.

Common bindings end with step-link and the separately pinned step-roles table.
Then come goals-0/problem-0 through goals-19/problem-19 and manifest. Each goal
is bare `!1 [[ID [D H B]]]`, one mandatory singleton, never a wrapped map. Each
problem is the ordered actual common artifact reference array followed by exact
role `goals` last. No own problem, manifest, verdict or derivation is a problem
input. Retained P126 goals/problems are inert original subjects, not acceptance
dependencies. The manifest binds every preceding artifact, not itself. Common
byte counts/SHA256 are computed once per run in an immutable prefix; every
fresh compare independently recomputes them. Altered-byte controls recompute
directly. There is no cross-run cache or static hash substitution.

New generated ordinary records have canonical minimal quoting, one space,
byte-sorted map keys, and no final LF. Source files are LF UTF-8 without BOM.
No generated class-specific output is checked in. Ordinary generated/dependency
records and CODE are capped at 4 MiB; tool bytes at 32 MiB; retained binary
subjects at 64 MiB. Artifact sets are capped at 128 and source sites inherit
P126's 131072 cap. Overflow refuses, never truncates. Proof caps are unchanged,
including the 4 MiB body cap. No proof-size or replay claim has been measured.

## Exact term notation and main D

All macros below expand before kernel entry. `terms.trame` is the exact byte
construction. `andList`/`orList` use si_join midpoint balancing: for [a,b) the
split is a+floor((b-a)/2). A singleton is itself. Neg(P)=imp(P,-), Dec(P)=
or(P,Neg(P)); Nat comparisons mean Int lt/le of toZ operands. `eq` is ordinary
typed equality. Tuple fields are zero-based. There is no Boolean extensionality
axiom, implicit reduction or unrestricted Bool case rule.

```text
Frame = [Tuple Nat Nat Nat]             resume PC, caller ID, result destination
State = [Tuple Nat Nat [Map Nat Frame] Bool [Tuple Bool Bool Bool]
               Nat [Tuple Nat Nat] Nat]
        pc, depth, stack, done, exit(fault,halt,outerReturn), output,
        restored(caller,destination), tick
Cell  = [Tuple Nat Nat Nat Nat Nat Nat Nat Nat]

D = [A:[Map Nat Nat] S:State T:State CS:Cell CT:Cell
     bs:[Word 8] bt:[Word 8] rs:[Word 8] rt:[Word 8]
     qs:Nat qt:Nat js:Nat jt:Nat Snext:State Tnext:State]
```

Top-level v index for D position i is 14-i. Quantifiers lift all existing free
terms, including tuple/put/read terms, with binder-aware capture avoidance.
`Legal(p)=lt(toZ(p),toZ(n(N)))`, where N is freshly derived from hp_model's
complete original/selected inventory; no supplied count parameter exists.

`FrameRel(a,f,g)` is andList of four terms, in order: Legal(f.0),
eq(g.0,read(a,f.0)), eq(f.1,g.1), eq(f.2,g.2).
`StackRel(a,q,r,d)=all Nat. j<d -> FrameRel(a,read(q,j),read(r,j))`.
Unused total-map cells need not match.

`Inv(a,s,t)` is andList of EXACTLY eleven terms, in order:
Legal(s.pc); eq(t.pc,read(a,s.pc)); eq(s.field,t.field) for fields
1,3,4,5,6,7; Dec(s.done); Dec(t.done); StackRel(a,s.stack,t.stack,s.depth).
The eleven-term split is 5, then recursively midpoint. Full stack equality,
the successor invariant, selected successor equality and pop equality are NOT
premises.

For side z, let (s,c,b,r,q,j) be the corresponding six current arguments.
F(r)=or(eq(r,word8(1)),eq(r,word8(3))).
Halt(r)=or(eq(r,word8(2)),eq(r,word8(3))). Branch(b)=eq(b,word8(1)).
Outer=and(eq(c.0,n(3)),eq(s.depth,n(0))).
Returning=and(Neg(F(r)),Outer).
Terminal=or(F(r),or(Halt(r),Returning)). Tags outside 1/2/3 mean neither flag;
tag 3 retains BOTH flags. Every branch tag other than 1 selects FALSE.

`Next` has exactly P126 priority:

1. If done, return the ENTIRE current state, including stack and tick.
2. Else if Terminal, retain pc/depth/stack/restored; set done=+, exit=
   tuple(F(r),or(Halt(r),Returning),Returning), output=ite(Returning,q,s.output),
   tick=succ(s.tick).
3. Else done=-, exit=tuple(-,-,-), output unchanged, tick=succ(s.tick).
   RET(op=3) reads stack[j], resumes its pc, sets depth=j and restores its
   caller/destination; stack is unchanged. CALL(op=33) jumps to c.callEntry,
   pushes tuple(c.fall,c.caller,c.destination) at OLD depth, increments depth,
   retains restored. GO(op=4) jumps c.GO. IF(op=5) selects c.true/c.false with
   Branch(b). Other opcodes use c.fall. GO/IF/ordinary retain depth/stack/restored.

## Exact shared H and main B

`Other(op)=and(Neg(eq(op,3)),and(Neg(eq(op,4)),Neg(eq(op,5))))`.
`Edge(i)=and(Legal(CS.i),eq(read(A,CS.i),CT.i))`.
H has EXACTLY twelve slots in this order (zero-based):

```text
0  Inv(A,S,T)
1  eq(CS.0,CT.0)
2  imp(Other(CS.0),Edge(1))
3  imp(eq(CS.0,4),Edge(2))
4  imp(eq(CS.0,5),Edge(3))
5  imp(eq(CS.0,5),Edge(4))
6  imp(eq(CS.0,33),and(Edge(5),and(eq(CS.6,CT.6),eq(CS.7,CT.7))))
7  eq(Snext,Next(S,CS,bs,rs,qs,js))
8  eq(Tnext,Next(T,CT,bt,rt,qt,jt))
9  imp(and(Neg(S.done),and(Neg(TerminalS),and(eq(CS.0,3),Neg(eq(S.depth,0))))),
       eq(succ(js),S.depth))
10 same separate target guarded pop law
11 imp(Neg(S.done),andList([
       eq(F(rs),F(rt)), eq(Halt(rs),Halt(rt)),
       imp(eq(CS.0,5),eq(Branch(bs),Branch(bt))),
       imp(ReturningS,eq(qs,qt))]))
```

Numeric shorthand here expands to n('...'), word8 to word(8,'...'). The four
coupling terms split at 2. Crucially, fall/resume H2 applies ALSO to CALL.
Main ID `pc-step-current-preservation` has exactly this D/H and
`B=Inv(A,Snext,Tnext)`. Each Next occurs ONCE, in its own H equation, not in B.

### Mandatory singleton order

```text
0  pc-step-current-preservation
1  pc-step-saved-frame-push
2  pc-step-pop-depth-frame
3  pc-step-reduce-stutter
4  pc-step-reduce-terminal
5  pc-step-reduce-internal-return
6  pc-step-reduce-call
7  pc-step-reduce-go
8  pc-step-reduce-if-true
9  pc-step-reduce-if-false
10 pc-step-reduce-ordinary
11 pc-step-nat-trichotomy
12 pc-step-successor-injective
13 pc-step-byte-decisions
14 pc-step-guard-cover
15 pc-step-paired-terminal-cut
16 pc-step-witness-call
17 pc-step-witness-pop
18 pc-step-witness-fault-halt
19 pc-step-witness-stutter
```

Roots 0,3..10,14,15 share byte-identical D/H. No previously proved helper is
inserted into H. Any derivation must replay whatever lemmas it needs using
installed rules, with exact contexts and roots; a filename is not a lemma rule.

For roots 3..10, B is `imp(Guard(kind),and(eq(Snext,CaseS),eq(Tnext,CaseT)))`.
Case is the corresponding exact tuple described above, not a successor
invariant premise. These deliberately small reductions do NOT by themselves
prove preservation. Guard order is stutter, terminal, internal RET, CALL, GO,
IF true, IF false, ordinary. Stutter guard=S.done; terminal guard=
and(Neg(S.done),TerminalS). Others have outer guard
Active=and(Neg(S.done),Neg(TerminalS)) and then op=3/33/4, or
and(op=5,Branch(bs)), and(op=5,Neg(Branch(bs))), or
and(Other(op),Neg(op=33)), respectively. Return nonzero depth follows from
Active and op=3; it is not silently added as a safety premise. Root14 B is the
balanced eight-way disjunction of those guards. IF arms remain separate even
when their successor PCs coincide. No PC equality identifies a chosen arm.

Root1 D=[A,d,sq,tq,sf,tf] with sorts Map Nat Nat, Nat, two Map Nat Frame, two
Frame; H=[StackRel(A,sq,tq,d),FrameRel(A,sf,tf)];
B=StackRel(A,put(sq,d,sf),put(tq,d,tf),succ(d)).
Root2 D=[A,ds,dt,sq,tq,js,jt]; H=[eq(ds,dt),eq(succ(js),ds),
eq(succ(jt),dt),StackRel(A,sq,tq,ds)];
B=and(eq(js,jt),and(FrameRel(A,read(sq,js),read(tq,jt)),
StackRel(A,sq,tq,js))). Neither equality of pop depths nor live popped-frame
correspondence is an assumption. Root1 clips at successor depth; root2 clips
at the derived predecessor. Both keep all deeper, unused cells unconstrained.

Roots11..13 reproduce P126's mathematical helper sequents exactly, with NEW
IDs: closed all m,n. m<n OR (m=n OR n<m); [Nat Nat] with H=[succ(m)=succ(n)]
concluding m=n; [Word8] with empty H concluding
and(Dec(tag=1),and(Dec(F(tag)),Dec(Halt(tag)))). These are obligations, not
automatic decidability credits. They authorize no unrestricted Bool split.

Root15 B has terminal guard and andList in exact order: TerminalS=TerminalT;
successor field equalities 3..7; for each side, successor done=+ then successor
tick=succ(current tick); each of exit fields 0,1,2 equal separately. Thus it
retains both flags, outer-return, output and restored data and charges both
sides, including simultaneous fault/halt. It assumes no desired flags/result.

Roots16..19 have D=[A0:Map Nat Nat,Q0:Map Nat Frame,Q1:Map Nat Frame], empty H.
Construct A=put(put(A0,0,7),1,9), and on each side put at stack index0 the frame
(resume1/9,caller2,destination3). All four are universal constructive local
witnesses, no favorable-input gate: andList of all TWELVE instantiated H
terms, the applicable guard, then the successor invariant. Source PCs are
0 (CALL), then 1; target PCs 7, then 9. CS/CT all edge fields1..5 are 1/9,
caller2,destination3. CALL has opcode33/depth0/tick5, internal RET opcode3/
depth1/tick6, fault+halt opcode3/depth0/tick7, stutter opcode3/depth0/tick8.
Conditions are tag1, status tags 0,0,3,3; output4, return tokens6, pop0,
restored(2,3). Stutter prestate has done=+ and exit=(+,+,-); earlier prestates
have done=- and empty exit. Successors are explicit case tuples, NOT Next
expressions chosen to make H7/H8 reflexive. This is an abstract successful
CALL -> internal RET -> fault/halt -> full stutter prefix. Legal witness PCs
require N>=2, which is independently checked. No actual-site reachability or
actual runtime history is claimed by this local model.

## P126 premise correspondence and OPEN joins

At a P126 cut n<h with I(n), instantiate S=PS[n], T=PT[n], each Cell by the
actual row projections, b/r/q/j by the corresponding current history reads,
Snext=PS[succ(n)], Tnext=PT[succ(n)]. Then H0 is current I(n), H1 requires
P126 H2's two lookup clauses PLUS the lookup agreement conclusion of s3,
H2..H6 are the five applicable P126 H2 cell clauses, H7/H8 are P126 H3/H4,
H9/H10 are P126 H5/H6, H11 is P126 H7 after eliminating the already supplied
cut/pre-invariant antecedents. No history is repeated inside the local context.
Finite-map interpretation/H1/H2 instantiation belongs to P136 and remains
separate: this component neither proves it nor relies on a claimed result.

The following are independently OPEN: exact cell/map interpretation from all
retained concrete rows; pointwise binder-safe substitution and local-to-P126-s4
composition; full P126 s4; initial-case and induction assembly into P126 s5;
physical state/stack/pointer/alias and local-bank representation; actual
instruction and terminal/event/payload encoding; P59/P111 observation bridge;
caller/contracts, validity/ownership, hook/exhaustion/fault/charge/commit and
progress. This component adds no premise claiming any of them, no assumed
post-invariant, and no authority to infer their proofs from local agreement.

## Authored controls, not author-executed results

The cases command supplies synthetic complete typed CODE (including cold
GO/IF and same-label IF arms), checks every Cell projection, shared contexts,
side-distinct transition equations, all root/shard IDs, canonical exact problems
and bindings, capture-aware lift, constructive witness structure and input
mutations. It rejects bad projection shape/side, changed cold CODE/EOF,
changed paired inputs and artifact roles/path aliases. These are structural
controls, never a proof checker or a substitute for kernel replay. The owner
must build/admit both programs, run controls, generate/compare with the actual
selected complete CODE and P126 original output, then attempt all mandatory
singleton roots independently under unchanged caps. Reuse no result across
changed byte bindings. Failures remain unresolved, not impossible or accepted.

For filesystem refusal checks, the owner should use disposable copies, never
alter the retained original: omit a P126 file; replace one expected filename
with an unexpected filename at the same count; flip an original/cold cells
byte; swap the two IF arm fields; change a supplied dependency byte; append
one CODE byte; alter an emitted goal/problem role or digest. The same generate
or compare command must refuse each altered input/copy. Regenerate clean inputs
between independent mutations. In-memory controls do not pretend to execute
these filesystem integration checks or authenticate the retained executable.
