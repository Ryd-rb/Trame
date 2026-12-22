# RIVO-02 · Direct RV64I producer

This private proposal targets the Trame tree at `a01996e053f13dbe1009a2fd899c199e07920e82`. It owns no live task. No generated region is a callable function. Its one legal continuation is the runner’s exclusive end.

## Reproduce

Run from the repository root with Rust 2024, Cargo 1.98.1 and the pinned path dependencies. Build directories stay under `.trame-build`. The control is a development dependency. No other RIVO package is required.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD '.trame-build/rivo-rv'
$env:CARGO_BUILD_JOBS = '3'
$m = 'bootstrap/rivo/rv/Cargo.toml'
cargo fetch --locked --manifest-path $m
cargo fmt --manifest-path $m -- --check
cargo test --locked --offline --manifest-path $m
cargo test --release --locked --offline --manifest-path $m
cargo clippy --locked --offline --manifest-path $m --all-targets -- -D warnings
cargo build --release --locked --offline --manifest-path $m
```

For a private split demonstration choose a fresh parent. The following uses only the repository’s public split vector and original text. The 40 bytes are the original UM16 header and eight little-endian words.

```powershell
$homeRun = Join-Path $env:CARGO_TARGET_DIR ('demo-' + [guid]::NewGuid().ToString('N'))
$u = Join-Path $homeRun U
$out = Join-Path $homeRun OUT
$bundle = Join-Path $homeRun bundle
$evidence = Join-Path $homeRun evidence
$rv = Join-Path $env:CARGO_TARGET_DIR 'release/rivo-rv.exe'
New-Item -ItemType Directory -Path $u -Force | Out-Null
Copy-Item -LiteralPath examples/split.trame -Destination (Join-Path $u source.trame)
Copy-Item -LiteralPath examples/split.trame -Destination (Join-Path $u post.trame)
[IO.File]::WriteAllBytes((Join-Path $u source.um16),[Convert]::FromHexString('554d3136010008000101000805020001100206000403010002040000120604030105010012050606'))
[IO.File]::WriteAllText((Join-Path $u plan.trc),"!1 (base '0000000000010000' format rivo.m2/1 pins [] profile rv64i/1)",[Text.UTF8Encoding]::new($false))
& $rv plan $u
& $rv emit $u $out
& $rv evidence $u $out $evidence
& $rv seal $u $out $bundle
```

The general selection should have 376 bytes with SHA-256 `7f7d3d2c60b2f7cfe9c101afdb0c1db4ffa6585935a1a4fddf8337cec656b7d8`. The separately selected public 40-byte branch and 32-byte mask streams are typed assembly tests. The CLI has no input-specific dispatch.

## Port and evidence

All arguments are distinct OS arguments. Provide a private, stable, local working directory with no concurrent writers or substitutions. Each destination is a fresh sibling on its staging volume. The host checks path components, rejects reparse points, symbolic links, hard-linked files, extra entries, duplicate decoded fields, traversal, collisions and mismatched identities. It writes fixed names exclusively in a temporary directory, verifies exact contents, then renames. Cleanup is confined to files that this invocation created. Process death can leave private staging files. The harness must enforce permissions, process isolation and storage durability.

| Command after `rivo-rv` | Success covers |
| --- | --- |
| `plan U` | Input closure, source/image identity, constraints and profile. Final pin bytes and extent await layout. |
| `emit U OUT` | Full-domain producer replay and fresh `code.bin`, `target.trc`, `map.trc`. |
| `evidence U OUT DIR` | Regenerated output equals OUT. Writes separate stage, register, history, layout, fixup and typed records. |
| `seal U OUT BUNDLE` | Regenerated output equals OUT. Writes the closed ten-file select-02 bundle for the post program. |
| `submit U OUT BUNDLE CHECKER` | Reproduces and checks the supplied bundle, then runs the externally pinned cuts-02 checker via `--bundle BUNDLE`. Its scope is post to native. |
| `verify U OUT PEER` | Optional external process adapter using peer argv `check U OUT` and the packet-05 private M2 result protocol. |

One compact record on stdout contains exactly code, detail and status. Status and exit are `ok` 0, `reject` 4, `unresolved` 5 or `io` 6. The verifier path must be absolute and selected by a trusted harness. Never obtain a path from a data record. A process reply is diagnostic evidence. The harness must pin binary identities and apply an outer process-tree timeout. There is no implicit authority, network operation or shell command.

U contains exactly original `source.trame`, matching `source.um16`, selected `post.trame` and `plan.trc`. Even an identity post is supplied explicitly. Both text programs use `!u1`. The exact plan shape appears above. Supply a sixteen-digit lowercase hex base and sorted nonoverlapping pairs of byte offsets and nonempty lowercase hex covering whole instructions. Hash the original file bytes, including any legal whitespace. The target rows contain architectural mnemonics and complete memory-order hex. Positive byte spans partition the code in post-PC order with 64 for the prologue. The final return has no separate epilogue.

`layout.trc` preserves PC labels, actual and permitted writes, fixups, base, limits and guest step count. The index after the last source row is the exit label. A null label denotes a direct displacement. `selection.trc` preserves the full typed instruction stream, source tuples, lane map and pins. `original-post.trc` partitions the original domain by paired source and post histories. Both sequences, including any eliminated original steps, survive every rewrite. `post-binary.trc` records per-domain native edge sequences. `stages.trc` records smallest witnesses and the unmeasured cost scope. `evidence.trc` binds all three closures. Keep these records with U, OUT and BUNDLE for a proposed integration. The independent bundle protocol checks post only. Nonidentity rewrites still require independent original-to-post validation. These records are insufficient for a chapter 15 target request, proof or authentication.

## Selection and validation

The installed `rv.trame` contains 19 UM-S functions with no imports. `src/guest.rs` fixes names, signatures, declaration order, contracts, entry and capabilities. The existing typed-02 machine decodes and validates the module for each invocation. All code selection, lane operations, constant splitting, expansion, forward relocation and word packing occur inside that guest. Compile-time inclusion supplies bytes only.

`assemble(src, n, buf, labels, dst, manual)` returns a count of RV64I words. For general selection, src starts at offset 8 of a validated UM16 image. The guest receives just the 4n instruction bytes. Each symbolic record occupies two u32 words. Word zero stores a one-byte kind, x, y and a zero byte in increasing address order. Word one stores the last operand z as a u32 pattern. Kinds 1 through 17 follow `Inst::fields` in order. Kind 18 denotes a JAL to a post-PC label, including the end sentinel. The second pass resolves it against the instruction index at the jump, scales by four, then permutes the immediate bits. In manual mode the host supplies only checked 1..17 records, with no grants to rewrite them. The same guest performs the byte encoding. Decision 0006 supplies unsigned two’s-complement patterns for signed fields. `encode` supports raw aligned negative displacements. `seal` also demands a forward acyclic region and initialized outputs.

Cell r lives in x(13 + floor(r/4)), shifted by 16(r mod 4). Both inputs are extracted before any lane changes. Mask-and-merge preserves the other three lanes. The multiplier adds sixteen masked shifts with no memory, helper or M instruction. Loads of 2048..65535 round the high part before forming a signed low residue. Every br0 uses BNE +8 and a fixed JAL x0. Nonfinal returns jump to the end. The worst case is 4 + 63 × 112 + 9 = 7,069 words. Manual assembly admits 1..16,384 words. Guest storage is bounded by the row count, with a two-million-step budget, 262,144 retained path elements and a 4 MiB limit per compact record. Exhaustion leaves the affected operation unresolved.

The Rust decoder recovers every operand and checks all control and write sites, including unreachable ones. Definite full-register assignment intersects at joins. The only assumed inputs are x0 and zero-extended x10. Replay checks all 65,536 inputs at original, UM16, post, typed and decoded stages. It checks all sixteen packed cells at each reached post boundary, entire 64-bit results, logical tags, ticks, termination, protected registers, and both branch labels. Ordinary execution has no data effects. Two different initial register patterns supplement the structural argument. Missing sites or decision outcomes block CLI emission. Public tests use only immutable vectors from checker directories.

## Control and process integration

The read-only Rust control is `progress/provisional/rv64i/select-02/work`. Its `emit` builds an instruction list and patches labels, then `seal` encodes and checks pins. Its `Sealed` exposes the image and manifest. This package’s `emit` and `seal` instead invoke the guest. `Sealed` exposes immutable image, instructions, labels, fixups, spans and replay. `Pin` is an offset and exact byte vector. Control comparisons are in tests only. The original CLI accepts SOURCE NEW-DIR [BASE] and emits the ten artifacts reconstructed by `seal U OUT BUNDLE`. The control, bootstrap and checker remain unchanged.

```powershell
$checker = 'progress/provisional/refinement/cuts-02/work/Cargo.toml'
cargo fetch --locked --manifest-path $checker
cargo build --release --locked --offline --manifest-path $checker
$env:RIVO_CHECKER = Join-Path $env:CARGO_TARGET_DIR 'release/trame-refinement.exe'
& $rv submit $u $out $bundle $env:RIVO_CHECKER
cargo test --release --locked --offline --manifest-path $m --test port pinned_checker -- --ignored --exact
# After the trusted harness sets RIVO_VERIFY
cargo test --release --locked --offline --manifest-path $m --test port installed_peer -- --ignored --exact
```

On Linux use the same Cargo commands with native paths and executable names without the Windows suffix. The two ignored tests require explicitly installed peers. Fixture comparisons do not substitute for either run.

## Host boundary and remaining work

The pinned closed machine cannot open an OS path or spawn a process. For example, replacing a guest step by `[io [] [open] []]` gives an unknown opcode. Importing an undeclared file procedure fails the signature closure. Rust owns OS capabilities, compact transport, SHA-256, validated UM16 framing and evidence replay. The accepted wire, encode and VM components supply these stage-zero services. The effect boundary is isolated in storage and the process adapter. Future service ports must pass the same closed-directory, identity, coverage, alias, mutation, byte and process tests. The producer decoder and replay remain Rust development checks. Their replacement in Trame and independent certification remain open. No autonomous release, hardware result or trial is claimed.
