# A scalar compiler written in Trame

[The compiler](seed.trame) reads a length-framed, validated UM-S module and
emits the complete [systems x64](../sys/INTERFACE.md) code stream. In the
public self-build it reads its own source. Each of three runs uses 62,268
logical ticks and returns all 41,766 bytes. The last compiler also translates
four different programs. These are private development experiments.

Run `node tools/verify.mjs --rivo` at the repository root. This includes the
[installation procedure](../README.md), a fresh chain, an independent replay,
and the controls below. Use an exclusively owned local checkout and private
scratch space. Neither executable code nor tools come from the subject.
The x64 instructions run inside the monitored machine.

## What the result means

The host validates and links the first program. The [driver](../driver/INTERFACE.md)
uses the previous compiler's actual output for each successor. The guest sees
the source frame and an empty output allocation. It has no reference image,
placement list, external calls or system access. It resolves slot references,
calculates branch and fuel displacements, parses decimal literals and emits
the instructions. Host tools still prepare the framing, produce the site map,
validate code, provide the monitor and check individual translations.

[The test](../../../tools/rivo-seed.mjs) pins the input, image, job and empty
dependency list from [fixed reference data](pins.trc) outside the submitted
chain. It binds the checker and runner to the private installation. The
auditor independently repeats all three runs and checks the translations.
It requires `replay.match`, identical images and `partialBootstrap=yes`.
A changed policy digest must fail. The general theorem and host closure are
both unresolved. This result covers the scalar profile only. The full
compiler, operating system, loader, runner and checker remain dependencies.

## Input profile

Only the checked fixtures are used. The [formatter](../../../tools/rivo-align.mjs)
checks the restricted grammar and changes whitespace only. The frontend
validates both byte sequences. The two manifests have separate identities.
The tests compare their complete code and site maps, retaining the distinct
source pins. No change to ordinary UM-S syntax or its checker is required.

* One module A, one function f, signature `[ptr ptr] [] spec`, no imports,
  calls, statics or return values. Input and output use distinct allocations.
  The source manifest and module each have an eight-byte little-endian length.
  The manifest occupies 176 bytes, the first source header 96 bytes. The first
  step begins at frame offset 288. A step occupies 112 bytes. A jump and the
  next block header share 448 bytes. Only the last block returns.
* The first letter of each block label encodes arity 0 through 15 in
  `PABCDEFGHIJKLMNO`. The second is the ordinal in A–Z then a–z. The two
  letters of a local encode its block-local slot, low nibble first in the
  same nibble alphabet. Slots start at 3. Parameters precede definitions.
  A site starts with a shape letter and two base-52 ordinal letters.
  A store appends three underscores and the next free slot without binding it.
  The formatter allows up to 52 blocks, 240 locals per block and 600 sites.
* Forms `a`, `b`, `c` use one local, two locals, or a local and typed
  nonnegative decimal literal. Forms `f`, `g`, `h` denote a conditional,
  jump or return. Edge arguments must be locals. Only the 24 operation
  spellings in the formatter qualify. These cover wrapping unsigned
  arithmetic, division, remainder, bit operations, comparisons, selected
  casts, pointer offsets and integer loads and stores. The source grammar
  and independent check still apply to every edge and unused block.
* The last block needs at least six steps before return. It ends in a
  `store u128` or `store u16`. These conditions keep scratch available
  until its last use. No implied exception exists for other input.
  A program outside the subset, a failed check or an exhausted limit gives
  no successful compilation. The guest alone is not an input validator.

## Reading the program

| Blocks | Purpose |
| --- | --- |
| BA, GB, HC, GD | Count instruction and edge sizes and collect label addresses |
| DE, GF, DG | Move labels into scratch, install the operation table and write the wrapper |
| EH, MI, MJ | Read a site, generate its guard and resolve local operands and operation |
| MK, KL, LM | Emit unary and binary forms |
| MN, LO | Decode groups of 16 decimal digits and insert immediate bits |
| NP, GQ | Stream fields to aligned stores and retain the trailing partial word |
| LR, LS, JT | Select the transfer form and compute the conditional skip |
| GU, KV, LW, LX, NY, GZ | Resolve targets, stage arguments and write relative jumps |
| Ca, Eb, Bc | Finish the return and fuel paths with exact two-byte writes |

For output length L, the fuel stub starts at L − 7. The 336-byte scratch
area starts at L − 343 rounded down to a multiple of 16. The first 208 bytes
hold 52 little-endian block offsets. The remaining 128 bytes hold 32
four-byte operation descriptors. A wrapping multiply of the 16-byte operation
field gives a distinct high-five-bit index for each accepted spelling.
The constants implement the ABI, arithmetic masks and instruction templates.
None identifies this compiler's final branches or program length.

A unary step costs 64 code bytes, a binary step 92 and an immediate 98.
A jump costs 36 plus 28 per argument and a conditional 102 plus 28 per
argument across both arms. The final block therefore leaves at least
5 × 64 + 92 + 39 = 451 bytes when it starts. The label table is no longer
needed by then. Prior blocks contribute at least 36 bytes each, so moving
the initial four-byte offsets into scratch does not overlap them. Before the
penultimate step the remaining suffix is at least 195 bytes. Even allowing
for the partial stores, the descriptor table is still available. The final
store uses slot 29 or 31, near the end. The streamer then overwrites all
scratch, with no gaps or bytes beyond the published prefix. The tested
limits stay at 62,480 fuel, 130,000 output bytes and 250,000 compact values.

## Controls

[The receipt](evidence/chain.trc) records the source and artifact hashes,
logical costs and observed results. Each subject uses the actual third
compiler and the same two-buffer protocol. Each emitted byte sequence must
match a separately compiled host control. The monitor executes the guest's
output with the checked site map. The independent checker validates both
the compilation run and each subsequent invocation.

| Program | Generated bytes | Compiler ticks | Invocations |
| --- | ---: | ---: | ---: |
| [Arithmetic](controls/arithmetic.trame) | 1,522 | 2,446 | 8 |
| [Backward loop](controls/loop.trame) | 1,996 | 3,299 | 9 |
| [Division and rollback](controls/division.trame) | 944 | 1,515 | 9 |
| [Fifteen argument transfer](controls/edges.trame) | 2,156 | 3,444 | 7 |

The 18 successful results match direct integer formulas. The other 15
preserve the original buffers on division, grant or fuel faults. A self-run
one tick short also rolls back. The checker rejects an altered job and a
one-bit change to an immediate on an untaken edge after the digest is
recomputed. Fourteen invalid or unsupported source variants fail before
execution.

Sixteen additional translations and calls exercise the scratch boundary.
Each uses exactly six steps and a unary penultimate lookup of the first
descriptor. The minimum output is 468 bytes. The last step begins at
every odd offset modulo 16, once with a local u128 store and once with
an immediate u16 store. Each call has exactly seven ticks of fuel.
The receipt binds the full set of observations by digest.

The [token measurements](../../../benchmarks/tokens/README.md#scalar-compiler)
cover developer inputs only. No timing, physical energy or release claim
follows from the logical costs.
