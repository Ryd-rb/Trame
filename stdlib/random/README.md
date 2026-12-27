# Reproducible sampling

This profile is for tests, simulation and replay, **not secrets**. No OS, time, entropy, hidden state or shared generator. Supply and retain the state, stream identifier, algorithm and exact operation sequence. [Select](../SELECTION.md) a raw generator, a jump, the interval mapper alone or the complete shuffle. `sample_u32` needs no generator. No call allocates.

Numbers are u64 except `status:u16` and `word:u32`. The table lists payloads after status. **0** succeeds, **1** means rejection or incomplete work, **3** means invalid arguments. Check status before using a sample. An invalid stream is refused even for zero work.

## [PCG XSH RR 64/32](pcg.trame)

| Call | Payload |
|---|---|
| `pcg32_seed(seed,stream)` | initial state (0 on error) |
| `pcg32_next(state,stream)` | next state, output word |
| `pcg32_advance(state,stream,delta)` | state after delta draws, no output |

Version 1 uses the [PCG 32-bit algorithm](https://www.pcg-random.org/download.html). The stream is in [0,2⁶³), not a raw increment. Each stream has increment I = 2 × stream + 1 and transition T(x) = 6364136223846793005 × x + I, modulo 2⁶⁴. Seed to T(seed + I) with the same wrap rule. Every state is valid. Invalid streams preserve a supplied state and give a zero output word.

For each draw, take bits 27–58 (low bit numbered 0) of x XOR (x shifted right 18), and rotate that 32-bit value right by the top five bits of x. Use the **old** x. From seed 42, stream 54, the first two outputs are `a15c02b7` and `7b47f409` in hex. See the [reference sequence](https://www.pcg-random.org/using-pcg-c-basic.html). Streams are not a promise of statistically independent samples.

To skip ahead, compose affine steps by squaring: the square of x ↦ ax + b has coefficients a² and ab + b. Apply selected powers in increasing bit order, at most 64 iterations, with zero steps an identity. A skip counts **raw draws**, not accepted samples.

## [Bounded sampling and shuffle](sample.trame)

| Call | Payload |
|---|---|
| `sample_u32(word,bound)` | value in [0,bound) or zero on refusal |
| `pcg32_below(state,stream,bound,limit)` | next state, accepted value or zero, raw draws used |
| `shuffle_u64(p:ptr,cap,remaining,state,stream,limit)` | next state, remaining prefix length, raw draws used |

**Bound:** 1 through 2³² inclusive. Use [Lemire's multiply and reject method](https://arxiv.org/abs/1805.10941). Split the exact word × bound into high and low 32-bit halves. Reject if low < 2³² mod bound. Since the remainder is below the bound, skip the division when low ≥ bound. Otherwise test it; never replace rejection by a plain remainder of the word. Return high on acceptance. For each high value the accepted products lie in a half-open interval of length 2³² − (2³² mod bound), an exact multiple of the bound. There are equally many multiples in each interval. This removes mapping bias for uniform words, not defects in the source.

**Budget:** the mapper returns 1 for a single rejected word. The generator adapter retries until success or the draw limit, advancing even on rejection. Exhaustion gives 1. An invalid stream or bound gives 3 before budget checks. The two stateful sampling operations leave state and remaining count unchanged on 3, with zero value and zero draws.

**Permutation:** supply an aligned, initialized, exclusively readable and writable u64 prefix. Capacity is in words, at most 2⁶¹−1. Require remaining ≤ cap and remaining ≤ 2³², otherwise 3 before access. Start at the full length. For n > 1, sample below n and swap that index with n−1, skipping all memory accesses on a self swap. Decrement n. The suffix is final. No touches beyond the current prefix. A missing grant is a fault.

* Success leaves 1 item (0 for empty). With zero or one item there are no draws or accesses.
* On exhaustion with n > 1, resume with the **same buffer, returned state and returned n**, same stream and a fresh limit. Never restart from the original length. Earlier swaps remain committed.
* For `[1,2,3,4,5,6]` with the seed above, budgets 2 then 3 give the same result as 5 at once: `[1,6,2,5,3,4]`. Each accepted draw fixes one more position. Rejections cost budget but do not change the array. Total work is linear in draws used plus constant overhead.

[Native restart and jump checks](../../bootstrap/verify/cases/sampling.trame) · [independent controls](../../bootstrap/recovery/trame/library_sampling_controls.trame) (`library-sampling stdlib`).
