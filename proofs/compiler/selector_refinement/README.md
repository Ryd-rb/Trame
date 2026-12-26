# Selector translation refinement obligations (P19)

Independent first slice for the complete, separately selected `compiler.trc`
closure. These sources do not contain a function-name allowlist, producer
implementation, expected compiler verdict, proof derivation or release decision.
No build, control run or compiler inventory has been executed by this author.

## Build and run

Use the existing host build procedure. In an isolated build source copy only,
place this directory's `tools.trc` at `bootstrap/host/tools.trc`; preserve the
original shared manifest. Its paths are deliberately single-quoted, as required
by the host manifest reader, rather than ordinary-record canonicalized.
The shared dependency groups follow the current public host manifest. P205-02
synchronizes `recovery source` to its exact 52 ordered paths: the obsolete
`bootstrap/recovery/trame/replay.trame` now belongs to `verification_commands`,
which these selector programs do not select. No host authority or block group is
added. The complete actually selected manifest/source basis is still captured;
regenerate program-packet pins and packages after this selection change.
Build these programs using the independently bound host tool:

```text
start.exe build selector_refinement scratch/selector_refinement.exe INPUT_PIN_SELECTOR
start.exe check selector_refinement scratch/selector_refinement.exe INPUT_PIN_SELECTOR
start.exe build selector_refinement_cases scratch/selector_refinement_cases.exe INPUT_PIN_CASES
start.exe check selector_refinement_cases scratch/selector_refinement_cases.exe INPUT_PIN_CASES
start.exe pack selector_refinement_library scratch/selector_refinement-library.bin INPUT_PIN_LIBRARY
```

Replace each `INPUT_PIN_*` placeholder with its independently reviewed lowercase
SHA-256 of that exact program's input packet, not its executable hash. Pins are
program-specific: source order and packet profile are hashed. Both executables
select profile 0 (`command`); `selector_refinement_library` selects profile 2
(`library`) at packet byte offset 8, with no separate command-line profile flag.
The library packet therefore needs its own profile-2 input pin; neither command
pin can substitute. `start check` reconstructs an executable, so do not pass the
packed library `.bin` to it. Independently validate the retained packet bytes
and its library profile using the normal packet-validation procedure.

Run from the original source root, with this complete directory present:

```text
scratch/selector_refinement_cases.exe
scratch/selector_refinement.exe reconstruct compiler.trc scratch/p19-reconstructed
scratch/selector_refinement.exe check-reconstruct compiler.trc scratch/p19-reconstructed
scratch/selector_refinement.exe emit compiler.trc inputs/words.bin scratch/p19-subject
scratch/selector_refinement.exe check compiler.trc inputs/words.bin scratch/p19-subject
```

The words input is the complete, independently selected little-endian TCODE01
artifact, not a package, trace, supplied result, or selected function fragment.
`reconstruct` needs no emitter artifact. Its producer-match gate remains **open**.
`emit` requires exact agreement of the separately selected complete word bytes
with checker reconstruction. This does not attest their external provenance.
A different but equivalent lowering is unsupported, not silently normalized.
Both output commands require a new directory and read back every emitted byte;
the check commands regenerate from current original inputs, compare every file,
and reject missing, surplus, linked or differently named members. Do not retry
an interrupted write in the same directory. Partial directories are not results.

## Reusable library

Use the `selector_refinement_lib` source group in another local manifest, without
`main.trame` or the controls. The `selector_refinement_library` packet contains
that group and its dependencies; this is a Trame library, not a promised C ABI.

```text
frozen = r_read_frozen(context, manifest_path)
basis = sr_tool_basis(context)
bundle = sr_generate(context, frozen, complete_words, separately_selected, basis)
sr_store(bundle, new_directory)
sr_check(bundle, existing_directory)
```

These are interface descriptions; calls use ordinary `!s2` syntax. `frozen` must
be the unchanged four-slot result of `r_read_frozen`: exact concatenated source
bytes, positive little-endian u64 part lengths, exact original manifest bytes,
and `r_source_decode`'s typed program. It is not a producer-supplied parse tree.
Keep its objects and the basis/word bytes live while using the returned bundle.
`bundle` holds context, a bounded vector of `[filename, bytes]` reference pairs,
and retained-byte accounting. It borrows frozen inputs and owns generated data.
Lower-level helpers are not acceptance entry points: in particular,
`sr_function_goals` alone does not enforce the whole-subject binding gate.

No new shared reader is needed for P17: the existing immutable `r_read_frozen`
result is sufficient for both tools. Neither author needs the other's internals.

## Scope and independence

Every source module is read and SHA-256 checked against the selected manifest.
The existing independent typed `!s1` reader checks every function and every
block, not just the entry or its call closure. `r_source_words` reconstructs the
complete exact word stream, including unsupported/cold code. Whole-byte
agreement is mandatory before any per-function obligations are generated.

A function is eligible exactly when it has one block, 0--64 EQ/SELECT/LT/LE
steps, at most 128 total block registers, at least one ordered return value,
and only Bool or fixed-width integer inputs/results/operands. Every step has
one result and the terminator is RETURN. Signed and unsigned 8/16/32/64/128-bit
integers and Bool EQ/SELECT are included. Pointer equality, calls, arithmetic,
memory/effects, extra blocks (even cold ones), branches and void returns are
explicitly outside this slice. No function or site is dropped from inventory.
Uncalled single-block functions are eligible just like called ones.

Source expressions come from the original operation spelling and independently
typed source operand descriptors. A separate bounded word reader consumes actual
TCODE01 words: function/block identities, ordered signatures, exact opcode and
qualifier, result list, sequential destination register, all operands, list
terminators, ordered RETURN operands and the next function/end marker. It has its
own numeric opcode dispatch and typed register table. Registers are read only
after definition. All three SELECT operands are read and typed eagerly; both
value arms are total scalar terms. Bool conditions are mandatory. The target
reader does not call `r_emit_value`, `r_emit_types`, `r_emit_values`,
`r_source_words`, or the source expression dispatcher.

The reconstruction's source-derived site offsets delimit candidate functions;
its exact whole-image match binds all other bytes. This is not a general-purpose
independent decoder for arbitrary alternate encodings of unsupported functions.
Scalar sort/bit-literal formatting and kernel constructors are shared normative
facilities, not a shared source/target expression generator. Original source
literal spellings remain in retained bytes; proof literals retain all bit
identities, including signed extension and both halves of 128-bit values.

## Ordered goals

Each eligible function ordinal N has `fN.goals.trc` and `fN.problem.trc`.
No name inference is used. Goals occur as `fN.step0`, `fN.step1`, ..., then
`fN.ret0`, `fN.ret1`, ... in exact source order. Every step gets a goal even if
its result is unused, and every ordered return value gets a goal.

```text
[id [D H [eq SOURCE_EXPR WORD_EXPR]]]
```

D lists separate interleaved source and target registers, including future
results: `[S0 T0 S1 T1 ...]`, each of sort `Bool` or `[Word width]`. For R total
registers, register r on side s is `[v (2*R-1-(2*r+s))]`, with source side 0 and
word side 1. H starts with equality of each input pair in signature order.
After each step's goal, append **two separate** defining equations, first
`Sdst = SOURCE_EXPR`, then `Tdst = WORD_EXPR`. The current result is not assumed
in its own goal; no result equalities are injected as premises. RETURN goals
use the complete earlier definition prefix. Forward or cyclic definitions
cannot be constructed. Future variables remain unconstrained until defined.

EQ is typed `eq`, SELECT is typed `ite`, and LT/LE use `lt`/`le` after `uint` or
`sint` interpretation of each exact-width word. There is no expression-tree
inlining or sampled evaluation. The existing kernel sequent type checker
validates every generated D/H/conclusion before serialization. No inference
nodes, roots, derivation or evidence of goal discharge are generated.

The hypotheses describe full ordered straight-line executions rather than
assumed compiler correctness. All admitted operations are total, eager, pure
and single-result; the matched sequence and RETURN have fixed finite length.
The tool only produces the local refinement obligations. A complete compiler
claim must additionally close kernel derivations, producer match where open,
generator image/source correspondence, other operation/flow/effect classes,
coverage and the separate definedness obligations. `scope.trc` always says
`complete -`. No functional UM16 opcode contract is claimed.

## Package and exact roles

Common files, retained once per run:

| File | Problem role | Bytes |
| --- | --- | --- |
| `manifest.trc` | `compiler-manifest` | Unchanged selected source manifest |
| `sources.bin` | `source-bytes` | Original module bytes concatenated in manifest order |
| `lengths.bin` | `source-lengths` | Original partition lengths as little-endian u64s |
| `words.bin` | `word-subject` | Selected or explicitly reconstructed complete word image |
| `tool-manifest.trc` | `tool-manifest` | Exact local host build manifest |
| `tool-sources.bin` | `tool-bytes` | Exact selected generator/checker/host dependency sources |
| `tool-inventory.trc` | `tool-inventory` | Ordered source paths, authority, offsets, lengths, SHA-256 |
| `scope.trc` | `scope` | Scope limits, mode and explicit remaining gates |
| `inventory.trc` | `inventory` | All functions, blocks, sites, and eligible shard ordinals |
| `fN.goals.trc` | `goals` | Ordered goals for source function ordinal N |

Each `fN.problem.trc` is an ordered list of Artifact references in the table's
order. `goals` is the exact final role. Artifact names are lowercase role IDs,
never paths or function names. All ten role IDs use lowercase letters and
internal hyphens only, are at most 17 bytes, and satisfy the 96-byte identifier
bound. The problem does not reference itself, a verdict,
or a derivation. Every shard binds the **entire** source, subject, tool input
closure and missing-site inventory, not merely its selected function.
Canonical generated records use LF-free compact serialization, shortest legal
atoms, sorted map keys, and no final LF. Original input bytes are not normalized.
Tool source capture freezes the code on disk; correspondence to the executable
used remains an external gate, never inferred from successful execution.

`tool-inventory.trc` fields are `files`, `format`, `program`. Each file row is:

```text
[relative_path authority byte_offset byte_length sha256]
```

The command's selected dependency groups determine order. This does not read
other proof components or compiler producer code. Paths identify dependencies;
they do not grant any configuration or publication authority.

`inventory.trc` fields are `format`, `functions`, `shards`. Function rows are:

```text
[ordinal part begin end name contract input_type_codes output_type_codes reason blocks]
```

Block rows are `[global_ordinal name input_type_codes register_count sites]`.
Site rows, including terminators and cold code, are:

```text
[name begin end word_index opcode qualifier result_count operand_count edge_count]
```

Offsets are into the original part, with exclusive ends; word indices address
little-endian u64 words. Type codes are the unchanged independent source-reader
codes: Bool 1, ptr 2, unsigned 3--7, signed 8--12. Complete raw bytes retain all
names, signatures, literal spellings, effect qualifiers, operands and edges.
Every site's eligibility is its containing function's reason. Missing reasons
have deterministic precedence: extra blocks, step bound, register bound, void
return, non-scalar signature/operand/result, non-return terminator, unsupported
operation, result arity. `shards` lists all and only eligible function ordinals.
These reasons identify unproved scope; they do not justify deletion or vacuity.

## Bounds and validation handoff

Inherited source and word bounds are 4 MiB each; typed source tuples retain their
existing 256-item limits. Each goal shard and each generated compact index is at
most 4 MiB. There are at most 512 eligible shards, at most 32 MiB of retained goal
bytes, at most 16 MiB of captured tool sources, and at most 64 MiB retained package
bytes. Each function is capped at 64 steps and 128 registers. Exhaustion stops
before output-directory creation; nothing is truncated or credited. The input
inventory is complete or no package is produced. I/O failures may leave an
explicitly unusable partial fresh directory. No output cleanup is attempted.

The standalone controls contain only public synthetic subjects. They cover:
all eleven scalar Bool/integer signatures, separate source/word variable
bindings, eager SELECT condition typing, actual SELECT arm order, actual return
registers, signed128 comparisons, exact unsigned128 and negative signed literal
bits, uncalled/cold inventories, pointer and arithmetic exclusions, stale source
spelling/partition binding, reconstructed-vs-selected scope, whole-image entry,
opcode, cold literal and suffix changes, forward registers, qualifier rejection,
and noncanonical signed literal extension. They type-check goals but prove none.
These controls are **unrun**. The all-compiler eligible count is also unmeasured.

After freezing and building both programs, run controls and the two reconstruction
commands above, then repeat with separately retained emitter word bytes if
available. Verify selected mode, complete inventory, ordered final `goals` role,
exact readback/replay and all open gates. Independently validate the library
packet and final executable identities using the owner's normal build protocol.
Do not treat a successful control run, emitted problem or reconstruction-only
package as a compiler proof. Keep generated packages and build outputs outside
this source directory and outside Git.
