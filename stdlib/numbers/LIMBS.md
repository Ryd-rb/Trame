# Arithmetic across a slice of words

[Limbs](limbs.trame) updates existing u64 slices; it does not allocate or wrap a buffer in an integer type. Choose exactly the width you need and handle the carry explicitly. Use [Word](ARITHMETIC.md#word-operations) directly for a single step.

## Representation and access

Let B = 2⁶⁴. A slice p of n aligned words represents X = Σ p[i] Bⁱ, **least significant word first**. High zeros are allowed. This is a sequence of values, not a byte encoding. Use the [binary fields](../binary/README.md) for a wire order. An empty slice represents zero.

Counts, factors and word payloads are u64. Pointers are ptr. The first result s is u16. In order:

* Reject any count above 2⁶¹−1 with s = 3. Check both lengths before comparing.
* Reject a bad division prefix or divisor with s = 1.
* Otherwise s = 0. Each refusal returns a zero payload (false for a bit) and makes **no memory access**. Insufficient access to a required word remains a fault, not a status. Do not rely on rollback for a fault.

Supply initialized read-only words for queries. For updates p must be readable and writable, q read-only, with q either **identical** to p or disjoint. Both operands mean the original values even at identical pointers. No access for an empty slice, no partial overlap for an update. Nothing outside p[0,n) is written.

## Query

* `limb_used(p,n) → s,k` returns the smallest k with X < Bᵏ. Thus zero uses zero words. Stop at the first nonzero word from the high end. Lower words need not be accessed.
* `limb_compare(p,n,q,m) → s,order:i64` compares the two **magnitudes**, returning −1, 0 or 1. Find each used length, then compare from the high end if lengths tie. The slices may overlap.

## Update

Let W = Bⁿ and P be p **after** success, 0 ≤ P < W. Let Y denote the value of the n words in q. All five calls replace exactly n words. The status is not the carry.

| Call | Second result | Exact relation |
|---|---|---|
| `limb_add(p,q,n,c:bool)` | h:bool | X + Y + c = P + hW |
| `limb_sub(p,q,n,c:bool)` | h:bool | X − Y − c = P − hW |
| `limb_scale(p,n,f,c)` | h | X f + c = P + hW |
| `limb_mac(p,q,n,f,c)` | h | X + Y f + c = P + hW |
| `limb_div(p,n,d,h)` | r | hW + X = P d + r, 0 ≤ r < d. Require h < d. |

Use 0 or 1 for the value of a bit in these equations. At n = 0, W = 1; each call passes its valid final input through as the second result. The first four calls consume low words first. Feed the carry or borrow into the **next higher** slice. Division starts at the **highest** slice; start with h = 0 for ordinary division and feed each remainder into the next lower slice.

**Example.** To append a decimal digit 7 to 18446744073709551615, start with one word set to its maximum. Call `limb_scale(p,1,10,7)`. The word becomes 18446744073709551613 and the returned high word is 9. Retain both. To undo, `limb_div(p,1,10,9)` restores that maximum and returns 7. A carry is part of the mathematical answer, not an instruction to grow a buffer.

## Bounds and selection

Updates take one pass with constant extra space. The largest multiply-accumulate digit totals (B−1)² + 2(B−1) = B²−1, exactly within two words. At every division step the prefix is below d, so prefix × B + digit < dB. The quotient fits one word. Use word arithmetic when the prefix is zero; otherwise a single wide quotient gives both the quotient digit and, by subtraction, its remainder. Query work is at most linear. The scans and division are data-dependent.

`limb_used`, `limb_compare` and `limb_div` require no provider after [selection](../SELECTION.md). Addition, subtraction and each product require only the corresponding [Word](word.trame) procedure, not division or other numeric facilities. For a full module list Word before Limbs. See the [provider index](../PROVIDERS.md).

The chaining model extends [Rust word products](https://doc.rust-lang.org/stable/std/primitive.u64.html#method.carrying_mul_add). The division prefix condition corresponds to [Go Div64](https://pkg.go.dev/math/bits#Div64), with status rather than panic. Unlike [Python integers](https://docs.python.org/3.15/library/stdtypes.html#numeric-types-int-float-complex), this does not supply a sign, implicit resizing or general division between slices.

[Native caller](../../bootstrap/verify/cases/limbs.trame) · [independent controls](../../bootstrap/recovery/trame/library_limbs_controls.trame) (`library-limbs stdlib`).
