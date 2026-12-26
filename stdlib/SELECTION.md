# Selecting library code

There is no automatic standard-library import. A module descriptor names **whole** sources, not a linker request to prune uncited functions. To include a complete module, put its path and SHA-256 before the caller in `trame.sources/1`. For a smaller source use `bin/focus.exe` in the [checked development kit](../bootstrap/verify/INSTALLED.md), or the [checkout build](../benchmarks/tokens/README.md). The installed kit includes its pinned scanner beside the tool, **not** in programs built from the library. Ordinary `--local` and `--block` views are **not** modules.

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
3. [Build and independently replay](../bootstrap/verify/INSTALLED.md) the **new** descriptor. The freight result is 77. Inspect `linked.trame`: four library functions and `quote`, with no `isqrt`, unrelated numeric code or implicit provider. The [campaign](../bootstrap/verify/views.trame) also builds the full-module client separately.

```text
!1 (format trame.sources/1 modules [[price.trame 'OUTPUT_SHA256'] [freight.trame 'CALLER_SHA256']])
```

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

## What is and is not selected

* One compact `!s1` procedure library per plan; no wildcard, static data, device, window or pool declarations. Each root must be a distinct local function. The first is the new module entry. A named helper is not automatically a supported public contract.
* [Source index](../tools/context.trame) and independent record parsing must agree on declaration spans. Starting at the roots, visit direct calls and spawns in **every block**, including cold arms, until no names remain. Each declaration enters the work list once. Keep the original module name, source order and exact bytes from `[` to `]` of each retained declaration. Supply a fresh envelope. Reject duplicate sites and missing block targets in selected functions. No inlining, signature rewriting, branch pruning or dynamic discovery.
* Required procedure imports remain imports. Plan each provider separately; for example `bytes/lex.trame` may need `byte_at` from `bytes/scan.trame`. Bind providers before consumers with exact names and contracts. Never combine conflicting names by guessing a provider. No selection grants device access, storage or OS services.
* This creates source for a **new consumer**, not a proof of equivalence or a way to repair a rejected program. Check original modules independently; compilation, all existing source and proof obligations, permissions, path/branch checks, package verification and replay still apply. The plan is not a target ABI or a guarantee about runtime glue, transitive DLLs, instruction count or binary size. Review those for the actual target separately.
