# Application proofs (development)

These programs check **application contracts**, not the compiler's own
[local arithmetic lemmas](../compiler/README.md). Nothing here modifies
`tramec`, authorizes a release, or adds code to an application.

* [Arithmetic obligations](obligations/README.md) independently decode the original
  `!s1` file, reject missing function contracts and follow the typed CFG.
  Read [the trusted transfer semantics](obligations/CONTRACT.md). A
  successful claim covers every declared input interval of every function,
  not just the selected entry call. Partial witnesses are not a proof.
  The opt-in [affine profile](#exact-results-across-calls) also checks
  equations over original parameters and uses known bits for word bounds.
  [Pinned module lists](#pinned-module-lists) extend these two profiles
  to imports across separately authored files in one Windows build.
* [Guarded differences](difference/) retain comparisons **between**
  inputs on each path. For example, an unsigned subtraction can be safe
  because the program first compared the two readings, even if both
  readings separately span the entire type.
* [Checked arithmetic elision](#checked-arithmetic-elision) uses those
  proofs to replace redundant overflow checks. It is an opt-in source
  transformation with exact replay of **both** Windows packages.
* [Countdown loops](loops/) add exact affine results, checked intermediate
  expressions, a decreasing rank and a bound on logical work. The checker
  recovers the entry, header, body and return from the typed control flow.
  It does not take a suggested invariant as a premise. The proof covers
  each prefix through the last guard; example traces alone cannot prove
  termination. This profile does not cover arbitrary loops or recursion.
* [Order statistics](ordering/) check comparison programs over two to four
  words, including ties. Their result is either a specified rank or the
  entire sorted multiset. The checker derives the order classes from the
  original input positions, not the candidate's list of roots.
* [Guarded store](memory/) checks the original [put](../../examples/put.trame)
  under the [registered contract](../../progress/provisional/systems-ir/typed-02/work/fixtures/contract.trc)
  and a real caller job. It derives both index partitions, object, permission,
  byte and initialization effects and logical times. Only the single full
  initialized buffer, exclusive grant and supported operations qualify.
  Scheduled replay is for the job; the all-index argument uses symbolic
  transfers and map laws, not an extrapolation from that replay.
* [Channel handoff](handback/) checks a two-task transfer of exclusive
  access to part of one object. It tracks the slice in transit, in the
  child and in its completion until the parent joins. Its all-schedule
  claim concerns enabled steps of this finite UM-S program, not native
  threads or arbitrary communication protocols.
* [Search](candidate/generate.trame) is untrusted. It normalizes integer
  differences, selects interval premises with the needed signs, emits
  nonnegative multipliers and exact slack for `lin`, and uses `eval`,
  `hyp`, `andI`, `refl` and `lookup`. For nested writes it reads back
  through up to 32 updates. Each skipped key needs an exact disequality
  hypothesis or a checked closed comparison. `subst` composes the
  individual map steps. For a disjointness goal with two order
  hypotheses it can conclude **false** only when adding their affine
  forms cancels all variables and leaves a negative constant. This
  does not accept a program with an empty input interval.
  For loops it builds the base and
  successor sequents for `ind`, introduces guards with `impI` and projects
  facts from conjunctions. The [search](candidate/induct.trame) tries
  pairs of order facts with unit determinant, using exact signed integers;
  unsuccessful search leaves an obligation open. The
  [writer](candidate/stream.trame) emits canonical proof nodes directly.
  It reuses the [scalar producer](../compiler/scalar_candidate/) command
  interface and number conversion, and the same compact value and artifact
  encoders. A candidate contains no checker, authority or verdict.
* [The driver](build.trame) uses the ordinary installation and launcher.
  Its [direct replay](direct.trame) schedules the direct-source subset of
  the [program protocol](../../tools/program.trame). It copies a pinned request to
  a fresh private directory and checks for changes to the originals,
  snapshots and proof inputs. Windows and scheduled builds go through
  original-bound recovery, compiler check, replay and a second original-bound
  check. It compares all eleven members. On a cold build it asks the checker
  for the proof inputs and invokes search. After a source edit it can use
  [steps from a previous proof](#proof-search-after-a-source-edit).
  A [different scheduled job](#proof-search-after-a-job-edit) can also
  use the previous steps if its complete goals match.
  For fresh and reused candidates
  it runs the installed derivation kernel and requires fresh reconstruction
  and checking from the originals and complete package. It rechecks retained inputs,
  evidence and product bytes. The two kernel calls use the **same** kernel
  implementation. Compiler, startup, OS and hardware are shared assumptions;
  independent checking code is not an independent installation or approval.

## Reproduce

Use the [bound Windows startup](../../bootstrap/host/PROFILE.md) and
[private reconstruction tools](../../bootstrap/verify/RECONSTRUCTION.md), not a
candidate-supplied executable or install digest. From a clean checkout stage
each selection below in its own fresh root: copy its listed modules preserving
repository-relative paths; place that selection's manifest **copy** at
`bootstrap/host/tools.trc` there. Do not edit the checkout manifest.
The [host packet](../../bootstrap/host/PROFILE.md) is in group/module order.
Compute its SHA-256 independently before invoking the bound startup. For each
command run `start build NAME NEW_EXE INPUT_SHA256` then
`start check NAME NEW_EXE INPUT_SHA256` in the staged root. Match both
receipts, ordered input digest, exact executable size and digest. Keep
the checked commands together as `NAME.exe`.

| Manifest | Commands |
| --- | --- |
| [obligations/tools.trc](obligations/tools.trc) | `systems_obligations`, `systems_memory`, `systems_handoff`, `systems_induction`, `systems_order`, `systems_difference` |
| [candidate/manifest.trc](candidate/manifest.trc) | `systems_candidate`, `systems_controls` |
| [tools.trc](tools.trc) | `math_build`, `math_tests` |

```text
systems_obligations controls
systems_obligations controls2
systems_obligations elide-controls
systems_memory controls
systems_handoff controls
systems_induction controls
systems_order controls
systems_difference controls
systems_controls FRESH
recovery-verify derivation FRESH/problem.trc FRESH/goals.trc FRESH/derivation.trc
math_build windows-x64 SOURCE CONTRACT KIT KITPIN CHECKERPIN CANDIDATEPIN NEW_DIR [OLD_DIR]
math_build windows-x64-list LIST CONTRACT KIT KITPIN CHECKERPIN CANDIDATEPIN NEW_DIR [OLD_DIR]
math_build windows-x64-elide SOURCE CONTRACT KIT KITPIN CHECKERPIN CANDIDATEPIN NEW_DIR [OLD_DIR]
math_tests claims CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests affine CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests modules CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests modules-reject CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests modules-parallel CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests elision CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests elision-reject CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests tamper CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests reuse CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests parallel CASES KIT KITPIN BUILDPIN CHECKERPIN CANDIDATEPIN NEW_DIR
math_tests loops CASES KIT KITPIN BUILDPIN INDUCTIONPIN CANDIDATEPIN NEW_DIR
math_tests order CASES KIT KITPIN BUILDPIN ORDERPIN CANDIDATEPIN NEW_DIR
math_tests difference CASES KIT KITPIN BUILDPIN DIFFERENCEPIN CANDIDATEPIN NEW_DIR
math_tests difference-reject CASES KIT KITPIN BUILDPIN DIFFERENCEPIN CANDIDATEPIN NEW_DIR
math_tests put-job 2047 255 NEW_JOB
math_build systems/1 PUT CONTRACT KIT KITPIN MEMORYPIN CANDIDATEPIN NEW_DIR NEW_JOB [OLD_DIR]
math_tests store REPO KIT KITPIN BUILDPIN MEMORYPIN CANDIDATEPIN NEW_DIR
math_tests store-reject REPO KIT KITPIN BUILDPIN MEMORYPIN CANDIDATEPIN NEW_DIR
math_tests handoff-job SPEC 0 255 0 NEW_JOB
math_build systems/1 EXCHANGE SPEC KIT KITPIN HANDOFFPIN CANDIDATEPIN NEW_DIR NEW_JOB [OLD_DIR]
math_tests handoff CASES KIT KITPIN BUILDPIN HANDOFFPIN CANDIDATEPIN NEW_DIR
math_tests handoff-reject CASES KIT KITPIN BUILDPIN HANDOFFPIN CANDIDATEPIN NEW_DIR
math_tests handoff-parallel CASES KIT KITPIN BUILDPIN HANDOFFPIN CANDIDATEPIN NEW_DIR
```

Use a different nonexistent output directory each time. `CASES` is this
[cases](cases/) directory. Pins name the separately confirmed install
manifest, driver, obligation checker and search executable as applicable.
`SOURCE` and `CONTRACT` can be e.g. `invoice.trame` and `invoice.trc`
from that directory. Use `source-only` instead of `windows-x64` for a typed
root with parameters or when no target is claimed. For a `trame.induction/1`
contract substitute `INDUCTIONPIN` (the checked `systems_induction` digest)
for `CHECKERPIN`. [scale](cases/scale.trame) computes `7 + 3·units` over
the full u32 domain and calls it at 11 from the console root.
[quota](cases/quota.trame) is source-only: its [hint](cases/quota.trc)
describes the remaining balance as a function of the completed iterations.
The cap of four trillion withdrawals is a contract, not a test count.

For `trame.difference/1` substitute `DIFFERENCEPIN`, the checked
`systems_difference` digest. [Meter](cases/meter.trame) has three
helpers. Its [contract](cases/meter.trc) specifies billable usage as
`max(0, reading − previous − 1000)` on all u64 pairs and the exact
distance between any two i32 values as a u32. For three u64 sequence
numbers it asks for a **range**, not an exact result. On the strictly
increasing path, excluding two units from the span needs both comparisons:
`first < middle < last` implies `last − first ≥ 2`. Changing the second
test to `≤` keeps the console sample working but admits the faulting
triple (0, 1, 1). The [tests](difference_tests.trame) also change an
intermediate, a proof multiplier, the contract and the actual executable.
They require rejection of a valid derivation that omits an entire root
or silently excludes the smallest signed input.

The [difference search](candidate/difference.trame) treats the integer
inequality `x − y + k ≥ 0` as an edge from x to y of weight k. A vertex
for zero lets the same calculation use box endpoints. Strict comparisons
subtract one before search. For 2–8 integer variables, a full box prefix
and an explicit two-variable difference bound, search composes edges
through each intermediate vertex. It keeps only strict improvements,
tracking the contributing premise indices in a 64-bit set. A negative cycle
blocks ordinary order goals; a repeated edge cannot justify an improvement.
For a required `m·(x − y) + c ≥ 0`, a path of weight w supplies multipliers
m (1 or 2) and slack `c − m·w`, which must be nonnegative. The stock kernel checks
the resulting `lin` steps. For a disjointness goal, adding the two
opposing bounds must cancel every variable and leave a strictly negative
constant. Search tries the last pair, then the first guard and the last
if the first cross-variable guard moved ahead of single-variable guards.
If neither pair suffices for a two-input case, a negative cycle can
certify **false**: the coefficients cancel and the sum of the constants
is strictly negative. For example, a negative unsigned sum conflicts
with the two input lower bounds together, not either one alone.
This only discharges explicit disjointness questions. It cannot replace
the checker's nonempty input boxes or required original branch witnesses.
Neither this graph nor a successful sample execution is a premise
supplied to the checker.

With two integer inputs the first guard can instead bound their **sum**
on either side, using `le` or `lt` between `[add [v 0] [v 1]]` (or its
reverse) and an integer literal. Search negates coordinate 1 in the
graph only. It reverses that coefficient in every box, guard and goal,
never the constant. Thus `x + y ≤ M` becomes `x − (−y) ≤ M`. Negating
the same column on both sides preserves equality of coefficient vectors,
so the selected multipliers and slack still apply to the **original**
sequents checked by the kernel. A context needing both orientations is
outside this search. [Controls](candidate/controls.trame) include strict
and touching endpoints, bounds requiring two or three premises, a mixed
orientation and the refusal of an ordinary goal on an empty region.
This extends proof search, not the set of checked source contracts.

For `trame.order/1` substitute `ORDERPIN`, the checked `systems_order`
digest. [Median](cases/median.trame) branches on two signed 64-bit inputs
and inserts a third; its [contract](cases/median.trc) selects rank 1
(zero-based). A second function sorts signed 32-bit pairs and on equality
returns two copies of the same input. [Quartet](cases/quartet.trame)
uses five comparisons and a simultaneous rearrangement to sort four
unsigned 64-bit inputs. Its [contract](cases/quartet.trc) rules out
dropping an element even if the remaining values are in order.

The [order search](candidate/order.trame) builds a directed graph from
integer order hypotheses. Each strict edge contributes a unit gap;
nonstrict edges contribute zero. A matrix entry holds one plus the
strongest known gap (zero means no path) and the first hypothesis on
the path. A strict cycle stops search. For each required relation, search
offers an actual chain of hypotheses with unit multipliers and the exact
surplus gap as slack. Self-comparisons alone still use the affine solver.
The kernel checks the resulting `lin` and hypothesis steps, not the graph.
The [order tests](order_tests.trame) drop one class and regenerate a
real proof of the smaller problem: even after the kernel checks it, the
complete checker must refuse it. A separate control returns a sorted
tuple with the wrong multiplicities only when the two smallest inputs
tie. It must yield a concrete counterexample despite passing the sample.

`PUT` names the original guarded store above, `CONTRACT` its registered
contract, `MEMORYPIN` the checked `systems_memory` digest. `REPO` is the
checkout root. The example job has one initialized 2048-byte object,
index 2047 and byte 255. Its product is a scheduled UM-S package, **not**
a native executable. Run `parallel` only with capacity for two concurrent
compilers. It races writers, changes a test-owned path during a build,
interrupts an owned job and compares retries with clean results.

`EXCHANGE` and `SPEC` are [exchange.trame](cases/exchange.trame) and its
[split contract](cases/exchange.trc). Use the checked `systems_handoff`
digest for `HANDOFFPIN`. The two bytes and schedule index (0–9) select
**one** original-bound package under `products/store`. The parent sends
the first eight bytes of a 16-byte object, writes the second byte argument
at offset eight and joins. The child writes the first argument at offset
zero before returning the slice. The parent must return the two loaded
bytes in argument order; all other bytes and initialization marks survive.
[Tests](handoff_tests.trame) check every legal interleaving against the
full event stream, change just the schedule, exercise 2- and 4096-byte
objects and present a valid proof for an incomplete obligation list.
Even an equivalent load through a different operand is outside this
profile. Agreement on that job cannot supply a missing proof.

Read the last driver record and exit together. Exit 0 means `PROVEN` for
the stated mathematics only, 7 a reproduced `REFUTED` witness in
`obligations/scope.trc`. Invalid inputs/evidence (4), unsupported or
inconclusive obligations (5), I/O (6), missing output or any abnormal
termination leave delivery blocked. An error is never a counterexample.
In particular, [boundary](cases/boundary.trame) has a real u64 overflow;
[open](cases/open.trame) subtracts a value from itself. The original
[interval contract](cases/open.trc) loses that correlation and remains
unresolved. Changing just its profile to `trame.arithmetic/2` lets the
checker prove the result is zero for every i64.

`OLD_DIR` is an untrusted source of proof inputs, never verdicts or code.
For whole-proof reuse (`reusedProof +`) the dependency record must match
byte for byte, including originals, job,
target, tools and installation. With a complete proof and corresponding
obligations, the driver copies six files into fresh directories and skips
the discovery passes (`generate` and `propose`). The installed kernel checks
this candidate. Even if that succeeds, the independent checker must derive
the scope, problem and goals again from the current inputs, compare their
exact bytes and check the proof. Neither step counts an old result as evidence.
Package construction, checking, replay and final comparisons are all required.

On a complete hit for a Windows or scheduled build, the driver pins the
copied proof and starts the compiler and kernel without waiting for one
to finish before starting the other. The compiler reads the new source
and any job; the kernel reads the copied problem, goals and derivation.
It cannot establish that they describe the new product. The driver joins
both jobs even on failure. A compiler failure yields no build receipt.

After compilation the driver pins the complete product. The first
original-bound math pass (fresh checking on a complete hit, discovery
otherwise) can read it alongside the ordinary sequence of source-bound
check, compiler check, replay and source-bound check of the replay. If
the kernel rejects a cached proof, the product still goes through ordinary
replay. A replacement in an elision build has its own discovery and replay
after the original proof succeeds. Each audit has its own output, temporary
directory and launcher log. The driver joins both jobs even on replay
failure. Concurrent jobs may use more memory; this is not a speed claim.

An incomplete proof is a miss. With only a proof shard, the driver regenerates
the obligations and reuses the candidate only if problem and goals match.
A selected bad proof or altered scope cannot qualify. An incomplete
coverage claim stays unresolved even on a hit.

### Proof search after a source edit

For `source-only` and ordinary `windows-x64`, [edited search](edit.trame)
can use a previous derivation as a hint when only the source digest
changes in the dependency record. It compares the contract, checker
and semantics references and checks the old goals and problem bindings.
It never reads the old result. Even a complete proof left by an interrupted
build can only supply a hint. The driver **regenerates** the complete
new obligations, including caller and coverage requirements. Two cases
can skip the separate `propose` process:

* If all goal bytes match, copy the derivation body and bind it to the
  new problem. For example, permuting the arguments of the sort4 sample
  changes the program but not the proof of all order classes.
* For a previous derivation and fresh goals of at most 16 KiB each, keep
  the graph and replace only terminal `eval` steps with empty contexts.
  Their new conclusions must be true comparisons (`le`, `lt`) of
  canonical integer literals or conjunctions thereof. Compare signs,
  digit counts and digits directly, reversing magnitude order for two
  negatives. The search limit is 39 digits per magnitude, enough for
  signed and unsigned 128-bit endpoints. No machine conversion or
  wrapping is involved.
  Roots must keep their order and identifiers. Shared roots must agree,
  no changed step may serve as a premise and no two steps may merge.
  This covers edits to invoice quantities, signed factors and the
  [two offsets](cases/halves.trame) from the starts of the negative
  `i128` and upper `u128` ranges. Changing both arguments under the
  [interval contract](cases/halves.trc) changes two caller bounds.
  The [exact contract](cases/halves-exact.trc) also changes nonliteral
  substitutions on the same edit and therefore needs fresh search.

Otherwise use normal search. A chosen candidate must pass the installed
kernel and independent original-bound check; rejection does **not** retry
with a different proof. The executable is rebuilt and replayed as usual.
`reusedProof -` distinguishes a new proof from whole-proof reuse.
`logs/edit.trc` records the old source, hint and new candidate digests and
number of replaced leaves, not a verdict. The [edit regressions](edit_tests.trame)
also force a merge, split, changed tool, damaged binding, invalid deduction
and newly reachable division by zero. This is proof discovery reuse, not
incremental code generation or a claim about elapsed time.

### Proof search after a job edit

For `systems/1`, changing only the job in the dependency record always
invalidates the old problem. The driver rebuilds the package and asks
the independent checker to derive all obligations for the new caller,
data and schedule. If the goal bytes match, it can bind the old proof
body to the **new** problem instead of running `propose`. It never edits
proof steps for this case. Both job references must match their respective
bindings. Apart from those, only the scope, result, events, build record
and manifest may differ in the problem. A change to source, contract,
semantics, tools, installation or any other dependency prevents this hint.

The new candidate is not a cache hit (`reusedProof -`).
`logs/edit.trc` uses `trame.math-job-search/1` with the prior job digest
instead of the prior source and zero replaced leaves. Kernel rejection
blocks the build. Success still requires the independent original-bound
check and full product replay. Tests cross the guarded store boundary,
change the handoff schedule, broaden caller permissions and corrupt a
proof. Run `handoff-parallel` separately: it compares simultaneous edits
against clean builds, changes a live job during a build and retries from
the interrupted directory.

For either kind of edit, the driver hashes the prior derivation before
replacing an equal-length problem binding in its private read buffer.
A different length requires fresh storage. The files in the prior build
are never edited. The driver drops these file buffers before running the
kernel or falling back to full search, including on malformed hints.

### Proof writer limits

Within one full search, the writer indexes the **complete** canonical sequent:
ordered domains, ordered hypotheses and conclusion. A lookup compares bytes,
not just a hash. The current domain/hypothesis prefix can be kept while
its immutable arena nodes are the same. Extending an induction context
creates new nodes. Unique sequents are copied once as keys and appended
to the private output as steps are found. Every goal still has its own
ordered root, even if it shares a proof. No node is written to disk until
the entire search succeeds. The limits remain 512 goals, 32,768 nodes,
two million search charges, 128 nested containers (including the wrapper)
and 4 MiB per file. A failed search or exhausted budget cannot produce a
partial answer. The kernel and application checker still check the full
derivation independently of this index.

For closed comparisons and interval premises, the writer computes
`right − left` (minus one more for strict order). When the operands
are two integer literals or a literal and a variable, there is at most
one nonzero variable coefficient, +1 or −1. `ap_interval` returns the
variable index and sign as a key (or `r_none` for a constant). Callers
consume the constant in slot zero of the exact-integer workspace before
reusing it. Search still charges for two full rows.

For general affine expressions, [the writer](candidate/linear.trame)
keeps just one row for a sum or difference if an operand is a literal
or a variable. It updates the constant or the variable's coefficient
in that row. For `leaf − expression` it first negates every nonzero
coefficient of the expression, including the constant. A literal factor
uses the row's scratch space to scale all columns. Two compound operands
still need separate rows. Empty domains **and** empty hypotheses need no
interval table. These shortcuts retain operand validation, term depth,
exact integer limits and the full search charge, including skipped rows.

The writer borrows a one-byte decimal digit from the immutable term
arena. `ap_consume_literal` writes that digit to its destination without
freeing the borrowed string. Other literals still use the full integer
parser and its owned temporary, which the same helper copies and frees.
When emitting nonnegative coefficients and slack, the writer spells
zero and one directly. Digit charges are unchanged, including the
zero-cost spelling of an output zero.

The package is under `products/arithmetic`, `products/parts` (module list),
`products/reduced` (opt-in elision) or `products/store`. Never deliver the
private directory; the checks, inputs, logs and proofs stay outside the
eleven-member product. `released ~` means no publication authority. Independent
target reconstruction is not a universal proof of compiler correctness.
No Rust speed, energy, broad safety or release claim follows from these tests.

## Pinned module lists

Use `windows-x64-list` with a caller-selected `trame.sources/1` list
and an arithmetic contract (`/1` or `/2`) in definition order across
**all** the files. Put the fresh output outside the list's directory.
The [driver](modules.trame) snapshots 2–256 distinct, pinned modules
(up to 4 MiB total). The usual compiler, recovery and arithmetic limits
also apply. This checks one closed program, not separate object files,
dynamic linking or compatibility with future libraries.

1. Build and replay the list under `products/parts`. Stock recovery
   checks the original files, order and partitions, earlier procedure
   imports and contract names, the last module's entry, all definitions
   and their [joined source](../../bootstrap/recovery/trame/source.trame).
   It also checks the words and native package. The driver checks the
   list again against the caller's files before reporting.
2. Use that exact `linked.trame` as the **only** source for a second
   `windows-x64` build under `products/arithmetic`. This is the ordinary
   native arithmetic proof path, including reconstruction from the source,
   replay and verification of the full companion package. The derivation
   is about this program, not about the correctness of the linker.
3. Require both checked packages to agree byte for byte on `linked.trame`,
   `code.words`, `sites.tsv`, `build.bin` and `program.exe`. Check their
   source locations and maps separately: an offset in a module need not
   be the same offset in the joined file. Neither equality nor a proof
   about an unbound copy suffices. The driver and these comparisons are
   part of the trust boundary.

On success the `trame.math-list/1` receipt pins the list package's
`manifest` and `executable`, the `linked` source and the `companion`
manifest. Its dependency record binds the exact list, including relative
paths and module digests. Both builds and checks run even on a full
proof hit. A changed list or contract starts fresh discovery. This
extra compilation is a cost, not a speed improvement.

The [module tests](module_tests.trame) split Tariff into a quote, a
surcharge and a console caller. Changing the imported quote can break
its contract while leaving the console answer at 51. The tests also
split Invoice, narrow an imported precondition and leave a branch
unwitnessed. Run `modules-parallel` only with room for two builds.

## Exact results across calls

Select [`trame.arithmetic/2`](obligations/AFFINE.md) in the contract, using
the same build command. For this profile use the development kit pinned in
[checkpoint 71](../../progress/provisional/self-host/compiler-01/checkpoint-0071.json).
An output such as `[affine '11' ['7' '3']]` requires exactly
`11 + 7·input₀ + 3·input₁`, in mathematical integers. The inputs here
are the original function arguments, even after reordering block arguments.
The checker analyzes the callee body first. Every intermediate must fit
its machine type; a later cancellation cannot justify earlier overflow.

* [Tariff](cases/tariff.trame) subtracts two [quotes](cases/tariff.trc)
  for the same freight. The booking fee and weight charge cancel, so the
  surcharge is exactly `3·stops` and cannot underflow. Independent result
  intervals would lose the shared weight. The console call returns 51.
  Changing the weight coefficient from 7 to 8 preserves that result but
  violates the helper contract. The changed program needs a new proof.
* [Balances](cases/balances.trame) returns a signed sum and difference.
  Recovering twice the second input needs both coordinates in the correct
  order. The [contract](cases/balances.trc) also covers a cold function
  that cancels a debit or credit on both sides of zero.
* [Window](cases/window.trame) masks the shift count to 0..63, extracts
  a field, and narrows only after masking it to 0..255. Its
  [contract](cases/window.trc) is a range guarantee, not an equation
  for every extracted bit. The word transfer rules are installed checker
  semantics, not general bit-vector inference in the stock kernel.

The [regressions](affine_tests.trame) include two ways to get a false
bound: retaining eight-bit masks after widening before a shift, and
interpreting a returned comparison as if the callee and caller used the
same local registers. In the latter case the caller tests `x` but
narrows `y`. Visiting both branches with `y = 0` would miss the fault.
For each refutation the tests also check the kind of violation, the
function where it happened and the failing operation. In particular,
a bad return equation and a machine fault are distinct failures.

## Checked arithmetic elision

Use `windows-x64-elide` for a single pure `!s1` module with a closed
Windows entry and an arithmetic `/1` or `/2` contract. The [driver](build.trame)
first builds and replays the **original** and requires its entire proof,
including caller obligations and both outcomes of every branch. Only then
does the untrusted [rewriter](transform.trame) propose one edit per checked
`add`, `sub` or `mul`: append `w` to the bare opcode. It leaves existing
wrapping operations, casts, division, shifts, branches and even whitespace
untouched. No applicable site means no optimization claim (exit 5).

For example, [Slots](cases/slots.trame) extracts a byte at a variable
bit offset, then computes the last byte of a four-byte slot. Masking
establishes both the shift range and the bound `3 ≤ index ≤ 1023`
for **every** u64 packet. Its [contract](cases/slots.trc) also covers
two routines not called by the entry. The identifier `add` in
`[done ret [add]]` is a value, not an instruction to rewrite.

[Final checking](elide.trame) builds and replays the replacement, then
requires a separate [transfer check](obligations/ELISION.md).
The checker derives the sites from the original, compares both decoded
programs, binds both products and regenerates the entire original analysis.
The new proof keeps every original goal and adds a bound at each changed
site. A fitting mathematical result and its wrapping representative are
congruent modulo 2^W. Their difference lies strictly between −2^W and
2^W, so they are equal. The transfer from the actual typed operations
and the modulo law are installed semantics; the existing kernel checks the
submitted integer derivations, not an implementation of x64 or the OS.
An internal helper's assumption is valid only on its declared domain,
with all calls checked. The result is not an export for arbitrary callers.

On success `trame.math-elision/1` names the **reduced** executable and
manifest. Top-level proof fields and `reusedProof` refer to the original.
The `transform` record pins the original target, replacement source and
second proof. A prior build can supply only the original proof under
matching dependencies, never the transformation, verdict or executable.
From the completed private root, with the same verified tools, recheck:

```text
recovery-verify derivation elision/obligations/problem.trc elision/obligations/goals.trc elision/proof/derivation.trc
systems_obligations elide-check inputs/source.trame inputs/contract.trc products/arithmetic elision/replacement.trame products/reduced elision/obligations elision/proof/derivation.trc
```

The [regressions](elision_tests.trame) also compare logical instruction
words, site names and mapped native spans. The optimization does not apply
to the store or loop profiles. Never run or publish a partial product.

## Development evidence

Initial arithmetic and store run (`9f8e711`), Windows x64, development installation
`26a8348bf7ab26fb942b2ed53b033ae7260a1c59833bdccf9a83dc69bab21224`,
startup `0c617bc3c7f681490e3fa0d754d81915d74412e91f4b44cbe9e37836a6eb0ee5`.
These identify the run, **not** a source of installation authority. All
six host commands passed build and check. Both sets of checker controls
(49 arithmetic, 21 memory), candidate controls and the five integrated
groups above passed. For a direct comparison, independently build each
source with `KIT/bin/tramec-native.exe lower SOURCE --target windows-x64 --out ORDINARY`,
run `recovery-verify source-bound windows-x64 SOURCE ORDINARY`, compare
all members with the checked product and replay, then run the checked
program. Counts below are generated occurrences, required kernel roots
and distinct proof nodes, not counts of independent theorems.

| Case | Sites | Roots | Nodes | Process exit | PE text bytes (hex) |
| --- | ---: | ---: | ---: | ---: | ---: |
| invoice | 22 | 36 | 25 | 64 | 3aad |
| signed | 18 | 28 | 30 | 0 | 3919 |
| shift | 9 | 13 | 10 | 0 | 3475 |
| wide | 13 | 18 | 9 | 0 | 35cc |
| put (each selected job) | 7 | 50 | 89 | not native | — |

For the four native cases, all eleven files including the 24,576-byte
executable were byte-identical across ordinary build, checked product and
replay. Inspection with MSVC 14.44 `dumpbin /headers /imports /disasm`
showed the same entry RVA 0x2000, image size 0x216000, 0x1000 read-only
and 0x210000 writable virtual bytes, and only ExitProcess, GetStdHandle
and WriteFile imports from KERNEL32. Stack and heap each reserve 0x100000
and initially commit 0x1000. Identical instructions, data and imports
leave no added proof-specific execution or allocation path in these
programs. This is a structural result for those bytes, not a timing
claim, a measurement of OS allocations or proof of the lowering algorithm.

The store tests covered jobs at 0, 2047, 2048 and the largest u64. The
checker reproduced the faulty store at 2048 after changing `lt` to `le`.
Wrong byte, uninitialized or short object, wrong grant, stale job and
damaged map proof controls distinguish violation from invalid evidence.
An unreachable branch leaves checking unresolved even with a kernel-valid
certificate. A reachable duplicate node accepted by the stock kernel is
rejected here as redundant evidence, not reported as a false theorem.
The concurrency tests compare unchanged/edited requests to clean products
and require refusal of a second writer, an in-flight edit and a timed-out
request. They also occupy the replay destination on cold and warm builds:
even a fresh positive checker response must not yield a receipt. A compiler
refusal must block a receipt both without a cache and with a kernel-valid
proof under a forged key for the unbuildable source. Other controls use a
real proof from a different body and a damaged native proof that must fail
in the kernel.

No compiler or stock kernel sources changed. A protected independent
acceptance, more general fault and resource semantics, verification of
general optimizations, and matched resource-bounded Rust measurements remain open.

### Countdown replay

The [loop checker](loops/) and the extended [proof search](candidate/induct.trame)
use the existing kernel unchanged. The development installation for this run
is the [sparse compiler build](../../progress/provisional/self-host/compiler-01/checkpoint-0066.json)
with the same startup as above. Independently check the installation before use.

| Case | Source sites | Roots | Proof nodes | Exact result | Logical ticks |
| --- | ---: | ---: | ---: | --- | --- |
| scale | 10 | 8 | 134 | `7 + 3·n` | `5·n + 4`, plus 3 in the caller |
| quota | 7 | 4 | 130 | `9000000000000 − 2·n` | `5·n + 4` |

These are universal results under the [scale](cases/scale.trc) and
[quota](cases/quota.trc) contracts, not timings or claims about all loops.
The stock kernel checked the prefix inductions; the checker independently
verified their applicability to these source programs. The console call at
11 took 62 logical steps in the original VM. The ordinary build, checked
product and replay matched in all eleven files and the 24,576-byte Windows
program exited 40. Quota has no native claim.

The loop controls include a complete 256-input u8 cross-check. In a separate
variant of scale with a byte accumulator, 82 units fit (253), while 83
caused a checked addition fault. With the quota domain extended, the largest
input for which `5·n + 4` fits u64 is 3,689,348,814,741,910,322. The next
input still has a representable signed balance but must not receive a checked
clock claim.

A second derivation of the prefix theorem
using an extra true hypothesis puts `ind` below the root. It is valid in the
stock logic but the stricter profile leaves it unresolved. The difference
between a valid general proof and the required induction evidence matters:
checking only for the presence of the rule would not detect this change.
