# Two compiler generations in Trame

Run `node tools/verify.mjs --portable` from the repository root with the
locked dependencies cached. The hook checks both profiles, formatting,
lint and a full release-mode execution against the exact
[original receipt](evidence/rebuild.trc) and [mapped receipt](evidence/sites.trc).
For the separate UM16 checker and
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

## Guest-produced source locations

The same hook then runs the [16-input build](examples/sites.rs). It also
compiles [the source map generator](../../progress/provisional/self-host/encoder-01/work/sites.trame)
in Trame. The installed native emitter handles the additional module as
data. It never needs a native lowering of that generator.

Each generation starts from the same 250,850 source bytes and 16 explicit
lengths. It links them, emits private words and writes the observation
table from the freshly linked source. The build checker independently
associates the declaration, block and site names with each word position
while consuming the entire program. Admission compares **both products**
byte for byte. The decoder borrows its strings from the preceding
generation's actual table. This covers the 166 functions, 965 blocks and
3,213 instruction locations even where execution never visits a site.

| Product per generation | Bytes | Logical ticks |
| --- | ---: | ---: |
| Linked source | 242,900 | 474,370,146 |
| 36,315 little-endian words | 290,520 | 269,177,273 |
| Observation table | 48,243 | 271,094,462 |

The seed and both subsequent generations each run the 18-case corpus.
The last also builds the 15-input compiler and the separate optimizer
from their source parts, including their tables. The previous compiler
runs the corpus again and checks the expected UM16 bytes for a power of
two reduction. The controls keep their original code, names and clocks.

The [receipt](evidence/sites.trc) retains one tuple per target in the
order source parts, lengths, linked source, executable, observation table
(all five identified by SHA-256), then the link, code and table clocks.
The controls are the previous compiler followed by the optimizer. The
verification hook reruns the executable and checks the complete compact
record. The tests independently construct that record and check short
outputs, short budgets, wrong names, stale tables and changed words.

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
supplies the initial seed, its location table, host runtime and independent
checks. The 16-input compiler regenerates its own locations. Reproduction alone cannot establish compiler correctness,
an independent bootstrap trust proof, a live trial or a release.

## Trame strength reduction

The [optimizer source](../../progress/provisional/self-host/encoder-01/work/powers.trame)
is a separate Trame program. The installed compiler links three modules
and emits the pass again when the example runs. The pass must reproduce
the checked 22,576 source bytes, 25,520 code bytes and the two logical
clocks (41,138,211 and 22,053,430). The initial build checks its code
against the independently assembled typed declarations and every imported
procedure. The example uses the host VM for decoding its proposed UM16
bytes and the wire library for spelling `!u1`. Recompiling that text with
the original Trame compiler must reproduce the proposed bytes exactly.

The pass first runs the unmodified Trame encoder on the original input.
Only after successful structural and edge checks does it gather all
direct targets and walk the instructions. One byte per register in a
u128 tracks unknown, a power of two, or zero. At entry only r0 is unknown.
Kill all facts at direct destinations and after a jump or return. Preserve
them across conditional fallthrough unless it is also a destination. Read
both operands before overwriting any destination. Constants, moves and
known products establish new facts. Other writes kill the affected fact.

A known zero factor gives a zero constant. One gives a move. Otherwise
a power-of-two factor gives a shift by its exponent. Multiplication and
left shift both retain the low 16 bits. Known product exponents add,
with sums of 16 or more producing zero. Leave all uncertain multiplies
unchanged. No instruction is deleted, so logical ticks and locations
remain available to the checker. A proposal alone carries no proof credit.

Run `node tools/verify.mjs --portable --rv64` to check the pass, fixed
candidates, independent model, selector and refinement components. The
example reads one original `!u1` from standard input. It writes one
candidate on success. Exit 4 reports source rejection, 5 unresolved
(including exhausted resources), 6 I/O failure and 2 incorrect usage.
`--identity` checks the rebuilt pass and writes its compact tool binding.

For the full cross-process replay choose a **new** private evidence
directory. After the component checks, run from the repository root.

```powershell
node tools/power-check.mjs .trame-build/compiler-portable/release/examples/powers.exe .trame-build/select-02/release/trame-rv64i.exe .trame-build/cuts-02/release/trame-refinement.exe NEW_DIRECTORY
```

The [record](evidence/powers.trc) binds both source versions, requests,
machine code, complete responses and two negative controls. The new
directory retains exact raw files and local executable identities.
Each of the six requests checks 65,536 inputs across source, preopt,
postopt, target and binary. The original source stays bound to the plan.
The postopt relation uses the [full-state check](../../progress/provisional/refinement/cuts-02/work/INTERFACE.md)
for rewrites. The native checker independently decodes the final bytes.

| Public case | Original bytes | New bytes | Original RV64I steps | New RV64I steps | UM16 ticks each |
| --- | ---: | ---: | ---: | ---: | ---: |
| double | 540 | 144 | 8,847,360 | 2,359,296 | 196,608 |
| scale | 760 | 364 | 4,112,384 | 3,301,376 | 286,720 |
| join | 1,160 | 764 | 18,423,808 | 11,935,744 | 466,944 |
| Total | 2,460 | 1,272 | 31,383,552 | 17,596,416 | 950,272 |

Step totals sum the checked paths over all inputs. These are modeled
instruction counts. They do not measure silicon, latency, memory or energy.
In `join`, the first multiplication changes and the second must stay.
Forcing that second shift first fails at 8,192. An invalid jump after a
return is rejected at PC 1. The public objective, history and review
placeholders cannot authorize a program or qualify a trial.
