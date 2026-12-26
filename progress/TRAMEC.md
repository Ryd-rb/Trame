# Tramec migration ideas

## Queued · Compiler speed, memory and shared incremental builds · 25 December 2026

> Trame must have a faster compiler than rust with very low memory footprint and fast incremental builds that many agents developing the same codebase can trigger

Owner: compiler lead. Base: `1174183`. Queued after the Trame-only cutover, not yet measured.
Next: fix equivalent Rust and Trame workloads, toolchain versions, build profiles, memory and latency budgets and concurrent request counts. Compare isolated clean, no-op and edited builds, including shared-codebase contention. Require faster compilation, low peak process-tree memory, and correct incremental outputs matching clean builds for each caller’s inputs, with no cross-request state leaks or lost verification.

### Incremental build queue · 26 December 2026

**First target:** 32 agents editing one project without waiting for a project-wide build
lock. The queue belongs in `tramec`: callers must not need a separate script,
manual lock or background service to coordinate local builds. Count requests,
not processes; run only work that fits the shared CPU, memory and I/O budget.
These are tasks, not measured results or a change to the [verification rules](../DEVELOPMENT.md#verification-scheduling).

The installed project compiler should start a local worker on demand, accept
additional requests while it runs, and exit after an idle period. Test 1,000
queued requests independently of the 32 simultaneous clients. Bound active
jobs and memory by resources, not the number of tickets. Test the final
request racing with idle shutdown and recovery of claims after a crash.

The [installed project compiler](../bootstrap/verify/INSTALLED.md#incremental-project-builds)
shares work for Windows x64 scalar development. Each queue coordinates
one installation and user trust boundary, not arbitrary tools or cold
campaigns. The [worker budget](../bootstrap/host/PROFILE.md) separates
small edits from larger builds. Independent verification still covers the
whole result. These are implementation limits, not Rust timing results.

Base: `c481193`. Compiler lead owns integration, IB02, IB04 and IB07. **Priority:
queue correctness and performance fixes before new features.** IB01 has a
frozen integer, collection and fan-out trace; measurements are pending.
IB03 can use the same cases. Target **finer incremental compilation than
stock rustc**. A whole module, function or executable cache is insufficient.
Track changed typed operands and regenerated sites inside a function, retained
sites, conservative fallbacks and independently repeated checks. Compare to
warm incremental Rust on the same edits. A smaller emission unit alone is
not evidence of fewer total checks, lower latency or less memory.
Use separate checkouts or immutable overlays, not concurrent edits of one file.

| ID | After | Writer and task | Acceptance test |
|---|---|---|---|
| IB01 | — | Measurement: freeze a matched Rust/Trame edit trace and record the clean baseline. | Account for queue, compilation, checking, replay, I/O and peak process-tree memory separately. Keep every failure. |
| IB02 | IB01 | Inputs: snapshot the ordered source list, generated and embedded bytes, options and grants per request. Put outputs, temporary files, diagnostics and logs in private request roots. | Edit, rename or delete a source during a build. Get the exact original snapshot or an explicit retry, never mixed bytes. Two worktrees with the same paths but different contents remain isolated. |
| IB03 | IB01 | Language: specify separately identifiable module interfaces and bodies. Include types, layout, contracts, effects, ownership, imports and exported constants. | Change one private body, then a public contract. Explain why each consumer was retained or invalidated. Reject missing or ambiguous dependencies. |
| IB04 | IB01 | Compiler scheduler: admit work against a shared resource budget across campaigns, including child jobs. Let short checks progress beside full builds. | Queue 32 requests under memory pressure. No starvation, orphan children, resource-limit violations or project-wide lock during compilation. Recover reservations after worker exit. |
| IB05 | IB02, IB03 | Compiler: track dependency edges for parsing, binding, proof inputs, lowering, inlining, code generation and linking. Compute the invalidation set before enabling reuse. | A leaf edit spares unrelated modules. Include callers that consumed a body, a layout or a constant. Cover cycles, deletion, module reorder, target and compiler changes. Rebuild conservatively on unknown inputs. |
| IB06 | IB02, IB04 | Artifact store: coalesce identical work within the same authority scope. Use immutable, versioned entries and atomic publication per key. | 32 identical requests produce one successful computation, not 32. Distinct keys can overlap. Cancel a waiter, then lose the writer mid-publish: no partial read, stale writer overwrite or lost wakeup. |
| IB07 | IB05, IB06 | Code generation: reuse unchanged module results and relink in canonical order, rebuilding affected offsets, origins, source maps and bindings. | Randomize completion order. Clean and incremental builds agree byte for byte, including embedded consumers, faults and diagnostic order. |
| IB08 | IB05, IB06 | Independent checker: reconstruct dependencies separately, bind proof inputs to the exact snapshot and recheck final products. | Reject a stale proof, a substituted module and a corrupt entry. Invalidate proof-only edits without assuming all code changed. Never reuse an acceptance or release decision. |
| IB09 | IB06 | Storage: bound shared disk and resident memory, isolate private roles and retire only unreferenced owned entries. | Exercise eviction with active readers, out-of-space, interrupted cleanup and restart. Preserve live inputs, unknown paths and evidence. |
| IB10 | IB07, IB08, IB09 | Compiler integration: expose check, build, test and “why rebuilt?” on one graph. Stage manifest updates privately; one integrator reconciles against the current base. | Merge independent edits in both orders. Detect same-file conflicts and stale bases. No lost source pins, edits to another request's checkout or reuse of its grants. |
| IB11 | IB10 | Independent measurement: repeat the frozen trace and compare every request with a clean build of its own snapshot. | Meet the gates below per workload and concurrency level. Publish misses as well as wins; retain the complete cold campaign. |

**First experiment.** Use an integer kernel, a collection library and a fan-out
graph with a shared dependency; add the file-indexing CLI when ready. Run
**1, 4, 8, 16 and 32** requests with identical, disjoint and conflicting edits.
Include cold, warm no-op, leaf, shared interface, generated input, proof-only,
target switch, failure and cancellation. Compare isolated and shared storage at
equal budgets. Separate check-only, debug, optimized and verified delivery.
Do not compare a warm hit with a cold Rust build.

**Gates.** Require zero stale results, missed invalidations or cross-request
leaks. Key reuse by exact relevant bytes, dependencies, toolchain, schema,
target, profile, settings and authority, not path or timestamp. Keep profiling
outside timing. Report p50/p95 latency, first diagnostic, throughput, queue and
lock wait, duplicate work, peak commit, cache residency and disk growth.
Preregister memory ceilings after a pilot. Apply [the edit-loop exit criteria](RUST-PARITY.md)
per claimed cell: lower p95 and peak memory than pinned Rust, uncertainty shown,
no throughput regression, unchanged guarantees. Report verified delivery
separately. A fast edit check never replaces independent final replay.

Start from the [source refresh logic](../tools/bindings.trame),
[compiler input path](provisional/self-host/compiler-01/work/snapshot.trame),
[existing scheduler](../bootstrap/verify/schedule.trame) and
[unchanged-evidence checks](../bootstrap/verify/README.md).
Keep the current formats replayable; version any changed contract.

## Migration findings

This note tracks ZUNO findings for the [self-hosting plan](0009-self-hosting.md). Paths refer to Trame at `1deb006` and the evolving draft identified in each review. Findings are source-level unless a verification result is explicitly recorded.

## ZUNO-221 through ZUNO-240 · 24 December 2026

All 20 original answers matched the complete prompts from the sources now in `e9c7ba6`. A targeted follow-up for 237 corrected the comparison and boolean syntax. These are reviewed source choices, with no speed or independent verification claim. Cases live in the public developer trial groups `finite-machine`, `synthesis-terms` and `finite-domain`. Queue SHA-256 `605b033c2197fd2246e7089e4e3f4ef587e998a01efa958b3b364cd21a19dfd5`.

| Rank | Reply | Source decision | Pending regression or replay |
|---:|---:|---|---|
| 1 | 230 | Compare the four path words directly. Pass the candidate DAG pointer into the commit and keep the structural check on changes. | Cached extension, changed-but-equivalent path and 17-region limit |
| 2 | 225 | Read the opcode through its byte grant, skip empty octets and retain the ordered PC and branch fields. | Same successor, different arms and every byte of 65,536 event rows |
| 3 | 236 | Iterate over selected children. Defer exact-result indexing and read only the chosen arm. Preserve repeated witness writes. | Nested choice, retained witness and first hit on 65535 |
| 4 | 222 | Jump before reading registers, skip unused sources on moves and shifts and keep the full return tuple. | Jump over a return, both outcomes and full scan |
| 5 | 221 | Dispatch directly to the admitted UM16 arithmetic families, masking wrapping results. | All operators, minimum and maximum shifts, wrap and order |
| 6 | 224 | Bypass both mark calls on an unchanged coverage pair. Retain the ledger rereads and failure order. | Exact first witnesses and a mismatch before the second path write |
| 7 | 240 | Use word indices, two wrapping steps and explicit carry or borrow. Share one loop for short and long inputs. | Carry and borrow chains over 63 limbs and exact cancellation |
| 8 | 239 | Split a one-limb product directly, advance indices together for longer inputs and preserve the initialized extent. | Maximum square, two-limb square, zero and full 64-limb extent |
| 9 | 237 | Use signs to resolve opposite-sign predicates and lengths to order same-sign addition. Keep exact magnitude comparison for subtraction. | Negative predicates, zero, sign reversal and cancellation |
| 10 | 228 | Walk the interning records in 48-byte steps and read keys only as needed. Keep the first match. | Existing key with no stores and swapped-key append order |
| 11 | 229 | Share aligned word equality for roots and the three semantic fields. Exclude lifetime and scheduling scratch. | Different last use, changed operand and uninitialized padding |
| 12 | 233 | Follow selected children iteratively and keep left-to-right recursion for arithmetic. | Selected literal with an unreadable other child |
| 13 | 231 | Share the identity check for literal operands after constant folding and the same-node subtraction case. | Unit product, repeated child and zero interning |
| 14 | 235 | Carry partition activity and the deferred overflow status in the loop. Avoid the proposed extra call per input. | Full unpartitioned domain and error precedence after partition exhaustion |
| 15 | 232 | Walk six-word records backward and inspect last use before reading the opcode. | Duplicate roots, child at return and scratch outside the keys |
| 16 | 238 | Start at the highest payload word and decrement in the advance block. Avoid a separate previous block per limb. | Unequal lengths without payloads and high, low and alias comparisons |
| 17 | 234 | Stop on a bad length or sign before loading the next field. Keep packing and advancing together on success. | Negative and oversized first components with unreadable later roots |
| 18 | 226 | Derive the second register bank from the first without folding either execution or replacing the ordered failure checks. | Result before time, unreadable second input, outcome and cost disagreement |
| 19 | 223 | Skip an empty octet or advance one bit. Reject six consecutive gap probes on alternating masks. | Empty, low, octet boundary and high-bit witnesses in ascending order |
| 20 | 227 | Keep the current regression and full-domain loops. An extra transfer per successful input outweighs saving one final increment. | Regression first failure, full outputs, coverage and terminal cursor |

## ZUNO-201 through ZUNO-220 · 24 December 2026

All 20 original replies retrieved and compared with `cd2cf74`. Direct retrieval later matched all 20 prompts. Follow-ups clarified cases 205, 206, 207 and 215. Same-chat answers have no independent verification authority. Queue SHA-256 `ff2ee33da6e6b606c49d001dfd9253f4a23fd52442f31711b2645b1f296b140b`.

| Rank | Reply | Source decision | Pending regression or replay |
|---:|---:|---|---|
| 1 | 201 | Return the sums of fixed field lengths for prologue, guard and commit when sizing. | Zero and positive counts, sized and exact output |
| 2 | 202 | Measure register saves and copies without running the individual field writers. | Both save banks and zero or 256 copies |
| 3 | 203 | Add fixed call and return lengths after variable operand staging, sharing the copy size. | Empty and local arguments, exact final native ranges |
| 4 | 206 | Use the admitted code length to index local and operand columns directly. | A previously bound local with unreadable stride |
| 5 | 207 | Preserve operand validation against the old count before binding results and storing both columns. | Invalid forward reference after zero or one valid prefix operand |
| 6 | 204 | Load the common column stride once and request only the type and qualifier used by each operation. | Standalone and full-source cold opcode checks |
| 7 | 205 | Avoid stride reads on an empty list and short-circuit identical validated signature offsets. | Empty side without scratch access and different offsets |
| 8 | 210 | Use one ASCII reader with the original escape and UTF-8 fallback. | Zero, non-ASCII, sixteen and seventeen characters |
| 9 | 211 | Reuse that reader without broadening the lower-case hexadecimal alphabet. | Partial value, exact width, uppercase and overflow |
| 10 | 217 | Decode pairs in order and retain the accepted prefix when rejecting malformed data or marks. | Escapes, odd count, short grant and invalid mark |
| 11 | 208 | Walk fixed native shape columns and map strides with the original failure order. | Bad later signatures and untaken edges |
| 12 | 213 | Copy three-word values in row order with all reads before writes. | Exact initialization, empty input and event order |
| 13 | 214 | Share the row walk using signed plus or minus 24-byte steps. | Both overlap directions and self move |
| 14 | 215 | Reuse the loaded tag and monitor literal conversion without reading a rejected payload. | Local, wide operand at slot 255 and rejection of the next tag |
| 15 | 220 | Read object identity only for pointers. Stop on a live prefix and inspect posted channels only. | Retiring span, prefix hit, nonpointer and channel payload |
| 16 | 216 | Keep ascending byte fills and descending loads using exact byte permissions. | Empty, unaligned, high limb and access order |
| 17 | 209 | Walk UTF-16 commands, strings and paths without repeated range conversions. | Parent separator, terminator and packed command width |
| 18 | 219 | Read the frame only for active tasks. | Inactive actor without a frame and blocked synchronization cases |
| 19 | 212 | Share folded-byte comparisons and read the earlier filename length only after a name miss. | Equal case pair and different final byte |
| 20 | 218 | Advance the list only after accepting the current hit count. Keep distinct name buffers. | Same span in distinct sources, absence and duplicate |

## ZUNO-181 through ZUNO-200 · 24 December 2026

All 20 replies retrieved and reviewed against `cd2cf74`. The shader cases check words, cursors and grants only. Queue SHA-256 `cd759a28219b78dfc3799f27c0bfda0b4e9f2fbf235034efca64075d388edd63`.

| Rank | Reply | Source decision | Pending regression or replay |
|---:|---:|---|---|
| 1 | 197 | Copy exactly the used u32 words of the disjoint shader sections. Keep the general byte copier unchanged. | Odd destination, full and empty sections |
| 2 | 193 | Match positional kernel arguments first within the source count and fall back to name lookup. | Reordering, extra parameter and preserved prefix |
| 3 | 181 | Scale decimal limbs in groups of nine digits. A base-2^32 limb times 10^9 plus carry fits u64. | Positive and negative powers around each group boundary |
| 4 | 183 | Accumulate nine digits and flush at 128 significant digits. Retain the discarded nonzero flag. | Midpoint, cutoff, exponent and dots |
| 5 | 185 | Pass the first byte to the token walk. Include lower-case ASCII and still reject brackets, backslash and DEL. | UTF-8 tail, invalid byte, punctuation and EOF |
| 6 | 187 | Defer subtree advance and data loads until required by the node type and match. | Zero tag and matching key with unavailable value header |
| 7 | 191 | Remember the first visible match but scan for all hidden collisions before writing. | Hidden match after a visible match and type mismatch |
| 8 | 198 | Reject a name above the running minimum before the lower-bound comparison. Keep strict decoded order. | Unsorted and exhausted enumeration |
| 9 | 190 | Compare identical packed names directly. Hidden and visible spellings stay distinct. | Alternate escapes and hidden flag |
| 10 | 195 | Reuse the section limit and cursor. Full sections still consume input without narrowing rejected values. | Partial capacity and oversized rejected operand |
| 11 | 199 | Avoid rereading count and term on duplicate insertion. Use decoded equality after exact keys. | Nonunit stride and duplicate without a readable term |
| 12 | 194 | Walk 68-word signatures, reading ID only after matching result, length and types. | Mismatches with inaccessible tails |
| 13 | 182 | Leave the normalized high suffix alone after borrow clears. Trim when it reaches the top. | Propagating borrow, cancellation and untouched high word |
| 14 | 186 | Count decoded identifier characters using the same scalar reader. | Digit position, escaped 64th character and 65th rejection |
| 15 | 192 | Append in-order pairs directly and retain stable sorted prefix insertion for earlier names. | Mixed-order bindings and parameter IDs |
| 16 | 196 | End linear probes at the original slot, preserving multiplicative hashing and allocation order. | Collision then exact ID hit |
| 17 | 200 | Use absolute term and lock offsets for cloning and outer-term transfer. | Order, untouched fields and extra inner binding |
| 18 | 184 | After exponent saturation check every remaining character for syntax only. | Huge signed power and malformed suffix |
| 19 | 189 | Accumulate at most eight decoded hexadecimal digits in u32 before widening. | High bit, all ones, escape and ninth digit |
| 20 | 188 | Check owner first, then exact or decoded spelling and bounded wraparound. | Name resolution, duplicates and missing import in source builds |

## ZUNO-161 through ZUNO-180 · 24 December 2026

All 20 replies reviewed against `cd2cf74`, 19 retrieved and 163 supplied separately. This and the next two tables rank expected benefit against risk and implementation cost. The changes are adaptations in [compiler-01](provisional/self-host/compiler-01/work/). Execution and timing are pending. The [producer regressions](../bootstrap/verify/trials.ps1) supplement independent replay. Queue SHA-256 `e9120eb9a839361fcf79b40faeade8dcc28b92e2b88e9c9a1d582ab6e7335dcf`.

| Rank | Reply | Source decision | Pending regression or replay |
|---:|---:|---|---|
| 1 | 161 | Carry the loaded operand tag through staging and argument walks. Restore the missing code pointer and imports. | Local, signed, wide, truncated and zero-capacity fields |
| 2 | 163 | Cache source part, origin and exclusive bound. Advance four words on every visited row. | Adjacent and separated sites, crossing to a new part, original spans |
| 3 | 169 | Read only complete 64-byte blocks directly, one byte at a time. Leave padding and encoded length to sh_byte. | Unaligned inputs, lengths 55, 56, 63, 64, 119 and 120 |
| 4 | 170 | Use fixed u32 rotates and equivalent majority in the compression loop. Retain all rounds and checked reads. | Compare digests with platform SHA-256 |
| 5 | 172 | Reuse a single forward prefix walk for equality and first difference. | First, last, shorter and empty sides |
| 6 | 165 | Bound type lists including the terminator. Keep operand tag recording before rejection. | 256, 257, missing sentinel and prefix effects |
| 7 | 166 | Derive index columns from the validated word count. Walk maps by eight words. | Nonzero row start and mismatching PC |
| 8 | 167 | Split arithmetic, shift, logical and comparison signatures by opcode family. | Boolean, pointer, signed shift and conversion limits |
| 9 | 168 | Load owner only for terminators. Preserve both edges, exact primitive arity and call results. | Too many arguments or results, bad second edge |
| 10 | 164 | Read bounded row bytes and preserve the missing LF sentinel. | Intervening rows, malformed digit, overflow guard and final cursor |
| 11 | 162 | Advance the destination only for whole fitting fields. Keep byte stores and zero extension. | Exact, short, unaligned and 16-byte fields |
| 12 | 180 | Hoist native layout mode and advance by row stride. Validate actual end and arm after emission. | Both passes and altered cold arm |
| 13 | 176 | Skip mismatched tuple lengths and stop on the first exact tuple. | Empty, duplicate and final occupied slot |
| 14 | 178 | Parse decimal digits once, use the exact last-digit bound for u64, retain nondecimal token endpoints. | Leading zero, delimiter and overflow |
| 15 | 177 | Compare decoded scalars through the shared ASCII reader. Raw bytes alone cannot order escaped keys. | Escaped spelling and prefix order |
| 16 | 171 | Read each digest word once for its eight digits. | Eight loads and 64 byte stores |
| 17 | 175 | Separate quoted and unquoted command endings while keeping the next cursor. | 12 and 13 arguments, malformed quotes and 1900-unit limit |
| 18 | 173 | Read a prior separator only on adjacency. Check the closing record before the end token. | Adjacent rows, proper end and extra token |
| 19 | 179 | Read the drive prefix once. Fold the ASCII suffix and keep UTF-16 unit accounting. | Escaped suffix, non-ASCII lookalike and invalid components |
| 20 | 174 | Stop packing a device stem after four bytes, retaining all leaf checks. | COM9, COM10, reserved bases, double and final dots |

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
