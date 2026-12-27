# Exact variance and frequencies

Use [moments.trame](moments.trame) for **unsigned 32-bit** samples, or [selection and folds](STATISTICS.md) for `u64` means and quantiles. No floating-point mode, interpolation, omitted samples or reassociation ambiguity. Compare [Python's population and sample variance](https://docs.python.org/3.15/library/statistics.html#statistics.pvariance).

## Keep the numerator and denominator

Use a read-only, 4-byte aligned array at `p` with `n` initialized `u32` samples, capacity `c` **in samples**. Require `n ≤ c ≤ 2⁶²−1` and `n ≤ M = 2³²−1`. All scalar inputs and outputs are `u64` except the initial status `s:u16` and `sample:bool`. A wide pair `lo,hi` represents `lo + 2⁶⁴·hi`.

* `moments_u32(p,c,n) → s,S,lo,hi` computes the sum S and sum of squares Q in one pass. Empty gives all zeros. Retain the original count.
* `moments_combine(n1,S1,lo1,hi1,n2,S2,lo2,hi2) → s,n,S,lo,hi` adds counts and both totals exactly. No samples are reread. The combined count must still fit M.
* `moments_variance(n,S,lo,hi,sample) → s,lo,hi,den` returns the **unreduced** numerator `n·Q − S²` and denominator `n²` (population) or `n·(n−1)` (sample). Require at least one or two observations respectively. Constant data has a zero numerator, not a missing value.

Supplied summaries are numbers, not authenticated observations. Check `S ≤ n·M`, `Q ≤ M·S`, matching parity of S and Q, and `S² ≤ n·Q` (equality required for one sample). These conditions reject inconsistent inputs without proving that every accepted tuple is realizable. With the count bound, S fits 64 bits, Q fits 96, and both products forming the numerator fit 128. Check the smaller bounds **before** multiplying Q by n. Combining and evaluating take a bounded number of fixed-width operations.

## Count without allocating

* `mode_sorted_u32(p,c,n) → s,value,count,ties` checks nondecreasing order while counting runs. Return the **smallest** most frequent value, its frequency and the number of distinct values tied, including that one. No answer for an empty sample.
* `histogram_u32(p,c,n,base,bins,q,a,budget) → s` requires `base ≤ M`, `base+bins ≤ M+1` and `a ≤ 2⁶¹−1`. Provide `a ≥ bins` disjoint, aligned, read/write **u64** counters at `q` with no initialization required. Budget at least `2·n + bins`: first check all samples, then clear the output prefix and count in a second pass. Result `q[j]` counts occurrences of `base+j`; no tail access. Even an empty sample writes all requested zero bins.

Status 0 succeeds. Metadata errors (3) precede short output (2), then insufficient budget (5), all before array access. Inconsistent summaries, a sample outside the histogram or unsorted mode input give 4. A valid but insufficient sample gives 1. All refusals return zero payloads and preserve storage. Memory faults remain faults. Every operation uses constant extra space.

Example: `[1,1]` and `[2,4,4]` combine to `n=5, S=12, Q=38`. The two variances are 46/25 and 46/20. Mode returns `(0,1,2,2)`; for base 1 and four bins the frequencies are `[2,1,0,2]`.

[Native caller](../../bootstrap/verify/cases/moments.trame) · [independent controls](../../bootstrap/recovery/trame/library_moments_controls.trame) (`library-moments stdlib`).
