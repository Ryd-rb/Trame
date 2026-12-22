# Two compiler generations in Trame

Run `node tools/verify.mjs --portable` from the repository root with the
locked dependencies cached. The hook checks both profiles, formatting,
lint and a full release-mode execution against the exact
[compact receipt](evidence/rebuild.trc). For the separate UM16 checker and
the two earlier builds with host lowering, also pass `--rebuild`.

## What runs

The [linker and emitter](../../progress/provisional/self-host/encoder-01/work/INTERFACE.md)
are Trame procedures. Start with the [14 pinned modules](../rebuild/inputs.tsv)
and the [pinned emitter](input.rs). The build uses a native seed to link all
15 sources and emit the initial executable words. It separately constructs
the expected joined source, checks every procedure signature, validates
both representations and verifies every word against each typed module.
[The verifier](verify.rs) resolves its own function, block and local indices
and consumes each operand, both edges of each branch, every never-called
function and all trailing bytes. It also produces the names and word
positions used for observations. The checks share the host parser and type
checker. They are separate from the Trame indexing and emission logic.

The resulting executable reads no files and starts no subprocesses. In
each of two generations the running Trame program first links the original
242,332 source bytes under the exact 15 lengths. It then compiles those
freshly linked bytes, including its **own linker and emitter**. It compares
the complete source and executable against the installed versions and
decodes the bytes just produced for the next run. The two generations
invoke neither the native lowerer nor the Rust compiler. Admission is
closed to any byte change. `TCODE01` is a private compiler representation
with no UM16 or public target identity.

| Product per generation | Bytes | Logical ticks |
| --- | ---: | ---: |
| Linked source | 234,959 | 461,838,455 |
| 35,068 little-endian words | 280,544 | 259,764,835 |

All three programs run the [same public batch](../rebuild/evidence/batch.trc).
Each of the 18 cases must agree on status, byte count or position, ticks,
and every published UM16 byte. The seven successful cases also require
the exact set of initialized output bytes. The receipt binds the batch
once for all generations. It covers the separate length table, raw inputs,
linked source, executable, site table and both clocks.

## Runtime boundaries

The host decodes the fixed representation and supplies typed arithmetic,
disjoint borrowed memory, packed readiness marks and bounded caller-owned
frames, registers and transfer storage. It collects all branch arguments
before parallel assignment. Site events and logical ticks are committed
only on completion. A failed operation stops with the previous count.
On a fault or diagnostic, discard every destination, including partial
writes. Only a successful result exposes the specified initialized prefix.
Unit and differential tests exercise both branches, altered words and
literals, ordered events, exact and short budgets, wrong grants, exhausted
storage, tiny outputs and reuse.

The checked subset covers the closed, single-task compiler, with booleans,
pointers, integer widths through 128 bits, calls, block transfers and
bounded loads and stores. It does not install arbitrary modules, static
objects, allocation, device services or concurrent programs. Rust still
supplies the initial seed, verification, observation names, host runtime
and checks. Reproduction alone cannot establish compiler correctness,
an independent bootstrap trust proof, a live trial or a release.
