# Size integer compute work

[dispatch.trame](dispatch.trame) is a set of pure arithmetic helpers. No imports, clock, allocation, device discovery or submission. Supply limits from your chosen backend. The [compute profile](../../bootstrap/gpu/COMPUTE.md) and its [entry](../../progress/provisional/self-host/compiler-01/work/app_device.trame) and [memory](../../progress/provisional/self-host/compiler-01/work/app_memory.trame) readers define the source bounds used here. Other checks, including per-axis device limits, descriptor and memory requirements, queue rights, barriers and safe concurrent access, remain separate.

Every numerical parameter and payload is u64; status is u16. **0** means success for the stated checks, **1** means unavailable or outside issued work, **3** means invalid source dimensions or metadata. Validate source bounds first. Refusal clears payloads. Treat 1 as a reason to consider a separately checked alternative, never authority to run a fallback.

## Resource checks

* `dispatch_entry(x,y,z,shared,fuel,max_local,max_bytes,need_wide,have_wide)` returns status, local invocation count, shared **bytes**, and local × fuel. Each dimension and their product must be 1..1024, shared 0..16384 words and fuel 1..16777216. The last two inputs are booleans. Return 1 if local exceeds max_local, four times shared exceeds max_bytes, or wide arithmetic is needed but unavailable. The product with fuel is a per-group source iteration budget, not elapsed time.
* `dispatch_buffer(arrays,used,words,max_bytes,free_bytes)` returns status, new array count, new total words, and the added byte count. Each existing public array accounts for 1..268435456 words: arrays ≤ 31, arrays ≤ used ≤ arrays × 268435456 and used ≤ 536870912. Require 1..268435456 new words. Return 1 if adding the array would exceed 31 arrays or 536870912 words, or its four-byte words exceed either the per-buffer byte limit or free byte allowance. Account separately for overhead and alignment. The operation reserves nothing.

## Direct one-dimensional tiles

`dispatch_tile(n,local,limit,tile)` returns status, first item, live count, group count, padding lanes and total tiles. The axis has 1..1024 lanes per group and an externally supplied positive group limit up to 2147483647. Let G = min(limit, floor(2³¹/local)). One tile spans at most S = G × local items, so a tile-local invocation ID always fits signed 32 bits. Number tiles from zero. Return 1 if tile ≥ ceil(n/S), including n = 0. Otherwise first = tile × S, count = min(n − first, S), groups = ceil(count/local), padding = groups × local − count.

`dispatch_lane(count,local,group,lane)` returns status, tile-local invocation offset, active:bool. Use the same local bound. Count must not exceed floor(2³¹/local) × local. Return 1 if group ≥ ceil(count/local) or lane ≥ local. Otherwise offset = group × local + lane. Padded lanes have a real offset but active is false: **branch before adding first or forming any address**. The kernel must support rebasing. Independent tiles are not a device-wide synchronization proof.

For 197 items, local 64 and at most two groups per launch, tile 1 returns (0,128,69,2,59,2). Group 1 lane 4 handles item 196. Lane 5 is padding. No group is issued for an empty tile. All operations use constant time in the number of items and constant auxiliary space.

[Native caller](../../bootstrap/verify/cases/dispatch.trame) · [independent controls](../../bootstrap/recovery/trame/library_dispatch_controls.trame) (`library-dispatch stdlib`).
