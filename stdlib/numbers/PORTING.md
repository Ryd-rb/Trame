# Porting 64-bit integer code

Start with the invariant you need. Translating a method name without the range, rounding and failure rules can change a correct program. These are **porting choices**, not promises of identical type inference, exceptions, formatting, latency or code generation. Select just the required [procedures](../SELECTION.md).

## Easy mistakes

| Probe | Required distinction |
|---|---|
| `midpoint(4,1)` | Rust [u64](https://doc.rust-lang.org/stable/std/primitive.u64.html#method.midpoint) and Trame give 2. C++ [midpoint](https://eel.is/c++draft/numeric.ops.midpoint) rounds toward the first operand and gives 3. |
| `2⁶³ << 1` | Python's mathematical result is 2⁶⁴. A valid 64-bit **count** can still lose the top bit. Use [exact shift](SHIFTS.md) when bits may not be lost. |
| `0−(−2⁶³)` | The [mixed](MIXED.md) unsigned answer 2⁶³ fits even though negating the signed operand in its own type does not. |
| `0 / 0` | A failed division. The separate predicate [is_multiple_of](POWERS.md) is true for this pair; it is **not** a guard for division. |
| `ff!` in base 16 | [parse_u64](../text/README.md) consumes two bytes successfully. Require end-of-field when the whole input must be a number. |

## Rust u64: one complete name index

Snapshot of [Rust 1.101.0 u64](https://doc.rust-lang.org/stable/std/primitive.u64.html) on 2026-12-27. The 157 entries are **3 associated constants, 10 associated functions and 144 methods** before the trait sections. Include deprecated and experimental names; appearance here does not imply stability. This is not a count of the capabilities shipped by either language. A row can point to a direct operation, a composition, an explicit difference or a remaining gap.

To reproduce, expand each brace group independently, joining adjacent pieces without spaces. An empty option contributes nothing. Compare against the three index sections by exact name, checking duplicates and differences in both directions. For example, `{checked_,}ilog{,2,10}` covers six spellings. Counts are by expanded name.

| Family | Count | Rust name patterns | Trame choice or missing contract |
|---|---:|---|---|
| Bounds | 5 | `BITS` `MIN` `MAX` `{min,max}_value` | Use constants 64, 0, 18446744073709551615. Bounds belong to the declared type, not a platform word size. |
| Digits | 4 | `from_ascii_bytes{,_radix}` `from_str_radix` `format_into` | [parse_u64 / format_u64](../text/README.md) handle bases 2…36. Prefix parsing, no sign. Require the final offset separately, and decide the leading-plus policy. Formatting is minimal lowercase, not general format strings. |
| Byte order | 11 | `{from,to}_{be,le}` `{from,to}_{be,le,ne}_bytes` `swap_bytes` | [read_be, read_le, write_be, write_le](../binary/README.md) with width 8. [swap_bytes](README.md#bits-module) reverses the word. Use explicit order at a foreign boundary. UM-S portable bytes are little-endian, not an introspection of a remote host. |
| Integer conversions | 10 | `cast_signed` `{checked,saturating,wrapping}_cast` `{checked,saturating}_cast_signed` `{checked,saturating}_truncate` `truncate` `widen` | [UM-S](../../design/spec/03-systems.md) has representability-checked casts and equal-width bit reinterpretation. Specify signedness and failure separately. A generic truncation, wrapping or clamping adapter for every source/target pair is still missing. |
| Word arithmetic | 17 | `abs_diff` `midpoint` `{checked,overflowing,wrapping}_{add,sub,mul,neg}` `saturating_{add,sub,mul}` | [Scalar](README.md) handles checked and saturated sums, differences and products. For result bits and overflow use [carrying_add, borrowing_sub](ARITHMETIC.md) with the incoming bit clear, or widening_mul with a nonzero high word indicating overflow. For unsigned negation subtract from zero. A nonzero low word alone does not establish success. |
| Wide chains | 5 | `borrowing_sub` `carrying_add` `carrying_mul{,_add}` `widening_mul` | [Word](ARITHMETIC.md#word-operations) returns low then high. For a single added word use carrying_mul_add with the other addend zero. For chains over caller-owned slices use [multiword operations](LIMBS.md). No implicit allocation. |
| Mixed signs | 9 | `{checked,overflowing,saturating,wrapping}_{add,sub}_signed` `checked_signed_diff` | [Mixed operations](MIXED.md) distinguish flags for success and overflow. For wrapping arithmetic take the first overflowing result. Do not negate a minimum signed operand to implement subtraction. |
| Division | 22 | `{checked,overflowing,wrapping}_{div,div_euclid,rem,rem_euclid}` `div_{ceil,floor,euclid}` `rem_euclid` `{checked_,}div_exact` `saturating_div` `{checked_,}next_multiple_of` `is_multiple_of` | [div_rem, ceil_div, align_up](README.md) and [checked_div_exact, is_multiple_of](POWERS.md). Unsigned Euclidean quotient/remainder coincide with ordinary division. Nonzero divisors cannot overflow. Zero divisors still require a policy; saturation does not make invalid division succeed. |
| Powers | 15 | `{checked_,}ilog{,2,10}` `{checked_,overflowing_,saturating_,wrapping_,}pow` `{checked_,wrapping_,}next_power_of_two` `isqrt` | [floor_log, checked_pow, isqrt and next_power_of_two](README.md) plus [overflowing_pow and saturating_pow](POWERS.md). Select base 2 or 10 explicitly. A failed next power of two returns zero and false. Use the zero payload alone only for an intentional wrapping result. |
| Positions | 15 | `bit_width` `count_{ones,zeros}` `{leading,trailing}_{ones,zeros}` `{highest,lowest}_one` `isolate_{highest,lowest}_one` `is_power_of_two` `reverse_bits` `{deposit,extract}_bits` | [Bits](README.md#bits-module): popcount, leading_zeros, trailing_zeros, first_set, last_set, floor_power_of_two. Complement within the word to count zero or leading/trailing one bits. Lowest isolated bit = x AND (0−x modulo 2⁶⁴). [mask_expand / mask_compress](../algorithms/PERMUTE.md#word-masks) handle arbitrary masks; extract in bits.trame handles a **contiguous** field. |
| Shift counts | 14 | `{checked,overflowing,unbounded,wrapping,funnel}_{shl,shr}` `{shl,shr}_exact` `rotate_{left,right}` | [Shift policy table](SHIFTS.md) and [rotations](README.md#bits-module). The first overflowing result uses a masked count, while the first checked result is zero for an excessive count. Do not narrow the count before checking it. |
| Stop on failure | 15 | `strict_{add,add_signed,cast,cast_signed,div,div_euclid,mul,neg,pow,rem,rem_euclid,shl,shr,sub,sub_signed}` | Distinguish a returned failure from an unrecoverable fault. Require a caller-owned stop policy. No promise of equivalent panic or unwinding behavior. |
| Unsafe shortcuts | 12 | `unchecked_{add,cast,disjoint_bitor,div_exact,funnel_shl,funnel_shr,mul,shl,shl_exact,shr,shr_exact,sub}` | No unchecked escape. Validate counts and conversions; for disjoint bit fields require an empty intersection before combining. A successful sample does not prove a precondition. |
| Polynomial products | 3 | `{carrying_,widening_,}carryless_mul` | Not implemented here. Ordinary integer products cannot stand in for these. |

## C++ bit operations

The [C++23 draft bit synopsis](https://timsong-cpp.github.io/cppwp/n4950/bit.syn) has 13 function names and `endian`. In the [working draft](https://eel.is/c++draft/bit.syn) the function count is 19. The six additions are listed separately. Check vendor support rather than assuming a draft feature is installed.

| Surface | Trame choice for this profile |
|---|---|
| `bit_cast`, `byteswap`, `endian` | Equal-width integer reinterpretation only, swap_bytes, explicit byte order. Not generic object-representation copying. |
| `has_single_bit`, `bit_ceil`, `bit_floor`, `bit_width` | is_power_of_two, next_power_of_two, floor_power_of_two, bit_width. Check representability of the ceiling. |
| `rotl`, `rotr` | rotate_left and rotate_right take unsigned byte counts. For a signed C++ count use its nonnegative residue modulo 64, not an unchecked narrowing. |
| `countl_zero`, `countl_one`, `countr_zero`, `countr_one`, `popcount` | Leading and trailing zero counts, word complements and popcount. Include zero and the all-ones word in tests. |
| Draft: `shl`, `shr` | [Signed distances](SHIFTS.md#signed-distance) support the left convention. For the right convention reverse the direction **after** handling counts outside −63…63. Do not negate a minimum signed count. |
| Draft: `bit_reverse`, `bit_repeat`, `bit_compress`, `bit_expand` | reverse_bits, [bit_repeat](POWERS.md), mask_compress and mask_expand. Repeat the low field, not the top field. |

## Python integer methods

The [Python 3.15 additional integer methods](https://docs.python.org/3.15/library/stdtypes.html#additional-methods-on-integer-types) cover a different domain: Python integers can exceed a machine word. Enforce range first. For larger magnitudes use [limb operations](LIMBS.md) with an explicit width and manage the sign and growth separately.

* `bit_length`, `bit_count`: use bit_width and popcount **on the magnitude**, not the sign-extended representation. For −1 both answers are 1.
* `to_bytes`, `from_bytes`: explicit widths 1–8 and explicit endian are covered by [binary fields](../binary/README.md). Signed two's complement, zero-width fields and wider values require additional policy. Reject an unrepresentable result instead of truncating it silently.
* `as_integer_ratio`, `is_integer`: a known integer gives itself over 1 and is integral by type. This says nothing about a floating argument. For actual rational operations see [signed fractions](FRACTION.md).

For another language family, compare Java [Long.compress and expand](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/lang/Long.html#compress(long,long)) with the same explicit word-mask operations. See the [whole-library crosswalk](../CROSSWALK.md) for other profiles.
