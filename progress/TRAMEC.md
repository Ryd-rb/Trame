# Tramec migration ideas

This note tracks ZUNO findings for the [self-hosting plan](0009-self-hosting.md). Paths refer to Trame at `1deb006` and the evolving draft identified in each review. Findings are source-level unless a verification result is explicitly recorded.

## ZUNO-141 through ZUNO-160 · 23 December 2026

The nine-minute retrieval window returned all 20 IDs and zero unreadable items. The queue hash was `855e02752a5f88a71a263f04a814234722c55278bef01dcddd5f7a38a73934b1`. Review used the compiler-01 draft at `7da4e77`, chapters 03 and 13, typed-02 and ports-01. Every response needed at least one branch spelling corrected. The implementations in `work/scheduled.trame` use explicit `go` and `if` transfers. The ranking weighs first-error preservation, reuse and implementation cost. The final column identifies deferred cases in `work/cases/zuno/scheduled.trc`. These producer cases exercise the new helpers through the source interpreter and have no authority over independent judgments.

| Rank | Reply | Decision and evidence | Deferred case |
|---:|---:|---|---|
| 1 | 151 | Adapted. Check every adjacency and bound before the first write. The validated delta then fits in 128 bits. | Late gap and deficit with read-only grants, carry and borrow |
| 2 | 147 | Adapted. Search the first possible segment, then preserve byte order and permission precedence. Writes skip marks. | Earlier uninitialized byte and later gap, tiny shares |
| 3 | 156 | Adapted. Separate order from payload errors. A cancellation request still permits ordinary completion. | Timeout, repeated request, partial completion, repeated visibility |
| 4 | 141 | Adapted. Compare the signed displacement against the available distances before adding. | Both i128 extremes and u64 one-past |
| 5 | 148 | Adapted. Share 147's binary search and copy rows backward, including the split row. | Full table, exact boundary, distinct tail |
| 6 | 153 | Adapted. Check both operand widths together and record the old release even on failed CAS. | Upper limb mismatch and unchanged successful write |
| 7 | 146 | Adapted. Require reduced shares before scaling to units of 2^-127. Mark larger exponents unresolved. | Noncanonical zero, full, odd numerator, exponent 128 |
| 8 | 150 | Adapted. Check one-based identity and lifetime before offset and frame. | Outer-frame one-past, escaping current-frame pointer |
| 9 | 158 | Adapted. Keep completion and visibility distinct. Only a strictly intervening visibility tick allows finish. | Stale actor binding, blocked, partial and cancelled |
| 10 | 152 | Adapted. A refused choice scans for other runnable actors before classifying terminal or deadlock. | Two waiters, external choice and completion |
| 11 | 154 | Adapted. Bind endpoint identity as well as payload tuple and causal ticks. | Wrong instance, duplicate post and blocked take |
| 12 | 155 | Adapted. All active phases exclude CPU access, even visible transfers awaiting finish. | Retired then visible, touching ranges, overflow |
| 13 | 142 | Adapted. Use last-byte bounds and share the forward and inverse displacement. | Last u64 address, aliases, invalid inverse |
| 14 | 144 | Adapted. Check width before extent and extent before alignment. | Simultaneous defects, insufficient alignment |
| 15 | 157 | Adapted. Copy only the confirmed byte prefix and set exactly its marks. | Existing suffix, zero bytes and excess count |
| 16 | 149 | Adapted. Compact in place, skipping stationary stores and comparing both limbs. | Equal adjacent runs and removed gaps |
| 17 | 159 | Adapted. Reuse 153's width check for ports with exact direction. | Invalid direction, bit 127 and high-limb mismatch |
| 18 | 160 | Adapted. Check model authority before loading and reuse 159's queued-read checks. | Denied model, bits 64, 127 and 128 |
| 19 | 143 | Adapted. Mask the wrapping negative cursor and check remaining capacity before adding. | High alignment, exact end and rounding overflow |
| 20 | 145 | Adapted. Require one whole authorizing row for the requested direction. | Overlapping partial rows, first match and overflow |

The job decoder, runtime callers, end-to-end replay, independent correspondence checks and bulk execution remain pending. No timing claims follow from the algorithmic comparisons.

## ZUNO-121 through ZUNO-140 · 23 December 2026

The ten-minute clipboard window yielded all 20 requested replies, zero missing and zero unreadable. The queue hash was `5e5896289be855c10fead074bef79558b2be0090f4d2175c86405a95fc221e86`. Review used the compiler-01 draft at `7da4e77`, the Win64 layout of the installed Vulkan headers and the corresponding surface code. The ranking favors correctness and reuse across applications. All entries contributed to `work/player.trame`. The last column names pending coverage in `work/cases/zuno/player.rs`. There are no measurements or executed compiler checks for this batch.

| Rank | Reply | Decision and evidence | Deferred case |
|---:|---:|---|---|
| 1 | 122 | Adapted. A CPU surface can have 32 public buffers. A compute plan reserves one for private state. Validate each graphics row while writing and discard a failed block. | Mixed descriptors, empty sets, 32-slot boundary |
| 2 | 121 | Integrated. Two separate stage names and a dynamic-rendering chain fit a 768-byte call buffer. | Distinct names and independent blend and capture flags |
| 3 | 132 | Integrated. Keep enabled features separate from queried capabilities and compact the extension list. | All four extension combinations |
| 4 | 136 | Integrated. A 128-bit product holds the 8193-delta limit times a 24-bit significand. Use exact floor and saturation to avoid a rounding dependency in diagnostic timing. | Tiny periods, carry, saturation, invalid exponent |
| 5 | 131 | Integrated. Compute-only submissions leave wait and signal fields empty. | Present and compute submissions with reused storage |
| 6 | 125 | Integrated. Keep stage and access masks at full width and the queue family sentinel on both sides. | Access bit 32, ignored family indices |
| 7 | 133 | Integrated. Only the validation mode enables the synchronization chain and layer. | Layer disabled, high addresses and API version |
| 8 | 138 | Adapted. Share signed extraction with pointer input and translation with the synchronous message queue. | Negative coordinates, repeated keys, synthesized mouse |
| 9 | 135 | Integrated. Check stride and pool separately and avoid shifting by the machine width. | Zero, 36 and 64 bits, pool-only overflow |
| 10 | 134 | Integrated. Selection requires queue flags, capacity and presentation support in one family. | Unsupported widths and graphics-only families |
| 11 | 126 | Integrated. Encode exact viewport axes through 2^24 using integer normalization. | Axes 1, 3, 1920 and the upper bound |
| 12 | 123 | Integrated. Only one of the two argument pointers is set for a binding. | High handle and inactive pointer |
| 13 | 137 | Integrated. Measure before writing and take the unsigned magnitude of signed minimum. | Exact capacity and unchanged one-short input |
| 14 | 130 | Integrated. Reuse 102 and carry the selected transform and alpha to the swapchain call. | Fixed extent and transform selection |
| 15 | 129 | Integrated. Keep allocation and view records disjoint in a single reusable block. | Nontrivial level count and high handle |
| 16 | 139 | Integrated. Check monotonicity during wide summation and use nearest ranks. | Carry, inversion and 20 values |
| 17 | 127 | Integrated. Bound the shift before clamping a short axis to one. | Last legal level, excess and asymmetric axes |
| 18 | 140 | Integrated. Wrap a shelf only when the right margin would be crossed. | Exact fit, wrap and exhaustion |
| 19 | 124 | Integrated. Use one embedded compute stage and the requested optimization flag. | Quick compilation and normal compilation |
| 20 | 128 | Integrated. Two aligned paired stores cover adjacent filter and address fields. | Reset padding and unchanged argument values |

These are checks of source and ABI arguments. Vulkan device behavior, validation reports, workload results and the independent compiler checks remain separate obligations.

## ZUNO-101 through ZUNO-120 · 23 December 2026

The eight-minute clipboard window yielded all 20 matching replies, zero missing IDs and zero unreadable items. This round used the local queue `private/ZUNO.json` with SHA-256 `74d9c35acb01871b782db372c327f7a5601dafbd4ac6e1ee15eb39b07ac49811` and the compiler-01 draft at `7da4e77`. The ranking favors correctness at service boundaries and coverage of both player modes. Each retained algorithm is in `work/player.trame`. The last column identifies pending cases in `work/cases/zuno/player.rs` for the installed driver. No runtime or speed result is claimed.

| Rank | Reply | Decision and source evidence | Deferred case |
|---:|---:|---|---|
| 1 | 108 | Adapted. Check each local axis, the two-axis product before multiplying again, shared bytes and Int64. A full three-axis product may exceed u64. | Maximal u32 axes and one-short limits |
| 2 | 109 | Adapted. Check both command lists and bound the indirect base by 893 to exclude the fault word. | Empty startup and bad final dispatch |
| 3 | 101 | Integrated. Match all required memory flags within the mask. First local wins, otherwise the final compatible type wins. | Bit 31, empty range and two fallbacks |
| 4 | 111 | Integrated for validated plans. Count private storage, optional metrics, per-slot allocations and public resources. | Exact range and insufficient allocations |
| 5 | 106 | Adapted. Drop a redundant invalid Boolean. Preserve first retained draw consumption and check cache keys before CPU counts. | Invalid count on cache hit and miss |
| 6 | 105 | Adapted. Preserve the broad source dependency on sample-to-color transitions and reject unknown layouts. | Exact masks and invalid enum |
| 7 | 110 | Adapted. Validate each binding index and both descriptor and combined resource budgets. | Each one-short limit |
| 8 | 112 | Adapted. Track presence separately and carry the masked deltas into the high word. | Missing versus zero, wrap and carry |
| 9 | 116 | Adapted. Validate the scalar range and reserve terminator space for each UTF-16 output. | Truncation, surrogate, overlong and one-short |
| 10 | 104 | Adapted. Check the extension terminator at the exact name length within the 256-byte field. | Suffix and length 255 |
| 11 | 102 | Adapted. Use Boolean constants, reject inverted extents and honor 1, 8, 2, 4 alpha priority. | Fixed and clamped sizes, missing alpha |
| 12 | 115 | Integrated. Scope errors precede probe and mode errors in the player parser. | Competing violations |
| 13 | 114 | Adapted. Require typed u16 loads and preserve the signed lower endpoint. | Signed endpoints and unsigned sample cap |
| 14 | 120 | Integrated. Emit a complete cancel record on overflow and the reserved leave identifier. | Full queue with stale data |
| 15 | 119 | Adapted. Update focus before applying probe filtering. | Two focus changes around a close |
| 16 | 118 | Integrated. Preserve sign bits and avoid controller reads during probes and inactivity. | Extreme stick values and empty input |
| 17 | 107 | Adapted. Derive resource requirements from kind and level count. | Allocation flags and zero extent |
| 18 | 103 | Integrated. Preserve enumeration order while checking both format and color space. | Wrong space before valid formats |
| 19 | 117 | Integrated. Widen scaling and truncate signed half-differences toward zero. | Probe on smaller odd display |
| 20 | 113 | Integrated. Stop the heap sift when the replacement already dominates both children. | Duplicates, descending, empty and unsigned maximum |

Several supplied fragments used quoted Boolean digits. The installed subset requires the signs `+` and `-`. Helper order also changed where a caller preceded its callee. All decisions remain subject to the bulk compilation, independent correspondence and actual application runs in Decision 0009.

## ZUNO-81 through ZUNO-100 · 23 December 2026

All 20 requested replies were present in the 180-minute clipboard window. None were unreadable. The review compared the proposals with the active `progress/provisional/self-host/compiler-01/work/` draft based on `1deb006`. The local queue for this round had SHA-256 `5dae56a0e1a7812b4ba971c36cfdd9e8215cc028950c6929213339e23e50ce5d`. Keep the working queue in `private/ZUNO.json` in this checkout and the reviewed findings here.

Ten replies contributed changes, three are deferred and seven were rejected. Rank favors correctness and usefulness in the current migration, then expected savings in the actual callers. Estimates count source operations on the indicated path. Elapsed time, memory and energy remain unmeasured.

| Rank | Reply | Decision | Source finding and expected effect |
|---:|---:|---|---|
| 1 | ZUNO-81 | Applied fix | `search.trame` now passes a pointer through `powers`. This repairs a type error. Kept the original queue order and rejected six skip stages. On mask bits 1,3,…,63 they would do 224 shifts instead of 64. |
| 2 | ZUNO-85 | Applied | `bytes.trame/xzero` peels unaligned bytes and loops by word up to floor(end/8). `tuples.trame/front_start` clears 2 MiB in one call, so 262,144 whole-word iterations lose the alignment and remaining-length checks. No rounding up near the u64 limit. |
| 3 | ZUNO-86 | Applied | `transfer.trame/xoperand` reads one tag when capacity is zero. A local costs 2 × (3 + 4) bytes, a literal 2 × (2 + 8). This skips four field calls per operand on the sizing pass in `native.trame`. Nonzero capacity keeps the four field boundaries and register pairs from `TARGET.md`. |
| 4 | ZUNO-83 | Applied | `decode.trame/nvalues` uses the tag it read. Local tag reads fall from two to one and valid literal tag reads from three to one. Standalone `nvalue` and `nadvance` retain their interfaces at the cost of a helper call. A valid 257th operand writes its type before count rejection. |
| 5 | ZUNO-84 | Repaired and applied | `bytes.trame/xnum` uses a u64 loop with a full capacity check, byte stores and zero extension. The submitted casts fault on values such as 256 narrowed to u8. Mask to 255 first. Kept `xbytes` for u128 fields. See `bootstrap/portable/src/scalar.rs` at `checked_unsigned`. |
| 6 | ZUNO-88 | Applied | `shapes.trame` rejects a foreign owner before reading parameters and stops when either list ends. For m matching arguments, word reads fall from 5m+2 to 4m+2. The shared `nadvance_tag` also serves `arg_type` and `xstage`. `ins_sig` still checks both arms. |
| 7 | ZUNO-95 | Applied | `facts.trame/fact_merge` uses 16 aligned loads and stores for a fresh row instead of 128 byte copies, then marks it valid. The 136-byte stride preserves alignment and valid control edges go forward. Later stores occur only on new disagreements. Once a cell equals 131072 + 16 × target + index, either branch of the old merge returns that value. |
| 8 | ZUNO-82 | Adapted | `wire.trame/wire_nat` drops one division per accepted digit. `stdlib/bytes/lex.trame:141–155` already validates the full decimal and its u64 range. Keep checked accumulation. The cutoff 1844674407370955161 with final digit ≤5 is sound. The lexer rejects leading zeros and overflow earlier than the reply expects. |
| 9 | ZUNO-96 | Applied | `search.trame` keeps the length gate and compares the header plus pairs of instructions, then exactly four bytes for odd counts. `rank.trame` uses `search_slot` with stride 320 from byte 8192. Equal 64-instruction candidates take 33 comparisons instead of 264. The eight-attempt limit bounds the total benefit. |
| 10 | ZUNO-93 | Applied in part | `tuples.trame/front_start` installs the empty tuple at word zero. Return zero immediately for empty lists and begin other searches at word one. Kept one ordered append path and the 524288 sentinel. Separate singleton and endpoint loops add up-front reads and duplicate most of the scan. |
| 11 | ZUNO-98 | Defer | `web.trame/wasm_leb` can combine two bytes only through position 8190. Signed 64 at 8191 must still write C0 and return 8193. The proposal handles this. Reassess after the shared `xnum` change. W1 calls `wasm_leb` for constants and section sizes. |
| 12 | ZUNO-97 | Defer | `live.trame/um_masks` can skip unused shifts, but another opcode classifier would duplicate `um_reads` used by facts and masking. The table agrees with the helper. Opcodes 0, 14 and 15 are outside the valid UM16 set in `design/spec/02-um16.md`. |
| 13 | ZUNO-91 | Defer | `paths.trame/command_arg` saves two reads per plain argument and none per quoted argument. The separate loops preserve quote and NUL checks. `command_spans` accepts at most 12 arguments, each at most 1900 UTF-16 units. |
| 14 | ZUNO-89 | Reject split | `wire.trame/wire_hex` already reaches the ASCII case in `stdlib/bytes/decode.trame/key_scalar`. The extra dispatch still reads each plain byte and rereads the escape lead. Retain the short-input partial value, e.g. `abc` gives (false,2748). |
| 15 | ZUNO-92 | Reject split | `paths.trame/path_copy` would lose four separator operations per whole-path unit at the cost of a second copy loop. Parent mode still needs every write. For `a/bc` it returns 2 with units `a / NUL c`. |
| 16 | ZUNO-87 | Reject split | `abi.trame/win_input` already stops at a mismatched tag. Unrolling leaves 25 builder and 18 service reads, including terminators, and one read on a first-tag zero. Little upside for two checks per service entry. |
| 17 | ZUNO-100 | Reject as written | `shell.trame/first_change` could save two helper calls per matched byte. The submission uses unsupported `shr`, supplies u64 shift counts where u8 is required, and expands 11 sites to 54. Keep the lead-owned loop and the exact first mismatch. A single guarded pair of u8 loads is the smaller option if replay profiles warrant it. |
| 18 | ZUNO-90 | Reject as written | `wire.trame/wire_text` already uses the shared scalar decoder. The proposed `ne` is unavailable and the escape path rereads its first byte. Keep the 16-decoded-character bound and reject NUL before packing. |
| 19 | ZUNO-94 | Reject as written | `tuples.trame/front_name` uses exact decoded equality. An odd stride does cycle through 2¹⁸ slots, but `ne` is unavailable. Equal full hashes still collide, the physical layout changes, and locality may worsen without evidence of clustering. |
| 20 | ZUNO-99 | Reject as written | `manifest.trame/text_match` already handles internal zeros. The split uses unsupported `ne`, adds setup for short tokens and changes checked increment order on mismatch. With a nonzero high half the matcher must consume all eight low bytes even when zero. |

The operation list in `progress/provisional/systems-ir/typed-02/work/src/ir.rs:421–424,762–765` uses `eq`, `inv` and `lsr`. A UM16 instruction name alone is insufficient for a compiler written in `!s1`.

### Integration and deferred checks

- All eight edited Trame modules retain their existing function signatures. In `rank.trame`, E enqueues and P pops give head = 64 − 2E + P ≥ 54 because E ≤ 9 and P ≥ E − 1. Tail ≤ 64 + 1 + 9 × 64 = 641 exclusive. The queue stays inside words 16–1023. Candidate zero still prepends 0 and 1, then appends 2 before ascending swaps.
- The migration lead included `cases/zuno/mod.rs` from `bootstrap/portable/src/hosted.rs` under the test configuration. Eight development tests exercise the installed guest with the `self-host` feature. They cover queue order and exact candidate bounds, tuple saturation, fact stores, tag reads and scratch writes, both signature terminators, field capacity, sizing versus emission and lexer offsets. For `00042` expect (false,1,0) and for 2⁶⁴ expect (false,19,0).
- At the planned freeze, refresh source pins and check the installed driver, standalone and embedded consumers, independent translation, diagnostics and exact generation replay under Decision 0009. Changed source sites and memory operations require fresh evidence. This review was limited to source inspection. Compilation, tests, lint, replay and profiling remain deferred.

## Implementation review · 23 December 2026

The queue block type issue identified in this review is addressed in ZUNO 81 above.

- **Cover every four-cell transfer.** From the supplied strategy §36.6, enumerate the 256 base-four choices of old sources for four destinations. Give each old cell two distinct words. Compute expected results from an immutable snapshot. Exercise each choice on both arms, including identical targets with different arguments. Compare the selected tuple, arm identity and one commit. Keep ordered staging in `transfer.trame`.
- **Test competing failures.** Adapt §36.4 to `native_pe` in `native.trame`. First hold inputs valid and vary the executable limit over 0, 1, R−1, R and R+1 for rounded file length R within the allowed limit. Expect status 76 and required length R when the limit is below R, with no executable writes. Then combine a short limit with invalid input to ensure index, shape and ABI errors still win. Guard both sides of the buffer. Do not publish failed output.
- **Pack sparse entries only after proving order.** §8 suggests one u64 per (u32 endpoint, u32 ordinal), halving the pair payload in 52. Bound both fields and retain the two-run lookup requirement. Treat the estimate as table space only. The new draft driver also calls `native_roles` with joined text after mapping. Keep that text alive through publication.

## Driver and native emission · ZUNO 41–60

Encoder paths below are under `progress/provisional/self-host/encoder-01/work/`. Draft paths refer to the uncommitted `compiler-01/work/` sibling as reviewed on 2026-12-23. Recheck them as the port moves.

- **First candidate · 41.** `emitter.trame:414–447` and `sites.trame:114–143` both run `check_statics` and `code_index`. After core success, a private sites path could consume that index on identical immutable input if every core callee preserves it. Keep both standalone checks and diagnostic order. **End reuse before source mapping.** Draft `origins.trame:72–96` uses the offset stored in W[5] for module-name scratch, overlapping the endpoint table.
- **Decimal literals · 54.** For validated magnitudes in `emitter.trame:203–220`, split the low limb at 32 bits. With m = 2^32 − 1, use `t=(lo & m)*10+d`, `u=(lo >> 32)*10+(t >> 32)`, `lo=((u & m) << 32) | (t & m)`, `hi=hi*10+(u >> 32)`. Carry is 0 through 9. On wrapping negation subtract the borrow from hi if the pre-negation lo was nonzero. Cover 2^64, −2^127 and 2^128−1.
- **Origins · 49 and 48.** Draft `origins.trame:156–169,193–218` can cache a whole four-word row for ordered sites. Prove a complete row exists before loading, then establish `start <= at < end <= bound` before translating the span. Check gaps, crossings and status 69 versus 70 precedence. If recording origins during linking, sample the destination after the separator at `linker.trame:207–215`. Defer origin errors to preserve link, core and sites priority.
- **One offset experiment · 51 and 50.** `sites.trame:95–110` calls the encoder with zero capacity. Reuse actual word positions from `emitter.trame:352–411` for named body kinds only. Kind 1 gives B, kinds 3 and 5 give S, and F is separate. Only S needs a numeric PC for the mapper. Keep exact public rows, row identity, cursor diagnostics and exhaustion checks. Fall back on insufficient space. Include the cost of 16 bytes per start/end pair.
- **Sparse indexing · 52.** `emitter.trame:121–182,352–364` indexes all functions before body records. A later function name can precede an earlier local in the index. A single append vector is unsafe for binary search. Verify two sorted runs or merge them. Include the direct block lookup and preserve scratch diagnostic 62.
- **Native checks · 58 and 59.** Draft `transfer.trame:149–158` already stages arguments. Use `(a,b,c) -> (b,a,a)` with six distinct input words on both arms. Draft `bytes.trame:31–44` measures rel32 from the end of the field. Prove signed fit before writing four bytes, including boundary values.
- **Keep current contracts · 42, 45 and 60.** Draft `bootstrap/portable/src/hosted.rs:13–21,57–65` publishes both linked text and executable and grants byte alignment to source and joined text. Keep separate storage and byte copies. In `bootstrap/rivo/driver/src/m2.rs:139–159`, preserve candidate order. With baseline (100,100), (90,100) and (100,90) are incomparable. Size-first selection would change the winner for one ordering.

## During the port

- **Lexer · 35.** Keep `stdlib/bytes/scan.trame:14-25` separate from `stdlib/bytes/lex.trame:3-11,165-173`. Horizontal space accepts space and tab. The token reader also accepts LF and CR. The byte reader returns 256 at EOF, distinct from 255. In the 13 top-level Trame files under `progress/provisional/self-host/encoder-01/work`, all 39,976 raw whitespace runs were seven bytes or shorter. An eight-byte classifier cannot skip a full whitespace group on that corpus. Prioritize precise byte offsets and first-error behavior. Long identifiers are a different workload.
- **Selection · 32.** The Trame B+ tree already uses two selects in `stdlib/bplus/bplus.trame:159-178`. Both consume the original condition and interval. For [2,2,2,7,9] and key 2, lower and upper probes are [2,1,0] and [2,4,3]. Preserve the exact path even on unsorted contents. This is a useful case for checking target select lowering and simultaneous transfer of loop arguments.
- **Memory · 36.** In `stdlib/collections/bitset.trame:210-230`, a forward word zip can read earlier writes. With source starting at byte 0 and destination at byte 8, XOR over words [1,2,4] yields [1,3,7], whereas copying all inputs first gives [1,3,6]. Keep sequential behavior on overlap. Derive disjointness from checked object identity, extents and grants. Rust borrowing helpers and the six-region cache in ZUNO-39 are bootstrap details.
- **Heap · 38.** Keep the first stopping comparison in `stdlib/collections/heap.trame:45-70`. A valid memory view does not prove heap order. On [0,2,9,8,9,9,9,1] with replacement 5 the chosen path has values 2,8,1. Stop before 8. Searching up from the leaf can skip the stop. Treat bottom-up sifting as unsafe without an ordering proof.

## When porting optimization rules

- **Counter loops · 40.** `bootstrap/kernel/src/direct/counted.rs:290-312` already identifies the case where the second variable is the cursor. For a proven wrapping i32 map `(x,y) -> (a*x+b*y+c,y+t)`, start with t=1. Squaring gives `(a*a,b*(a+1),(a+1)*c+b*t,2*t)` using the old coefficients. No division. Keep the existing admission and original guest charges. This reduces arithmetic in the emitted program, with no established effect on compiler build time.
- **Fenwick ranges · 34.** `stdlib/trees/fenwick.trame:59-94` subtracts two wrapping prefixes. Advance the larger endpoint by clearing its lowest set bit until the endpoints coincide. The remaining reads cancel. For [13,15) the two walks need three loads instead of seven. Require a fully readable stable range and sufficient fuel, preserve both original walks' charges, and keep original observation and fault paths.
- **Limited fuel · 33 and 37.** For the update in `stdlib/trees/fenwick.trame:40-55`, valid i < n gives h = highest set-bit index of i XOR n. Writes equal one plus the count of zero bits in i below h. For the read-only walk in `stdlib/rollback_dsu/rollback_dsu.trame:52-63`, a root at depth d costs 15*d+10 before the size inspection. These counts apply to the existing guest instructions. Re-derive them if the guest changes. Avoid assuming that Trame bit-count helpers are single instructions.

Only apply a rewrite after proving its scope, effects and failure order. Keep the checked original available. All performance claims remain open for the planned bulk pass.
