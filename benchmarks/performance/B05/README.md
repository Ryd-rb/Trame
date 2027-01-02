# B05 · Paired runtime analysis

Arithmetic only, per [P02](../P02/README.md). No measurements, provenance,
randomization, equivalence or calibration claims. Independently validate
the seal, inventory (including **all** extras), execution order, unique
requests, identities and outcomes against the original evidence before
projecting it here. A broken seal invalidates the run regardless of output.
This is not F04's independent reconstruction or a bootstrap change.

## Input and result

`analyze PLAN MATRIX` takes two compact records (4 MiB each). Shapes:

```text
!1 (format trame.orders/1 seal 1 cells [[r0 RUST_ORDERS LLVM_ORDERS] ...])
!1 (format trame.samples/1 plan 'PLAN_SHA256' sides [
  [r0 rust [[0 T ok 97 100 1 1] [1 C ok 98 100 1 1] ...]]
  [r0 llvm [...]] ...])
```

* Seal is the positive attempt number including failed attempts. Use unique
  lowercase ASCII IDs (letters, digits, hyphen, underscore; 1–128 bytes).
  Include r0–r98 per [P03](../P03/inventory.tsv), file, compute and extras,
  **each** with a matching `-cold` ID. Each order string has 20 T and 20 C
  characters, indicating which side ran first, in scheduled pair order.
* Pin exact PLAN bytes by lowercase SHA-256. One side per (ID, opponent),
  40 records `[index first status T C uT uC]` in index order 0–39.
  Scale totals and absolute errors to common integer units within each
  pair **exactly**, never round. Use unsigned 64-bit quantities. Preserve
  invalid readings as text (e.g. `'-1'`), not wrapped integers. Use
  `ok` only for validated pairs; `contaminated` also covers unresolved
  measurement assumptions; other statuses denote ineligible work.
* Exit 0 requires all sides win or match. Exit 1 reports a nonpassing
  family. Missing sides, bad coverage, schedule mismatch or ineligible
  pairs are unsupported; contamination, invalid readings or errors
  outside [0,total) are uncertain. No trimming. Structural errors such
  as duplicate keys/IDs or stale plan: exit 2, unsupported. Treat any
  tool or transport failure as no result.
* `trame.analysis/1` binds both files. For valid sides `pooled`, `tFirst`
  and `cFirst` give sample and success counts plus the two central
  ordered fractions: `centers [a b c d]` denotes **(a/b + c/d)/2**.
  Pooled ranks 20,21 and split ranks 10,11 use paired T/C, never separate
  medians. Only pooled results decide; check order bias separately.

For F = twice the ID count and seal i, the one-sided test level is
1/(60 F i(i+1)). Across all seals, sides and both tests the union bound
is at most 1/30 by telescoping (third slot reserved). This assumes the
conditional independence and null in P02, not a latency confidence interval.
`strictTail` and `matchTail` are exact p-value numerators over
`denominator` = 2^40. Sum binomial coefficients from 0 to 40−w by
symmetry. Compare to `maxTail` = floor(2^40 / (60 F i(i+1))) via
successive integer division. `minCount` = 41 means unattainable.
Compare C−uC−T to uT only when C−uC ≥ T. Positive slack counts strict,
zero also counts for match. Compare fractions by Euclidean quotients,
reversing at each reciprocal. For a midpoint straddling one compare the
two distances to one the same way. This avoids even full-width cross
products. Strict significance and midpoint < 1 wins; else inclusive
significance and midpoint ≤ 1 matches; else midpoint > 1 loses, otherwise
uncertain. No weighting.

## Reproduce on Windows x64

Use the [host starter](../../../bootstrap/host/PROFILE.md) on PATH.
From the checkout root stage the scoped manifest in a **fresh** ignored
directory; never replace the checkout's host manifest.

```powershell
$b = 'benchmarks/performance/B05'
$s = (New-Item -ItemType Directory private/b05-check).FullName
New-Item -ItemType Directory "$s/bootstrap/host"
Copy-Item "$b/tools.trc" "$s/bootstrap/host/tools.trc"
Copy-Item "$b/*.trame" $s
'memory','io','files','output','digest','entry','text','lists','tables','records','filesets' |
  ForEach-Object { Copy-Item "bootstrap/host/$_.trame" "$s/bootstrap/host" }
start.exe build compare "$s/compare.exe"
start.exe check compare "$s/compare.exe"
$v = (Resolve-Path benchmarks/performance/P02/vectors.trc).Path
Push-Location $s
start.exe build analyze analyze.exe
start.exe check analyze analyze.exe
start.exe build cases cases.exe
start.exe check cases cases.exe
.\cases.exe $v fixtures
.\analyze.exe fixtures/plan.trc fixtures/pass.trc
.\analyze.exe fixtures/plan.trc fixtures/loss.trc
.\compare.exe --controls
Get-ChildItem fixtures/*.json | ForEach-Object { .\compare.exe $_.FullName }
Pop-Location
```

**Replay evidence.** Expect zero exits except loss (1). All 13 P02
vectors and the embedded boundary and rejection controls passed. At
F=416, seal 1 the cutoff was 22,025,473: 34 strict successes passed
(4,598,479), 33 failed (23,242,039). Seal 3 rejected 34. In the 416-side
synthetic family, 415 wins plus one exact tie passed; replacing only
mix-cold LLVM with 1,000,001/1,000,000 failed. Controls also cover
invalid intervals, duplicate IDs and pairs, missing data, order faults,
a ratio-of-medians reversal and near-u64-limit arithmetic.

For the 11 complete valid vectors, compare `cases` lines
`[name strict strictTail decision]` to the existing tool's elapsed
wins, p-value × 2^40 and strict pass. The private legacy adapter repeats
the same integers in all three slots with A=C, B=T and familyCells =
F i(i+1) to align the stricter attempt budget. Only strict and edge
pass there. No binary64 result feeds the analyzer; the comparison
does not test the inclusive rule or confer three-metric credit.
