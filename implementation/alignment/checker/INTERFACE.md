# trame-pair 0.1.0

Originally implemented by sol-checker, ported by astra-lead for the compact successor. The executable links checker-core, the independent checker-data service encoder and SHA-256. It has no producer parser, VM, formalizer or model adapter.

Run the built executable with exactly `--stdin`. Close stdin after one frame:

```text
8 bytes: ASCII TRPAIR1 followed by NUL (54 52 50 41 49 52 31 00)
u32 little-endian author byte length; exact raw author Contract bytes
u32 little-endian critic byte length; exact raw critic Contract bytes
EOF
```

Each record is bounded to 4 MiB before allocation. Truncation, wrong header, trailing bytes and invalid arguments reject. Oversized records are unresolved. Read/storage failures use exit 6. The caller must enforce wall time/memory limits, close the pipe and treat process loss or malformed stdout as failure.

The process hashes both exact subjects after complete valid framing, then parses each solely with checker-core. It checks full UM16 domain, effects/profile grammar, objective ID, revision and exact logical bound, and compares all 65536 triples with mathematical integer arithmetic and selected-arm semantics. Successful comparison requires agreement for every input; ordinary counterexamples preserve the checker's first input in ascending order. Raw lexical/structural errors and unsupported profiles preserve the checker diagnostic code, detail, input and reject/unresolved classification. Constraint failures reject before further enumeration. Failure is never objective impossibility.

Stdout is one ordinary compact record with header `!1 ` with exactly `format`, `status`, `author`, `critic`, `checked`, `code`, `detail`, `input`. The format is `trame.pair/1`. Status is `agreement`, `reject` or `unresolved`. Both digest fields are lowercase SHA-256 strings whenever framing is valid, including contract failures; otherwise both are null. On agreement, exit is 0, checked is 65536, code is `alignment.equal` and input is null. On every error checked is 0. Reject exits 4, unsupported/unresolved exits 5, storage/internal failure exits 6. There are no output files or release/approval operations. A broken stdout causes exit 6; the receiver must reject incomplete output.

Agreement concerns formal records under the installed checker semantics. The trusted alignment caller still authenticates objective history, binds both sealed raw readings and the approved process binary, checks clauses and natural-language meaning, enforces stop controls and withholding/unblinding policy, and obtains independent review. This process cannot supply OS/model isolation, human authorization, live-trial evidence or a release decision.

From the repository root:

```powershell
cargo test --locked --offline --manifest-path implementation/alignment/checker/Cargo.toml --target-dir .trame-build/alignment-pair
cargo test --release --locked --offline --manifest-path implementation/alignment/checker/Cargo.toml --target-dir .trame-build/alignment-pair
cargo fmt --check --manifest-path implementation/alignment/checker/Cargo.toml
cargo clippy --locked --offline --manifest-path implementation/alignment/checker/Cargo.toml --target-dir .trame-build/alignment-pair --all-targets -- -D warnings
```

Eight tests include seven actual-process cases: equivalent contracts with different raw digests; first difference at 2048 and only difference at 65535; bound/objective/revision mismatch; malformed, duplicate, positional and unsupported contracts; exact digest retention on invalid contracts; truncated, oversized and trailing frames; argument rejection; closed output shape; and synthetic read failure. Tests create no source/output files. Build products remain only under the assigned `.trame-build/alignment-pair` for lead-owned cleanup. Dependencies are exact pins and Cargo.lock fixes all transitive versions. No automated image tests or physical performance claims are made.
