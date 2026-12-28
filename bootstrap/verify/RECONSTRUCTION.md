# Private reconstruction controls · Windows x64

This guide describes only the campaign's private `reconstruction` tree
under `private/self-host-SESSION/installed-recovery`. It is not the public
`Trame` kit and is not supported for application work. These controls
reconstruct the compiler and retain regression coverage; they cannot own a
human objective, requirements, plan, approval or application delivery.
Only an externally authenticated operational host may own those decisions.
The [public command](INSTALLED.md) currently supports UM16 only and refuses
with status 5 while no host service is configured. No control below is a
fallback for that refusal.

Keep this private tree unchanged. Verify `stage_product.exe`
and obtain the SHA-256 of `install.trc` from the external installation
report, not from the copy you intend to use. Substitute that digest for
PIN. Choose fresh output and evidence paths outside the installation and
input directory. Keep the sources and parent directories quiescent.

## Incremental project builds

The campaign uses its private **top-level** `reconstruct.exe` for queue
controls. These examples are regression recipes, not application commands:

```text
reconstruct.exe lower main.trame --out first --installation-pin PIN
reconstruct.exe submit modules.trc --installation-pin PIN
reconstruct.exe status TICKET --installation-pin PIN
reconstruct.exe wait TICKET --out second --installation-pin PIN
```

The worker can regenerate individual typed operands within a function on
small closed Windows programs. For example, edit an unsigned decimal literal
in an ordinary binary operation, a scalar return or a single-argument call.
The JSON `detail` field identifies a full build or the number of changed and
total source sites, the base job and additional scalar-tail copies. This is a generation shortcut, **not**
a verification shortcut. A new snapshot still gets full source-bound
reconstruction in a separate process. Unrecognized edits use the ordinary
compiler. A rejected proposal is retained and retried as a fresh full build.

The first word printed for each submission is its ticket. Use `check SOURCE`
to check without copying a product. Use `batch LIST` to submit up to 4096
inputs in one call (one UTF-8 relative path per line, relative to LIST).
Each printed ticket is a separate submission. Batches capture inputs before
locking and commit groups of up to 16. If an input is invalid, its group is
not submitted. Previously printed tickets remain valid.
`cancel TICKET` cancels one unfinished request, not other waiters. The
worker stops an active job only after its last waiter cancels. `stats`
counts a job as running until the worker has joined the child. `drain`
restarts interrupted work and waits for the queue, not for individual
results. Check ticket status before using any product.

The default queue is under `.trame-build`. To share work across checkouts
pass the same `--queue PRIVATE-DIR` on all commands. Use one private local
directory per project and trust boundary. Do not edit its contents.
Callers may submit at the same time. Give each a different output path.
Identical requests share one build, not one ticket. Up to eight distinct
jobs can run at once, subject to CPU and memory. Inputs up to 16 KiB
(including the pinned list and all modules) use 64 MiB slots rather than
512 MiB. Each small compiler or verifier process has a 64 MiB commit
limit. A large request waiting for memory need not block smaller ones.
The worker keeps 512 MiB in reserve; this is not a machine-wide quota.
The first miss starts a local worker; it exits after three idle seconds.
The worker never needs a service installation. Pending tickets survive
worker exit. A host that ends a whole process tree can also end the worker;
use `wait` or `drain` to resume.

This path accepts Windows x64 scalar programs, pinned `trame.sources/1`
lists and editable lists such as `!1 (format trame.project/1 modules
[library.trame main.trame])`. Editable lists generate pins privately, never
in the shared sources. The compiler shares identical inputs and builds;
a changed program always gets a complete independent check. A development cache
hit is **not** a release or independent delivery decision. Keep the queue
outside the installation. Use fresh output directories.

For products up to 512 KiB including the manifest, the compiler takes a
single read-only snapshot of all 11 files. It checks every length, digest
and source binding before copying from those bytes. Larger products keep
the per-file path. Both paths check the staged directory before publishing
and check the new output again after the non-replacing move. If a move
fails while the destination is absent, the compiler retries up to three
times, rechecking all staged files each time. It never replaces an output.

## Choosing library code

The private reconstruction tree includes `bin/focus.exe`, `bin/focus-scan.exe` and the
scanner pin. Verify them against the external installation binding first.
They run only at build time. No library is linked by default. Choose a
whole source file from `stdlib` or select named procedures, including
everything they call. Use a private, fresh output directory, byte-preserving
stdout redirection and a legal temporary directory. In this example replace
`KIT` with the absolute installation path:

```text
KIT\bin\focus.exe KIT\stdlib\numbers\scalar.trame --explain ceil_div
KIT\bin\focus.exe KIT\stdlib\numbers\scalar.trame --plan ceil_div > price.trc
KIT\bin\focus.exe KIT\stdlib\numbers\scalar.trame --library price.trc > price.trame
KIT\bin\focus.exe KIT\stdlib\numbers\scalar.trame --library price.trc --check price.trame
```

Stop on any error. Inspect and protect the **plan** before producing the
module. Here it must include exactly `div_rem` and `ceil_div`. Use the
plan's output SHA-256 for `price.trame` in the descriptor, before the
caller. Each procedure import needs its own explicit provider. The
explanation reports byte spans, calls and operation names; it is not the
plan. These tools do not grant rights or replace checked export and replay.

To require an explicit budget, add `--limits FILE` to each command. For
this example a limits file could contain:

```text
!1 (format trame.library-limits/1 maxBytes 2048 maxFunctions 2 imports [] exclude [isqrt] operations [add call div eq if rem ret select])
```

The caps apply to one projected source, not the executable. Import and
operation lists allow only the names shown; exclusions also cover helpers.
These single-library limits apply per invocation. Review the
final `linked.trame`, the complete product and its evidence separately.

## Whole-program selection

For a procedure-only client with one entry, put the provider files after
the option in dependency order. For example, if `main.trame` imports
arithmetic from the scalar module, run:

```text
KIT\bin\focus.exe main.trame --bundle KIT\stdlib\numbers\scalar.trame > bundle.trc
KIT\bin\focus.exe main.trame --compose bundle.trc KIT\stdlib\numbers\scalar.trame > program.trame
KIT\bin\focus.exe main.trame --compose bundle.trc KIT\stdlib\numbers\scalar.trame --check program.trame
```

Stop on errors and review `bundle.trc` before composing. Verify module
pins, the complete function list, every binding and the outer output pin.
Use `program.trame` as a single source for checked export. Each imported
procedure needs one earlier provider with a matching contract. Unused
providers and duplicate selected functions are rejected. There are no
implicit path lookups. A bundle permits at most 64 modules and 4 MiB of
combined source. Use `--limits FILE` on **both** commands to bind a
whole-program budget. Its `imports` list must allow the procedure names
crossing module boundaries. Unlike a single-library plan, a bundle plan
pins the exact policy bytes. A source budget is not a binary size limit.

By default the source's declared entry is the only client root. To
choose a different primary function add `--entry NAME`. To keep more
operations, repeat `--also NAME` once per additional function. Use the
same options and order on `--bundle` and `--compose`. Each client root must be
a distinct definition in that client, not an import. Only the primary
becomes the module entry; shared dependencies appear once. Review the
client's ordered roots in the plan even when the emitted bytes agree.

To include additional provider definitions, repeat `--keep MODULE FN`
with the declared name of an explicitly listed provider and its local
function. This does not invent an import or change the entry. Review
the ordered pairs in `kept` (`trame.bundle-plan/2`) and repeat them
when composing. Without that option the plan remains version 1.
[Example and path priority](../../stdlib/SELECTION.md#keep-a-definition-from-another-module).

For per-function rules, change the source policy format to
`trame.library-limits/2` and add a required `procedures` list.
Each row is `[Module function maxSourceBytes [callees ...] [operations ...]]`.
Give exactly one row per emitted definition (not import) in output order.
The byte cap covers the original declaration, including brackets. Require
distinct direct call and spawn names in first-seen order across all blocks.
The operation allowlist includes terminators and applies only to that
function. All global limits still apply. Read `spans` in the projection
or bundle report to review these details.

With `--plan` or `--bundle`, request a separate report **instead of**
a plan. For the scalar example:

```text
KIT\bin\focus.exe KIT\stdlib\numbers\scalar.trame --plan ceil_div --why div_rem
KIT\bin\focus.exe KIT\stdlib\numbers\scalar.trame --plan ceil_div --suggest-limits
```

`--why NAME` shows one shortest path from a root to a selected declaration,
with original byte offsets. It enforces any supplied limits on the entire
selection. `--suggest-limits` drafts a version 2 policy from the actual
selection. Do not mix these modes or combine a suggestion with supplied
limits. Review the draft independently before using it: it includes every
dependency already present. Both reports support `--check FILE`.

## Executable size policy

For a composed procedure program `program.trame`, use the Windows x64
export below with `--source program.trame --product product`. A separate
`binary.trc` policy checks the **whole** product after successful export.
Replace `PIN` here with the trusted manifest SHA-256 from the successful
export, and the example pairs with *every* function and its byte cap, in
the order of the reviewed bundle, including entry and helpers:

```text
!1 (format trame.binary-limits/1 manifest 'PIN' maxBytes 32768 maxSiteBytes 8192 maxOtherBytes 24576 functions [[helper 2048] [main 4096]])
```

```text
KIT\bin\focus.exe program.trame --account product --limits binary.trc > account.trc
KIT\bin\focus.exe program.trame --account product --limits binary.trc --check account.trc
```

For a checked ordinary Windows x64 console product, you can first draft
the version 2 policy with exact observed byte counts and the fixed direct
imports. Use the trusted export manifest pin, not a local guess:

```text
KIT\bin\focus.exe program.trame --suggest-binary product PIN > observed.trc
KIT\bin\focus.exe program.trame --suggest-binary product PIN --check observed.trc
```

Review this baseline against your own ceilings and required imports before
saving an approved policy. Never automatically replace the old limits with
new measurements. The draft's `--check` only confirms its bytes. Use the
separate `--account` command with your approved limits to enforce them.

The caps are for the complete executable, all mapped native sites, and
all other file bytes (including headers, adapters and padding). Function
caps apply to their mapped sites. Check the report before distribution:
`siteBytes + otherBytes` must equal `program.bytes`. The eleven product
members must still match; no extra files. The reviewed source must equal
the linked program. Limits and report are independently pin-sensitive.
These file sizes say nothing about process memory. This accounting step
does not run, verify or approve code in place of checked export.

To require the ordinary Windows x64 console adapter's direct imports,
change the format to `trame.binary-limits/2` and add these two fields
inside the same policy: `dll KERNEL32.dll imports [ExitProcess GetStdHandle WriteFile]`.
The version 2 report adds the DLL and ordered symbols from the executable.
Version 1 does not check imports. A forbidden import rejects the product;
it is not stripped. File adapters and other targets are not supported
by this policy. Transitive system loads are outside its scope.

## Checked effect contracts

Use the top-level project compiler with a Windows x64 source or module
list. Save the inferred compact record as UTF-8 without a BOM, then
**review it**. Keep the reviewed file separate from the sources. Do not
regenerate it as part of the build that it guards.

```text
reconstruct.exe effects modules.trc --installation-pin PIN > limits.trc
reconstruct.exe check modules.trc --effects limits.trc --installation-pin PIN
reconstruct.exe lower modules.trc --effects limits.trc --out first --installation-pin PIN
```

To make the contract mandatory without repeating a flag, use an editable
`trame.project/2` file. The policy path, like the modules, is relative to
that file. All are captured together under the same 16 MiB snapshot
limit. For example, switch between providers implementing the same
imports by changing just the first module. Both must fit the same limits.

```text
!1 (format trame.project/2 modules [provider.trame main.trame] effects limits.trc)
```

This works with `lower`, `check`, `submit` and individual projects in
`batch`. An explicit flag cannot replace the project's policy.
`effects` on such a project also enforces its existing policy; use the
ordinary source list to propose new limits for review.

For example, this contract lets a procedure read its first pointer
and return an alias of its second, but never store through either:

```text
!1 (format trame.effects/1 entry inspect services [] functions (
  inspect (contract inspect_contract inputs [ptr ptr] outputs [ptr]
    needs [[read 0]] returns [[0 1]] fails [identity access uninitialized])))
```

This illustrates one signature, not a Windows console entry. Use every
function in the linked program, including unused helpers. Entry, service
list, function names, contract IDs and ordered types must match. A change
may **narrow** the three sets in each row, never widen them. Adding or
removing a helper requires a new review. Duplicates,
unknown fields, unknown effects and non-pointer indices are errors.

* `needs` lists `[read input]` and `[write input]` separately. Input and
  result positions count **all** arguments and results from zero.
  `returns` lists `[result input]` for every possible pointer origin.
  These refer to argument paths, not disjoint storage. If two arguments
  alias, writing one may change what is visible through the other.
* `fails` lists potential operation faults, not returned status values.
  `overflow` covers checked addition, subtraction, multiplication and
  signed quotient overflow (also remainder); `zero` covers division or
  remainder by zero. `cast` covers conversions that may lose range and
  `shift` unbounded or excessive shift counts. Safe widening, wrapping
  arithmetic, in-range literal counts and safe literal divisors do not
  add those faults. Pointer operations can require `identity` and
  `position`; loads and stores can require `identity`, `access` and, for
  multi-byte accesses, `alignment`. Loads also require `uninitialized`
  and Boolean loads `boolean`.
* `services` is empty for ordinary programs. The Windows build adapter
  requires `[WinFilesV1]`. This records its presence, not the particular
  files it may touch. No row grants host access or memory permissions.

Analysis uses the independently checked linked UM-S, not a run or a
provider's declaration. It follows both arms, simultaneous block
transfers, pointer offsets, selects, calls and tuple returns to a fixed
point, including loops and recursion. Changing a module in the ordered
list selects a different provider at link time. A matching import name
and contract ID are insufficient if the replacement adds effects:

```text
effect violation: main fails overflow at main.fee:call -> quote.calc:add
```

The path names original function and site IDs in the linked program.
This is a conservative structural check, not a claim that the path is
feasible. It recognizes direct unsigned widening and simple comparisons
on the only incoming branch to a block. For example, testing the divisor
against zero before passing it on the nonzero arm rules out `zero` there.
It does not assume facts at joins or infer arbitrary preconditions. A
more complex guard may still prevent a listed fault. The check does not
prove safety, fuel, stack or storage bounds, validate the truth of a
named contract, or change the program, timing model or release gates.
All 256 positions of a transfer tuple are supported. Unresolved pointer
origins, more than 262144 flow edges or a record over 4 MiB stop the
requested check.

The guard belongs to the ticket, not the shared build. Use `submit SOURCE
--effects FILE` to capture a policy even without a project file. The
`effects` digest on `status` names the saved bytes. A ready job means the
ordinary product is available; `wait` still enforces the saved policy
before copying, even after a cache hit or a policy edit on disk.
`wait` cannot add, replace or remove the policy. To change it, submit
a new ticket.
A refusal leaves the requested product absent and does not invalidate
another caller's build.
Success adds a compact `trame.effect-check/1` line binding the installation,
product manifest, exact policy bytes and canonical inference.

For checked exports of `windows-x64` and structured CPU `kernel/1`
programs, add `--infer-effects` or `--effects FILE` to the product command
below. Both write `logs/effects.trc` and `logs/effect-check.trc` under the
new evidence directory. Only the latter enforces a reviewed policy.
Kernel signatures and sites describe the checked UM-S expansion. For
multi-module delivery pass a pinned `trame.sources/1` list and the same
reviewed `--effects FILE`; editable projects are for development only.

With [whole-program selection](#whole-program-selection), infer and
check the composed `program.trame`. Source budgets constrain which
operations are present. Effects also check what those operations can
do through calls: changing a divisor guard from `b == 0` to `b == 1`
can introduce `zero` without changing the operation list.

## Checked exports

The campaign uses the private `stage_product.exe` to stage and compare
control products. These are reconstruction recipes only, not public
application exports. They do not authorize delivery or release.

```text
stage_product.exe --source main.trame --target windows-x64 --product program --evidence checks --installation-pin PIN
stage_product.exe --application clock --output-file Clock.exe --evidence clock-checks --installation-pin PIN
stage_product.exe --application scan --device --output-file Scan.exe --evidence scan-checks --installation-pin PIN
```

The first control produces `program/program.exe`. Some control products
are standalone executables; that does not make them approved applications.
Keep the evidence separately. The stager checks named inputs, replays the
product and compares staged bytes before completing the private control.
A failed command does not authorize using any output.

For a multi-module Windows program, use the same command with
`--source modules.trc`. Keep the `trame.sources/1` descriptor and its
original relative paths together. The stager checks each digest,
records every module and separately binds the ordered bytes and lengths.
It refuses aliases, duplicate modules and stale source lists.

* Finite targets: `um16/1`, `web-um16/1`, `rv64i/1`, `aarch64/1`,
  `x86-64/1`. Use `--plan PATH` for a pinned CPU region. Never execute
  a region or monitored `code.bin` as a native program.
* Use `web-app/1` with `--module PATH` for a separate module. For an
  offline browser preview use `--target preview/1 --product NEW.html`
  with a compact `!u1` source. The `colorfield/1` workshop accepts only
  the original `examples/rgb565.trame`. Open the checked document manually
  in a browser with WebAssembly and JavaScript enabled.
* Other targets: `kernel/1`, `graphics/1`, `systems/1` and
  `rivo.sys-x64/1`. Systems observations take an optional `--job PATH`.
* The player requires Windows, the corresponding fonts and Vulkan 1.3
  with dynamic rendering. Select a device entry with `--unit NAME`
  (default `main.trame`). Use the Vulkan SDK validator for SPIR-V;
  specify `--shader-validator PATH` if needed.
* For CPU branch counts add `--tune 812,0,60,-124,1,245` to a surface
  export. Each triple is a signed seed, signed case and positive step
  count. Reproduce each sum and ordinary replay. All builds use baseline
  x64 instructions, including `--portable`.

### Optional local review (device development only)

To opt in, add `--feedback PATH_TO_TRUSTED_EDITOR.exe` to the device
export. This embeds the exact editor bytes (1 byte through 2 MiB).
Only use an editor you trust and are entitled to redistribute. Install
that same file as `Feedback/Review.exe` beside the application. Without
the option or a matching editor no review is available. The editor is
external software; its behavior is not verified by Trame.

In interactive play a supporting application can request a local review
on a pointer press or F8. A probe cannot open the editor. The player
pauses for the editor and passes the requested frame via standard input,
not a file. Decide manually in the editor what, if anything, to share.

## Boundaries

`bin/tramec-native.exe` is a private reconstruction producer, not an
application entry point. Its lowering verb is `lower`, not `build`. The
campaign keeps its `player.trame` and `emit.trame` dependencies beside it. Use `syntax PATH` for a revision 2 grammar check. Only migrate on
explicit request: direct `migrate OLD` stdout byte-for-byte to a new
file and require `verify/recovery-verify.exe migration OLD NEW` to pass.
Use the frozen source checkout and its campaign for audited self-builds.

`verify/recovery-verify.exe` checks original sources and products. The
launcher restricts processes and records loaded modules. Compiler success
alone does not establish correctness. The library is under `stdlib`;
device imports need explicit grants. The protected public `Trame/tramec.exe`
is separate and has no service configured here. It must refuse protected
requests. No queue, producer, stager or control fixture is installed in that
public kit. These reconstruction controls confer no application or release
authority.
