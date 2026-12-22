# RIVO native development driver

This is a local implementation of the missing ninth port. The returned
archive contained a blocker report. No returned compiler driver or
independent release approval is implied. The protected `tramec` client
and its service configuration remain separate.

## Install and exercise

From the checkout root on Windows x64, with the locked Rust dependencies
already cached, choose an unused directory below a private, quiescent
parent that only the trusted launcher can write. Keep the executable
tree and its ancestors protected throughout use. The full command builds
each peer separately and copies its binary to an ordinary single-link
file. It also checks all three target profiles, a linked systems compiler,
a standalone function, stopped jobs, failure cases and regeneration.

```powershell
node tools/rivo.mjs --private --test private/rivo-demo
$env:RIVO_DRIVER_INSTALL = (Resolve-Path private/rivo-demo/tools/policy.trc).Path
$driver = (Resolve-Path private/rivo-demo/tools/tramec-native.exe).Path
& $driver build examples/split.trame --target rv64i/1 --out private/rivo-demo/split
& $driver check private/rivo-demo/split
& $driver replay private/rivo-demo/split --out private/rivo-demo/replayed
& $driver fragments --out private/rivo-demo/emitter
```

Use a new name for each installation. The parent must exist. Without
`--private`, the policy is unsealed and the driver makes no isolation
declaration to the systems checker. Do not select private mode on a
shared or writable input tree. Read-only file attributes alone cannot
establish isolation. These are local development runs under a trusted
single writer. They confer no authority for a protected live trial.

The launcher hashes the canonical compact policy and supplies that exact
digest at build time as `RIVO_DRIVER_INSTALL_SHA256`. It rechecks all
installed files and retains `deployment.trc`. Both `rivo-driver` and
`tramec-native` use the same command implementation. Runtime
`RIVO_DRIVER_INSTALL` locates the pinned file. Arbitrary host paths in
candidate data cannot select a service. A deployment is location-specific.
Library users of `Host::open` must obtain the pin independently. All paths
are separate OS arguments. Child environments are cleared except for
explicit peer capabilities. The driver invokes no shell and never maps
produced bytes as executable host code.

## Products

* `build SOURCE --target PROFILE --out NEW [--plan PLAN]` accepts
  `!u1` for `rv64i/1`, `x86-64/1` and `aarch64/1`. The two executions of
  the installed Trame encoder must agree on diagnostics, output bytes
  and ticks. The decoded UM16 and source programs must agree too. The
  default `rivo.m2/1` plan places code at 0x10000 with no pins. An explicit
  plan must match the profile and is preserved byte for byte.
* A bounded search starts from the original unit. Every admitted rewrite
  must have passed the installed checker. Each cost is recomputed for the
  post program across all 65,536 inputs. [The Trame decision](policy.trame)
  replaces the current choice only when neither its machine byte length
  nor the sum of its modeled post-program ticks grows and at least one
  shrinks. It keeps the earlier choice on ties. The winner is emitted and
  checked again with the original code, plan, exact UM16 and maps. No
  claim about physical speed or a global optimum follows from this rule.
* `build SOURCE --target rivo.sys-x64/1 --out NEW [--job JOB]` accepts a
  closed [frontend bundle](../front/INTERFACE.md) or one self-contained
  `!s1` module. Exact source, linked signatures, validated snapshot,
  compiler image and decoded layout are preserved. With a job the separate
  [checker](../scheck/INTERFACE.md) compares one concrete observation.
  A matching fault is still a fault. See the saved status, completed
  ticks, event sequence and buffers in `result.trc`. Without a job the
  invocation field is null and no dynamic correspondence is claimed.
* `check PRODUCT [--expect HASH]` and
  `replay PRODUCT --out NEW [--expect HASH]` rederive every file from
  scratch under the same pins and compare the entire directory. Replay
  retains the matching new product. Supply the original manifest SHA-256
  from an independent record when identity matters. A consistent
  replacement of an entire product is otherwise a different valid input.

A successful command writes one compact `!1` status and returns 0. Its
detail is the SHA-256 of the new manifest or fragment evidence. Rejection,
unresolved and I/O use 4, 5 and 6. Human stops cannot turn into success.
Products use `rivo.product/1` with the profile, installation hash, exact
asset list and claim. The limit is 4 MiB per file, 1,024 entries, five
nested directories and 64 MiB total. Compilers, encoders and checkers
impose additional bounds. Never use a receipt to bypass fresh checking.
A failed private stage may remain for diagnosis. Publication uses a fresh
sibling with a no-replace rename. Only an exact, successful temporary
replay is removed file by file.

## Bootstrap scope

`fragments --out NEW` emits the real instruction-template evaluator,
then compiles it again from each preceding generation's actual bytes.
It requires identical code, source frame and full site manifests at
gen0, gen1, gen2 and confirmation. It writes `rivo.fragments/1`.
Binding, lowering, relocation, the monitor and host services remain in
Rust. This is a fixed point of instruction emission.

`bootstrap S --job JOB --out NEW` is the stricter whole-compiler port.
Each run must consume the exact frozen source and produce the entire
successor compiler in buffer 1. Prefix the raw manifest and every raw
module in dependency order with its own little-endian u64 byte length.
Buffer 0 is exactly that read-only initialized frame. Buffer 1 starts
empty with its entire capacity writable. Only an empty host directory
and empty explicit dependency list are supported. The job and all grants
are identical across generations. Each successful successor is read from
the observed initialized prefix, compared with the deterministic profile
and executed in the bounded monitor. The three observations must agree.
The final `rivo.chain/1` binds source and all three tuples of compiler
manifest, job, result and dependency hashes. An ordinary echo program
does not qualify. A partial emitter cannot be submitted as this chain.

## Development evidence

The [process receipt](evidence/driver.trc) covers 32 commands. The
linked scanner and encoder produced the original 40 split bytes in 3,463
ticks. All three profiles checked split, fresh reconstruction and a second
arithmetic program. Matching whole-instruction pins passed on each
architecture. The test refused an altered bit at the same boundaries,
a forged result even after rebinding its claims, a stale generation,
an omitted service, a collision and an invalid instruction after a return.
Library tests also interrupt a staged write and check the original files
and unexpected contents survive. The fixed point is deliberately tested
separately from rejection of a noncompiler. Full native self-compilation,
a blind review, physical measurements and protected admission remain open.
