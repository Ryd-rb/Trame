# WebAssembly 32 · closed core module 1

Use the [same two originals and ordered descriptor](LINUX.md#reproduce-the-ordered-input).
In an empty work area:

```text
tramec-native build choose.trc --target wasm32-c/1 --out core
tramec-native check core --expect PIN
tramec-native replay core --out fresh --expect PIN
```

Substitute the external lowercase SHA-256 of the resulting manifest.
These commands produce and check files, never run them. This is a private
development profile for **core computation**, not a process, a component,
WASI, a browser adapter, UM16, W1 or W2. No host capabilities. No
compiler dependency on a module engine or assembler. See the
[private campaign](../../../../../bootstrap/verify/CROSS.md).

## Scope

* Exact target **wasm32-c/1**, ID 90, manifest `trame.module/1`,
  `target.trc` exactly
  `!1 (format trame.closed/1 id 90 profile wasm32-c/1)`.
  Use the twelve [closed scalar members](LINUX.md), original binding,
  operation matrix, limits, fault priority and tick rules. Also refuse
  FoldBytesV1 and ScanBytesV1 anywhere. The `program` member is a binary
  module, not an OS executable. No mode or imports. Limit 64 MiB **as
  stored**, without padding or an external data file.
* [WebAssembly Core 1.0, 5 December 2019](https://www.w3.org/TR/2019/REC-wasm-core-1-20191205/),
  little-endian binary version 1. Only the exact sections and integer
  instructions described below. No start, imports, custom sections, data
  segments, floats in code, post-MVP extensions, shared state or growth.
  Require a fresh, successfully validated instance with empty imports.
  Insufficient engine resources, rejected modules, unexpected traps or
  missing exports are not Trame faults. Never substitute engine status,
  process exit or a truncated low byte for the invocation result.

## Interface

The only exports, in order, are functions of type [] → [i32]. Interpret
the results as unsigned bits. Observe the **same instance** throughout.

| Export | Before the first run | After the run |
|---|---|---|
| `run` | Executes to termination | Returns the same value again without further logical steps |
| `fault` | 0 | 0 or the first fault kind |
| `word` | 0 | 0 on success; failing TCODE word PC otherwise |
| `ticks` | 0 | Committed sites, 0 to 65,536 inclusive |

On success `run` returns the **full u32**. On a checked fault it returns
5. A successful 5 has `fault=0`; an overflowing addition has `fault=10`.
For the ordered example the tuple is [42,0,0,5]. The getters expose no
memory, host calls or state mutation.

## Binary layout

Let R be the positive number of mapped sites (at most 262,144 by map
capacity). Fixed five-byte LEB fields below use four continuing low groups
then a final group of the remaining bits, with unused bits zero. For
nonnegative i32 constants the last sign bit must also be clear. Use
fixed ten-byte signed LEB for all source i64 literals: nine continuing
groups then 0 or 127 according to bit 63. Use the specified signed
representation of negative constants. Inside site bodies, also use five
bytes for word PCs, successor and continuation rows, cell displacements
and bounds derived from the source. Other fixed literals, counts, indices
and lengths use minimal encodings. No extra bytes.

1. Magic and version. Type section at byte 8: two signatures, [] → []
   and [] → [i32]. Function section at 18, five-byte length and count,
   four type-1 functions followed by R type-0 functions.
2. Table at 33+R, private funcref, min=max=R (both five bytes).
   Memory at 48+R, private, min=max=17 pages of 65,536 bytes.
   Globals at 54+R: six mutable i32, initialized with i32.const;
   V=65536, F=12304, fuel=65536, fault=0, pc=entry row (five bytes),
   word=0. Export section at 97+R: indices 0 through 3 as above.
3. Element section at 129+R, five-byte length, a single active segment
   for table 0, offset i32.const 0. Five-byte vector length R and five-byte
   function indices 4 through R+3 in order. Never mutate the table.
4. Code section at 145+6R, five-byte size and count R+4. The four
   public function bodies including their one-byte size prefixes occupy
   66, 5, 13 and 10 bytes. First private body at 250+6R. Each map range
   starts at the five-byte body size and ends just after the final end.
   A nonzero arm points immediately **after** else. No holes or overlay.

## Execution

* The zero-initialized memory holds tuple scratch X at 8192, frames
  starting at 12288 and register cells starting at 65536. The respective
  exclusive ends are 12288, 16384 and 1114112. Relative offsets use the
  checked site index; even the maximum 4 MiB word stream has fewer than
  2²⁰ words. Multiplication by 16, tuple sums, V and effective addresses
  fit i32 without wrapping. Store each cell as two aligned i64s, clearing
  the high half. Frame fields are aligned i32s at offsets 0 and 8.
* On first invocation write the synthetic root frame (saved V=65536,
  continuation=−1). Loop until pc=−1, dispatching row pc by call_indirect
  of type 0 on table 0. No native recursion. A site has three i64 locals
  for operands and result. Set word to the original PC before the fuel
  check. Fault if fuel is zero. On any fault set the kind and pc=−1 and
  return immediately, preserving committed state and fuel. Otherwise
  decrement fuel once on commit.
* Before scalar work guard one new cell. Use unsigned i64 comparisons,
  unsigned extension of boolean values, widened addition and a 2³²−1
  guard, prechecked subtraction, and unsigned shift after checking
  count ≤31. Advance to the next site. Registers use V-relative memory,
  not a lossy i32 encoding of a 64-bit value.
* A conditional wraps the validated boolean to i32 for if/else. Stage
  every selected tuple in X before overwriting registers. For a jump
  commit to V and set pc to the destination block row. On call require
  F<16384 then check the callee tuple fits beyond the live locals. Save V
  and next row at F, advance F by 16 and V past the locals, commit and
  select the callee entry. On return commit to V, back up F by 16 and
  restore V and pc from that frame. On successful termination read the
  result from X. No observable partial transfer.

## Independent handoff

Reconstruct both packages from authenticated originals. Check the full
binary, LEB widths, section and function bounds, instance initialization,
table, signatures, labels, stack typing and memory access before drawing
any conclusions from maps. Account for all helper code, direct and indirect
edges, untaken arms, storage and fuel boundaries, fault priority, ticks
and state on repeat invocation. Establish trap freedom under the stated
resource assumptions and compare complete logical streams. Tool validation,
instruction listings, matched tuples and even two matching engines do not
supply these proofs, physical qualification or release authority.
