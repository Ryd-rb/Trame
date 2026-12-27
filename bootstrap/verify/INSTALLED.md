# Trame development tools · Windows x64

Keep this directory private and unchanged. Verify `trame-export.exe`
and obtain the SHA-256 of `install.trc` from the external installation
report, not from the copy you intend to use. Substitute that digest for
PIN. Choose fresh output and evidence paths outside the installation and
input directory. Keep the sources and parent directories quiescent.

## Choosing library code

The development kit includes `bin/focus.exe`, `bin/focus-scan.exe` and the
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

## Checked exports

Run the following from a private workspace, using the full path to
`trame-export.exe`. No PowerShell script or development checkout is needed.

```text
trame-export.exe --source main.trame --target windows-x64 --product program --evidence checks --installation-pin PIN
trame-export.exe --application clock --output-file Clock.exe --evidence clock-checks --installation-pin PIN
trame-export.exe --application scan --device --output-file Scan.exe --evidence scan-checks --installation-pin PIN
```

The first command produces `program/program.exe`. Applications are
standalone. Keep the evidence separately. The exporter checks named inputs,
replays the product and compares the staged bytes before publication.
A failed command does not authorize using any output.

For a multi-module Windows program, use the same command with
`--source modules.trc`. Keep the `trame.sources/1` descriptor and its
original relative paths together. The exporter checks each digest,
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

`bin/tramec-native.exe` is the raw local compiler. Its direct commands
bypass the isolated launcher. Keep `player.trame` and `emit.trame` beside
it. Use `syntax PATH` for a revision 2 grammar check. Only migrate on
explicit request: direct `migrate OLD` stdout byte-for-byte to a new
file and require `verify/recovery-verify.exe migration OLD NEW` to pass.
Use the frozen source checkout and its campaign for audited self-builds.

`verify/recovery-verify.exe` checks original sources and products. The
launcher restricts processes and records loaded modules. Compiler success
alone does not establish correctness. The library is under `stdlib`;
device imports need explicit grants. The separate protected client
`bin/tramec.exe` has no service configured here. It must refuse protected
requests. These development tools confer no release authority.
