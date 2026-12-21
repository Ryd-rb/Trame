# 05. Coverage and release

This chapter defines the coverage part of the Trame acceptance decision. The applicable requirements are COV-01 through COV-03, LIVE-01, FAULT-01, COST-01 and MEM-01. The gate checks what the actual candidate does, including the behavior added by the compiler. A coverage pass alone grants no permission to release.

## 1. Private execution before certification

The public build operation creates a private candidate, verifies it, then publishes those exact bytes with their evidence on success. A pending candidate has no exportable executable, install path, deployment capability or success status. Failure returns diagnostics and reproducible test inputs. A privileged verifier can reconstruct a private candidate to investigate a failure.

Run candidates in an isolated evaluator. Provide only the modeled input and effects. Bound resources and fail closed on timeout or lost traces. Model devices with test doubles unless a controlled hardware test is part of the target qualification. Observe execution outside the program. An instrumented sibling that adds counters can guide test generation, but the release evidence must describe the unmodified candidate. Linking, relocation that changes code, rewriting or adding a wrapper after verification requires rechecking the resulting subject.

The certificate scope fixes the objective and contract versions, program and stage identities, target and execution model, admissible inputs and environments, fault assumptions, and checker versions. The checker reconstructs these dependencies before accepting cached evidence. A caller cannot shrink the input domain or drop a difficult fault in order to pass.

## 2. Construct the inventory before observing hits

Derive the following inventory from the approved profile and the actual artifacts. Independently decode each executable stage. An omitted or unrecognized construct blocks certification. The agent generating tests has no authority to define the denominator.

| Stage ID | Required subject and replay |
|---|---|
| `source` | Universal program before rewriting. Execute its formal semantics. |
| `preopt` | Validated intermediate program entering optimization, including any guards already inserted. |
| `postopt` | Program after optimization. Verify each rewrite against its predecessor. |
| `target` | Chosen target instructions or target-specific implementation before final encoding. Include generated helpers. |
| `binary` | Final executable bytes. Reconstruct instructions, edges and entry points from these bytes and the checked loading contract. |
| `circuit` | When present, each control transition of the delivered circuit under its declared reset, clock and input model. |
| `faults` | When applicable, replay each required fault class at the stages it can affect and observe propagation and recovery. |

M1 uses the first five stages. Its virtual target has no delivered circuit and assumes healthy execution without modeled injected faults. Record both exclusions and verify these conditions. A missing model for a required physical claim blocks that claim. Errors and recovery paths belong to every stage in which they occur. They are never optional exclusions.

For each applicable stage, enumerate the entry, executable sites, transitions, outcomes and terminal sites. A decision obligation is identified by its stage subject, site and outcome label. Keep distinct outcome labels even if two edges converge immediately. Count every evaluated short-circuit decision, multiway case, reachable dynamic destination, generated guard, exception dispatch and recovery choice. For indirect control flow, derive a checked finite target set before counting. An unresolved target set leaves the inventory open. A register comparison that merely computes data introduces no control branch. Its value still needs a correctness check. Retain all unconditional steps and exits for reachability and path reconstruction.

For each adjacent pair of stages, relate sites and outcomes to their origins or record a verified transformation that introduces, merges, splits or removes them. Test both outcomes of a later alignment check even if earlier code lacked the check. A conditional lowered into arithmetic still needs both witnesses in its earlier stage. A mapping explains correspondence. It never directly credits a hit in another stage. Identity passes retain both stage records and must establish exact subject and semantics equality before sharing any replay computation.

## 3. Decide branch and path obligations separately

A witness contains enough information to replay the initial state, input, environmental choices, schedule, injected events and observed steps under the fixed model. A replay qualifies when the actual stage takes the named transition and the checker verifies the trace. An instruction simulator can witness concrete execution within a named machine model. It cannot certify unobserved silicon behavior. Abstract interpretation, solver answers, and jumping directly into a handler supply no concrete hit. Convert a solver model into a real input and run it.

For every outcome, apply these rules over the union of admitted executions.

| Evidence | Decision |
|---|---|
| A checked execution takes the edge | Credit that outcome in its actual scenario and stage. |
| A proof establishes feasibility but no execution takes it | Require a concrete replay. |
| A checked proof excludes the edge in all scenarios | Reject the program until the impossible branch is removed. Recheck the revision starting at the earliest affected stage. |
| No hit and no proof of impossibility | Mark unresolved. A timeout cannot settle reachability. |
| A witness and a proof of impossibility conflict | Halt and investigate the checker, models and subject bindings. |

Apply the same reachability check to dead executable regions. Do not retain unreachable code in an earlier submitted stage merely because a later optimizer discards it. A program with no decisions reports zero branch obligations. It must still execute the entry and check its paths, effects and terminal behavior.

A finite path is the ordered sequence of stage transitions from entry to a particular exit, retaining repeated visits, outcome labels and observable control events. Track inputs separately from path identity. The same path may produce distinct outputs. A test proves what happened for the witnessed input. Establish functional correctness across the rest of the domain independently.

Let D denote all admitted executions. Let T cover executions represented by checked tests and P the union of classes covered by checked proofs. Require evidence that every member of D belongs to T or P, and that each included class meets its obligations. One constructive method starts with the whole input domain and recursively partitions it on transition predicates. Check that the children cover their parent. Prove a class empty, execute all its members, or supply a checked proof for the complete class. An impossible combination of otherwise reachable branches can close a path class without deleting a branch. Preserve any outstanding remainder. Use exact set union when classes overlap.

For A07, tests 00 and 11 hit all four individual outcomes. They leave paths 01 and 10 uncovered. A08 permits checked class proofs to close those gaps in a general profile. A09 still requires a concrete hit on each feasible outcome. M1 uses the stronger exhaustive procedure below.

## 4. M1 replay algorithm

The healthy UM16 machine is deterministic, forward only, with one unsigned 16-bit input. Structural checks must succeed before execution. Use the same input for each stage and an independently evaluated contract.

1. Validate the first four stage word sequences and independently decode the final bytes. Check identity of the instruction sequences for the M1 identity pipeline. Allocate a fresh hit set and input ledger per stage.
2. Visit every integer k from 0 through 65535 exactly once per stage. Reset machine state for each run. Record instruction indices, conditional outcomes, terminal site, logical ticks and ordered result triple. Reject a bad transition, a missing return, a wrong result or a violated tick bound.
3. Compare each run with the contract and preceding stage, including exact logical ticks. Retain the first mismatching input and step for diagnosis. If replay is distributed, merge by input identity. A duplicate cannot stand in for a gap.
4. Require the exact full input set, reachable instructions and terminals, and all conditional outcomes. Under this closed model, a complete replay missing an outcome proves it unreachable. Partial replay gives no such result.
5. Reconstruct counts from replay. The most compact reproducible witness for an outcome is the smallest k that takes it, together with the bound subject and model. Keep the ability to rerun the entire domain.

For the split example, instruction 2 selects the path. Its nonzero fallthrough to instruction 3 occurs 2,049 times and returns at 5. The zero branch to 6 occurs 63,487 times and returns at 7. Check k equal to 2048 and 2049 explicitly. A reversed comparison or an off-by-one threshold can still hit both edges. Comparing the complete triples exposes the error. The two paths, 65,536 inputs and five stage records describe different quantities.

## 5. Systems, hardware and unbounded executions

Include scheduling, interrupts and device choices as admitted execution inputs. For loops or unbounded services, prove coverage of all finite prefixes by induction over initial states and all admissible successor cases. Establish safety, exclusion of reachable deadlocks, required completion and the temporal contract on infinite traces using the proof rules. Check that fairness assumptions are explicit, consistent and admit the required service behavior. A finite run, a bounded unrolling or a safety invariant alone cannot close a progress obligation. Each feasible branch must still occur in a recorded finite execution prefix. If proof search cannot close the remaining space, withhold certification.

For circuits and GPU programs, inventory the delivered control choices, including predicated execution, active and inactive lane outcomes where modeled, synchronization and recovery. Check all allowed masks and schedules by partition proofs or execution. A passing test on one lane gives no general proof. A physical measurement attests only to the observed trial and declared setup.

Keep a normal ledger and a separate fault ledger. Each fault scenario fixes its model version, allowed injection site, triggering state or tick, mutation, duration and expected response. Validate each injection against that model, then run the ordinary transition rules. Require a concrete representative for each required fault class and concrete witnesses for the feasible outcome obligations in each applicable scenario. Use checked proofs or exhaustive executions for the remaining instances. A fault-only alarm may be unreachable in healthy runs. If a changed model removes its last feasible trigger, invalidate the old witness and apply COV-03. A forced handler call does not satisfy A12.

## 6. Release report and regression checks

Report per stage and scenario the subject, applicability reason, covered outcomes and witnesses, paths executed, additional proved classes, pending obligations and violated claims. Use symbolic descriptions when counts are infinite or unknown. Avoid percentages with an uncertain denominator. The gate requires every applicable ledger to close and every other verification gate to succeed.

Regression checks include deleting one input while duplicating another, merging two stage reports without checking identity, omitting a generated failure branch, changing a single byte after replay and removing the injected fault that justified an alarm. Each must block publication. Diagnostics must locate the stage, site, violated rule and smallest known witness or missing obligation.

## 7. External scope

Apply [chapter 10](10-external-inputs.md) to external-data variants. Each variant has a derived entry domain with a checked enforcement mechanism. The full-domain source remains independently accountable. No witness transfers from a historical sample to untested future behavior.
