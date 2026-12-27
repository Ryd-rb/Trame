# Stable multi-key order for word records

Use [radix.trame](radix.trame) to order fixed-width rows by unsigned u64 columns. Only row numbers move. Refine in **reverse priority order**: least significant column first. Each step may use its own direction. No imports, callbacks or hidden storage. Use [indirect order](INDIRECT.md) instead for a short ordered prefix, read-only selection or sorting a contiguous column without temporary rows.

For data already in physical order, [search the column](COLUMNS.md) directly without extracting keys or sorting indices.

## Example

| Row | Division | Points |
|---:|---:|---:|
| 0 | 42 | 0 |
| 1 | 3 | 9 |
| 2 | 42 | 2⁶³ |
| 3 | 42 | 2⁶³ |

Store those two columns interleaved, without the row numbers. Supply capacity 8, count 4 and stride 2. Four output words and 260 scratch words suffice.

1. Order by points (key 1, descending) → [2,3,1,0]. Two varying bytes, at opposite ends of the word.
2. Refine by division (key 0, ascending) → [1,2,3,0]. One varying byte. Rows 2 and 3 retain their relative order; the points ordering within division 42 is intact.

## API

* `radix_order_u64(p,c,n,stride,key,desc,q,d,work,w) → s,passes`. Output all n indices at q of capacity d, ties by increasing original row, even when descending. No previous contents required.
* `radix_refine_u64(p,c,n,stride,key,desc,q,k,work,w) → s,passes`. Reorder the k initialized indices at q. They need not be a permutation or a sorted prefix. Repeats are allowed. Preserve incoming order on ties.

These are disjoint, aligned u64 word buffers. Positions and lengths are u64 **words**, direction a Boolean, status u16 and passes u8. Key of row r is p[r × stride + key]. No access to other columns, padding or unselected rows. Supply read permission and initialization for these keys, read/write access to the selected q prefix and scratch. Scratch need not start initialized.

Let L be n for order or k for refine. Required scratch is **L + 256** words if L ≥ 2, otherwise zero. No key or scratch access below two rows. With one row, order only writes 0 to q; refine only validates q[0]. Nothing is touched for an empty selection.

Check in order, returning no passes and making no writes on refusal:

1. **3** if c, d (or k) or w exceeds 2⁶¹−1, stride is zero, key ≥ stride, or for nonempty input (n−1) × stride + key ≥ c in mathematical integers. There is no requirement for trailing padding after the last selected column.
2. **1** for k > n on refine.
3. **2** for d < n on order or insufficient w on either call, even for equal keys.
4. **4** for a supplied index ≥ n on refine. Read only through the first invalid index before any key or scratch access.

The first three checks precede any access. Memory faults remain faults. On success s is 0. Only the specified prefixes of q and work may change.

## Cost and stability

Passes counts the byte positions at which the selected keys differ, from zero to eight. Combine the differences from one sample with bitwise OR. A byte is constant exactly when that byte of the combined difference is zero. Skip it. This mask does not depend on the input order.

Process remaining digits from low to high. For descending order complement each byte before counting, **not** the final row order. Exclusive prefix sums give disjoint bucket starts; the counts sum to L. Scattering from left to right preserves encounter order in each bucket, so a later digit cannot disturb ties established by earlier passes. Alternate q with the temporary rows and copy back only for odd parity.

Work is O(L + passes × (L + 256)) plus constant shape checks. Each nonconstant digit takes a counting and scattering scan, even for a small input. This is a work bound, not a measured crossover point against comparison sorting.

### Choosing for a contiguous column

Each cell gives **radix / [argsort](INDIRECT.md) source ticks** for one ascending stable order of the same keys. Both produce the entire index vector. Radix uses an extra n + 256 scratch words; argsort uses none.

| Rows | Equal (0 passes) | Seven low-byte values (1) | All bytes vary (8) |
|---:|---:|---:|---:|
| 16 | 660 / 4449 | 7891 / 4367 | 56076 / 4234 |
| 128 | 4916 / 64029 | 23235 / 61819 | 132012 / 61513 |
| 512 | 19508 / 333629 | 75843 / 322755 | 392364 / 320064 |

Skipping constant bytes paid off for equal keys. With seven values it took more work at 16 rows and less at 128 and 512. **Argsort used fewer ticks on every wide-key sample.** These are evaluator counts, not native timings or a general cutoff.

Run `library_cases library-order-work stdlib` from the checkout with the corresponding development tools. The [control](../../bootstrap/recovery/trame/library_radix_controls.trame) gives each call a million ticks. It checks every row against an independent ranking and consumes both results. Setup, reference work and result checks are outside the counts.

[Native example](../../bootstrap/verify/cases/radix.trame) · [independent controls](../../bootstrap/recovery/trame/library_radix_controls.trame).
