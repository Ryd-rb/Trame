# Successful-cut control/event candidates (P109)

Untrusted Trame !s2 constructor for the P108 final contract, frozen compiler
base `6080ea2d874b780df47a1633ca994de011b37029`. Only this folder was edited;
P102 and all prior work remain untouched. No build, test, controls, candidate
generation or replay was run by this writer. No independent obligation/checker
implementation was inspected. P108's final six singleton shapes/IDs have now been relayed and reconciled.
Exact selected byte compatibility and all replay results remain pending.

## P109-01 supervisor diagnostic and source correction

Supervisor reported both builds stopping with host error 6, module 18, at
byte 11371 (EOF) in the prior 11,373-byte generate.trame. Quote-aware static
inspection located an unclosed NV-selection loop near EOF. That loop now
uses explicit multiline forms with its missing closing bracket restored.
The static source review also covered the other P109 files' delimiters,
quotes, local/enclosing names and direct call arities. No statement, premise,
proof rule, cap or selected-root association was changed by this correction.
No build, test, candidate execution or kernel replay was run by this writer;
this is source evidence only, not a successful reconstruction/check result.
Supervisor rebuild and exact six-shard replay remain required.

## Commands and binding

```text
control_event_candidate PROBLEM GOALS NEW_DIRECTORY
control_event_candidate_controls PROBLEM GOALS
```

Reusable API is the shared r_sc_package(c,problemRaw,goalsRaw), borrowing
immutable inputs and returning separately owned [problem,goals,derivation].
Drop once with r_sc_package_drop (nil allowed). Scalar record and byte/data
factories are reused read-only, not scalar proof generation. Original
problem/goals bytes, spelling/whitespace/final LF are copied unchanged. The
actual problem bytes are bound into a canonical complete trame.derivation/1
with no final LF. Selected IDs/order and exact root sequents are preserved.
Any unsupported member refuses the WHOLE package before output; no filtering,
new assumptions, statement weakening or local goal selection occurs.

The quoted-path manifest is local, NOT installed host wiring. No checker,
proof evaluator, inference oracle or new kernel rule is selected/implemented.
CLI construction precedes fresh-directory creation; originals' bytes and
file identities are checked before/after writes; all three outputs are read
back. Require the complete successfully flushed candidate-only receipt.
I/O failure may leave partial/complete unusable output. Use private quiescent
paths; privileged concurrent replacement is not covered. Exit 4 invalid
input/binding, 5 unsupported/resource/internal, 6 I/O.

## Six final singleton mathematical roots

Adapters compare exact D, ordered H and B, not trusted IDs. Domains are the
public GO eleven-sort or IF seventeen-sort lists in P108's proposed contract.
Nat/Int/Bool/Word128 distinctions and original incoming variable order remain
exact. Source guard Ps is eq(gs,word128(1)); target Pt is N(eq(gt,word128(0))).
There is no assertion that arbitrary raw words implement the same predicate.

* `control-event-go`: two SiteMap bindings, the payload equality, clock
  equality and both eq(activeFlag,false) hypotheses, exactly in contracted order.
  Independent opcode-4 Event tuples; arm ordinal 0 on both sides; direct next
  labels; no guard or branch premise.
* `control-event-if-true/false`: current-site and BOTH successor SiteMap
  bindings, eq(Ps,Pt), BOTH OPEN per-arm payload equalities, eq(cs,ct), both
  active-false equations and the GIVEN Ps/N(Ps), exactly in contracted order.
  Independent opcode-5 events select their payload, arm ordinal and next
  label according to their respective actual guards.

Each B is the P59-balanced conjunction of the seven clauses, in this order:
(1) arm identity; (2) mapped selected next-PC identity; (3) exact P59 six-field
Match_M on the independently constructed Event tuples; (4/5) each updated
or(done,terminal(Event)) equals false; (6/7) each event clock projection is
its OWN succ(inputClock). The Match conjunction is separately P59-balanced;
ONLY field 1 is mapped through M. Its payload is Int and its clock is Nat.
No cross-side active equality or selected-event equality is assumed.

## Direct proof construction

No saturation, unrestricted Bool split, enumeration or general search is used.
All matching happens before any proof node is emitted.

* GO clauses use the precise SiteMap/payload hypotheses. IF transports the
  GIVEN Ps or N(Ps) through the explicit Bool equality Ps=Pt using subst,
  then installed branch proves BOTH selectors take the same ordinal. Each
  selected next-PC/payload proof consumes only its corresponding per-arm
  binding, while the other root hypotheses remain present unchanged.
* Tuple proj exposes each of the six independently constructed Event fields.
  Site/payload/clock equations compose through equality substitution. Clock
  congruence uses only the explicit input-clock equality and succ; each own
  clock observation is also a separate direct projection, not erased by Match.
* Active-false equations and the successful-cut false fault/halt fields
  reduce each updated done formula to its exact closed false expression;
  the resulting eval is transported back through the actual equations.
* Arm, next-PC and Match observations are NEVER conflated, even when labels
  happen to be equal under a valuation. Backward substitutions lift all old
  free variables under their fresh binder. These fixed root terms have no
  quantifier binders. Identity component cases avoid creating unused
  reflexivity candidates; there is no sweeping proof-search DAG or new rule.

The cut proofs emit hyp, refl, subst, branch, proj, andI and closed eval;
the final NV constructors additionally emit someI.
Proofs are untrusted candidates until exact independent typing/inference
replay, including complete ordered-root closure, succeeds.

## Final root IDs, counterexample and nonvacuity

The six singleton profiles in fixed numeric order are:

```text
0 control-event-go
1 control-event-if-true
2 control-event-if-false
3 control-event-arm-counterexample
4 control-event-nv-true
5 control-event-nv-false
```

The first three cut constructors are unchanged by this reconciliation. IDs are
copied from the selected input; exact full sequents, not a trusted name or
supplied verdict, control construction. No different sequent is substituted.

The counterexample now has D=[Nat], H=[], arbitrary q=v0, and EXACT B:

```text
and(eq(ite(true,q,q),ite(false,q,q)),
    Not(eq(ite(true,n(0),n(1)),ite(false,n(0),n(1)))))
```

Both destinations equal the same arbitrary q, without a label inequality or
fixed-PC restriction, while source/target arm ordinals remain 0/1. The proof
uses explicit literal-guard branch steps and equality transport for the
q-dependent first leaf; only the distinct-arm second leaf is a closed eval.
It does NOT attempt to eval a formula containing free q or add an arm field
to the P59 Event. Equal next PCs/Match cannot alone identify an arm.

NV roots have D=[], H=[], EXACT B=some Word128(some Word128(balance6(L))).
Inside both binders gs=v1, gt=v0; Ps is eq(gs,word128(1)) and Pt is
Not(eq(gt,word128(0))). Es/Et are independently constructed opcode-5 tuples
with site Nat0, respective ite(Ps/Pt,z7,z9) Int payloads, false fault/halt and
succ(Nat0) clock. The six leaves, in exact balanced order, are:

1. eq(Ps,Pt)
2. eq(Ps,true) or eq(Ps,false), respectively (an equality, NOT Not(Ps))
3. eq(get(Es,2),get(Et,2))
4. Not(or(get(Es,3),get(Es,4)))
5. Not(or(get(Et,3),get(Et,4)))
6. and(eq(get(Es,5),Nat1),eq(get(Et,5),Nat1))

The true proof chooses both words1; the false proof both words0. A closed eval
proves the fully opened six-leaf body, followed by two exact someI nodes.
The inner witness keeps gt bound while gs is the chosen constant; the outer
someI then closes gs without capture. No arbitrary Boolean split, universal
Word128 enumeration or actual-runtime payload codec is introduced.
The old closed fixed-next counterexample and simple guard-only witness shapes
are now unsupported, not retained as substitute selected goals.

Full cut contexts also have ordinary concrete mathematical valuations:
matching per-arm Int payloads, clocks0, done flags false, and consistent map
bindings sc->tc, s0->t0, s1->t1. Equal source sites require agreeing target
bindings as in the actual decoded inventory. This explanation is not a new
kernel map-existence rule or a proof of source/execution reachability.
The common NV payloads 7/9 are witness constants only. Neither NV root grants
credit to a literal-impossible actual arm or establishes a real state trace.

## Trust and OPEN links

P59 Event=[Tuple Nat Nat Int Bool Bool Nat] has NO next-PC or arm field, and
state is opaque Int. No payload codec, state projection, actual transition,
ISA effect, native layout, caller/contract, event chronology, ownership/grants,
site/control alignment, reachability, exhaustive branch coverage or release
is established here. P25 guard alignment and P25/P56 per-arm payload transport
remain conditional explicit premises, not facts established by this library.
Successful-cut false fault/halt fields do not establish that actual executions
cannot fault. No physical observation, source-to-term translation or global
history is certified. Final P108 inventory must separately resolve each
successor's first instruction/terminal row, retain both arms including aliases
and cold/self/back/forward edges, preserve originals/spans/operands and bind
actual artifacts; no supplied table/digest/verdict is consumed as authority.

## Supervisor build, pins and replay

Follow ../generator/README.md's private scratch-tree procedure: freeze/copy
exact selected relative sources, place this manifest at
scratch/bootstrap/host/tools.trc, freeze startup/settings and keep the
separately trusted checker outside the construction closure. Do not edit the
shared manifest or protected wiring.

```text
START build control_event_candidate NEW_EXECUTABLE
START check control_event_candidate NEW_EXECUTABLE INPUT_PIN
START build control_event_candidate_controls NEW_CONTROLS
START check control_event_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS SELECTED/problem.trc SELECTED/goals.trc
NEW_EXECUTABLE SELECTED/problem.trc SELECTED/goals.trc NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

Obtain independent program-specific INPUT_PIN and CONTROL_INPUT_PIN from
build receipts; bind each to its frozen manifest/selected closure. Neither
HEAD, source-base pin, executable digest nor the other program's pin substitutes;
no pre-build pin is fabricated. Startup/compiler/host/OS remain trust inputs.
First require P108's independent source/inventory/problem/nonvacuity checks,
then replay exit 0 with format trame.derivation-result/1, status checked,
released ~. Construction receipts or favorable controls cannot substitute.

## Unrun controls and resources

Controls accept a compatible selected input and construct all six final
families, including the arbitrary-Nat counterexample and nested NV witnesses. They exercise deterministic
separately owned mutable outputs, original bytes/problem binding and no final
LF. Negative cases remove an actual per-arm payload premise, remove the IF
branch premise/add an extraneous GO premise, replace the post-clock with the
pre-clock, supply malformed input and omit final goals binding. Sixteen seeded
pseudorandom IDs exercise independent rebinding and stale bytes. This is
candidate-construction/lifecycle checking, NOT proof evaluation or a verdict.
Supervisor still owes original-change, existing-output/missing-file,
write/read/close/flush, stdout, interruption, cache/closure and exact-artifact
regressions. Exact selected-byte replay remains pending; no controls ran here.

Independent negative: copy the arbitrary-Nat counterexample derivation to
scratch and change the distinct-arm eval leaf so its false branch ordinal is
Nat0 instead of Nat1, retaining D=[Nat], H=[]; reject with proof.eval.
For NV-true, change only its chosen gt word1 to word0 in the closed eval body,
leaving the selected B and someI witnesses unchanged; reject proof.eval. Also
append a byte to goals without rebinding: reject exact binding, not budget
exhaustion. No negative variant is claimed replayed.

Inherited caps: 1..512 ordered unique goals, 32768 proof nodes, 2000000 charged
work units, 128-container nesting, 4 MiB each input AND complete wrapped output;
arena/parser bounds remain unchanged. Registered package/CLI state is cleaned
on ordinary failure; inherited/transient exceptions have no proved strong
recoverable-OOM contract. Resource failure is fatal to the attempt; discard
process/outputs. No allocator, lifetime, timing or release theorem is claimed.
