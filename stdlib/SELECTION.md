# Selecting library code

There is no automatic standard-library import. A module descriptor names **whole** sources, not a linker request to prune uncited functions. To include a complete module, put its path and SHA-256 before the caller in `trame.sources/1`. For a smaller source use `bin/focus.exe` in the [private reconstruction tools](../bootstrap/verify/RECONSTRUCTION.md), or the [checkout build](../benchmarks/tokens/README.md). The reconstruction tree includes its pinned scanner beside the tool, **not** in programs built from the library. Ordinary `--local` and `--block` views are **not** modules.

## Plan, inspect, compose

Use a fresh private directory and byte-preserving stdout redirection. Stop at any nonzero exit; discard partial files. For example, from a staged input tree with the relative paths below:

```text
focus stdlib/numbers/scalar.trame --plan ceil_div checked_mul checked_add > price.trc
```

Read the compact `trame.library-plan/1`. It includes the source size and SHA-256, module name, ordered roots, **every** included function signature and contract (body replaced by `~`), every required procedure import and the prospective module size and SHA-256. Here the exact order is `checked_add checked_mul div_rem ceil_div`: `ceil_div` calls `div_rem`. Reject this plan if any dependency is unwanted. Review bodies and preconditions in the pinned source. Keep a trusted copy of the plan outside mutable inputs.

```text
focus stdlib/numbers/scalar.trame --library price.trc > price.trame
focus stdlib/numbers/scalar.trame --library price.trc --check price.trame
```

`--library` takes **one** plan. It recalculates the entire record from the supplied source and roots and requires byte equality before emitting a module. `--check FILE` compares the exact output without printing it; it works with `--plan` too. Changing even an unselected function invalidates the plan. A self-consistent substitute is not authorization: protect the reviewed plan, output identity, scanner and toolchain independently.

1. Copy the unchanged [freight caller](../progress/provisional/self-host/compiler-01/work/cases/native/freight.trame) to `freight.trame`. It explicitly imports the three roots and their contracts.
2. Use the actual 64 lowercase hex digits for each file below, not the placeholders. For `price.trame` take the plan's **output** pin. Save as `modules.trc` beside the two files.
3. [Build and independently replay](../bootstrap/verify/RECONSTRUCTION.md) the **new** descriptor. The freight result is 77. Inspect `linked.trame`: four library functions and `quote`, with no `isqrt`, unrelated numeric code or implicit provider. The [campaign](../bootstrap/verify/views.trame) also builds the full-module client separately.

```text
!1 (format trame.sources/1 modules [[price.trame 'OUTPUT_SHA256'] [freight.trame 'CALLER_SHA256']])
```

The [catalog caller](../bootstrap/verify/cases/catalog.trame) uses five independent projections. It validates a UTF-8 field, locates its last separator, round-trips a three-byte little-endian length and pairs chunks with a duplicate-key range. Its [build](../bootstrap/verify/library.trame) checks the exact closure of each module before constructing the source list; it needs neither UTF-8 output nor big-endian codecs.

## Dependency reasons and hard limits

To trace why a declaration is present, replace `--plan` with `--explain`. The compact `trame.library-report/1` contains the same plan under `plan`, the count of local functions, imported names, and the set of operations. Its `spans` are in original declaration order. Each records `name`, half-open **byte** offsets `start` and `end` in the original file, direct `calls` (including spawns) and `operations` from all steps and terminators. For example, `ceil_div` pulls in `div_rem`, which contributes `div` and `rem`. Offsets exclude separators. The report is for inspection; only a plain plan is accepted by `--library`.

An optional `--limits FILE` is enforced before printing **any** plan, explanation or module. For the freight example, save this as `limits.trc`:

```text
!1 (format trame.library-limits/1 maxBytes 2048 maxFunctions 4 imports [] exclude [isqrt] operations [add call cast div eq if le mul rem ret select])
```

```text
focus stdlib/numbers/scalar.trame --explain ceil_div checked_mul checked_add --limits limits.trc
focus stdlib/numbers/scalar.trame --plan ceil_div checked_mul checked_add --limits limits.trc > price.trc
focus stdlib/numbers/scalar.trame --library price.trc --limits limits.trc > price.trame
```

All fields are required. `maxBytes` caps emitted **source** including its envelope. `maxFunctions` counts local functions including transitive helpers. `imports` and `operations` are allowlists, not requests to include anything. An empty list allows none. `exclude` denies any selected declaration with that name, even a dependency. Each list must contain distinct identifiers. Op names are tags, not types or operands: `load` permits all supported load widths. Excluding `div_rem`, removing `rem`, reducing the function limit to three or exceeding the byte budget causes refusal, never substitution.

Keep the limits file under the same change control as the caller. Limits filter an exact plan without changing its bytes. Supply them again when materializing; a plan alone does **not** bind a policy, an external provider's internals or another module. Apply limits independently to each provider and inspect the combined checked product.

### Why is a function here?

Add `--why NAME` to a `--plan` or `--bundle` command for one shortest dependency path. This is a separate **report**, not a plan to emit. For example:

```text
focus stdlib/numbers/scalar.trame --plan ceil_div checked_mul checked_add --why div_rem
focus bootstrap/verify/cases/invoice.trame --bundle stdlib/numbers/scalar.trame progress/provisional/self-host/compiler-01/work/cases/native/freight.trame --why checked_mul
```

The first selects `div_rem` because `ceil_div` calls it. The invoice uses `checked_mul` **directly** and through `quote`; the shorter direct path wins. For the invoice's `div_rem` the route is `invoice → quote → ceil_div → div_rem`. Removing one route might leave others. Inspect the complete reports before changing code or providers.

The compact `trame.library-reason/1` contains a pin of the matching plan bytes, an optional pin of the exact limits file, and `steps` in root-to-target order. Each step is `[module name kind start end]` in the **original module's source bytes**, with an exclusive end. A single-source path may end at an unresolved `import`. A bundle follows each crossing to the selected provider's definition. The root itself has a one-step path. Ties follow root list order, then direct call or spawn order in the declarations. This is a static path through the selected source, not a dynamic trace.

An unselected name is refused. Limits still apply to the **entire** selection before printing anything, not just the requested path. Check a saved report with `--check` and the same inputs. Do not mix `--why` with `--suggest-limits`.

### Pin the provider, calls and budget of each function

A global allowlist does not distinguish an ordinary arithmetic helper from its caller. Use `trame.library-limits/2` when you also need an **exact ordered roster** and separate constraints for each emitted function. Version 1 remains valid without the new field. Both versions use the same commands and output formats.

Save this as `rules.trc` for the invoice bundle below. These caps match the current declaration sizes exactly; even whitespace inside the declaration counts.

```text
!1 (format trame.library-limits/2 maxBytes 4096 maxFunctions 6 imports [ceil_div checked_add checked_mul quote] exclude [isqrt] operations [add and call cast div eq if le mul rem ret select] procedures [
  [Numbers checked_add 413 [] [add cast if le ret]]
  [Numbers checked_mul 417 [] [cast if le mul ret]]
  [Numbers div_rem 340 [] [div eq if rem ret]]
  [Numbers ceil_div 404 [div_rem] [add call eq if ret select]]
  [Shipment quote 490 [ceil_div checked_mul checked_add] [and call cast ret select]]
  [Invoice invoice 427 [quote checked_mul] [and call cast eq ret select]]
])
```

Each row is `[Module function maxSourceBytes [calls ...] [operations ...]]`. Require exactly one row for each function in final declaration order, providers before the caller. For a single source, list only retained **definitions** in original order. An import is not a definition. All global caps, exclusions and allowlists still apply.

* The case-sensitive module and function name must match. A path, alias or ordinal is not a module identity. Names do not authenticate a source: independently bind the reviewed source and plan pins as usual.
* The inclusive byte cap is for the original function, from its opening bracket through its closing bracket. Compute it as `end − start` in the corresponding report. It excludes the enclosing module, separators, imports and compiled bytes. Keep the global source and final executable caps too.
* List the **distinct direct** call and spawn names in first appearance order across every block, without transitive dependencies. For example, `invoice` needs `quote` and `checked_mul` but not `div_rem`. The latter still needs its own row.
* The local operation list is an allowlist of distinct identifiers. Include terminators. Giving `mul` to `checked_mul` does not permit it in `invoice`. A broader list is not a requirement to use every operation. This does not distinguish types, literal operands, call counts or runtime behavior.

Use the same file with `--limits rules.trc` at planning, emission and checking. A bundle plan binds this file's bytes. A single-source plan does **not**: a policy rechecks that projection without changing its bytes. For the single-source freight example, use the four Numbers rows and no other rows with the earlier global limits. No declaration may silently inherit another function's rule.

### Start from the measured closure

For a larger selection, ask for a **draft** of the version 2 limits instead of typing the dependency tables. These commands do not produce a plan or program:

```text
focus stdlib/numbers/scalar.trame --plan ceil_div checked_mul checked_add --suggest-limits > candidate.trc
focus stdlib/numbers/scalar.trame --plan ceil_div checked_mul checked_add --suggest-limits --check candidate.trc
```

The same flag works with `--bundle` and the usual ordered providers. It returns a canonical `trame.library-limits/2` record with the measured output size and function count, present imports, operation sets and one rule per emitted function. Each rule uses its exact original span size and direct calls. There is no inferred denylist: `exclude` starts empty. For the scalar example the maximum source size starts at **1626 bytes**, not the more generous 2048 in the example above.

Review **before** using it. A suggestion describes what the input requests, not what it deserves. Remove unwanted dependencies by changing the requested roots, code or providers; set explicit denials and budgets; then pass the reviewed file with `--limits` to planning and emission. Keep it separate from later drafts. `--check` here only detects a changed suggestion: a same-size edit with the same operation and dependency sets may leave it unchanged. Keep verifying the source pins, exact plan and final bytes.

The flag cannot be repeated, combined with `--limits`, or used with other modes. Planning and enforcement never discover or refresh a policy implicitly.

## Compose a whole procedure program

Use `--bundle` when the caller has a single entry and all selected imports have explicit procedure providers. Give **only** the providers you want, dependencies first. The client comes first on the command line but is processed as the final consumer. No path is taken from a plan. Example from the checkout root with the [invoice](../bootstrap/verify/cases/invoice.trame) and [shipment](../progress/provisional/self-host/compiler-01/work/cases/native/freight.trame) clients; save this as `budget.trc`:

```text
!1 (format trame.library-limits/1 maxBytes 4096 maxFunctions 6 imports [ceil_div checked_add checked_mul quote] exclude [isqrt] operations [add and call cast div eq if le mul rem ret select])
```

```text
focus bootstrap/verify/cases/invoice.trame --bundle stdlib/numbers/scalar.trame progress/provisional/self-host/compiler-01/work/cases/native/freight.trame --limits budget.trc > invoice.trc
focus bootstrap/verify/cases/invoice.trame --compose invoice.trc stdlib/numbers/scalar.trame progress/provisional/self-host/compiler-01/work/cases/native/freight.trame --limits budget.trc > program.trame
focus bootstrap/verify/cases/invoice.trame --compose invoice.trc stdlib/numbers/scalar.trame progress/provisional/self-host/compiler-01/work/cases/native/freight.trame --limits budget.trc --check program.trame
```

Stop and inspect `invoice.trc` **before** the second command. The `trame.bundle-plan/1` must list exactly `checked_add checked_mul div_rem ceil_div quote invoice` in output order. There are five bindings: both callers need `checked_mul`; its definition must appear just once. `quote` costs 77. The executable checks the exact total of 231 and returns the paid shipment count **3** (0 on error). The campaign launcher reserves exit codes ≥125. Export `program.trame` directly as [one source](../bootstrap/verify/RECONSTRUCTION.md#checked-exports). The composed module has no imports. In this example `sources.bin` and `linked.trame` must both match the entire reviewed `program.trame`, including separators. This is a new program, not a way to remove checks from an existing executable.

* Each entry in `modules` is a full report for its own projection. Check each `plan.source` against the original input; `plan.output` describes that individual projection, **not** the bundle. Each `bindings` row names a consumer, procedure, contract and provider. The outer `output` pins the composed program. Paths can move; order, contents (including unselected code), and policy bytes cannot.
* Starting at the client entry, each needed import must resolve to **one** function with that name among the offered providers, with the same contract identifier and an earlier position than its consumer. Process consumers in reverse order to gather all required roots before projecting a provider. Flatten selected functions without changing their bytes, dropping only the resolved import declarations. No fallback search, renaming or inference from a package registry. The normal checker still has to verify types, bodies and behavior.
* Reject unused providers, duplicate module names, ambiguous offers, backward dependencies and collisions among retained functions. For overlapping libraries, project the desired providers separately first. Up to 64 modules including the client; 4 MiB each for combined inputs, final output and plan. A procedure-only self-contained client can use zero providers.
* `--limits` is optional. For a bundle it binds the **exact** policy bytes into the outer plan; `--compose` must use the same policy. `imports` permits procedure names crossing module boundaries, even though no imports remain in the output. The other limits apply across the combined program, including the client's own operations. The plan is not signed: keep it and the policy under the caller's control.

### Select one operation across modules

[Find the provider paths for an entry](PROVIDERS.md#single-entry-recipes). The table is for reviewing inputs, not an instruction to discover or import code automatically.

Use `--entry NAME` with `--bundle` and `--compose` to choose **one definition in the client** instead of its declared entry. A root can be a library procedure, not necessarily a standalone process entry. For example, choose [write_progress](io/PROGRESS.md) and its in-memory writer directly, without generating a separate client module:

```text
focus stdlib/io/progress.trame --bundle stdlib/memory/bytes.trame stdlib/io/memory_port.trame --entry write_progress > writer.trc
focus stdlib/io/progress.trame --compose writer.trc stdlib/memory/bytes.trame stdlib/io/memory_port.trame --entry write_progress > writer.trame
focus stdlib/io/progress.trame --compose writer.trc stdlib/memory/bytes.trame stdlib/io/memory_port.trame --entry write_progress --check writer.trame
```

Check the final module's `plan.roots` in the bundle plan before composing. The seven retained definitions are `transfer_shape transfer_forward copy_bytes mp_window push_bytes io_decide write_progress`. There is no `pull_bytes`, `read_progress` or `fill_bytes`. The client pin still covers the **entire original file**; changing the unselected reader invalidates the plan too. The reported spans refer to that original, not to an intermediate projection.

Repeat the choice on composition. Omitting it uses the declared entry; this is the same plan only if it names the same function. The option never bypasses validation of that declared entry, resolves an imported root, chooses a provider or adds an extra root. All limits and checks still apply. Use the same entry on `--bundle` with `--why NAME` or `--suggest-limits`.

For the default entry `read_progress`, omit the option in both commands. If you also want a separate, reusable client projection with an unresolved import, you can still project it first. Its bundle plan pins **that projection**, so don't substitute one plan for the other:

```text
focus stdlib/io/progress.trame --plan read_progress > read.trc
focus stdlib/io/progress.trame --library read.trc > reader.trame
focus stdlib/io/progress.trame --library read.trc --check reader.trame
focus reader.trame --bundle stdlib/memory/bytes.trame stdlib/io/memory_port.trame > memory.trc
focus reader.trame --compose memory.trc stdlib/memory/bytes.trame stdlib/io/memory_port.trame > memory.trame
focus reader.trame --compose memory.trc stdlib/memory/bytes.trame stdlib/io/memory_port.trame --check memory.trame
```

The projection has `read_progress`, `io_decide` and an import for `pull_bytes`. The bound version replaces the import with the reader, `copy_bytes` and three internal helpers (`mp_window`, `transfer_shape`, `transfer_forward`). They are dependencies, not public entry points. There is no `push_bytes`, `write_progress` or `fill_bytes`. To switch readers, change the explicitly supplied provider inputs and regenerate the bundle plan. This is library code for your caller, **not** a standalone process entry.

Source examples from the installed development tools at `02b19a0b`. The denominator is all function definitions or total source bytes in the original module **plus the actual providers needed for that operation**. The numerator is the final composition, including the new source envelope.

| Root | Functions selected / available | Source bytes selected / available |
|---|---:|---:|
| [glob_cost](bytes/GLOB.md) | 1 / 12 | 676 / 12,976 |
| [parse_u64](text/README.md) | 3 / 5 | 2,934 / 5,152 |
| [read_progress](io/PROGRESS.md) | 7 / 11 | 7,392 / 13,055 |
| [gzip_header](compression/FRAMES.md) | 8 / 20 | 7,728 / 18,853 |
| [json_string](records/JSON.md) | 10 / 19 | 11,844 / 21,909 |
| [sort_u64](algorithms/README.md) | 4 / 4 | 4,729 / 4,736 |

The last row drops no function: whitespace and the envelope can change byte counts by themselves. In a separate projection for each of the 237 new public procedures at that revision, 231 dropped at least one function and six required all of them. The check compared each emitted body and order with the declarations reached by following calls, spawns and named providers. These are **source** results. Measure a real consumer's executable separately.

### Keep several operations from one client

To keep both the writer and reader in **one** reusable module, add `--also NAME` for each additional root. Keep the provider list explicit. One shared definition, one copy:

```text
focus stdlib/io/progress.trame --bundle stdlib/memory/bytes.trame stdlib/io/memory_port.trame --entry write_progress --also read_progress > duplex.trc
focus stdlib/io/progress.trame --compose duplex.trc stdlib/memory/bytes.trame stdlib/io/memory_port.trame --entry write_progress --also read_progress > duplex.trame
focus stdlib/io/progress.trame --compose duplex.trc stdlib/memory/bytes.trame stdlib/io/memory_port.trame --entry write_progress --also read_progress --check duplex.trame
```

The two seven-function closures share five definitions. The union has **nine**, not fourteen. The writer remains the entry. Only `pull_bytes` and `read_progress` are added; `fill_bytes` and `move_bytes` are still absent. To use the result as a provider, name the composed module instead of the original three, then the [unchanged consumer](../bootstrap/verify/cases/progress.trame) and its runner. This creates no new process entry point.

* The primary root is the declared entry unless changed by `--entry`. Extra `--also` roots follow it in command order. These must be distinct definitions in the client. A provider procedure is not a client root. Repeating `--entry` is still an error.
* Review **every** root in the client plan and repeat the same ordered list at composition. Even naming an already reachable helper explicitly changes the plan. It does not duplicate that definition in the output.
* The combined closure must satisfy the same policy. Use `--suggest-limits` on the **combined** request for a draft. With `--why NAME`, a shortest path can start at any selected root: the reader explains `pull_bytes`, and the writer wins the equal-length tie for `io_decide`. No provider is discovered automatically.

### Keep a definition from another module

Use `--keep MODULE FN` if you want to expose a procedure from an **explicitly listed provider** as well as definitions from the client. The module argument is its declared name, not a path. You do not need a wrapper call or an artificial import.

For example, combine [field cursors](bytes/fields.trame) with [literal matching](bytes/pattern.trame) but leave the replacement writer out. Supply exactly these two files. Inspect the plan before composition:

```text
focus stdlib/bytes/fields.trame --bundle stdlib/bytes/pattern.trame --also byte_rfield --also byte_line --also byte_word --keep BytePattern match_bytes > kept.trc
focus stdlib/bytes/fields.trame --compose kept.trc stdlib/bytes/pattern.trame --also byte_rfield --also byte_line --also byte_word --keep BytePattern match_bytes > kept.trame
focus stdlib/bytes/fields.trame --compose kept.trc stdlib/bytes/pattern.trame --also byte_rfield --also byte_line --also byte_word --keep BytePattern match_bytes --check kept.trame
```

This produces one `ByteFields` module, entry `byte_field`, with twelve definitions and no imports. The six matching definitions include the scratch-table builder but no `replace_bytes`. The output alone can supply the [existing consumer](../bootstrap/verify/cases/pattern.trame). Add its runner as usual. Keeping a function includes all of its code, **not** any permissions to call it.

* With at least one `--keep`, the result of planning is `trame.bundle-plan/2`. Review the additional top-level `kept` list, here `[[BytePattern match_bytes]]`, in flag order. Without it, plans stay `trame.bundle-plan/1`. Reproduce the same requests when composing, including redundant ones. Removing or reordering explicit provider requests changes the plan even if the output would not change.
* The provider must define the requested name itself. No fallback to a namesake, an import or a client root. Repeating the same request is an error. A kept provider can itself require **earlier** providers. Its plan lists explicit roots first, then any additional roots required by imports. A kept root creates no import on its own. Unused providers, ambiguous bindings and duplicate included definitions are still errors.
* For `--why`, paths start from the primary client root, then the `--also` list, then the `--keep` list. Shortest path wins; this order breaks ties between roots. Use the same ordered lists for budget suggestions. The same exclusions and limits cover the full union. An explicit request cannot override them.

For the work done on real inputs, [compare source ticks](COSTS.md). A source-size limit does not constrain the number of times a function can run.

## Account for the actual executable

After the checked single-source Windows x64 export, use **a separate binary policy** to bound physical inclusion. Keep the product directory complete. Put the approved 64 lowercase hex digits printed by the successful exporter for its **manifest** in place of `PIN`, not the kit pin, not the program hash and not a value derived from an unverified directory. For the invoice example, save `binary.trc`:

```text
!1 (format trame.binary-limits/1 manifest 'PIN' maxBytes 32768 maxSiteBytes 8192 maxOtherBytes 24576 functions [[checked_add 2048] [checked_mul 2048] [div_rem 2048] [ceil_div 2048] [quote 2048] [invoice 2048]])
```

```text
focus program.trame --account product --limits binary.trc > account.trc
focus program.trame --account product --limits binary.trc --check account.trc
```

1. `maxBytes` caps the **entire file** `product/program.exe`. `maxSiteBytes` caps the sum of all [native site intervals](../progress/provisional/self-host/compiler-01/work/TARGET.md#closed-program). `maxOtherBytes` caps everything else, including headers, shared adapters and padding. It is not a measurement of runtime memory.
2. `functions` is the complete, ordered list of pairs `[name maximumSiteBytes]`, **including** helpers and the main function. Each cap is inclusive. No wildcards or defaults. Obtain names from the reviewed bundle, not from an unverified program. Excess in one function is refused even if the whole program is under budget.
3. Review the `trame.binary-account/1` record: program, source, policy and manifest identities, number of sites, per-function source size, half-open native file offsets and exact native sizes. Require `siteBytes + otherBytes = program.bytes`. A smaller source need not save file bytes if padding absorbs the difference. Keep the record independently and compare with `--check`. Rebuilds require their own checked manifest authorization.
4. This mode requires a closed procedure-only program exactly matching both original and linked source. It checks all eleven product members, the source partition, declaration origins, selected closure, ordered site names, code-word tags and contiguous native intervals, starting at offset 0x5000. No extra files or directory entries. Each ordinary member is bounded to 64 MiB (manifest, policies, input and report: 4 MiB). Other layouts and targets require their own accounting rules.

The account is a **budget on an already independently checked export**, not a compiler or instruction verifier. It never executes the product. It cannot authorize a substitute manifest, prove the platform glue or enumerate effects of services outside the binary. Protect the checkout, policy and evidence from concurrent writers; check the executable hash again at the point of use.

### Specify the direct Windows imports

For the ordinary Windows x64 console profile, require an exact loader list in addition to the existing budgets. Use the same `--account` command with this successor policy:

```text
!1 (format trame.binary-limits/2 manifest 'PIN' maxBytes 32768 maxSiteBytes 8192 maxOtherBytes 24576 functions [[checked_add 2048] [checked_mul 2048] [div_rem 2048] [ceil_div 2048] [quote 2048] [invoice 2048]] dll KERNEL32.dll imports [ExitProcess GetStdHandle WriteFile])
```

The `trame.binary-account/2` result adds `dll` and `imports` read from the pinned executable. Names and order must match exactly. The reader checks the [fixed console layout](../progress/provisional/self-host/compiler-01/work/TARGET.md#closed-program), single descriptor, lookup and address tables, terminators and absence of bound or delayed imports. It does not infer a list from source-level calls. An extra, missing or reordered name fails before output. Version 1 remains the original byte-budget policy without an import check.

The three imports are part of this target's adapter **even for pure arithmetic**. If the application forbids one, reject this build. A policy cannot remove that import, switch on a file service, or grant access. Other adapters, multiple DLLs and other targets are deliberately unsupported here. This checks direct static imports, not operating system forwarding, transitive loads or behavior. It relies on independent verification of the full product under the pinned target contract.

### Draft the exact binary limits

After a successful Windows x64 console export, you can get the starting values directly from the product. Use the same reviewed source, complete product directory and externally approved **manifest** PIN as for `--account`:

```text
focus program.trame --suggest-binary product PIN > observed.trc
focus program.trame --suggest-binary product PIN --check observed.trc
```

This emits a canonical `trame.binary-limits/2` **draft**, not a pass against your project's size or dependency policy. The tool applies the full account checks, including the fixed console DLL and three direct imports above. It sets each cap to what was measured, with **no headroom**. No arbitrary import list, guessed product identity, unlinked procedure, extra provider or prior policy is accepted here.

Review every name, import and size before accepting a new baseline. Compare the draft with your previous approved ceilings. Do **not** substitute a freshly generated policy at each build; that would accept growth automatically. To keep the same ceilings for a new build, review the new product and update just the old policy's manifest pin. Then use `--account product --limits binary.trc` with that explicit approved policy. Checking a draft with `--check` only checks exact reproducibility, not approval.

Example: for the [invoice program](../bootstrap/verify/cases/invoice.trame) composed at `dd3d923c` and checked with development kit pin `26a8348bf7ab26fb942b2ed53b033ae7260a1c59833bdccf9a83dc69bab21224`, the six measured site spans were:

| Function | Site bytes |
|---|---:|
| checked_add | 904 |
| checked_mul | 975 |
| div_rem | 848 |
| ceil_div | 1,004 |
| quote | 1,064 |
| invoice | 812 |

The 44 sites used 5,607 bytes, the other regions 23,065 bytes and the complete file 28,672 bytes. Lowering a single function cap can catch growth even when padding hides it at the file level. These are measurements of one build, not fixed properties of a function or its execution time.

## What is and is not selected

* One compact `!s1` procedure library per single-module plan; no wildcard, static data, device, window or pool declarations. Each root must be a distinct local function. The first is the new module entry. A named helper is not automatically a supported public contract.
* [Source index](../tools/context.trame) and independent record parsing must agree on declaration spans. Starting at the roots, visit direct calls and spawns in **every block**, including cold arms, until no names remain. Each declaration enters the work list once. Keep the original module name, source order and exact bytes from `[` to `]` of each retained declaration. Supply a fresh envelope. Reject duplicate sites and missing block targets in selected functions. No inlining, signature rewriting, branch pruning or dynamic discovery.
* In a single-module projection, required procedure imports remain imports. Plan each provider separately; for example `bytes/lex.trame` may need `byte_at` from `bytes/scan.trame`. Bind providers before consumers with exact names and contracts. Never combine conflicting names by guessing a provider. No selection grants device access, storage or OS services.
* This creates source for a **new consumer**, not a proof of equivalence or a way to repair a rejected program. Check original modules independently; compilation, all existing source and proof obligations, permissions, path/branch checks, package verification and replay still apply. The plan is not a target ABI or a guarantee about runtime glue, transitive DLLs, instruction count or binary size. Review those for the actual target separately.
