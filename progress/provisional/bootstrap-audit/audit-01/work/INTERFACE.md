# Independent bootstrap translation audit (provisional)

Owner: `sol-ba1`. Task: `bootstrap-audit`; reservation `audit-01`. This is development work, not task acceptance, a live trial, a compiler theorem or a self-build result. The public A80 control is deliberately manufactured and reproducible; it is not two real compiler generations.

## API and command

The standalone crate exports `audit(source: &[u8], Product::Image(image)) -> Report` and `audit(source, Product::Rejected) -> Report`. `Report::to_compact()` emits canonical compact transport 1 bytes without a newline. Public fields retain status, exact source and image byte counts/SHA-256 identities, refusal disposition, diagnostic, byte witness (offset, PC, expected and actual bytes), optional input, completed input count and logical trace digest.

```
trame-bootstrap-audit SOURCE IMAGE
trame-bootstrap-audit SOURCE --rejected
```

Stdout is exactly one `!1 (format trame-bootstrap-audit/1 ...)` record with LF framing. Fields are sorted; there is no JSON input/output or alternate format. Exit 0 means the single audit passed, including independently confirmed invalid-source refusal. Exit 4 means incorrect translation, malformed source with an image, or refusal of valid supported source. Exit 5 means unsupported profile/version, resource bound or malformed invocation. Exit 6 means file/output I/O failure. These latter cases never establish a correct compiler refusal. The CLI only reads the two explicitly supplied files and never executes candidate instructions as host code. Image files named `--rejected` can be addressed as `./--rejected`.

## Exact supported judgment

Only the compact `!u1` UM16 identity encoder is supported. Every lexical instruction field is independently parsed by checker-core, including fields after a return. Registers, immediates, arity, every successor, reserved fields, 1..64 instruction counts and termination are checked. Legal horizontal spacing, CRLF and optional final line terminators are admitted without normalizing the source identity. Other source profiles and unknown UM16 versions remain unresolved; ordinary compact records cannot substitute for UM16 source.

For valid source the auditor constructs the unique complete `UM16` header and four-byte words directly from checker-owned instruction fields, compares the full image and retains its first difference. The comparison includes bytes not observable at runtime, reserved bytes, truncation and suffix data. Matching outputs, hashes of other generations or dead code cannot excuse a difference. Exact identity encoding intentionally excludes optimizing or alternative lowering passes; these require their own checked relation.

After exact byte correspondence, independently decode the image and compare the source and binary traces for every k from 0 through 65535, in order, resetting registers each run. Each trace includes the ordered result, PCs, branch outcome labels, terminal site and tick count. The report hashes the chapter-07 trace records, streaming them in ascending input order. For the public split this gives 65536 completed inputs and trace digest `0337230edb0fd851c077027f4146cd653f7deb364a5de3a98e3608ae2bba097f`.

The result does not certify the source against an objective, reject globally unreachable source branches for publication, establish a five-stage release ledger or authenticate any actor. Structurally valid dead-code source can have an exact translation, while remaining ineligible for program certification. Wrong fields in that dead code are still translation failures. There is no release/export capability in this crate.

For a compiler refusal, only an independent known-syntax or structural invalidity establishes an audit pass. A valid program refusal is a failure even if its later program certification would fail coverage. Unsupported profile/version, oversized data, I/O failure and resource exhaustion are unresolved, not verified invalidity.

## Resource bounds and trust

Source and image inputs each have a 4 MiB inclusive audit resource ceiling; a structurally valid UM16 image is at most 264 bytes. The CLI reads at most limit+1 bytes from each regular input file. It never binds a truncated prefix as the full input identity. Oversized API arguments are refused before hashing or parsing. A lexical preflight rejects more than four instruction fields before checker-core constructs field vectors, bounding token allocation even for long hostile lines. There are at most two 64-step traces and one bounded trace record live during replay; at most 2*65536*64 modeled instruction steps execute. Trace hashing processes at most 65536*137 bytes. No unbounded path inventory is allocated. Allocator or operating-system termination is outside an in-process recovery guarantee; callers should supply process limits where required.

The trusted dependency is independently implemented `implementation/checker-core` (parser, validator, decoder, modeled interpreter and compact report writer), plus Rust/MSVC runtime and sha2 0.10.9. No self-host, producer parser/wire/encoder/VM, generation source, design oracle, serde or serde_json is linked. The source and binary paths deliberately share the checker machine semantics, independently of the producer. This is not a second independently implemented checker kernel. There is no protected actor isolation or immutable file-store authority here; read bytes are owned snapshots, and callers must retain them and this tool's identity for later replay. Evidence records bind the dependency source hashes tested.

## Reproduction and integration

From the repository root in PowerShell:

```powershell
$env:CARGO_BUILD_JOBS='3'
cargo test --offline --locked --manifest-path progress/provisional/bootstrap-audit/audit-01/work/Cargo.toml --target-dir .trame-build/audit-01
cargo test --offline --locked --release --manifest-path progress/provisional/bootstrap-audit/audit-01/work/Cargo.toml --target-dir .trame-build/audit-01
cargo fmt --manifest-path progress/provisional/bootstrap-audit/audit-01/work/Cargo.toml -- --check
cargo clippy --offline --locked --manifest-path progress/provisional/bootstrap-audit/audit-01/work/Cargo.toml --target-dir .trame-build/audit-01 --all-targets -- -D warnings
cargo clippy --offline --locked --release --manifest-path progress/provisional/bootstrap-audit/audit-01/work/Cargo.toml --target-dir .trame-build/audit-01 --all-targets -- -D warnings
```

Both modes pass eight API tests plus one CLI integration test. The tests cover all 16 instruction shapes, 4080 single-byte mutations, all truncated lengths and a suffix, dead instructions, invalid operands/edges, false refusals, supported legal spellings, resource and count boundaries and compact report parsing. CLI scratch fixtures remain under `.trame-build/audit-01/cli-fixtures-PID`; no cleanup was performed.

`fixtures/a80.trame` binds exact 84-byte source; the corresponding correct 40-byte image and both identical incorrect images are retained alongside standalone compact reports. The wrong images change inclusive `ule` opcode 5 into strict `ult` opcode 13 at byte 12/PC 1. Both fail with the same witness despite identical image SHA-256. `fixtures/a80-functional-witness.trc` retains the concrete disagreement at k=2048: expected (0,2048,0), actual (1,0,0). The API test executes this witness independently. It also checks a change to an unreachable immediate whose outputs and traces agree for all inputs; that translation still fails.

After the normal task claim and dependency review, move useful crate files to `implementation/bootstrap-audit/`, change the manifest checker-core path to `../checker-core`, regenerate/check the lock offline, and revalidate commands using a new bounded target directory. The CLI integration fixture helper currently walks five ancestors from this provisional manifest to find the repository scratch root; change that walk to two ancestors after transfer. Add the crate to integration only after independent review. Parent lead owns ledger/checkpoints, commits and integration. Preserve all A80 failures and preceding failed development test results in evidence.

Next action: lead review and normal claim/transfer when dependencies permit; actual Trame compiler self-builds and independent bootstrap-chain audit remain blocked by self-host, symbolic and refinement prerequisites.
