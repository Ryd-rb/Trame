# P02 · Windows x64 runtime protocol 1

**Pass only if one verified Trame candidate matches or beats both controls
in every registered cell. Slowdown allowance: zero.** This is a directional
paired test on elapsed time, not a bound on mean or worst-case latency.
It extends the strict rule in [chapter 8](../../../design/spec/08-performance.md)
with a separate non-strict test under [the queue contract](../../../PERFORMANCE.md).
No assembly, certification or release inference.

## Protocol

* One AMD Ryzen AI Z2 Extreme (8 cores, 16 logical processors), Windows 11
  x64, MSVC x64 ABI. Single worker, same fixed physical core and logical
  processor, sibling idle. Permit **x86-64-v3** through AVX2, BMI1/2,
  FMA, LZCNT and POPCNT equally; no v4, extra vendor extensions, GPU or
  unbounded native targeting. Check the full level and OS vector state
  before admission. Audit flags, linked instructions, library dispatch
  and reachable fallbacks; pin common system services separately. No silent
  downgrade. Verify feature guards and fallback behavior outside timing too.
* Freeze CPU stepping, topology, microcode, board, firmware, OS build,
  libraries, power/frequency policy, affinity, priority, cache preparation,
  alignment, ambient and temperature limits, rest/reset and maximum pair
  separation. Set numeric limits from development pilots **before** sealing.
  No competing work, builds, profiling or interference. Follow quiet/resume in
  PERFORMANCE.md around measurement groups, not calibration or analysis.
* For each workload pin the objective, domain, distribution, layout, ABI,
  initial state (including initialized bytes), operation sequence and count,
  budgets, required outputs and ordered effects. Include errors, exit,
  fault priority, observable ticks/sites, recovery and permitted memory
  accesses. Same input knowledge, algorithm and specialization freedoms,
  scratch, parallelism and tuning limits; log time, compute and human/AI
  effort. No unproved alias, alignment or arithmetic assumptions.
* T retains all Trame obligations, even if the client observes less.
  Require independent equivalence for the declared client contract and
  independent replay of T including fuel, traces, checks and fallback.
  Controls need not implement private T machinery but may not skip any
  client obligation. A fast valid-input kernel cannot stand in for a wider
  contract. Keep fast incumbents visible; if equivalence is only empirical,
  label exploratory and hold the affected comparison, don't buy a pass
  with a slower checked-cost diagnostic.
* Use tuned idiomatic rustc at opt-level 3 and separately authored direct
  LLVM IR optimized with pinned opt and llc. Both may use LLVM machinery;
  require independent source histories, build closure, disassembly and
  actual useful work, not two wrappers, rustc IR recycled as direct IR,
  or Trame-derived controls. Withhold other outputs and timings from the
  IR author. Tune only on development data; include credible feature, LTO,
  training and codegen variants. Freeze strongest valid controls per
  workload on development evidence before confirmation. Retain competing
  non-dominated variants as additional comparisons, never pick after exposure.

### Common wall-clock boundaries

Use monotonic QueryPerformanceCounter elapsed **block totals**, exact ticks
and frequency converted to rational ns. Same endpoints on both sides;
never compare pipe wakeups to internal clocks. Make inputs available in the
same representation. Exclude only precommitted external fixture preparation,
measurement infrastructure and independent after-stop validation equally.
No time subtraction, overlapping setup, deferred work or hidden amortization.

| Cell | Start | Stop |
| --- | --- | --- |
| Cold | Parent immediately before creating a fresh process for the block, no warmup or retained client state | After completion, output delivery, required persistence and process exit |
| Resident | Same in-process clock immediately before accepting a new block after load, reusable validation and one fixed disjoint warmup block in a fresh process per side | After the whole block, required output publication, synchronization and per-block cleanup, before external inspection |

Cold means process cold, not a claim of empty OS caches. Include loading,
initialization and mandatory proof checks at cold start. Resident may
exclude only demonstrably reusable one-time work; record it separately.
Restore prescribed initial state; charge all request-dependent work including
input ingestion, reset, guards, conversion, allocation, dispatch, fallback,
adapters and transfers. For **file**, time actual open/read through final
write, required flush and close, not just the kernel, even when resident.
Synchronize all pending effects before stopping. Consume and independently
check every result afterwards (bytes, counts, checksums, effects and faults);
bind each to its timed input and product. No cached answers, constant
requests, dead results or seed-only changes with identical useful work.

Pilot empty, delay, wakeup, minimum-span and known-work controls. Increase
matched block sizes on pilot data only. Freeze calibration records and a
conservative absolute error rule for each side covering endpoint placement,
resolution, frequency error, overhead and residual bias. Validate calibration
before and after collection. Retain raw readings; never infer zero error
from matching samples or average away systematic error. Unknown bounds,
failed calibration, carryover, uncontrolled drift, order bias or dependent
pairs preclude confirmation. Precommit diagnostics and rejection limits.

## Family and custody

1. Preserve [r0 through r98](../../collections/results/immediate-z2/rows.tsv)
   by ID, client, mode, size, operation unit and distribution (P03/B01),
   plus **file**, non-collection **compute**, and distinct held-out sizes,
   tails, alignments and realistic mixes. Historical pipe results are not
   samples. Each workload/distribution/layout/size and control variant set
   gets **both** boundaries: use the base ID for resident and append
   `-cold` for cold. Assign unique stable IDs to all extras. Register both
   opponents for every ID; if one control has extra variants, pair each
   with the other frozen control under new IDs with fresh observations.
   No duplicate IDs, case aliases, pooled variants or dropped prior cells.
2. F01 seals [cells.trc](../../../PERFORMANCE.md#acceptance-and-repair).
   Bind by SHA-256 the exact candidate and two control artifact sets
   (sources, tools, flags, wrappers, binaries, policy, verification and
   replay) and the protocol bundle (this revision, full ID mapping, target,
   budgets, timings, calibration, attempt ledger, randomization, input
   commitments and custody). Same verified T bytes per workload against
   both opponents. Independent custody keeps confirmation inputs, seeds
   and answers away from tuning. Reject leaks, changed bytes, substitutions
   or unbound fields; no leg may influence the other.
3. For each ID **per opponent**, schedule exactly 40 independent pairs.
   Independently shuffle 20 T-first and 20 control-first labels and randomize
   cell order before exposure. Commit generator/version, seeds, requests,
   block sizes, resets and sequence privately. Use distinct fresh changing
   work per pair across both legs and attempts, byte-identical within a
   pair. No shared T measurements. Reset between sides. Repetitions inside
   a block are not independent samples. Log every attempt including faults,
   order, timestamps, conditions, uncertainty and validation. No trimming,
   replacement, optional stopping or selective reruns.
4. Let N count **all** registered IDs including boundaries and extras;
   F = 2N counts both opponents, even failures. Minimum before extras:
   N = 202, F = 404, 16,160 pairs. Number confirmation seals i = 1,2,...
   across repairs, including aborted or invalid seals. Spend at most
   `0.05 / (i(i+1))` per seal. Use threshold `1 / (60 F i(i+1))` for
   each of match and strict win; reserve the third slot unused. Thus each
   is at most `0.05/(3F)`; a union bound over both decisions, all sides
   and all attempts costs at most 0.05 since `1/i - 1/(i+1) = 1/(i(i+1))`.
   Require fresh independent evidence conditional on past results. Tuning
   is descriptive only. On failure retain evidence, follow repair, reseal
   with new held-out data and schedule; no budget reset or pooling.

## Decision per ID and opponent

Check registration and completeness first. Missing or ineligible work,
wrong identities, invalid outputs, missing/duplicate pairs or schedule
mismatch: **unsupported**. For eligible work require 40 positive totals
T,C with finite absolute bounds `0 <= uT < T`, `0 <= uC < C` in like units.
Invalid readings, contamination or unresolved measurement assumptions:
**uncertain**. Preserve reasons. A broken seal invalidates the entire
confirmation. Never reduce F or compute a passing verdict from a subset.

Sort the 40 exact paired ratios T/C; M is the midpoint of ranks 20 and 21
(one-based), not a ratio of medians. Report both order strata separately
(counts and midpoint medians of ranks 10 and 11) as well as pooled evidence.
No rounding, epsilon, weighting or floating-point threshold comparisons.

| Test | Count w only when | Median gate |
| --- | --- | --- |
| Strict win | T + uT < C - uC | M < 1 |
| Zero-margin match | T + uT <= C - uC | M <= 1 |

For **each** count use the exact upper tail under the null that independent
pairs each have probability at most 1/2 of satisfying that inequality,
conditional on scheduled conditions. Pass that test only with its median
gate and

```text
p = sum(choose(40,j), j=w..40) / 2^40
60 F i(i+1) sum(choose(40,j), j=w..40) <= 2^40
```

Use exact non-overflowing arithmetic. Credit **win** first, else **match**
if its own test passes. Otherwise record **loss** if M > 1 (observed
slowdown, not a reverse significance claim), **uncertain** otherwise.
If T's upper bound exceeds C's lower bound, count neither; equality
counts only for match.
Exact zero-error ties can match but cannot win.

F04 independently reconstructs all raw decisions, binds exact registration
and matrix digests in decision.trc and reports both sides, counts, tails,
medians, splits and failures. Require qualified review of custody, instruments,
work and arithmetic. **One nonpassing side fails parity**, regardless of
aggregate speedup. Report joules, concurrent peak committed bytes, size and
build costs separately, including unknowns. The three-metric assembly
objective retains its own registration and strict tests.

## Public rejection checks

[Vectors](vectors.trc) are synthetic, not a registration. Each case lists
name, seal i, runs of `[multiplicity T C uT uC]`, then expected verdict.
Except for the deliberately incomplete case, split each run equally between
orders; for odd counts alternate which order
gets the extra pair. Use distinct pair identities. Recompute the tails and
midpoints above. At F = 416, i = 1, 34 qualifies (numerator 4598479), 33
does not (23242039). Counting just one opponent would wrongly admit 33.

Also mutate an otherwise passing family one change at a time:

* Replace only the last cold LLVM side by the slowdown or noisy tie:
  loss or uncertain respectively; both fail the whole gate.
* Rewrap rustc IR under a new digest, skip a file flush required by the
  contract, reuse a warmup answer or omit a fallback: unsupported.
* Drop an ID, duplicate a pair, use 21:19 order, swap in another binary
  after sealing or replace a slow block: reject confirmation, retain evidence.
