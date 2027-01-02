# Testing

For test discovery, assertions, sampled properties, exhaustive checks,
branch coverage and rerunning failures, see the [SDK test runner](../../sdk/TESTING.md).
Its scalar and UM16 source suites are separate from the UM-S helpers below.

## Shrinking a reproducible u64 failure

Use [shrink.trame](shrink.trame) only in a test consumer. The program under test need not include these functions or even know that a test exists. Record the original input, seed and generator, exact program and test policy, context, budget, outcome and count. Reproduce the failure before shrinking and replay the result before filing a regression. The smaller input supplements, not replaces, the original.

## Pick the predicate

Provide `failure_probe_u64(p:ptr,x:u64) → verdict:u16` via a [direct procedure binding](../SELECTION.md). Return 1 **only for the same failure**, 0 for a pass and any other value if the observation cannot be classified. Keep the predicate, data and relevant environment fixed. No hidden exception handler converts faults or timeouts into failing inputs. An attempt budget bounds **calls**, not the cost or effects of the chosen provider.

The [supplied example](probe.trame) borrows three naturally aligned readable u64 words: floor, threshold and required mask. If x < floor, return 2 after reading only the floor. Otherwise read both other words and fail when x ≥ threshold and x contains every bit in the mask. No stores. This can isolate a minimum feature combination under a numerical threshold. For a monotone threshold test choose floor = mask = 0.

A [different provider](../../bootstrap/verify/cases/square_probe.trame) detects when x² exceeds u64 without overflowing. It takes only a floor and returns 65535 for an unclassified input. The [caller](../../bootstrap/verify/cases/square.trame) links just the boundary search from this library. The smallest overflowing input is 4294967296.

## Pick the guarantee

Both calls take `(p:ptr,seed:u64,budget:u64)` and return `(s:u16,best:u64,calls:u64)`. Seed is the actual suspect value. Calls include testing it. Neither routine writes to p. Each keeps only scalar state.

* `failure_boundary_u64` gives the **global** minimum for a total, monotone predicate on [0,seed]: every value following a failure must also fail. Start lo = 0, hi = seed, a known failure. At each step try lo + floor((hi−lo)/2); a failure replaces hi, a pass advances lo to one past the test. Stop at equality. Even the full domain takes at most 65 probes including the seed. Monotonicity is the caller's obligation, not inferred from selected samples.
* `shrink_bits_u64` needs no monotonicity. Try clearing each **set** bit from highest to lowest. Retain the change only if the predicate still fails, then restart from the new highest bit. Each acceptance strictly reduces the population. A final uninterrupted pass verifies that **no single remaining set bit can be cleared**. A pass at k set bits costs at most k calls, so even with restarts at most 1 + 64×65/2 = 2081 probes are needed.

With threshold 10, floor and mask zero, seed 21 fails. Boundary search tries 21, 10, 5, 8 and 9, returning 10. The bit search tries 21, 5, 17, 1, 16 and 0, returning 16. Both are correct; bit clearance cannot turn 21 into 10.

| s | Meaning of best and calls |
|---|---|
| 0 | Search finished. The last call may have spent the entire budget. |
| 1 | Seed passed. best = 0, calls = 1. |
| 2 | Budget exhausted before a needed probe. With zero calls there was no access and best = 0. Otherwise best is a confirmed failure, not a finished minimum. |
| 3 | Unclassified observation. Stop, discard the candidate (best = 0) and report the count including the unclassified call. |

A predicate that mutates its context between probes violates the repeatability contract. In particular, isolate test state before replay. Do not retry an unresolved observation as if it were a pass.

[Full caller](../../bootstrap/verify/cases/shrink.trame) · [independent controls](../../bootstrap/recovery/trame/library_shrink_controls.trame) (`library-shrink stdlib`).
