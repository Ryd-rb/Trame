# Native development tools

Run `node tools/verify.mjs --baseline --rivo` at the repository root on
Windows x64. With the locked dependencies already cached, this tests the
ten components offline in debug and release, checks formatting and strict
Clippy, then installs single-link copies in a fresh private directory and
runs the [driver](driver/INTERFACE.md) and [audit](audit/INTERFACE.md)
controls. Keep the directory exclusive throughout the run. The executable
paths and exact digests stay in the local deployment record.

## Two inputs

| Input | Stages | What is checked |
| --- | --- | --- |
| Compact UM16 | [Front end](front/INTERFACE.md), [RV64I](rv/INTERFACE.md), [x86-64](x64/INTERFACE.md) or [AArch64](arm/INTERFACE.md), [search](opt/INTERFACE.md), [verifier](verify/INTERFACE.md) | The original must pass. Check each proposed replacement, including byte pins, across the full 16-bit domain. Keep the original unless the selected replacement improves at least one cost without regressing the other. |
| A closed scalar systems program | [Front end](front/INTERFACE.md), [systems compiler](sys/INTERFACE.md), [systems checker](scheck/INTERFACE.md), [audit](audit/INTERFACE.md) | Reconstruct the translation and one concrete job's effects, faults, trace and fuel. Run guest instructions in a bounded interpreter. No guest gets native execution privileges. |

The [driver receipt](driver/evidence/driver.trc) covers 32 checks. The
scanner and encoder emitted the exact 40-byte `split` image. The
[audit receipt](driver/evidence/audit.trc) covers eight independent UM16
controls, including an altered program, a false refusal and missing or
incorrect checker pins. For the systems test the real observer replays
a program that writes one word. The independent checker accepts the
right source and rejects a different immediate after every digest has
been updated. A synthetic claim with identical later generations must
fail at that first translation twice. Those generations are invalid test
inputs. No positive chain verdict follows from this control.

On `examples/split.trame` the proposed and original costs are reproducible.

| Target | Code bytes before → selected | Modeled post-optimization steps before → selected |
| --- | ---: | ---: |
| RV64I | 376 → 328 | 329,729 → 327,680 |
| x86-64 | 39 → 39 | 329,729 → 327,680 |
| AArch64 | 40 → 40 | 329,729 → 327,680 |

The steps are model counts. The [separate collection timings](../../benchmarks/collections/results/7945hx/checked.md#trame-versus-rust)
compare another workload with handwritten Rust.

## Boundaries

RIVO returns 1–6, 8 and 10 supplied code. Returns 7 and 9 reported
blockers. The systems compiler and native driver were implemented here
against the public interfaces. The [restricted scalar compiler](seed/INTERFACE.md)
now reads its own source frame and emits its entire x64 code stream.
All three generations pass independent replay. The final compiler also
translates four unrelated programs. The earlier instruction-template
experiment remains separate. The host still supplies the first compiler,
framing, validation, site maps, execution services and checking. Full
language support, a general translation proof and host closure remain open.

This work is provisional. It changes no protected client, versioned
language rule, accepted task, live trial or release status. A successful
private run assumes the launcher owns its installation and can exclude
concurrent writers. Only a protected deployment can establish the
stronger host and independence requirements.
