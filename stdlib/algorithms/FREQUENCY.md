# Exact statistics for integer frequencies

[Frequency](frequency.trame) treats a value with weight f as f observations. Use this when 10 million identical readings fit in a single row. No expansion, sorting, floating point, allocation, scratch or imports. For ordinary unsorted observations with writable storage see [order statistics](STATISTICS.md).

## Inputs and outputs

Every call begins with `(p,c,w,a,n)`: p points to u64 values, w to u64 frequencies, c and a are their respective capacities in **words**, and n is the row count. The two aligned slices are read-only and may overlap. Only the first n rows can be accessed. **Zero frequency skips the value entirely**: it need not be readable and does not participate in ordering. W below is the sum of all frequencies. All numbers are u64 except the leading status s:u16.

| Procedure and additional arguments | Results on success |
|---|---|
| `weighted_mean_u64` | `0,whole,rem,W` for the exact sum of products divided by W. No ordering requirement. |
| `weighted_nth_u64(k)` | `0,value,row,offset` at rank k in repeated order. Zero-based physical row and repetition within that row. Equal adjacent rows keep separate identities. |
| `weighted_quantile_u64(num,den)` | `0,whole,rem` for inclusive linear interpolation. The answer is whole + rem/den, **not** rem/W. Keep the original denominator even when reducible. |

For the last two operations require nondecreasing values at all positive-frequency rows. A late descent rejects even a request for the first observation. Check in this order; all refusal payloads are zero:

1. **3**, before any access, for either capacity above 2⁶¹−1, n above either capacity, or for quantiles den = 0 or num > den.
2. **4** for W exceeding a word or required order violated. Check for count overflow before reading that row's value. A necessary read without a grant or initialization remains a fault.
3. **1** for W = 0 or, for indexed selection, k ≥ W.

## Examples

Values [2,99,8,8] with weights [1,0,3,2] represent [2,8,8,8,8,8]. Rank 5 is 8 in row 3, offset 1. Restrict n to the first three rows: the sum is 26, W is 4 and the mean is 6 + 2/4. The first quartile is at rank 3/4, also 6 + 2/4. The median is 8 + 0/2. All of these ignore 99.

Do not substitute a different definition of a weighted percentile. The method here is equivalent to taking [inclusive cuts](https://docs.python.org/3.15/library/statistics.html#statistics.quantiles) **after repetition**. Scaling all frequencies preserves the mean but may change these cuts. Weights [1,1] on [0,12] give lower quartile 3. Weights [2,2] give 0. Unlike [fmean](https://docs.python.org/3.15/library/statistics.html#statistics.fmean), this mean accepts only unsigned integer values and weights and retains its exact remainder.

## Bounds

Use one pass for the mean. As long as W fits a word, every partial sum of products is bounded by W·(2⁶⁴−1) and fits u128. For an ordered query, first validate the entire sample and obtain W. Walk the weights once more, subtracting whole rows from the requested rank. For a quantile use rank k and residue t from (W−1)·num divided by den. If t = 0 or both ranks lie in the same row, the first value x is the answer. Otherwise skip any zero weights to the next value y, and add (y−x)·t/den to x, retaining its exact remainder. Here k < W−1, and both products fit u128. All scans take at most linear work in **n**, independent of W.

[Native caller](../../bootstrap/verify/cases/frequency.trame) · [independent controls](../../bootstrap/recovery/trame/library_frequency_controls.trame) (`library-frequency stdlib`).
