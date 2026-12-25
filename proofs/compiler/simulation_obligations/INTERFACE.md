# P59: conditional finite-history simulation obligations

Author sources only, unbuilt/untested by author. No proof derivations, new
kernel rules, evaluator, compiler safety or release authority. Earlier proof
components remain frozen except the owner's separately authorized one-space
P33/P46 corrections. This component selects P33 helpers read-only, with those
current bytes freshly pinned. No candidate proof/producer/checker internals
were inspected. All generated files belong in scratch, not Git.

## Commands, inputs and owner validation

From the original frozen repository root, not the scratch build stage:

```text
simulation_obligations dependencies NEW_DEPS.trc
simulation_obligations generate compiler.trc CODE NEW_DEPS.trc NEW_DIRECTORY
simulation_obligations compare compiler.trc CODE NEW_DEPS.trc DIRECTORY
simulation_cases
```

CODE is separately selected complete raw TCODE01 (e.g. code.words), not a
fragment, native image or silently substituted reconstruction. First compare
every byte with independent r_source_words, then decode every actual function,
block, instruction, operand/result and terminal payload through exact EOF.
Original/target opcode, qualifier, destination and ordered typed identities
are checked with frozen P33 decoding helpers. A reconstruction-only pilot is
only that; byte agreement supplies no producer provenance or semantic proof.

r_read_frozen reads every compiler.trc source, checks actual file hashes and
positive part boundaries. The original manifest's computed SHA-256 must equal
`1345b6e96ea9939645e591467bd791b960eaa0b415ad126abc4d30377727fdff`.
Dependency generation hashes the local host manifest, all selected modules
(including P33), and this INTERFACE.md. Generate/compare reconstruct the exact
canonical descriptor from those actual files; supplied bytes must match it.
Noncanonical dependency descriptors are rejected, not silently normalized.
Every consumed file is bound by actual byte count/hash, including the running
generator executable; no supplied count/digest grants credit. OS, loader,
startup compiler, kernel and tool admission remain explicit residual trust.

Copy the selected closure to private scratch and this local tools.trc to
scratch's bootstrap/host/tools.trc, never edit the shared host manifest.
Single-quoted paths and underscore program/group names preserve its grammar.
Use separately admitted start and absent product destinations:

```text
start build simulation_obligations NEW.exe
start check simulation_obligations NEW.exe SIMULATION_INPUT_PIN
start build simulation_cases NEW_cases.exe
start check simulation_cases NEW_cases.exe SIMULATION_CASES_INPUT_PIN
```

Use each distinct independently bound64-digit input-packet pin, not a product
digest or the other program's pin. Join/admit products before executing. Retain
input/tool pins, settings, commands, start/end/exits and complete diagnostics.
No author build/test results are claimed; all validation remains owner-run.

## Compact kernel roots: final interface for the proof author

`goals.trc` is the bare canonical list with exactly these two independent roots:

```text
!1 [[simulation-family-join [D H B]] [simulation-prefix-induction [D H B]]]
```

### simulation-family-join

D is nine Bools, oldest first: A,C0,C1,C2,C3,C4,C5,C6,Q. Thus A=v8,
Ck=v(7-k), Q=v0. H has exactly nine entries, in order:

1. A.
2. The following explicit balanced disjunction of seven cases:

```text
or(or(C0,or(C1,C2)),or(or(C3,C4),or(C5,C6)))
```

3. Through9: imp(and(A,Ck),Q), k=0..6 in order.

B is Q. The split at7 is3+4, at3 is1+2, and at4 is2+2. No unrestricted
Boolean split or silent completeness is used: orE requires the explicit H[1].
This is a generic logical entailment, not actual family preservation.

### simulation-prefix-induction

D has three entries: `[Nat [Map Nat Bool] [Map Nat Bool]]`, representing
horizon h, prefix predicate I and event predicate E. H has exactly two entries:

```text
read(I,n('0'))
all Nat (imp(lt(toZ(n),toZ(h)),
            imp(read(I,n),and(read(I,succ(n)),read(E,n)))))
```

B is the **combined** induction conclusion:

```text
all Nat (and(imp(le(toZ(n),toZ(h)),read(I,n)),
             imp(lt(toZ(n),toZ(h)),read(E,n))))
```

Exact compact sequent (no metanames or hidden definitions):

```text
[[Nat [Map Nat Bool] [Map Nat Bool]] [[read [v 1] [n '0']] [all Nat [imp [lt [toZ [v 0]] [toZ [v 3]]] [imp [read [v 2] [v 0]] [and [read [v 2] [succ [v 0]]] [read [v 1] [v 0]]]]]]] [all Nat [and [imp [le [toZ [v 0]] [toZ [v 3]]] [read [v 2] [v 0]]] [imp [lt [toZ [v 0]] [toZ [v 3]]] [read [v 1] [v 0]]]]]]
```

Inside each Nat binder, n=v0, h=v3, I=v2, E=v1. This is a genuine conditional
Nat-induction obligation over arbitrary finite horizons, not an assumption
that every prefix already satisfies I or that whole histories are equal.
At h=0 only the initial invariant is required; no event0 correspondence is
required. Both compact roots are uniform, small and independent; no proof node
from one is a circular premise of the other.

## Separately bound expanded OPEN obligations

The compact helpers do NOT close the concrete history joins. These independently
pinned, directly usable bare goal/problem pairs are emitted for attempted proof:

- `history-step-goals.trc` / `history-step-problem.trc`, root
  `simulation-history-step`.
- `history-instantiation-goals.trc` / `history-instantiation-problem.trc`, root
  `simulation-history-instantiation`.

Both have identical D and H, arities17 and11. Their complete sequents are
serialized, not replaced by prose or an accepted count. They remain explicitly
OPEN in schema.trc regardless of any compact-root success. The external manifest
pins each separate file and the roles table pins its exact path.

D ordered index0..16 (oldest first):

```text
0 h:Nat
1 S:[Map Nat Int]                 2 T:[Map Nat Int]
3 R:[Map [Tuple Int Int] Bool]
4 X:[Map Nat Event]               5 Y:[Map Nat Event]
6 TS:[Map [Tuple Int Event] Int]  7 TT:[Map [Tuple Int Event] Int]
8 OS:[Map Nat Int]                9 OT:[Map Nat Int]
10 PS:[Map Nat Nat]              11 PT:[Map Nat Nat]
12 DS:[Map Nat Bool]             13 DT:[Map Nat Bool]
14 FS:[Map Nat Event]            15 FT:[Map Nat Event]
16 SiteMap:[Map Nat Nat]
Event = [Tuple Nat Nat Int Bool Bool Nat]
         opcode site payload fault halt clock
```

Outside binders D[index] is v(16-index); under one Nat binder it is
v(17-index) and the step index n is v0. Nat ordering always uses toZ, never
an ill-typed integer comparison of Nat operands. No nested recursive definition
is supplied to the kernel: the following acyclic notation is fully expanded.

Notation:

- Related(n) = read(R,tuple(S[n],T[n])).
- terminal(e) = or(get(e,3),get(e,4)).
- Match(x,y) is balanced conjunction of six field equalities; for field1 only,
  compare `SiteMap[get(x,1)]` to get(y,1), not raw site-number identity.
- StepS(n) = eq(S[succ(n)],TS[tuple(S[n],X[n])]); StepT analogously.
- Active = not DS[n] and not DT[n]. Negation is imp(p,false).
- Case0 = Active and both event opcodes in8..30.
- Case1/2/3/4 = Active and both opcodes exactly4/5/3/33, respectively.
- Case5 = Active and each opcode is31 or32 (external-memory).
- Case6 = DS[n] and DT[n] (terminal stutter, not a new instruction opcode).

The cases are disjoint by typed opcode/flag tests. Their coverage is an
**explicit hypothesis**, not inferred from a snapshot or assumed silently.
An internal RETURN does not automatically mean whole-run halt: event flags,
actual call stacks and contracts must be instantiated/proved separately.

Invariant Inv(n), in exact balanced-conjunction component order:

```text
Related(n)
eq(OS[n],OT[n])
eq(PS[n],PT[n])
eq(DS[n],DT[n])
imp(DS[n],Match(FS[n],FT[n]))
imp(DS[n],and(terminal(FS[n]),terminal(FT[n])))
imp(DS[n],eq(get(FS[n],5),PS[n]))
imp(DS[n],eq(get(FS[n],2),OS[n]))
imp(DT[n],eq(get(FT[n],5),PT[n]))
imp(DT[n],eq(get(FT[n],2),OT[n]))
```

Every conjunction/disjunction with k components splits at floor(k/2),
recursively, preserving order. This applies to6/7/10-component expressions
as well as the public seven-case split.

H, exact index order0..10:

0. Initial Related(0), equal OS/OT at0, PS(0)=0, DS(0)=false, PT(0)=0,
   DT(0)=false, balanced in precisely that order. Initial first-terminal values
   are unconstrained: no terminal event has occurred.
1. Source laws, forall n, guarded by n<h, balanced clauses in this order:
   StepS(n);
   DS[n+1]=or(DS[n],terminal(X[n]));
   OS[n+1]=ite(DS[n],OS[n],get(X[n],2));
   PS[n+1]=ite(DS[n],PS[n],succ(PS[n]));
   FS[n+1]=ite(DS[n],FS[n],ite(terminal(X[n]),X[n],FS[n]));
   get(X[n],5)=PS[n+1];
   imp(DS[n],and(eq(S[n+1],S[n]),eq(X[n],FS[n]))).
2. The exact analogous target laws, using T,Y,TT,OT,PT,DT,FT.
3. forall n, n<h implies the explicit balanced or(Case0,...,Case6).
4. forall n, n<h implies both explicit disjunctions
   `terminal(X[n]) or not terminal(X[n])` and its target counterpart.
   These are actual orE premises; there is no unrestricted Bool-split rule.
5..10. For family k=0..5, forall n:

```text
imp(and(n<h,Related(n),StepS(n),StepT(n),Casek(n)),
    and(Related(succ(n)),Match(X[n],Y[n])))
```

These six facts are history-specific, guarded per-family conditional premises.
They are NOT unqualified forall-state preservation, entire-trace equality,
state safety, or the induction conclusion. The state transition equations are
per-side and independent. There is NO stutter-preservation hypothesis: it must
follow from current Inv, per-side retention laws and the Case6 flags.

The OPEN history-step B is:

```text
all Nat (imp(n<h,imp(Inv(n),and(Inv(succ(n)),Match(X[n],Y[n])))))
```

The OPEN history-instantiation B is:

```text
all Nat (and(imp(n<=h,Inv(n)),imp(n<h,Match(X[n],Y[n]))))
```

Non-circular composition/dependencies are recorded in schema.trc. The expanded
step still requires actual history laws and guarded family facts, with generic
family-join as a helper. Expanded prefix instantiation requires that step,
compact prefix-induction, and checked bindings of abstract predicate histories
I/E to Inv/Match. There is no lambda/comprehension or new map-existence rule:
those pointwise predicate-map bindings/existence are explicitly OPEN joins.
A proof of the compact conditional induction alone does not provide them.

## Genuine nonvacuity data

schema.trc includes a concrete horizon3 model, not an approved execution:

```text
S = [0,1,1,1]             T = [10,11,11,11]
X = [(8,0,7,false,false,1), (8,1,9,true,false,2), (8,1,9,true,false,2)]
Y = [(8,100,7,false,false,1), (8,101,9,true,false,2), (8,101,9,true,false,2)]
OS=OT=[0,7,9,9]           PS=PT=[0,1,2,2]
DS=DT=[false,false,true,true]
FS = [placeholder,placeholder,X[1],X[1]]
FT = [placeholder,placeholder,Y[1],Y[1]]
R true at (0,10),(1,11), false elsewhere; SiteMap(0)=100, SiteMap(1)=101.
TS is constant1, TT constant11; other SiteMap values may default100.
```

Each placeholder is explicitly stored in the serialized model. Histories are
finite prefixes of total maps: beyond the shown horizon use the final state,
observations, paid, done and first-terminal values and repeat the fault event.
This satisfies the per-side recurrence and stutter equations. The active
instruction case occurs at0 and1, with a successful then faulting step; step2
is retained-event stuttering. Other active cases have false antecedents in
this toy model, while inventory separately retains every actual program site.
Restricting to horizon0 witnesses the zero-event case without requiring an
invented terminal or event observation. The model asserts no actual compiler
input, memory grant or safety. Controls check its concrete recurrences and
success/fault/stutter fields, not a new evaluator for kernel expressions.

## Complete program inventory and artifact integrity

sites.trc derives encountered source AND actual target opcode counts, family
counts and totals by traversing all sites. It contains no expected41,906 total
or accepted supplied coverage count. Families cover only encountered opcodes;
unknown opcodes reject. Cold code is never exempted. Block rows retain part,
function ordinal/original offset, global block ID, block span, names, exact
parameter types, complete ordered original binding definitions and all sites.

Each site begins with its derived zero-based global source-site ordinal, then
preserves its original node/span/name, source/target opcode and
qualifier, actual first/past word indices, source/decoded destination or null
for terminal instructions, result types, original/decoded typed operands,
complete original instruction/terminal syntax and every validated actual
TCODE word in its interval. Nil operand tuples are represented explicitly.
Definition tables preserve register-to-original-binding identity.
The intended SiteMap binds each emitted source-site ordinal to its actual first
TCODE word index. Binding real trace IDs to that ordinal/word encoding is an
explicit OPEN instantiation obligation, not a name-only equality assumption. Exact
original bytes/partition and complete code role independently seal this map;
no symbolic goal closes its semantic interpretation automatically.

The first nine non-goal roles are originals, partition, compiler-manifest,
dependencies, generator, code, sites, shapes(schema.trc), roles. Each paired
problem is a bare list of ten `(bytes N name ROLE sha256 DIGEST)` records with
those nine roles in that order, then its exact goals bytes under name `goals`
LAST. No problem/verdict/derivation/proof role appears inside a kernel problem.
External manifest/roles bind compact and both expanded goal/problem pairs.
Roles are lowercase/digit/hyphen IDs<=96 bytes with alphanumeric ends, not paths.
Finalize all flat path entries and roles bytes, build one immutable nine-role
prefix per invocation, append each goals binding, then externally pin each
file. No circular self-pin and no cache across invocations. The manifest is
not its own artifact. Every output uses canonical compact bytes without LF.

Compare regenerates from actual originals/code/deps/tool, never from supplied
proofs or goal contents, and compares every file plus closed directory count.
It is one implementation's independent regeneration, not two audited generator
implementations. Metadata remains status open; no compact or expanded result
can substitute for actual state-history, family, terminal stutter/coverage,
caller/contract, event chronology, ownership/validity, observation/site-map and
progress instantiation obligations. No unconditional compiler proof follows.

Limits: original closure/code/deps4MiB each, tool32MiB, inventory64MiB, each
goals/schema record4MiB, exactly16 output artifacts including manifest. Host
allocation failure remains unresolved/failure. Bounded invocation lifetime is
required for intermediate allocations. Parsers must precede raw owners in
cleanup. Library si_bundle(c,frozen,actualCode,checkedDeps,toolBytes) assumes
inputs already authenticated by the CLI and returns role/path/bytes rows.
Controls supplied but UNRUN cover compact/expanded arities/canonical syntax,
all static families with a cold return, target mutation refusal and unknown
opcode refusal, problem role pins, and the explicit nonvacuity model.
All builds, controls, independent kernel typing/proofs and actual replay remain
owner-run, with failures retained. No release authority.
