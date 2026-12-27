# Trame development tools · Windows x64

Keep this directory private and unchanged. Verify `trame-export.exe`
and obtain the SHA-256 of `install.trc` from the external installation
report, not from the copy you intend to use. Substitute that digest for
PIN. Choose fresh output and evidence paths outside the installation and
input directory. Keep the sources and parent directories quiescent.

## Incremental project builds

Use the **top-level** `tramec.exe` from your project directory. For example:

```text
tramec.exe build main.trame --out first --installation-pin PIN
tramec.exe submit modules.trc --installation-pin PIN
tramec.exe status TICKET --installation-pin PIN
tramec.exe wait TICKET --out second --installation-pin PIN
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
