# rivo-opt · private M2 candidate search

Run `rivo-opt search U OUT` against a fixed, private, immutable directory. OUT must be new with an existing parent outside U. Use local absolute paths or ordinary relative paths without parent components. Do not use shared or concurrently writable parents. Use an externally isolated harness and trust only the pinned programs it installs.

## Files and results

U and each numbered child of OUT contain exactly four regular single-link files.

| File | Meaning |
| --- | --- |
| source.trame | Original compact `!u1` source. All rows and successors undergo producer validation. |
| source.um16 | Exact image with the same instruction sequence and canonical header, length and reserved bits. |
| post.trame | Valid compact program. A different input instruction sequence consumes the first optional trial. |
| plan.trc | Compact record as below, with no extensions. |

```text
!1 (base '0000000000010000' format rivo.m2/1 pins [] profile rv64i/1)
```

Profiles are `rv64i/1`, `x86-64/1` and `aarch64/1`. The base uses exactly 16 lowercase hex digits. Each pin is an ascending pair of byte offset and nonempty even-length lowercase hex text. Ranges must be disjoint, aligned and representable. Final instruction boundaries and bytes require an emitter. In proposal mode the original plan travels with every candidate and all target constraints remain pending.

The output starts with `0000`, whose post is the exact original *source* even if the supplied post differs. Following decimal names are contiguous, in deterministic admission order. Only post can change. Equal instruction streams deduplicate regardless of whitespace. A malformed source, original-image mismatch or missing original outcome rejects the operation. Invalid optional rewrites may be skipped. All surviving candidates are retained, including dominated ones.

Stdout is one compact record with exactly code, detail and status. Status and exit pairs are ok/0, reject/4, unresolved/5 and io/6. Success covers the search only. Capture stderr separately as LF-delimited compact evidence. Keep it private. Per-candidate records preceding an error are provisional. A cleanup failure can also produce a plain stderr diagnostic.

Staging cleanup first checks the entire bounded, two-level tree against the
known candidate and peer file names. An unknown entry, link or reparse point
retains the whole stage for diagnosis and emits a cleanup diagnostic. It never
recursively deletes an unreviewed peer tree.

## Trust and process ports

With neither peer variable set, the operation produces proposals and **no target ranking**. For process checks set both `RIVO_OPT_EMITTER` and `RIVO_OPT_VERIFY` to pinned, absolute paths to ordinary executable files. Use the emitter matching the plan. The harness must enforce these identities, control the environment, bound memory and disk and forbid descendants surviving the job. The optimizer never resolves a command through the unit, runs a shell or executes the code region.

1. Copy the candidate into a scratch U and invoke `EMITTER emit U E`. E is a new path. Require a successful exit and one compact status record.
2. Require exactly `code.bin`, `target.trc` and `map.trc`. Check version, profile, base, source, post, image and plan digests, exact row bytes, contiguous offsets, widths, total coverage, aligned spans, post PCs or sentinel 64, final address and whole-instruction pin ranges. No operand or ISA interpretation takes place here.
3. Invoke `VERIFIER check U E` with that same unit and sealed directory, matching the packet-05 private port. Require consistent exit and status. Re-read all seven files to detect changes. A baseline failure, malformed peer output, process failure or unresolved/human stop aborts the transaction. An explicit alternative rejection or pin conflict removes only that proposal. Preserve the peer's exact decoded code and detail in the evidence.
4. Recheck the input and candidate directories before same-parent installation. Linux uses rename with NOREPLACE and Windows uses directory rename to a fresh destination. The private parent and absence of concurrent writers are premises. No crash recovery, authenticated admission, malicious-process confinement or power-loss durability is claimed.

Peer stdout and individual files have a 4 MiB ceiling. Peer code and detail have additional 128 and 16,384 UTF-8 byte caps. The CLI grants each direct child 30 seconds. Direct-child termination cannot control detached grandchildren. The harness must treat resource, process and artifact failures separately from program counterexamples.

## Rewrites and observations

The typed-02 interpreter decodes the three installed `!s1` modules from embedded source on each search. `src/machine.rs` registers one exact signature per closed module with no imports, storage, ports or external calls. Every invocation has 128 ticks. Only identical invocation arguments share cached answers during one search.

| Kernel | Inputs → outputs | Role |
| --- | --- | --- |
| reduce | u8, u16, u16, bool, bool, bool, u8 → u8, u16 | Encoded operator, operand values, known flags, equality of definitions and a checked shift. Result kinds 0 keep, 1 literal, 2 left, 3 right, 4 shift left one. Wrapping arithmetic, logical shifts and unsigned comparisons use UM16 widths. |
| flow | five u16 → u16, bool, bool | Live-out, reads, writes and next reads/writes. Remove a dead pure assignment, compute incoming liveness and test RAW, WAR and WAW hazards. |
| dominates | six u64 → bool | Compare two complete triples, retaining all strict trade-offs and exact ties. |

Facts distinguish constants, initial input, fresh defining PCs and register-specific joins. Each forward join intersects facts. All operand reads use the incoming environment. Copies use the lowest current equal register. Compaction retargets every direct edge to the next surviving row. For scheduling, both rows must be pure and the second must have no direct incoming edge. A terminal fork can become two renamed straight-line arms. With predicate p and values a for nonzero and b for zero, emit `m = (p == 0) - 1` modulo 2^16 and `b XOR ((a XOR b) AND m)`. Fresh names come only from unused initially zero cells other than r0. Reject pressure, nested control or more than 64 rows. This construction may miss profitable allocations. It never spills.

Source and preopt are the same immutable semantics, bound by the exact source and image. Replay every original and post path on the pinned producer VM. Each `rivo.cuts/1` row holds inclusive lo and hi, original steps, post steps, post return locations and original ticks. Each step is a PC and chapter 07 tag. Equal destinations keep distinct tags. The source path reconstructs eliminated observations, including the return. The post path is never charged as source time. An ascending second pass replays all rows and checks partitions, outputs, tags, locations and ticks. Coverage inventories retain first witnesses and counts for every required site and outcome. This double execution uses the same producer. Only the external checker can establish native equivalence and preserved state.

## Bounds and evidence

`RIVO_OPT_BUDGET` is a canonical decimal 0 through 16, default 8, counting attempted edits including prunes. Identity is mandatory and outside this allowance. Seed zero, no randomness, no measurements. Start with simplification, masking and swaps by increasing PC. A new survivor places its simplification and mask after the current queue head and appends its legal swaps. The optional supplied post has priority over generated edits. Stop at queue exhaustion or the edit cap. At most 17 candidates, 34 peer calls, 64 rows per program, 65,536 inputs and two passes per survivor with two executions per input. Each expansion adds at most 65 queue entries. A cut chunk holds at most 256 rows. In the worst case every input can require its own cut. Stream diagnostics into bounded private storage.

Search records bind immutable inputs, target clobber allowance and budget. Screen records give UM16 written cells, live register bitsets, coverage, cuts and model costs. Candidate index and parent refer to admission order. The estimate is [static UM16 rows, sum of executed post rows, maximum effective live-in cells]. In process mode replace the first component by sealed byte count before dominance checks. Only successfully checked process candidates enter the ordered non-dominated index list. Ties use ascending index. Keep baseline even outside that list. A smaller estimate establishes no elapsed-time, energy or memory claim. No result from different candidates can be combined. Target clobbers, relocations, physical allocation and proof artifacts belong to the pinned peers. Scratch outputs are transient. Retain the emitter and checker evidence in the harness, keyed by the seal hashes.

## Stage-zero boundaries and reproduction

The gap test tries a minimal block with one `[s [] [OP] []]` step and a return. The installed typed decoder has no primitive for exec, rename_noreplace, sha256, run_um16, vec_push or map_get. Rust handles processes and files in peer/io, exact hashes and producer loading in unit, VM replay in replay, and collection traversal, renaming, queue management and serialization in transform/search. These primitive gaps do not imply that fixed-buffer algorithms are impossible in UM-S. Moving the remaining orchestration and mask construction into bounded buffers remains open. Use the scalar control tests, all-input VM comparisons, deterministic directory comparison, public projection tests and explicit child-process doubles as parity gates. The host never substitutes a Rust result for a failed typed rule.

From the repository root set the Cargo target below `.trame-build`. Run `cargo test --locked --offline --manifest-path bootstrap/rivo/opt/Cargo.toml` and repeat in release. The process test is a separate harness-free test executable. No sibling binaries are required. The installed composition test requires RIVO_RV, RIVO_X64, RIVO_ARM and RIVO_VERIFY. Use `cargo test --release --locked --offline --manifest-path bootstrap/rivo/opt/Cargo.toml --test search installed_composition -- --ignored --exact`. Use `cargo test --release --locked --offline --manifest-path bootstrap/rivo/opt/Cargo.toml --lib peer::vectors::installed_mutants -- --ignored --exact` for direct public verifier probes. These hand-authored projections require compatible verifier diagnostics. The unchanged controls must succeed and every specific mutation must fail for the expected reason. The source-ticks mutation is a local cut test because the private port has no submitted tick field.

This patch is private development work. It grants no acceptance, admission, live-trial credit or publication authority.
