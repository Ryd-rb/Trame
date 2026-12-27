# Integer probabilities and samples

[These operations](chance.trame) accept a **word**, not a generator. Supply a uniform u64 and retain its origin for replay. No imports, allocation, OS entropy or hidden retries. Intended for tests and simulations, **not secrets**. Do not assume that concatenating outputs from a small generator automatically makes an independent uniform 64-bit source.

All arguments and results are u64 except pointer p, status s:u16 and chosen:bool. Status 0 succeeds. On 1 retry the **same decision** with a fresh independent word, charging a retry budget. Status 3 means invalid input, 4 an unrepresentable weight sum. On refusal all other results are zero or false. A successful decision can still be false.

## Exact mapping

* `sample_u64(word,bound) → s,value` targets [0,bound). Zero bound gives 3.
* `sample_range_u64(word,lo,hi) → s,value` covers the **inclusive** interval. Reject hi < lo with 3. For the entire word domain, return word unchanged. Otherwise add lo to the successful result for bound = hi−lo+1.
* `bernoulli_u64(word,wins,total) → s,chosen` selects with probability wins/total. Require total > 0 and wins ≤ total. The two deterministic cases succeed even on a word that the underlying mapper would reject. Otherwise test whether the accepted result is below wins.

Let W = 2⁶⁴. Split the exact 128-bit product word × bound into high and low halves. As in [Lemire's algorithm](https://arxiv.org/abs/1805.10941), reject just when low < W mod bound. If low ≥ bound, skip computing the remainder. Otherwise use (W−bound) mod bound. For each high half h below bound, the accepted products lie in [hW + W mod bound,(h+1)W). That width is divisible by bound, so every interval contains exactly the same number of multiples of bound. This establishes uniformity **conditional on acceptance and a uniform input**, not generator quality.

## Stream without a known length

`reservoir_slot(word,i,k) → s,chosen,index` plans the arrival of item i (zero-based). The caller owns k slots. A zero capacity always skips. Fill slot i for the first k arrivals. For later items draw in [0,i] and replace that slot only if below k; the last possible i, 2⁶⁴−1, uses the entire word. On a skip return index 0. No slot is touched. Advance the stream only on success.

Each new item enters with probability k/(i+1). Each existing item survives with probability i/(i+1), leaving the same inclusion probability for all items. This is a sample without replacement, **not** a random ordering of the chosen items. See [C++ sample](https://eel.is/c++draft/alg.random.sample).

## Integer weights

`weight_total_u64(p,n) → s,total` and `weighted_pick_u64(p,n,word) → s,index` borrow n naturally aligned, initialized, readable u64 weights. Require 1 ≤ n ≤ 2⁶¹−1 before access. Sum in order and stop on the first overflow (4). Reject a zero total with 3. A missing grant is a fault, not a zero weight. Keep the weights fixed through both passes.

The picker validates **all** weights before mapping the word. For an accepted ticket, take the first index whose inclusive cumulative sum exceeds it. While descending the remaining suffix, the residual ticket stays strictly below the remaining weight. A zero weight cannot win. For [0,7,0,9] the total is 16. Tickets 0…6 choose index 1 and 7…15 choose index 3. One or two linear passes, constant extra space and no stored cumulative table. The other functions are constant work.

Compare [Python choices](https://docs.python.org/3/library/random.html#random.choices) and [C++ discrete_distribution](https://eel.is/c++draft/rand.dist.samp.discrete). This contract uses exact bounded **integer** weights and reports retry or overflow rather than rescaling silently. For sampling with replacement, repeat with fresh words. See also [32-bit sampling and resumable shuffle](README.md).

[Native caller](../../bootstrap/verify/cases/chance.trame) · [independent controls](../../bootstrap/recovery/trame/library_chance_controls.trame) (`library-chance stdlib`).
