# Look up a column without extracting it

[columns.trame](columns.trame) reads just one unsigned u64 column of fixed-stride rows. Use a single [binary cut](#operations) for a sparse query or sweep many ordered keys at once. No temporary array, callback or imports. To search through **row numbers** rather than physical order use [indirect lookup](INDIRECT.md).

For descending keys 11, 7, 7, 0, the range for 7 is [1,3) and that for 5 is [3,3). The ordered batch 7, 7, 5 writes **1, 3, 1, 3, 3, 3**. Duplicate inputs retain separate answers. An empty interval is an insertion point, not failure.

## Shape

Every call starts with `p,c,n,stride,key,desc`. Row i's key is word `p[i × stride + key]`. Supply n rows, capacity c **in words**, a nonzero stride and a column number key smaller than stride. No padding after the last key is necessary. For a contiguous array use stride 1 and key 0. Use true for descending, false for ascending. Status s is u16; flags are bool, buffers ptr and the other arguments and results u64.

Provide stable readable, aligned keys. Other columns need not be readable. Faults are not refusals. No call proves an allocation or grants rights. Except for the order check, assume the selected column is already ordered in the requested direction.

## Operations

| Name | Additional arguments | Results on success (s = 0) |
|---|---|---|
| `column_sorted_until_u64` | — | s, first row that breaks order relative to the preceding row, or n. Equal keys are allowed. Stop at the first inversion; no reads for n < 2. |
| `column_bound_u64` | x, upper | s, first row **not before** x, or first row **after** x if upper. Return n when there is no such row. |
| `column_range_u64` | x | s, lower cut, upper cut. Half-open range of all rows with key x. |
| `column_ranges_u64` | queries, m, dst, d | s, 2 × m. For each of m contiguous query words, write lower then upper cut to dst, capacity d **words**. Write exactly this prefix. |

Only the batch writes. Supply a separate aligned destination with write access; no read permission on it is needed. The queries may overlap the row keys. All query keys must be readable and monotone in the **same** direction as the rows. With no queries the batch accesses nothing. With no rows it still validates the query order and emits zero pairs.

## Refusals, in order

1. **3**, payloads zero, before access: c, m or d exceeds 2⁶¹−1, key ≥ stride, or n > 0 and (n−1) × stride + key ≥ c in mathematical integers. For n = 0 no key needs to fit. A one-row column can have a stride of 2⁶⁴−1.
2. **2**, exact word requirement 2 × m, before access: d too small, even if the answer cannot fit in a valid buffer.
3. **4**, zero words: the first inversion in the queries. No row access.

No writes on ordinary refusals.

## Why two searches?

Each binary cut halves its active interval. The equal range starts the second search at the first cut. The batch validates the query order once, advances a row cursor only forward, and reuses the last two cuts for adjacent equal queries. For a distinct next query, no row before the preceding upper cut can be a match. Advancing costs at most n row steps; rechecking a boundary costs at most a constant per query. That gives O(n + m) time instead of m independent O(log(n + 1)) searches. **A sparse batch can still read more keys.** All paths use constant auxiliary space.

## When does the sweep pay off?

On 1024 rows, the batch took **more** evaluator work for two widely spaced queries but **less** for 1024 dense ones. Each cell below is the sum of independent single-range calls **/** one batch, in logical source ticks. Both paths checked every answer. These are not native timings or a general crossover rule.

| Rows | Queries | Input | Ascending | Descending |
|---:|---:|---|---:|---:|
| 32 | 2 | Extremes | 406 / 603 | 472 / 607 |
| 32 | 32 | Dense pairs | 6364 / 1864 | 7948 / 1939 |
| 32 | 32 | Repeated | 7200 / 1498 | 7200 / 1483 |
| 1024 | 2 | Extremes | 736 / 15483 | 802 / 15487 |
| 1024 | 1024 | Dense pairs | 384708 / 58909 | 474776 / 61459 |
| 1024 | 128 | Repeated | 56960 / 12475 | 56960 / 12490 |

Run `library_cases library-columns-work stdlib`. Row i uses column 1 of stride 3, with key floor(i/3). The query vectors contain 0 and n, floor(j/2) for query index j, or the same key floor(n/6) throughout. Reverse both sequences for descending. Each call has a million ticks of fuel. The batch pays for checking the query order and writing the result. The single-call totals **do not** include caller-side stores. Neither includes setup, independent references or result checking.

For the measured sources, a single range selected four functions (3177 source bytes) with no store. A batch selected six (7362 source bytes) and no binary-cut code. These are source projections, not executable sizes.

[Native caller](../../bootstrap/verify/cases/columns.trame) · [independent controls](../../bootstrap/recovery/trame/library_columns_controls.trame) (`library-columns stdlib`).
