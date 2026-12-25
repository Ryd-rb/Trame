# Native whole-slot Boolean candidate construction (P82)

Untrusted Trame !s2 candidate constructor for the relayed P81 whole-slot
Boolean representation v1, compiler base
`6080ea2d874b780df47a1633ca994de011b37029`. Only this folder was edited.
No build, controls, generation or independent replay of this revision was run
by this writer. No independent generator/checker implementations were read.
No protected compiler/checker/host wiring or prior proof scope was changed.

## Interface and closure

```text
native_bool_candidate PROBLEM GOALS NEW_DIRECTORY
native_bool_candidate_controls PROBLEM GOALS
```

`r_nb_package(c,problemRaw,goalsRaw)` borrows immutable bytes and returns
three separately owned buffers [problem,goals,derivation]. Drop once using
r_sc_package_drop (nil allowed). Original problem/goals bytes are copied
unchanged, with exact received whitespace/spelling/final LF. The complete
canonical derivation binds the actual problem and has no final LF. Selected
IDs/order/contexts/conclusions are not rewritten or chosen by this tool.
An unsupported selected root refuses the WHOLE package before output.

The local quoted-path manifest reuses scalar records and byte/data factories
read-only, not scalar proof generation or a prior standalone entry. The
package adapter reuses those factories and original binding/lifecycle logic,
adding a producer-side root-closure compaction before serialization. No
oracle, proof-inference checker, proof evaluator, P62 entry or new kernel
rule is selected/implemented. Existing scalar prefixes in shared diagnostics
do not select scalar goals or grant authority.

CLI construction precedes fresh-directory creation; original file identities
and bytes are revalidated before/after writes; all three writes are read back.
Require the complete successfully flushed candidate-only receipt. Partial or
complete output left by I/O failure is not success. Use a private quiescent
parent; privileged concurrent path replacement is not proved safe. Exit 4
invalid input/binding, 5 unsupported/resource/internal, 6 I/O.

## Mathematical profile and supported families

Use exactly P81's macros W(k)=word64(k), N(p)=imp(p,false),
Same(p,q)=and(imp(p,q),imp(q,p)), and
Canon(b,L,H)=or(and(N(b),and(eq(L,W0),eq(H,W0))),
                 and(b,and(eq(L,W1),eq(H,W0)))).
All variables are de Bruijn depths in the relayed oldest-first D.

Structural adapters now cover the common 31-root family:

* High-zero and L=ite(b,W1,W0) from one Canon; whole-Word64 TEST false/true
  guard correspondence in Same form, either direction/order. The earlier
  full-pair-zero variants and individual implications are also accepted.
* `bool-eq-injective`: two Canon facts, concluding
  Same(and(eq(AL,BL),eq(AH,BH)),Same(a,b)), including BOTH limbs.
* `bool-copy`: whole-pair read-after-put at the identical Nat destination,
  using the precise Map Nat (Tuple Word64 Word64) contract.
* `bool-select`: three Canon facts; output logical ite(p,a,b), with BOTH
  lanes selected by eq(PL,W0) in the exact reversed BL/AL and BH/AH order.
* `bool-write-true/false`: D=[Bool], with the GIVEN b or N(b), synthesizing
  concrete one/zero low and zero high. No arbitrary Bool split is assumed.
* All 16 AND/OR/XOR/Bool-EQ bit cases, using two Canon facts plus the GIVEN
  genuine logical case for each input. Arithmetic lows are exactly:
  wrap64(x*y), wrap64(x+y-x*y), wrap64(x+y-2*x*y), and
  ite(eq(XOR_low,W0),W1,W0), x=uint(AL),y=uint(BL).
* INV's two logical input cases: Canon(N(b),wrap64(1-uint(L)),W0), modeling
  masked NOT/zero-high rather than arbitrary word complement.
* Closed canonical false/true witnesses and EXACT P81 low-byte/high-lane
  counterexamples, including noncanonicality and whole-pair inequality.

Matches use exact D, ordered H and B, not trusted goal names. No ambient
premise is added, dropped or independently asserted. Other representation
layouts, root connectives/association, unlisted effects or extra assumptions
are refused. This is a bounded constructor, not a complete solver. Any exact
P81 root mismatch or search/resource failure remains unresolved for replay.
The first-four-root table in the relayed text was partly truncated; adapters
therefore include each described correspondence, its swapped Same form and
its individual directions, without claiming the missing text was inspected.

## Construction, not inference validation

Canonical inputs are split only through their GIVEN disjunctions with orE.
Local contradictory arms are discharged, not used as vacuous root contexts.
Root models exist with each input false/(W0,W0) or true/(W1,W0), respecting
any explicitly given bit case. Full state nonvacuity still needs independent
establishment; no counterexample is executed machine code.

Propositional constructor search only builds hyp/and/imp/or/absurd rule
applications from current hypotheses; it never concludes eq(p,+) from p.
Its bounded forward construction and hypothesis-disjunction cases do not
introduce arbitrary Bool cases. Arithmetic effects become closed eval lemma
candidates ONLY after actual canonical word equalities replace incoming
low limbs with W0/W1. Case-consistent logical outputs are separately derived;
inconsistent canonical children close by the explicit opposing logical facts.
No arbitrary Word64 enumeration, equality-from-order rule, source-result
assumption, nonlinear universal proof or imported evaluator is used.

Word transport uses refl/subst with explicit fresh-binder shifts. Copy uses
lookup/proj and equality transport; SELECT uses actual Canon(p) arms and
branch on the full-word zero comparison, transporting all three components.
Pair injectivity uses all four Canon input cases: same bits construct both
limb equalities, different bits derive the necessary contradictions and
logical implications. Same is propositional equality, not Bool extensionality.

Search can create unused tentative factory nodes. package.trame retains
exact ordered-root transitive closure and remaps earlier references before
serialization; it checks no inference and emits no verdict. The construction
cache is not reused after this final compaction. No omitted proof node is
replaced by a placeholder or external verdict. Independent replay is required
to establish that the exact emitted DAG is well-typed and correct.

## Explicit trust and always-open obligations

This constructor consumes P81-selected goals/problem; it DOES NOT reconstruct
or authenticate compiler inputs, 11 product files, PE/maps, linked original
rows, IF/EQ tables, carrier inventory, original source/product provenance or
admitted C0/tools. P81's independent attachment/check must establish those
exact roles and byte identities. Its opaque IF row stream is never parsed or
relabeled by this candidate. No hardware/ISA is executed here.

All kernels remain CONDITIONAL on given Canon, effective register/slot
representation, initialized backing and grants, ISA TEST/branch/SELECT,
AND/OR/XOR/INV/EQ bit-to-arithmetic behavior and source logical meaning.
The arithmetic models apply only on canonical inputs. Input initialization,
caller/edge relations, payload/callee history, loads, unknown family-0
carriers, global maintenance, control/event/continuation, fuel/check-bound,
compiler provenance/history, reachability and exhaustive branch coverage
remain open. No machine Boolean is assumed universally canonical. No
physical-state validation, hardware observation or release follows.

## Supervisor build, pins and replay

manifest.trc is NOT installed host wiring. Follow ../generator/README.md's
isolated scratch-tree procedure: freeze/copy exact selected relative sources,
place this manifest at scratch/bootstrap/host/tools.trc, and freeze startup
and settings. Keep the separately trusted checker outside this closure.

```text
START build native_bool_candidate NEW_EXECUTABLE
START check native_bool_candidate NEW_EXECUTABLE INPUT_PIN
START build native_bool_candidate_controls NEW_CONTROLS
START check native_bool_candidate_controls NEW_CONTROLS CONTROL_INPUT_PIN
NEW_CONTROLS P81/problem.trc P81/goals.trc
NEW_EXECUTABLE P81/problem.trc P81/goals.trc NEW_DIRECTORY
recovery-verify derivation NEW_DIRECTORY/problem.trc NEW_DIRECTORY/goals.trc NEW_DIRECTORY/derivation.trc
```

Get INPUT_PIN and CONTROL_INPUT_PIN separately from program-specific build
receipts; independently bind each to its frozen manifest/selected closure.
HEAD, source-base pin, executable digest and the other program's pin do not
substitute; no pre-build pin is fabricated here. Startup/compiler/host/OS
remain trust inputs. First require P81's complete independent attachment and
nonvacuity gates, then exact replay exit 0 with format
trame.derivation-result/1, status checked, released ~. No construction receipt
substitutes, and no validation result is claimed by this writer.

## Controls, negatives and resource boundaries

Unrun controls accept the selected package and construct 33 structural
families (the 31 common shapes plus two extra full-pair-zero laws), with
separate-owned deterministic buffers, preserved original bytes/problem
binding and no output newline. They refuse weakened/missing Canon, a
nonzero-high write, malformed transport and absent final binding. Sixteen
seeded pseudorandom IDs exercise independent rebinding and stale bytes.
These are candidate-construction/lifecycle checks, NOT an independent proof.

Independent negative: copy a symbolic derivation to scratch and change its
closed eval N(eq(W1,W0)) to N(eq(W0,W0)), retaining its local context; replay
must reject the false eval with proof.eval. Also append a byte to goals
without rebinding: reject binding, not budget exhaustion. Supervisor still
owes original-change, existing-output/missing-file, write/read/close/flush,
stdout, interruption, cache/DAG closure and exact final-artifact regressions.
No controls or negative variants were run here.

Inherited limits: 1..512 goals, 32768 RAW proof nodes, 2000000 charged work
units, 128-container depth, 4 MiB each input AND complete wrapped derivation.
Logical construction depth is 16 with bounded eight-pass premise closure.
Registered package/CLI state is cleaned on ordinary failure; inherited and
transient construction exceptions have no proved strong recoverable-OOM
contract. Resource failure is fatal to the attempt; discard process/outputs.
No allocator, cleanup, timing or performance theorem is claimed.
