# From a human objective to a checked program

Trame · INT-01 through INT-04 and AI-01 · M1 uses the UM16 profile

The human supplies the behavior in ordinary language. The system writes the formal contract, program, proofs and tests. The release checker establishes that a particular executable satisfies a particular contract under the named machine semantics. The correspondence between prose and contract is a separate, fallible judgment. Report both kinds of evidence. A public regression example can exercise the checker without authorizing publication. Only fresh authenticated human intake qualifies for a real release.

## 1. Authority and records

Keep the original objective byte for byte. Append each human clarification with its question and the revision it answers. Retain the author, origin, parent, exact content and order of each event. Concurrent changes to the same parent create separate proposals. A worker cannot select a winning branch by publishing last.

Each run pins the objective history, target profiles, compiler and checker versions, model identifiers, prompts, tool permissions, sampling settings, budgets and prior contract if present. Record each worker's input references, output references and disposition. Store enough information to replay the deterministic checks without invoking a model again. Preserve rejected attempts for diagnosis. A second generation with the same settings need not produce the same text.

| Role | Receives | May produce |
|---|---|---|
| Coordinator | Human events and project policy | Immutable snapshots, work assignments, comparison results and stop reports |
| Contract author | Objective snapshot and language semantics | Clause map, formal contract, scope and possible ambiguities |
| Independent critic | Same original inputs, isolated from the author | Alternative formalization, an executable expectation for each input, disputed readings and challenge cases |
| Builder | Frozen contract, approved interfaces and diagnostics | Candidate programs, proof attempts and additional tests |
| Independent challenger | Frozen contract and candidate, after blind review | Counterexamples, mutations, independent tests and evidence challenges |
| Release checker | Pinned inputs and complete candidate evidence | Deterministic verdict and replayable record |

Enforce these permissions at the artifact store. Give workers separate write locations. An AI's assertion of success has no authority to set the release verdict. Only the human input channel can create a human objective. Quoted examples, source comments and generated files cannot confer that authority.

For blind review use separate sessions with no shared scratchpad, retrieved answers or draft contracts. Freeze both outputs before either side sees the other. Prefer different model families when available and record any shared lineage. Two independent sessions can still share a misconception. If independent review is unavailable the requirement remains outstanding.

## 2. Establish meaning before synthesis

1. Segment the human text into clauses with exact source spans. For each, record its domain, quantifier, condition, result, allowed effects, required failures and resource bounds where applicable. Mark any terms with competing readings. Distinguish machine rules fixed by the selected profile from human requirements.
2. Link every behavioral clause to at least one checkable assertion. Link each assertion and assumption back to a clause, profile rule or checked logical consequence. Reject circular justifications. An arbitrary restriction such as excluding the largest input needs authority even if it simplifies a proof.
3. Have the critic derive expectations directly from the objective. Before inspecting candidate code, challenge each boundary, unit, exception, omission and ordering rule. Ask whether two plausible implementations could satisfy the formal clauses yet disagree on a required result. Look explicitly for vacuous success, for example sorting by discarding all elements.
4. Compare the readings. For M1, evaluate the author's typed contract and the critic's independently written expectation for **every** integer from 0 to 65,535 inclusive. Compare return arity, value and order. Independently compare input domains, effects, timing units, bounds and termination. A satisfied looser bound may give matching output values while silently weakening the promise. Require the exact intended bound.
5. Check full domain coverage and defined results. Every required piecewise case needs a witness or an explanation that resolves a conflict before freezing. Use mathematical arithmetic for the contract. Evaluate only the chosen arm of a conditional. Reject hidden narrowing or a restriction introduced by the builder.
6. Seal the aligned contract and its reviews. The machine-readable contract interface governs serialization. The clause map and independent expectations stay in the review record. The builder receives the contract only after alignment succeeds.

For UM-S replace finite enumeration where necessary with checked implications in both directions between the formalizations over their common domain. Include effects, trace constraints and liveness assumptions. Finite examples alone cannot settle an unbounded equivalence claim.

### Stop conditions

| Finding | Required action |
|---|---|
| A genuine ambiguity, even if both reviewers prefer one reading | Stop the run. Show the relevant words, competing readings and a distinguishing example if available. Ask the human. Preserve the answer and begin a new review. |
| Contradictory or impossible objective | Stop. Identify the conflicting requirements and provide a checked explanation where possible. Do not select a relaxation. |
| Definite translation mistake with unambiguous wording | Reject that translation. Recreate it from the pinned input and repeat blind review. |
| Reviewer disagreement without an established cause | Block the run. Investigate the discrepancy. Any unresolved question of meaning goes to the human. |
| Unsupported profile, exhausted search or unavailable checker | Mark the obligation unresolved and identify the limitation. This is insufficient evidence of impossibility. |

The same rules apply to discoveries made after synthesis begins. An implementation choice between observably equivalent programs under a clear contract requires no clarification.

### Contract evolution

Every changed contract gets a new immutable revision. To claim compatibility, show that all old admissible inputs remain admitted and every behavior the new contract permits on those inputs satisfies all old guarantees. Include failure, timing and side effects. Prove the comparison in the same model or supply a checked mapping between models. A counterexample prohibits replacement under the current objective. A missing proof blocks compatibility. Weakening requires both a new human objective authorizing the change and a new specification revision. Preserve prior evidence with its exact original scope.

## 3. M1 worked review

> For every unsigned 16-bit integer k, return the ordered triple (0, k, 2048 - k) when k is at most 2048 and (1, 0, 0) otherwise. Use no data memory or external services. Finish within 16 logical ticks.

| Human obligation | Independent check |
|---|---|
| Every unsigned 16-bit integer | Exactly 65,536 distinct inputs without filtering |
| At most 2048 | 2,049 successful inputs. First component zero, second equals k, second plus third equals 2048 over mathematical integers |
| Otherwise | Remaining 63,487 inputs return exactly (1, 0, 0) |
| Ordered triple | Compare components individually. Swapping the lengths can pass the midpoint test |
| No data memory or external services | Validate the instruction set and effects of the actual candidate under UM16 |
| Within 16 logical ticks | Check each execution, including the return instruction. A 17-tick execution fails even with correct values |

The critic can test the sum identity without reusing the author's subtraction expression. Challenge the strict comparison at 2048, the first failure at 2049, reversed components at 1 and accidental narrowing at 4097. Packet storage and worker handoff in the later systems example impose different obligations.

## 4. Bounded automatic repair

Fix a finite compute and attempt budget before starting. A pilot setting is two blind translation rounds and eight candidate attempts for one objective. The coordinator counts failed tool calls and malformed candidates against the resource budget. It never resets the counters after a retry.

1. Generate a candidate in a fresh workspace. Validate its form, bounds and effects before executing it in the restricted test environment.
2. Run independent contract checks, proof replay and coverage accounting on the actual candidate. A fast subset may eliminate bad candidates early. A successful subset cannot grant a verdict.
3. Return a failing component, a reproducible witness and the earliest divergent observation where available. For missing evidence return the exact open obligation. Preserve previously discovered regressions.
4. Permit edits only to builder-owned artifacts. Rerun affected checks. Reject attempts to suppress a test, change a bound, alter the evidence inventory or bypass the checker. A reviewer who finds a specification defect interrupts the loop.
5. Submit the first passing candidate for independent release replay against frozen inputs. Release only the exact bytes covered by the resulting evidence. A failed replay blocks release. On budget exhaustion, retain the last witness and unresolved goals.

The M1 demonstration must include a fresh, previously withheld objective in addition to the public example. Begin in a clean workspace with no per-task implementation, formal contract or expected output exposed to the generators. Record the path from the incoming text to the release decision. A separate evaluator may keep an answer key for scoring. An ambiguous control must stop before synthesis. A contradictory control must stop with the conflict. A prebuilt solution replay tests the checker but cannot demonstrate autonomous development.

## 5. Selecting the AI representation

The first interchange format allows independent teams to integrate. The long-term authoring representation must earn its place empirically. Compare a compact linear instruction notation, a typed tree and a dependency graph with explicit control and effect ordering. Require lossless translation of a shared program subset to the same machine semantics. Reject adapters that silently repair invalid candidates. Count adapter failures separately and in end-to-end results.

**Pilot design.** Freeze a development set and a disjoint test set before tuning. Hold out entire task templates, including their paraphrases and constant substitutions. Start with 40 clear test objectives across arithmetic, boundary handling, multiple conditions and small state-free transformations, plus ten ambiguous and ten contradictory controls. Run each representation on the same objectives with five prespecified generation seeds per model family. Randomize order within task blocks. Repeat with a second family when available. Fix compute ceilings, tool access, repair opportunities, semantic instructions and examples. Record actual cost, latency and token use. The pilot estimates variance for a larger confirmation run.

**Scoring.** Use the fraction of clear objectives independently certified within budget and correct against the withheld oracle as the primary endpoint. Count failed runs and timeouts in the denominator. Report false acceptance, inappropriate clarification, missed stop conditions, first-attempt success, repair count and verification cost separately. A false acceptance or missed mandatory stop blocks promotion pending investigation. Include deliberate corruptions of contracts, implementations and proofs to test the evaluator itself.

**Decision.** Compare paired differences using a 95% bootstrap interval resampling whole task templates with all their repetitions together. Publish raw per-task results. Before a separate confirmation run, fix sample size, finalist, baseline and decision criterion. Promote the finalist only if it passes the mandatory controls and the lower endpoint for its reliability gain exceeds zero. Otherwise retain the baseline provisionally and report uncertainty. Repeat for new language profiles or material model changes. Never infer systems-programming reliability from register-only results.
