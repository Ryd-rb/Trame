# Native development bootstrap

This temporary backend takes an installed, typed Trame program and lowers its instructions to checked Rust at build time. Rust handles code generation for the host CPU. The installed encoder is [written in Trame](../../progress/provisional/self-host/encoder-01/work/encoder.trame). Its input is UM16 text. This backend's input is a closed UM-S graph.

The [collection operations](../../progress/0005-library-measurement.md) remain Trame source. The compiler includes [typed loop optimizations](../../progress/0008-native-loop-lowering.md), including searches, shifts and sifts. They check instructions, helper bodies, transfers, effects and clock charges. No collection name, benchmark identity or measured result selects an implementation.

Reducible graphs of up to 128 blocks become direct branches and nested loops. The compiler orders strongly connected components and recursively removes each unique loop header. Larger graphs and graphs with multiple loop entries keep a typed block dispatcher. The planner tests exercise every directed graph on four blocks and check that all optimized transfers have a valid target. Each successor receives all its parameters together. Checked arithmetic, explicit wrapping, logical shifts, narrowing, little-endian scalar loads and stores, position checks and operation budgets keep their separate semantics. A grant carries allocation identity, alignment, initialized bytes and separate read/write ranges. Grants are per invocation. The host must provide live disjoint buffers, initialize metadata correctly, keep all writes private until success, and discard the run on error. Allocation identifiers never come from the guest. The caller chooses whether to retain a trace. Both modes count completed source instructions, including on failure.

## Faults and logical time

The [UM-S reference clock](../../design/spec/03-systems.md) advances on completion. The native backend checks that the next instruction has fuel before attempting it. A completed call counts even when a callee faults. A failed operation leaves its own tick unspent, preserves earlier completed writes and contributes no effect to the committed prefix. A run that faults must still be discarded.

Use `ticks()` in both modes and `trace()` in traced mode to compare that prefix with the typed machine. On a traced fault, `failed_site()` returns the attempted instruction separately. Exhausting the budget before an instruction yields no attempted site. Tracing disabled means there is no site stream. Compare the returned fault, all completed ticks, bytes and initialization marks in that mode.

For a pointer with the right invocation and allocation, check the physical extent before alignment, then initialized bytes for reads, then the requested effect range. Region creation proves the underlying Rust borrow. A narrower effect range cannot hide a prior alignment fault. A failed check grants no access. Tests exercise a denied misaligned word, an out-of-bounds misaligned word, an uninitialized denied word, a foreign pointer, overflow and all fuel cutoffs in a nested load.

Scope is single-task, closed, scalar code. The backend refuses imports, static objects, calls with recursive dependencies, group types, external operations and allocation. It cannot provide authorization, guarantee physical timing or establish the safety of a whole module. Matching development runs do not prove a compiler theorem.

## Checks

With the locked toolchain, run `cargo test --manifest-path bootstrap/native/Cargo.toml --target-dir .trame-build/native-bootstrap --offline --locked --release`. Also run without `--release`, then use `cargo fmt --manifest-path bootstrap/native/Cargo.toml -- --check` and `cargo clippy --manifest-path bootstrap/native/Cargo.toml --target-dir .trame-build/native-bootstrap --offline --locked --all-targets -- -D warnings`.

The first three checks passed in both test profiles with formatting and strict Clippy on Windows x64, Rust 1.98.1. The source machine and native candidate agreed at every visited function/site, branch, memory position, width, value, final buffer and output for 32 library operations and the tested valid, rejected and capacity-limited compiler cases. These comparisons cover the supplied cases. Separate controls rejected uninitialized reads, unauthorized writes, misalignment, one-past-end access, foreign pointers and exhausted fuel. Full derivations, formal refinement and an independent checker for the generated host machine code remain open.

## Library expansion

The second cross-check adds the two hash maps, Fenwick and segment trees, a treap, sparse and dense graphs, a disjoint-set forest and selected scalar boundary cases. Seven tests passed in both profiles. The separate [benchmark harness](../../benchmarks/collections/) uses the same translation and buffer checks in both the functional replay and timed runs. Only trace collection is disabled while measuring.

The next extension covers the [radix prefix tree and range-minimum table](../../stdlib/indexes/) and [weighted compressed sparse rows](../../stdlib/paths/). Exact and longest lookups, insertion failures, tied minima, capacity failures, unreachable vertices, arithmetic overflow, cycles and bad endpoints are among the cases compared. All nine native development tests passed in debug and release builds with formatting and strict Clippy.

## Contiguous moves

The build recognizes an exact counted loop over one or two word columns. It checks the typed compare, update, carried values, load/store order, helper calls and byte address computation. On an untraced invocation a single preflight checks all column identities, disjoint grants, permissions, alignment, ranges, overflow and fuel. Only then can overlapping copies run. The ordinary final branch still executes. The budget charge per moved element is 20 steps for one column or 36 for two. Restricted cases that cannot pass the preflight, including tracked initialization and aliases, use the scalar graph.

Tests change helper arithmetic and loop-carried values to check rejection, and rename all functions to check that recognition is structural. Twelve operations across fourteen modes at 1,001 budgets compare returned results or faults, partial writes, marks and exact ticks with the traced scalar path. All 14 native tests and three benchmark tests passed in debug and release, with strict all-target lint and formatting. No task acceptance follows from this development evidence.

## Full region grants and grouped ticks

The machine can establish full reads, sufficient alignment, absence of initialization tracking and full writes to exclusive regions for the duration of a borrow. A recognized seven-step word helper uses a checked slice of eight-byte chunks when fuel, invocation identity, a zero base offset, access kind and index all qualify. Its access implies representability of the byte address. Any declined condition runs the ordinary helper from its first tick. This includes a store with enough fuel to modify memory but too little to return.

The ordinary untraced path charges pure operations together with at most one final fallible operation. An incomplete group exposes the original exhausted budget before that instruction. Traced execution retains each individual site. The [word tests](tests/words.rs) exercise every limit around indexed reads/writes, partial words, missing grants, marked storage, nonzero offsets, foreign pointers, arithmetic overflow and mixed calls with pure prefixes.

### Borrowed record and column graphs

The generator can keep the same checked Rust borrow through calls and loop edges. It analyzes the full typed dependency graph, including both arms of every branch. Traces, unsupported graphs and declined grants retain the ordinary implementation. All entry guards run before charging credit or changing storage.

- [Record walks](lower/loan.rs) have one allocation and a zero-offset entry. Every address delta must be a multiple of eight. Internal pointers carry word indices, including one-past, and `pos` returns the byte offset. The generator propagates possible nonzero bases through joins and calls. An offset followed immediately by an access can share one strict bounds check. A miss at the exact endpoint charges the offset and any intervening helper return before reporting the access fault. A trailing partial word disables this path.
- [Column operations](lower/columns.rs) can forward up to six disjoint buffers to exact checked slot helpers. Read and write requirements propagate to a fixed point across edges. The machine packs the first six grants into two bits per region at each borrow. Only a verified ordered prefix can use these bits together. Other layouts check disjoint indices and use each selected region's own rights. A write-only grant suffices only when no path can read it. An alias, a stale pointer, a nonzero base or tracked initialization declines the borrow. Tiny single-buffer accessors retain their inline scalar fallback.
- [Credit accounting](src/loan.rs) bounds the number of deferred steps by summing both arms and each expanded call site. A bound above 8,192 disables borrowing. The top 8,192 unsigned balances encode shortfalls. Excess initial credit stays in reserve, even at `u64::MAX`. Before a write, backedge or final return the machine settles the exact prefix. A failing operation charges its completed predecessors and yields to an earlier budget stop.
- [Store groups](lower/stores.rs) require every address and enough credit through the last write. If the check fails, the original stores determine which bytes change. [Counted reads](lower/reads.rs) can discard a speculative result and replay from the unchanged incoming tuple. An indirect minimum checks the contiguous range once and each key separately. Ordering a pair of unsigned words by its high and low halves preserves the original first winner on ties. [Word idioms](lower/bits.rs) check every constant, operand, carried argument and helper before reducing the work to bit operations.

The [borrow tests](tests/loans.rs) compare results, fault precedence, partial writes and logical ticks with the traced graph, and mutate recognition inputs. A [unit-test program](tests/fixtures/positions.trame) exercises joined pointers, signed offsets and faults after committed writes. No permission, profile or performance result transfers between invocations.

#### Checked fields and repeated visits

The generator carries a known instruction count through a unique incoming edge and short scalar helpers. Multiple incoming edges settle their own prefix on the selected path. A checked strided address can use the number of reachable first words as its bound. For a one-based field the bound includes a partial final row only when that field is complete. A miss reconstructs subtraction, multiplication, addition, byte offset and access in their original order.

A fixed page header can share the row bound. Its addition and the following field addition keep independent overflow and budget checks on failure. For binary search in a complete page the compiler verifies the midpoint, field offset, tie rule, both interval updates and the final return. The search visits the same midpoints even on unsorted contents. A range outside the page resumes at the original loop header.

[Read-only walks](lower/scans.rs) can check whole records once per visit. A chain of comparisons can return directly when the generator also verifies every exit operand, loaded field and return. Otherwise the ordinary graph evaluates the stopping row. A circular first-match scan charges 16 ticks per visit and accounts separately for the final header and return. A backwards scan checks both returns and inspects the two parts of a wrapped range in reverse order. A linked walk evaluates the source predicate and charges only successful continuing edges. With a fixed key and immutable contents, more completed transitions than complete rows prove a repeated state. That untraced walk consumes its remaining credit and reports the budget stop.

[Mutable circular walks](lower/records.rs) track the current and next rows, the remaining count and all other carried values. The generator follows each continuing path, checks the backedge and defers writes until the entire iteration has succeeded. A load after a queued write disqualifies the transformation. A one-row ring reads its successor before committing to the aliased row. The machine reserves enough credit for the most expensive path and charges the path actually taken. An exit, failed check or unfinished iteration resumes with its original inputs and all prior commits.

A strided fill checks that the first word of each requested record exists and that every iteration can complete. All neighboring fields remain unchanged. A short budget or allocation keeps the original store-by-store behavior.

Circular probes and updates walk contiguous spans. Only the boundary between spans needs a wrap check. An empty-slot probe examines up to four fully authorized row heads together and resolves the first match in source order. The generator can isolate the ordinary loop and its exits in a cold continuation when a read-only probe covers every exit. The continuation receives the actual arguments at the loop header, including the pending cost of the selected incoming path.

An acyclic graph of read-only column calls can count its operations in a local variable, including the completed prefix before a failed instruction. The generator checks both arms and every callee. The outer call settles the count and gives an earlier budget fault precedence. Helpers shared with a mutating graph accept that graph's live clock.

For a [binary indexed tree walk](lower/bits.rs), each visit sets the lowest zero or clears the lowest one. No traversal can take more than 64 steps. A wrapping update reserves credit and checks the full writable span before it starts. A sum reads a decreasing sequence of valid words and pays 14 ticks per visit plus the final header and return. A partial buffer, a changed carry or a different arithmetic instruction keeps the ordinary checks.

For a bounded parent walk the compiler checks the read, equality test, decreasing counter and every backedge argument. A successful fixed point passes the observed ID, remaining count and equality result to the original successor. An invalid link or exhausted traversal falls back with the original inputs and balance. A linked record walk can return the address of a complete leaf directly if the verified exit returns precisely its ID and address.

A bounded chain of two-word rows can use one check for the prefix, capacity and credit. The search validates each payload and link, retains the incoming link position on a hit and runs the actual return projection for either successful exit. A nonempty visit costs 34 ticks. A short table, an invalid pair or a visit limit reached before termination leaves the original walk intact.

[Read-only searches](lower/walks.rs) can check complete rows once per visit. The compiler retains each typed comparison, selection, carried argument and exit expression. It accepts a field only if constant or selected from two valid constants. The stop predicate and next identifier must depend only on the current identifier, immutable rows and unchanged inputs. On this evidence an extra completed visit beyond the number of rows proves a cycle. Partial rows, unproved inputs and short budgets keep the checked path.

An indexed fill and subsequent loops in the same multi-column function can share their original grants. The [bulk induction proof](lower/bulk.rs) checks that only the unit-stride cursor changes on the backedge. A complete fill costs twelve ticks per element. A short grant or low credit resumes the original checked loop before the first write.

[Bitset reductions](src/bulk.rs) reserve 399 ticks per word for counting,
charge 15 plus six per set bit, then reuse the balance for further complete
chunks. Count and pairwise updates stop at the first incomplete word under
the active grants and initialization marks. A pairwise update requires
distinct regions and writes only the common initialized prefix. The ordinary
loop handles the rest, including any partial operation or fault.

The [indexed sift recognizer](lower/indexed.rs) verifies a d-ary search, the key and ID comparison, the indirect minimum, both placements and the carried hole index. The [runtime](src/loan/indexed.rs) bounds the depth by 64 moves for arity at least two. An upward move costs 48 ticks. A downward move across `k` children costs `28 + 30k`. The no-move branch after a comparison pays the same cost as a move, including the final placement. A root or leaf needs 22 ticks. Descent through the parent bound also pays five entry ticks. An invalid child restarts the checked graph at the current hole with all completed moves charged. The size and degree are invariant, so the restart pays the pure entry instructions exactly once. Short budgets and unsupported shapes keep the original store order and cutoffs.

[Packed population prefixes](lower/packed.rs) require eight full words and a verified packing loop. The first seven counts occupy nine bits each. Partial groups retain masking and individual instruction checks. For selection, the generator verifies the complete word, complement, population and bit-selection helpers. A byte population prefix locates the byte containing the requested rank and a fixed table gives the bit within that byte. The original loop count determines the charge even when the rank is invalid.

### Conditional word updates

The lowerer recognizes a scan that tests each word against a selector and ORs in a mask on a match. It checks both paths, the read and write helpers, argument order, carried values and the exact loop back edges. An untraced fast path requires the full exclusive word range and enough remaining fuel for every iteration to take the update. It then charges 14 steps per iteration plus 10 per taken update, including stores that leave a word unchanged. The final header and exit still run normally. Any declined probe leaves the original checked loop in control.

[Graph tests](tests/words.rs) compare all 65,536 four-vertex adjacency matrices to scalar execution and check partial state at fuel and grant boundaries. [Lowering tests](tests/shifts.rs) reject similar loops with different semantics.

## Compiler frontend

`scan_record::<TRACE>(source, scratch, budget)` runs the Trame-written
[compact grammar](../../progress/provisional/self-host/encoder-01/work/INTERFACE.md#complete-compact-record-grammar).
Source is borrowed immutably, scratch exclusively. The wrapper grants only
complete scratch words. Empty slices get no access. Query capacity with an
empty scratch slice, check for status 15, allocate the indicated words under
the calling policy, then retry with a fresh step allowance. The generated
decoding helpers stay private. A grammar result grants no typed or executable
status. The tests compare the reference machine's entire event trace for
accepted, malformed and short-scratch inputs. They also parse the frontend,
encoder and library modules with both implementations.

`scan_headers::<TRACE>` uses the same grants and fuel policy to build a
[declaration index](../../progress/provisional/self-host/encoder-01/work/INTERFACE.md#declaration-index).
The generated Trame code checks names, function signature syntax and entry
resolution. A successful result returns the declaration count and leaves
source offsets in caller-owned scratch. Only use them with the same source.
Every installed module is also decoded separately by the Rust bootstrap.
Full body validation and contract resolution remain mandatory.

## Loop lowering and storage

[Decision 0008](../../progress/0008-native-loop-lowering.md) records the source identities and tests. The compiler builds one function at a time through a buffered writer. The graph planner uses a forward check, then depth-first decomposition for other small graphs. The original dispatcher remains available. No Trame program name selects an optimization.

- The remaining budget is debited for completed instructions. A grouped debit reserves a fallible last instruction separately. Inlined calls retain the helper's entry, operations, return and caller completion. A failed operation is uncharged. Traced execution continues to record individual sites.
- Aligned whole-word views are local to one borrow. A full cached word view can coexist with a byte input. Narrower views check the intersection of live, initialized and permitted bytes. A trailing partial word confers no extra access. Failed probes resume at the original instruction. A speculative read-only call graph can restart only with all original state intact.
- `Region::uninitialized_packed` takes exactly `len.div_ceil(8)` metadata bytes, cleared on successful construction. Byte i uses the low-to-high bit at i mod 8 in byte i / 8. The original flag API still works. `Machine::checked_bytes` enforces the active pointer, interval and readiness checks. Storage inspection by the trusted host never grants guest read permission.
- The [loop tests](tests/bulk.rs) compare fill, index fill, word combinations and bit counts with scalar execution. Only proved complete iterations can be skipped. [Generic updates](tests/span.rs), [first-match and minimum scans](tests/words.rs) and [heap sifts](tests/shifts.rs) also check the helper graphs, both transfers, carried arguments and access order. Tracing, insufficient rights, uncertain arithmetic or insufficient fuel preserve the original behavior.
- `stream_record` and `stream_headers` deliver batches of up to 256 completed events. Check the final result and expected end of stream. Rejecting a batch stops delivery with the earlier accepted count. Scratch and observations stay private until success. Ordinary traced machines preserve full history.
- `index_headers` lends the checked offsets together with immutable borrows of both input and scratch. A spelling can contain escapes. Interpret it with the original grammar. The [focus tool](../../benchmarks/tokens/README.md) emits verified, explicitly incomplete development context.

[Host measurements and reproduction](../../benchmarks/native/README.md) cover the planner, scanner and word kernels. [Collection timings](../../benchmarks/collections/results/7945hx/checked.md) include all regressions.

## Reading function bodies

`scan_module::<TRACE>(stage, input, scratch, budget)` adds ordered stages
`Blocks`, `Flow`, `Operations` and `Moves` after `Record` and `Headers`.
The original record and header entry points still work. For a bounded trace
use `stream_module(stage, input, scratch, budget, accept)`. See the
[Trame implementations and status codes](../../progress/provisional/self-host/encoder-01/work/INTERFACE.md#operation-types-and-transfers).

A successful body scan reports a count of ordered body records. The header
and body offsets belong to this exact immutable source. Discard scratch on
all other statuses. A call to an unbound external procedure or port leaves
an unresolved type obligation (48). No result grants permission to execute.

[Machine comparisons](tests/same.rs) check full traces, including load and
store values, failed prefixes, exact and short grants, and both trace modes.
The installed sources and library modules also run through flow and move
checking. A larger spawn/join example exercises an explicit budget above
the interpreter limit and fails closed at the lower limit in both machines.

### Closed development linking

The `Statics` stage checks the byte layout of every declared constant after
the body passes. `link_modules` invokes the installed Trame linker on a
batch partitioned by a separate little-endian length table. The caller
provides distinct scratch and output loans, each with a packed readiness
map of exactly one bit per byte rounded up. Scratch uses whole words. Both
destinations start logically uninitialized. Successful output passes a
readability check for exactly the reported prefix. Nonzero status and
faults require discarding **both** destinations. The caller must still check
the result against the complete original bytes and contracts.

See the [stage definitions](../../progress/provisional/self-host/encoder-01/work/INTERFACE.md)
for status and capacity conventions. Tests cover partial writes at fuel
boundaries, missing and unused imports, long escaped identifiers, wrong
contracts, services and independent parsing of the entire installed graph.

## Bit loops and prefix scans

The default backend recognizes typed loops for population count, bit
width, trailing zeros, bit reversal and byte reversal. It checks the
complete backedge and each shift, preserves the final header and declines
a fold if the counter could overflow. Trace execution and the historical
two-generation lowering retain their original steps.

A complete directory block uses seven base-512 digits for its inclusive
prefixes. The eighth count contributes only to the total. For a byte
scan of at least 64 admitted bytes, the runtime can compare 32 bytes at
a time against up to two members of the actual class. A different byte
resumes the table lookup at the start of that group. Both the readable
range and the fuel allowance bound the slice before any probing.

## Grouped first-match search

After the existing full read and budget preflight, the untraced word
search tests eight little-endian words at a time for ranges of 64 words
or more. Short ranges use the original scalar search. A matching group is
searched in order to recover the first hit. A partial tail follows the
same scalar rule. Speculative reads stay inside the authorized initialized
slice, which may include words after the first hit. Only preceding misses
are charged. The original continuation handles the matching iteration or
the final miss. Traced execution and declined preflights are unchanged.

Use the [paired scan suite](../../benchmarks/collections/examples/scans.rs)
to compare early hits, shuffled hits, duplicate keys and misses. These
workloads use the Rust slice position operation as the control.
