# 04 · Proof checking and evidence

This chapter defines what a checker must establish for Trame. The first milestone uses a finite proof by evaluation. The UM-S extension adds symbolic derivations. The same rule governs both. Every mandatory claim must have a checked derivation for the exact subject under review.

For exact symbolic proof serialization, type rules and checked examples use [chapter 12](12-proof-kernel.md).

## 1. Scope of the claim

The checker takes the frozen contract, program, target, admitted environment, stage artifacts, transformation maps and submitted evidence. It derives its own obligation list from those inputs. An AI, optimizer, borrowing analysis, test generator or external theorem prover may propose evidence. None can edit that list or certify its own answer.

The trusted implementation includes the input decoders, contract evaluator, semantics of the relevant machine and environment, obligation generator, proof kernel and final release decision. Replaying a test also depends on the specified runner and its observation mechanism. Keep their versions and assumptions in the evidence record. Use separate implementations for production code generation and independent checking. Reviewers must be able to reproduce the verdict without a model session or a solver's private state.

The mathematical claim concerns an exact formal contract. Alignment of that contract with the human objective requires a separate intent review. A claim about physical execution additionally depends on the match between the hardware and its declared model. An executable for the reference machine confers no certification on a native port.

### Reject vacuous proofs

1. Freeze the objective, approved clarifications, contract version, input domain and allowed assumptions before evaluating the candidate. Keep preconditions separate from guarantees.
2. Derive a witness for every required operating mode. Check that the formal input domain contains every input promised by the objective. A single witness establishes only nonemptiness. For M1 enumerate the entire domain.
3. Give every guard in the contract a precise outcome. Prove totality, consistency on overlaps and every required existence claim. A conditional requirement whose trigger is impossible needs review. Resolve an ambiguity with the human. An impossible program branch is governed by COV-03.
4. Permit environment assumptions only at named boundaries. Check that an allowed environment response exists after every reachable admissible interaction that requires one. For fairness assumptions also establish existence of an admissible infinite continuation wherever infinite operation is required. Reject circular arguments that assume the program's own guarantee.

## 2. M1 finite kernel

UM16 accepts one unsigned 16-bit input and returns three unsigned 16-bit values. The proof covers all 65,536 inputs to an acyclic, deterministic, register-only subject. There are no unspecified initial registers, interrupts or external data reads. Detect an unsupported instruction or environment before replay. The exhaustive argument depends on these restrictions.

For each required stage independently decode the actual subject, validate the entire structure including unreachable bytes, and check its control-flow constraints. The UM16 program has at most 64 instructions. Every nonterminal successor advances the instruction index and remains inside the program. Every terminal instruction returns a triple. Thus the remaining instruction count is a decreasing natural number. Count the return as one logical tick.

The following is kernel pseudocode. Its names denote operations, independent of the delivery encoding.

```text
check_finite(contract, stages, final_bytes)
  validate_contract_and_domain(contract)
  derive_stage_inventory(stages, final_bytes)
  for k in integers 0 through 65535
    expected = evaluate_contract_with_exact_integers(contract, k)
    require expected is defined and each result fits u16
    for stage in required_execution_order
      trace = replay(stage, initial_state(stage, k))
      require all steps legal and trace ends in a permitted return
      require trace.result == expected
      require trace.logical_ticks <= contract_bound(k)
      require all stage-specific safety and effect claims
      check_logical_correspondence(stage, trace, k)
      record_executed_edges_and_path(stage, trace, k)
    record_completed_input(k)
  require every input completed in every stage
  reconcile_coverage_with_independently_decoded_inventory()
```

Use mathematical integers in the contract evaluator and evaluate only the chosen arm. Never let a host integer conversion silently wrap the expected result. The final replay consumes the exact bytes proposed for release. Bound each replay by the stage's checked termination measure. The split objective has a stricter 16-tick contract bound, including return. A runner timeout blocks certification. Compare every required logical observation, including logical ticks across refinements, using checked mappings. A producer cannot erase a mismatched observable by labeling it internal.

The inference rule **finite** derives the universal claim from total domain enumeration, determinism, structural legality and a successful derivation for each input. A checker may stream this derivation. For parallel execution use a completion bitmap per stage, indexed by input. A slot becomes complete only after its checks succeed. Merge disjoint assigned partitions and demand every bit. A count of 65,536 submitted rows could conceal a duplicate and an omission. The independent checker must recompute from the subjects even when given summaries.

For the split objective, the predicate `k <= 2048` holds on 2,049 inputs. The mathematical difference `2048 - k` lies in `[0,2048]` on that arm. Each other input returns `(1,0,0)`. At 2048 the expected triple is `(0,2048,0)`. Changing the predicate to strict inequality fails precisely at this boundary if the rest stays unchanged. A candidate that always returns the first triple with wrapped subtraction fails at 2049. Neither a proof of arithmetic bounds alone nor a coverage percentage closes the functional obligation.

## 3. UM-S symbolic kernel

### Terms and certificates

Use typed first-order terms over Booleans, mathematical integers, naturals, fixed-width words, finite products and total maps. Represent partial operations by explicit validity predicates and result values. A read from a map representation always needs a separate legality proof to justify a machine access. Definitions must be acyclic or carry checked structural recursion. Translate program loops into transition obligations.

Use a topologically ordered sequence of proof nodes. Each node supplies its rule, indices of earlier premises, typed parameters and claimed conclusion. The checker recomputes a sequent consisting of a context of hypotheses and one formula. Use binder indices, capture-avoiding substitution and exact term comparison after definitional reduction. Reject ill-typed terms, forward references, leaked local hypotheses and undeclared symbols. An accepted root must match the generated goal under precisely its approved context.

| Rule group | Kernel action |
|---|---|
| Hypothesis and implication | Select a hypothesis in scope. To introduce implication, discharge its local hypothesis. To eliminate it, require a derivation of the exact antecedent. |
| Logic | Form a conjunction from both proofs or project a conjunct. Introduce a disjunction with a chosen arm. Eliminate it by deriving the same conclusion under each alternative. Derive any formula from checked falsity. Define negation as implication to falsity. |
| Quantifiers | Generalize a fresh variable absent from the open assumptions. Instantiate with a term of matching sort. Introduce an existential with a checked witness. Eliminate it with a fresh local witness absent from the conclusion and outer context. |
| Equality | Check reflexivity and substitution of equals in a typed formula. Reduce tuple projections, word operations on literals and reads of updated maps at provably equal or distinct keys. |
| Arithmetic | Evaluate closed terms exactly. For linear integer inequalities, rewrite strict order using a unit gap. Check a proposed nonnegative integer combination of known nonnegative affine forms by comparing normalized coefficients. A negative constant proved nonnegative yields falsity. |
| Induction | Require a natural-number base case and a successor derivation under the induction hypothesis. For finite words, allow exhaustive instantiation over the exact width. |

Use these rules to check generated program obligations. Represent byte ownership in a separate state ledger. Copying a logical fact about a prior ledger cannot create new permission in the successor. Each transfer must preserve the bound of one full share per byte and consume the transferred amount from its source. Use exact dyadic fractions. At a join prove the block invariant for every incoming edge using the edge's arguments. For an ordinary write establish a live allocation, bounded address arithmetic, required alignment and full permission. Verify ordering for a handoff, including completion of conflicting device activity.

For example, simultaneous writes to `[0,k)` and `[k,N)` could overlap only at an integer i satisfying both `k - i - 1 >= 0` and `i - k >= 0`. Adding the forms with coefficients one yields `-1 >= 0`. This discharges separation. Liveness of the allocation remains an independent goal.

### Infinite execution

Generate a transition relation T over program, scheduler, memory, device and fault state. Include every permitted choice. Check initial states imply invariant I, each allowed transition preserves I, and I implies the safety predicates. Prove every reachable nonterminal state has an enabled permitted successor. Model legitimate external waiting explicitly. Adding an artificial self-loop to a blocked state would conceal deadlock.

For required completion, track each request through submission and response with a matching identity. Prove progress for an arbitrary accepted request, including under repeated arrivals. For general temporal obligations use a checked finite monitor recognizing a violation under the permitted fairness assumptions. Require a verified translation from the temporal formula or an explicitly specified monitor with reviewed meaning. Acceptance of an infinite violation means repeated visits to its accepting set. For multiple required recurring sets use a cyclic counter that advances on each required visit and marks a completed round.

On a finite reachable product of the program and monitor, enumerate successors and check for a reachable accepting cycle. Return a replayable prefix and cycle when one exists. On an infinite product, one sufficient certificate gives an inductive invariant and a fixed-length lexicographic tuple of natural numbers. Check that the tuple never increases on any product step and strictly decreases on leaving each accepting state. Infinitely many accepting visits would require infinite strict descent. Failure to find such a tuple leaves the goal open. Bounded simulation cannot discharge an infinite trace claim. Keep concrete branch witnesses independently.

## 4. Invalidation and negative tests

Bind each checked result to the complete subject, contract, hypothesis set, stage, target model, checker semantics and premise identities. On any change invalidate the dependent closure, including branch inventories affected by rewritten code. Reuse an independent result only after establishing identical inputs to its judgment. Never reuse physical observations across incompatible hardware or fault configurations.

Test a missing input disguised by a duplicate, a precondition excluding the error path, a stale stage mapping, a malformed arithmetic combination, a permission copied after transfer, and a service that stays safe while starving one request. A validated counterexample refutes the affected claim. An invalid proof rejects that evidence. Missing evidence, an unsupported rule or exhausted resources leaves the obligation unresolved. All block release until corrected. Only a separate checked contradiction of the objective itself justifies declaring the objective impossible.
