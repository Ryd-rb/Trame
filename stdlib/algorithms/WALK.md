# Map, filter and fold with explicit providers

The [loop module](walk.trame) makes ordinary direct calls to two **procedure contracts**. You decide the provider at link time. No registry, allocator, dispatch table, closure conversion or default library is linked automatically. To use the supplied [range and sum policies](policy.trame), put that file before the loop module and your [caller](../../bootstrap/verify/cases/walk.trame). To keep just one loop or replace one policy, [project the root](../SELECTION.md) and supply only its actual provider.

```text
focus stdlib/algorithms/walk.trame --plan map_filter_u64 > map.trc
focus stdlib/algorithms/walk.trame --library map.trc > map.trame
focus stdlib/algorithms/walk.trame --library map.trc --check map.trame
```

The exact declaration names in order are `walk_project_u64` (import), `walk_at`, `walk_shape`, `walk_end`, `map_filter_u64`. The [alternate build](../../bootstrap/verify/library.trame) puts the [positions policy](../../bootstrap/verify/cases/policy_positions.trame) before that projection and the [positions caller](../../bootstrap/verify/cases/positions.trame) after it. It keeps odd absolute indices instead of transforming their values. Neither the supplied policies nor the reducer is required. Review a new provider as executable code: the contract name alone is not a proof of behavior.

## Loops

Lengths, cursors, budget and values are u64, status and detail u16. Both loops visit the initialized u64 word array p from index `from` up to n, consuming at most `budget` **items**, including skipped ones. The scheduler chooses the budget; this is not a time bound on a provider. The next cursor is absolute. Resume with that cursor and an unchanged input suffix and policy.

| Call | Returns |
|---|---|
| `map_filter_u64(p,n,from,budget,q,c,context)` | s, next, written, detail |
| `fold_u64(p,n,from,budget,seed,context)` | s, next, accumulator, detail |

* 0: exhausted, next=n. This takes precedence over a simultaneous budget limit.
* 1: reached the budget before the end. Use the returned accumulator as the next seed, or advance the destination by **written** words, not by the number visited.
* 2: the next **kept** item needs space. The policy has run, but the item was not consumed. Even at c=0 dropped items can make progress.
* 3: invalid shape (n or c above 2⁶¹−1 or from>n). All payloads zero, no memory access.
* 4: a policy refused the current item; detail is its nonzero code. This precedes checking the destination. Like status 2, the cursor names the unconsumed item; preserve the complete prefix.
* 5: reducer requested successful early stop. Its new accumulator and the cursor **after** that item are returned even when it was the last item.

Detail is zero except on policy refusal. There are no speculative reads past the current item. Grant read access to visited input words, write access to the output prefix and the context reads required by the chosen policy. Arrays are naturally aligned. The supplied policies take separate, immutable contexts. Use disjoint output or compact exactly in place starting at p[from]. In-place writes cannot overtake the current item. For a partial in-place run track each output segment separately; a later segment may not be contiguous. Access faults are not refusal codes.

## Provider contract

Use `NAME_contract` for every named procedure. Policy calls are synchronous, deterministic and must not mutate borrowed state. Retrying an unconsumed item may invoke the policy again.

* `walk_project_u64(context:ptr,index,value) → (detail,mapped,keep:bool)`. The supplied provider takes aligned u64 words [lo,hi,scale,shift]. Inverted bounds refuse with 3. Values outside the inclusive bounds are dropped; neither case needs the last two words. Otherwise retain value×scale+shift, refusing overflow with 4. A drop returns zero mapped value. The alternate provider ignores context and value.
* `walk_reduce_u64(context:ptr,index,value,acc) → (detail,next,more:bool)`. The supplied provider checks acc+value, refusing overflow with 4. Otherwise return this sum and continue only while it is strictly below the target at context[0]. A nonempty call always considers the first item, even if the seed already reaches the target.

The supplied policies ignore index. On refusal both return zero value and false. Traversal uses constant extra storage and one policy call per visited item. Callback work and storage are additional.
