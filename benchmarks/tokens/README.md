# Sending less source for a local edit

The development command `focus` takes one complete public UM-S module. It runs the Trame declaration index and checks the full structural grammar with the Rust bootstrap. It emits one compact `!1` record with format `trame.context/1`. Every view includes the module name, entry, number of omitted declarations and the length and SHA-256 of the **original bytes**. A receiver with the original module can rederive and compare the complete view.

- Supply declaration names to include their contents. Other functions and statics keep their interfaces with `~` for the omitted body or initializer. Names use decoded spelling. Order follows the source.
- Add `--local` for a narrowly scoped edit. This also omits unrelated functions. The entry and direct call and spawn signatures remain, along with imports and static descriptors. Ask for additional bodies whenever the edit depends on them.
- Omit names for an outline. Add `--check FILE` to any of these commands to rederive the view and compare exact bytes without printing a new record. Duplicate or missing selections, truncated reads, inconsistent indexes and budget exhaustion fail.

Selected bodies preserve the compact **values**. Whitespace, quoting and field order can differ. Use the view for navigation only. It carries no execution or approval authority. Run all type, effect, ownership, proof and release checks on the full, exact subjects. Only share data the recipient already has permission to see. Never send a trial key or score to a builder.

## Reproduce

From the repository root with PowerShell 7.4 or newer, which supports byte-preserving native redirection, run the following. Choose a new private output path for the view.

```powershell
cargo build --manifest-path bootstrap/native/Cargo.toml --target-dir .trame-build/native-bootstrap --offline --locked --release --example focus
$exe = '.trame-build/native-bootstrap/release/examples/focus.exe'
& $exe stdlib/collections/bitset.trame --local count
```

[Measured cases](context.tsv) cover seven fixed local edits. Each case compares a complete source file with one full output record. All views include the binding overhead. The same files are used for each row below. A smaller view supplies less context, so use it only if sufficient for the task.

| Input | Ordinary tokens | Reduction |
| --- | ---: | ---: |
| Full sources | 32,741 | — |
| One body and all signatures | 7,586 | 76.83% |
| One body with local interfaces | 6,794 | 79.25% |
| Outlines only | 2,016 | 93.84% |

The single-function layout case saved only 33 tokens. If an excerpt would require a second request, sending the small source once can cost less. These figures measure the source part of a request. They exclude instructions, other messages, tool traffic, completions, retries, provider framing and charges. They do not measure correctness or end-to-end reliability.

For the optional development comparison, use [tiktoken 0.12.0](https://github.com/openai/tiktoken/tree/0.12.0) and a local [o200k_base vocabulary](https://github.com/openai/tiktoken/blob/0.12.0/tiktoken_ext/openai_public.py). The script checks the pinned digest, supplies the vocabulary offline and uses `encode_ordinary`. It rechecks every view. Results are tab-separated on stdout. Per-case token changes go to stderr. A changed input is a new subject.

```powershell
python tools/context-cost.py $vocabulary --compare benchmarks/tokens/context.tsv
```

Keep these tools outside the live compiler and role protocols. [Decision 0007](../../progress/0007-token-efficiency.md) applies to each change.

## One-block edits

Use `--block FUNCTION LABEL` when the task is confined to a single block.
This produces a separate `!1 trame.block-context/1` development record. It
preserves the full selected block, its function signature and first label,
every incoming predecessor's complete terminator, each distinct successor's
parameters, and the directly referenced interfaces. Both outcomes of a
conditional remain in its terminator even when both target the same block.
The source identity covers every omitted byte. The counts give the number
of other block bodies in this function and entirely omitted declarations
in the module. Referenced function bodies and static values remain absent.

```powershell
& $exe stdlib/paths/weighted_csr.trame --block dijkstra settle
```

The query and all control-flow checks consume the same budget. A bad local,
unknown edge or missing referenced interface stops the request. This view
omits other blocks' step sequences, proofs and the full contract registry.
Expand to the function or full module to reason about effects, invariants
or edits with a wider scope. Use `--check` with exactly the same selection.

The [six block cases](blocks.tsv) use the same offline tokenizer as the
original study. Run `tools/context-cost.py VOCABULARY --blocks --compare
benchmarks/tokens/blocks.tsv`. Each number includes a complete record or
source file, with the original identity overhead in every view.

| Function / block | Source | Full function and local interfaces | One block |
| --- | ---: | ---: | ---: |
| count / bits | 3,944 | 561 | 249 |
| dijkstra / settle | 5,061 | 1,132 | 368 |
| body_steps / op | 7,186 | 1,137 | 257 |
| flow_term / pool | 10,212 | 1,736 | 321 |
| invoke_op / external | 18,008 | 1,551 | 281 |
| move_term / first | 6,148 | 1,169 | 358 |
| Total | 50,559 | 7,286 | 1,834 |

The six narrow tasks used 96.37% fewer input tokens than whole files and
74.83% fewer than local function views. Two runs matched in every byte.
These comparisons omit user instructions, tool traffic, answers, subsequent
lookups and retries. They establish neither full-session savings nor accuracy.

## Compiler changes

Use `tools/context-cost.py VOCABULARY --compiler --compare benchmarks/tokens/compiler.tsv`
with the same offline setup. The [four cases](compiler.tsv) cover changes in
the layout checker, linker, emitter and power-of-two lowering. Each count
includes the exact source binding and incident control transfers.

| Function / block | Whole file | Local function | Selected block |
| --- | ---: | ---: | ---: |
| static_layout / multiply | 7,993 | 3,288 | 332 |
| link_core / contracts | 6,460 | 1,367 | 234 |
| emit_core / body | 10,430 | 1,090 | 488 |
| power_mul / reduce | 3,071 | 744 | 414 |
| Total | 27,954 | 6,489 | 1,468 |

Two runs matched exactly. These four views use 94.75% fewer tokens than
the full source files. A caller that needs more context must include the
extra retrievals and retries in its actual cost. No whole-session or
accuracy claim follows from these input sizes. The [paired replay
measurement](../../bootstrap/rebuild/README.md#replay-cost) covers a
separate compact exchange with every source and result retained.

## Scalar compiler

For [the one-function scalar compiler](../../bootstrap/rivo/seed/INTERFACE.md)
use the compact source to read the whole program. Use a block view to
inspect a specific calculation. With the setup above, run
`tools/context-cost.py VOCABULARY --seed --compare benchmarks/tokens/seed.tsv`.
[All 33 measurements](seed.tsv) matched exactly on a second pass.

| Material | o200k_base tokens |
| --- | ---: |
| Aligned UM-S source supplied at execution | 10,520 |
| Checked-in compact source with the same tokens of UM-S | 7,976 |
| Full function with digest and signatures | 8,494 |
| Median single block with incident edges and source binding | 454 |
| Smallest and largest of 29 block views | 217 and 900 |
| Signature outline | 78 |

The first two rows cover only the source bytes. Alignment is restored
locally, with an exact frame check and separate source identities. Skipping
the padding saves 24.18% on this input. The full-function view adds 518
tokens because it includes the only body and extra binding data. A single
block at the median saves 94.31% against the compact file and omits the
other bodies. Include every additional view in the cost of a real session.
