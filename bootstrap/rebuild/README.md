# Two compiler generations with a Trame linker

This is a development check of a fixed compiler core. The first generation
runs the installed Trame linker to combine the 14 [pinned sources](inputs.tsv).
The second runs the linker produced by the first on the same bytes. Each
generation must produce **identical linked source, generated Rust and logical
link ticks**. Both run the same UM16 encoder observations. The rebuilt linker
also repeats the batch on its exact fuel budget.

## Reproduction

Run `node tools/verify.mjs --rebuild` from the repository root with the
offline caches populated. `--all` includes the same checks. Both crates have
their own lockfile and target. The tests execute the compiler process and
the checker process, match the exact [batch](evidence/batch.trc) and
[receipt](evidence/check.trc), and run negative controls. The records have
no trailing line ending. Use binary pipes when replaying them manually.

The original packet binds the exact generated Rust, including private
procedures. The default rebuild explicitly selects the historical lowering.
The same verification command also rebuilds **both** generations with the
`borrowed-words` Cargo feature. This uses the current native backend and
requires the two generated sources to be identical to one another. The
additional test computes their length and SHA-256 from the compiled input,
requires a different Rust identity, and compares every other field and the
canonical encoding with the original packet. The current backend must also
reproduce the exact [second batch](evidence/borrowed-words/batch.trc).
The independent checker builds once per profile. Its default build accepts
only the original packet. Its feature build accepts only the second packet
and reproduces a separate [receipt](evidence/borrowed-words/check.trc).
Each rejects the other profile's packet. No submitted data selects a profile.

The chain has three distinct checks.

1. `audit.rs` builds an expected source from the original declarations,
   independently of the linker's table and copy loop. It decodes every input
   with the host UM-S parser, checks the signatures against installed
   contracts, locates each original declaration span and compares it to its
   decoded value. It binds even unused imports, checks the ordered pins and
   requires every definition exactly once. It checks every output byte and
   validates the whole joined module before host lowering.
2. The second build saves the first generation's observations. The final
   program checks the second generation against those bytes, the original
   UM-S interpreter and the ordinary UM16 parser and encoder. Each compact
   row contains the exact public source, status, position or output length,
   ticks and lowercase image hex, or null on rejection. Faults and budget
   limits cannot establish rejection. The batch also binds the ordered input
   manifest, linked source and generated Rust.
3. `check/` has a separate dependency graph containing the independent
   checker and provisional bootstrap audit. It reads a bounded compact record
   from standard input. The saved batch binds the producer observations.
   The checker independently derives the expected UM16 bytes, checks all
   instructions and compares execution on every u16 input for every valid
   program. It checks refusals on the malformed sources. The receipt binds
   the complete batch and the ordered audit reports, each prefixed by its
   little-endian u64 length. A separate digest covers a required negative
   report. Substituting the image for constant 2 into the source for constant
   1 must expose the first wrong byte at instruction zero. A test exercises
   this even without comparing the submitted batch to the saved one.
   A changed packet, extra field, invalid length or refusal status cannot
   earn a receipt. Exit 4 means rejection, 5 unresolved and 6 I/O failure.

## Replay cost

The complete packet takes 1,833 tokens and 3,266 bytes. The paired draft
took 3,384 tokens and 6,612 bytes. It carried hex source, redundant status
and digest rows and a second observation digest. The retained form quotes
the original text exactly, including CRLF, and binds each observation
once. Both measurements use the same Rust identity, 18 sources, results,
positions, clocks and 440 image bytes. The saving is 1,551 tokens (45.8%)
on this packet using tiktoken 0.12.0 with `o200k_base`.

Reproduce with `python tools/context-cost.py VOCABULARY --rebuild` using
the [pinned offline vocabulary](../../benchmarks/tokens/README.md).
The tool reconstructs the discarded draft only for this exact public
fixture and checks both digests. The comparison excludes instructions,
tool traffic, model replies, retries, billing and generation reliability.

## Boundaries

The 14 inputs close over 143 functions, including unused private library
functions. The link yields 210,284 bytes in 410,381,038 logical ticks per
generation. The public batch has 7 images (440 bytes), 11 refusals and
458,752 independent input runs. The identities of the outputs are carried
in the records. The test compares emitted Rust source, with the same
host compiler interface on both generations. It makes no claim of equal
host executable bytes.

Rust still provides the seed, checks the compiler source, lowers UM-S to
checked Rust, supplies typed arithmetic and bounded storage, and drives the
tests and independent checks. Cargo, rustc, the host linker and operating
system provide building, executable loading, storage and process I/O.
The linker only handles closed procedure imports. There is no full systems
release, bootstrap trust proof, live trial, performance or publication
claim here. Exact repeatability can coexist with a wrong compiler.
