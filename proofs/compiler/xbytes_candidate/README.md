# NativeBytes.xbytes candidate constructor

Untrusted Trame host !s2 producer for the exact received compact proof
goals. It is not a checker or an obligation generator. The public 36-root
D/H/B contract is received; actual generated problem/goals/scope bytes are
not generated or replaced here. No build, execution or replay is claimed.

## Scope and trust boundary

Target: NativeBytes.xbytes in
`progress/provisional/self-host/compiler-01/work/bytes.trame`, source pin
`6080ea2d874b780df47a1633ca994de011b37029`. The source eagerly computes
checked u64 pos+n before testing capacity or zero length. Callers must
establish successful addition for every normal-return claim. Writes also
require a live allocation, nonwrapping extent, full exclusive grants and
ordered conflicts. Initial data-byte initialization is not required.

No n<=16 restriction is introduced. Mask-to-u8 safety and mask/shift payload
correspondence remain unresolved, including actual zero tail contents for
long writes. The arbitrary Word8 store operand is not a proof of those
gates. The public contract's source-to-Int/pointer/store translation and
local-obligation composition remain explicit trust inputs. Closing its
roots cannot remove scope gates or certify complete function execution.

The mandatory scope Artifact must immediately precede the final goals
Artifact in the exact ordered problem. The constructor checks role shape,
uniqueness, position and final goal-byte binding, not the truth/admission of
scope or other role contents. The coordinator must authenticate, retain and
independently regenerate/compare all problem, goals AND scope bytes using
the separate obligation generator and its frozen dependency/source closure.

## Reusable construction and ownership

`r_xbc_package(c,problem_raw,goals_raw)` returns owned refs[3]: exact
copies of the received problem/goals and a canonical derivation.
`r_xbc_package_drop` consumes it and all three buffers; nil is allowed.
Inputs/context are borrowed; outputs do not borrow the temporary arena.
Separate calls must not share writable construction state. The CLI exits
on failure. Strong recoverable-OOM cleanup is not proved for every temporary
or inherited host constructor; never resume after resource failure.

Recipes emit installed rules with explicit earlier premises: hyp,
conjunction projection/introduction, impI/impE, allI/allE, ind, eval, lin,
branch, lookup, refl/subst and orL/orR. Nat induction constructs both base
and lifted successor cases. Guarded universal instantiation infers one
Int/Nat witness by consequent matching, then proves its guard. Nested-binder
matching and arbitrary existential search are unsupported. No new proof
rule, missing node or assumed conclusion substitutes for a failed recipe.

Linear witness construction is producer code, not an imported proof
checker. It normalizes add/sub, small literal multiplication and
`toZ(succ(k))`, using exact bounded integers for constants. Search covers
zero premises, one/two premises weighted 1..9 or 16, and three/four unit
premises, with nonnegative decimal slack. Closed literal decisions only
choose eval candidates; the independent kernel still checks them. The
coverage recipe explicitly derives double negation by implication rules,
not Boolean case splitting or double-negation elimination.

The public 36 roots use these control, affine, lookup and guarded-grant
families. The additional Nat-prefix developer control exercises reusable
finite-prefix construction; it is not an extra source theorem. Unsupported
recipes stop unresolved without creating an output directory. Final root
identity is compared structurally with each received sequent. Closure
compaction retains every ordered root and its entire transitive proof.

Limits: 1..128 goals; 32 domain entries/64 hypotheses; 32,768 constructed
nodes, 256 temporary facts, 64 orders/affine atoms, 2,000,000 construction
ticks; proof recursion 48, structural depth 128 and 4 MiB records. Separate
kernel/host integer, arena and operation limits also apply. Exhaustion is
not a proof of impossibility or a weaker accepted statement.

## Isolated build, candidate and independent replay

`manifest.trc` has quoted repository-relative source paths and one
`xbytes_candidate` command. It imports P01 data factories and unchanged
host/compact primitives, but no proof-rule/evaluator/checker entry point.
Never install this manifest or change a protected host manifest. Copy all
selected relative source paths into a fresh private scratch tree, with this
manifest at scratch's `bootstrap/host/tools.trc` only. Freeze that closure,
startup identity and settings before the coordinator's verification batch.

~~~powershell
& $Start build xbytes_candidate $Candidate
& $Start check xbytes_candidate $Candidate $InputPin
& $Candidate $Problem $Goals $NewDirectory
& $Checker derivation "$NewDirectory/problem.trc" "$NewDirectory/goals.trc" "$NewDirectory/derivation.trc"
~~~

Use a separately trusted absolute startup (not a shell alias), fresh
absolute output paths and a private parent. Obtain InputPin from the build
receipt and independently bind it to the manifest/source closure. Check
each exit code before dependent work. Select the read-only checker
separately, never from this manifest. Before crediting the real-helper
candidate, separately compare the independent generator's three original
outputs and authenticate scope and every role binding. Require replay exit
0 plus `format trame.derivation-result/1`, `status checked`,
`released ~`; this grants no release authority.

CLI: PROBLEM GOALS NEW_DIRECTORY. It retains/rechecks input file identities
and bytes; constructs all roots before creating fresh outputs; copies
problem/goals without reserialization; and serializes the derivation
canonically without a terminal newline. Host writes check complete write,
flush and close. Require exit 0 as well as the flushed candidate receipt.
Failures may leave partial files only after directory creation; they have
no acceptance authority. This is not a defense against hostile concurrent
path replacement: freeze inputs and use a privately owned output parent.
The original scope record and role mapping remain coordinator-owned inputs.

## Pending coordinator controls

The controls problem/goals pair selects six developer cases: genuine Nat
prefix induction, pos+n and absolute-byte bounds, zero/capacity no-write
selection, a byte frame and a closed 17-byte witness. Their scope explicitly
leaves source linkage/payload unresolved; they are not the independent
36 helper obligations. Run them in a separate fresh output directory and
replay with the same independent checker.

* Unavailable problem/goals: x<x under a consistent context must stop
  nonzero unresolved, without creating a candidate directory.
* Change one goal byte without rebinding: require refusal before outputs.
* Reuse an existing output directory: require refusal, preserving it.
* In a temporary positive derivation, increase only a lin node's final
  decimal slack by one. Keep its sequent, premises, roots and problem
  unchanged. Independent replay must reject the coefficient mismatch.
* Mutate a subst predicate to an unlifted outer variable; the independent
  checker must reject its scope/premise mismatch.

These are reproducible instructions, not executed or accepted evidence.
