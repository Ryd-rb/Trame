# 09. Search for verified implementations

The optimizer searches for an implementation that improves elapsed time, energy and memory use on the same workload. Keep the handwritten assembly comparator outside the search loop. Use the independent [performance protocol](08-performance.md) for all comparative claims. A prediction, a smaller instruction count or a collection of separate winners cannot establish a simultaneous win.

## 1. Search boundaries

M1 retains its identity pipeline. Its replay supplies a reference oracle. Begin optimizing physical code in M2. Add storage and concurrency transformations in M3, then lane and circuit mappings in M4.

Freeze the objective, input domain, effects, target capabilities, calling convention, observation model, mandatory byte regions, allowed runtime services and test protocol. Give each search a seed, a compute budget, maximum candidates, maximum verification work and a separate measurement budget. Charge failed trials. Record parent candidates, proposed edits, costs, proof status and counterexamples.

The point at which the source is frozen determines which changes are legal.

1. **Algorithm selection before freezing a source.** Generate alternative universal programs from the same contract. Try a direct translation, a different mathematical decomposition and a profile-specific specialization with a complete fallback. Require all objective constraints, including any fixed traces, at this stage. Treat each algorithm as a separate source subject. Perform a full build and review for each finalist. If the task supplied a fixed source, this freedom is unavailable. Use one selected portable source for all refinements in a portability claim.
2. **Optimization after freezing a source.** Every target implementation must reproduce that source's required observations, even where another algorithm also satisfies the objective. Bind the input, schedule, environment and admissible faults. Preserve observable results, termination, errors, byte layouts, logical memory events, ordered I/O, synchronization and logical ticks. Never switch sources halfway through a comparison. Respect exact regions and target restrictions.

## 2. Bounded offline search

Use the backend interface from [06](06-targets.md). Search workers operate on immutable candidates. One deterministic coordinator merges results in candidate identity order after each batch.

1. Seed the pool with the direct lowering and available checked implementations. Split code at effects, traps, branches, exact regions and synchronization boundaries. For each region record live inputs and outputs, ranges, ownership obligations, flags, exits and logical events. Convert register updates to fresh values per definition so a rewrite cannot accidentally consume a later version.
2. Enumerate equivalent expressions inside pure regions. Start with constant folding, reassociation of wrapping addition, common expressions, strength reduction and comparisons with known ranges. Every rule specifies bit widths, signedness, overflow behavior, side conditions and a proof recipe. Do not reassociate checked arithmetic across possible failures. AI proposals enter this same queue.
3. Generate native alternatives by changing instruction selection, register assignment, scheduling and branch versus selection. For a small region enumerate legal instruction sequences in increasing length up to the configured depth. Keep only candidates with compatible live outputs and resource use. Distinguish memory, traps and flags when deduplicating. M2 forbids spills. Try recomputation or a different allocation instead.
4. Reject ill-typed and structurally invalid candidates. Replay known counterexamples first. Execute boundary inputs and a rotating training subset in a restricted model. Reject disagreements and add each distinct failing input to the regression corpus. Sample agreement grants no equivalence evidence.
5. Estimate cost from the pinned target and training data. Retain several candidates with different bottlenecks. Divide each batch between improving the predicted frontier and exploring structurally diverse alternatives. Use deterministic round-robin selection across algorithm families, breaking ties by candidate identity. Retain the checked starting point even if its predicted cost looks poor.
6. Submit survivors for independent equivalence, proof and coverage checks on the sealed bytes. Only candidates that pass can enter measured tuning. Measure on the tuning partition, update the estimates and repeat until no queue remains or a budget is exhausted. An unsupported proof rule leaves the candidate ineligible. Failure to find a better program says nothing about global optimality.

## 3. Worked M2 rewrite

For the split objective, consider replacing the target branch with masked arithmetic. Let k be zero-extended, W be the unsigned target width of at least 16 bits, and subtraction below wrap modulo the target word size.

```text
bad   = unsigned_less_than(2048, k)      # exactly 0 or 1
mask  = wrapping_subtract(bad, 1)
left  = k AND mask
right = wrapping_subtract(2048, k) AND mask
return (bad, left, right)
```

For k at most 2048, the mask has every bit set and the difference fits the result. For larger k, the mask is zero. The internal wrapped difference is harmless only because this pure target operation has no observable failure. A trapping subtraction, an undeclared clobber or an extra data access invalidates the substitution.

For the public eight-instruction source, reconstruct source PCs 0,1,2,3,4,5 on success and 0,1,2,6,7 on failure. Charge six and five logical ticks respectively. A straight-line target can implement either logical history. The checker must independently reconstruct original values and events for each input. A constant tick count fails the refinement even if all outputs and the objective's deadline pass. Preserve both source branch witnesses. Independently inventory the target control flow. A branch-free target may spend more energy executing unused arithmetic. Measure it.

## 4. Storage and fusion

For M3, compute interference between storage regions over every admitted path and schedule. Two objects interfere if lifetimes can overlap, a pointer can escape across reuse, a callback or device operation is outstanding, or an observable address conflicts. Treat unknown pairs as interfering. Process regions in descending aligned size. Try the lowest legal free offset, then alternatives that reduce padding. Check alignment, capacity, allocation identity, initialization, ordering and complete lifetime evidence after placement.

Fuse producer and consumer operations only if the resulting mapping reconstructs all required events and their order. Eliminating a private compiler temporary may be permitted. Removing a source-visible write followed by a read because the final bytes match is invalid. So is interleaving two loops that originally finished all device reads before issuing any writes. A memory saving cannot depend on omitting required fault handling.

For M4 vary lane grouping, tile shape and local storage, or pipeline depth and resource sharing in a circuit. Validate masks, tail cases, resets, backpressure and event order. Include wrappers, transfers, dispatch and temporary storage within the declared comparison boundary.

## 5. Selecting and maintaining variants

For a fixed target and workload, candidate A dominates B when it is no worse on every prespecified cost and strictly better on at least one. Maintain non-dominated verified alternatives. During tuning retain uncertain comparisons for further sampling within budget. A trade-off remains a trade-off. Never collapse metrics into a score and report it as a three-way improvement.

Freeze the selected implementation and any dispatch policy before the independent evaluation. Keep related input families together when splitting training, tuning and held-out workloads. Search agents cannot read hidden inputs, timing results or the evaluator's private answer key. A subsequent search informed by test results requires fresh confirmatory data. Record all selections and failures. If no contender meets the performance goal, retain an eligible implementation and report the gap.

Prefer offline selection for a fixed deployment. If dispatch is necessary, prove every route and the fallback, exercise every feasible decision and measure the complete dispatcher. A new compiler, target revision, workload model or service dependency triggers review of affected proof and measurement records before reuse.

## 6. External input specialization

Use [chapter 10](10-external-inputs.md) for all assumptions derived from database contents, argument values and related profiles. Rank the total installed implementation against the direct version. Include per-batch precomputation, snapshot maintenance, domain storage, dispatch, fallback and candidate invalidation costs. A smaller hot body alone cannot establish a package-level memory saving.
