# Independent finite RV64I refinement checker

Owner `astra-lead`; supporting worker `sol-cuts2`, carrying forward `sol-cuts`.
Provisional task `refinement`, reservation `cuts-02`.
The live input and result ports accept compact transport 1 only. Ordinary records
use `!1 `; sources use `!u1`. There is no alternate parser, compatibility switch,
JSON dependency, importer or fallback. Coordinator-only `evidence.json` is task
metadata, never a checker input. Signed RV instruction fields follow decision 0006:
unsigned u32 patterns interpreted as i32, then independently range/alignment checked.

This is a technical development checker, without eligibility, admission, independent
role authentication, live-trial or publication authority. No producer implementation
or JavaScript oracle was read or linked. Imported checker-side implementations are
`trame-isa-models` from `isa-models/rvmodel-02/work`, current compact-only `trame-checker-core` and `trame-checker-data`,
and test-only current `trame-inventory`.

`selection::check_bundle(&Closure) -> Result<Checked>` consumes the exact private
producer-data format documented by select-02. It binds every bundle subject before
parsing, independently converts typed IR into the installed checker model, decodes
the actual loaded image, verifies its identity-loader semantics and ABI, checks
all three exported cut files against one another, and independently replays all
65,536 inputs at both symbolic and final-byte stages. Producer replay summaries,
cell maps, source spans and descriptive semantics strings are diagnostic data,
never semantic proof premises. Entry-to-exit finite cuts establish the supported
pure-region relation independently. Arbitrary initial scratch noninterference,
full-width output equality, protected-register preservation, acyclic progress,
every-byte decoding, and actual source/native inventory coverage are checked by
the independent model. Compact source is independently parsed by checker-core, then
encoded from its checked instruction fields into the independent model's UM16 port.

The exact public ten-artifact split candidate is consumed in place from
`progress/provisional/rv64i/select-02/work/candidates/split` using an explicit
name list, never producer source or a directory glob in the regression harness.
Bundle mode requires exactly those ten names, and all nine non-bundle names in
its subject table. Producer replay data is byte-bound only and is never a proof
premise. The retained artifact identities are recorded in `evidence.json`.
Its 376 code bytes have SHA-256
`7f7d3d2c60b2f7cfe9c101afdb0c1db4ffa6585935a1a4fddf8337cec656b7d8`.
These are public development artifacts, with no admission or trial authority.

`check_request(raw, &Closure) -> Result<Checked>` checks the **finite technical
portion** of the chapter-15 `trame.target-request/1` extension. Closed, versioned
Request, Plan, Package, Maps, Stage, Asset, Pin and Relation shapes reject unknown,
missing and positional fields. Duplicate decoded keys, including escaped aliases,
floats/exponents, signed decimal spelling, invalid UTF-8, trailing data and noncanonical IDs
are rejected before identity-sensitive parsing. Byte counts/digests are recomputed
over the original byte copies. The 128-container nesting bound and 4 MiB record cap
are enforced. Artifact names only index an explicit in-memory closure; no input
URL/path is fetched.

The request has seven ordered stages. Decode source, preopt and postopt
independently. For each, require all 65,536 inputs to meet the original
mathematical contract and tick bound, with every site and decision covered.
The four ordered relations bind the exact endpoints, cut rows and private
proof artifacts. A proof has only `format`, `from`, `to`, `cuts` and `method`.

| Adjacent stages | Proof format | Required check |
| --- | --- | --- |
| Source to preopt or preopt to postopt | `trame.rv64i-finite-proof/1` | `identity-source/1` requires identical decoded instructions |
| Source to preopt or preopt to postopt | `trame.rv64i-finite-proof/2` | `full-state-u16/1` compares all 16 registers and control at every tick |
| Postopt to target or target to binary | `trame.rv64i-finite-proof/1` | `exhaustive-u16/1` recomputes native refinement |

No other pairing is installed. A version 1 identity claim still requires
identical instructions. Version 2 starts both machines independently for
each input in ascending order. The first changed state, successor, decision
label or ordered return register fails, even if the terminal values match.
Check both submitted histories and the exit labels for each gap-free row.
Also compare independently computed path, coverage and stream reports to
the original. These equal histories justify identical witness tables for
the three portable stages. Missing resources remain unresolved.

Bind target instruction selection to **postopt**. The plan source and
enclosing pin contracts remain bound to the original. Portable cut output
labels must name the actual terminal UM16 registers. Native labels must be
x10,x11,x12. Target locations are instruction indices, binary locations
are byte offsets. Both decisions survive at coincident destinations.

Installed private scope attachments are:

- ABI: `trame.rv64i-abi/1` with `input`, `outputs`, `clobbers`. Input is x10,
  outputs x10,x11,x12; clobbers contain scratch only and must match the target.
- Limits: `trame.rv64i-limits/1` with `max_ticks` in 1..64.
- Environment raw bytes: `trame.rv64i-pure-region-environment/1`.
- Observations raw bytes: `trame.um16-full-logical-observations/1`.
- Features raw bytes: `trame.rv64i-base-register-features/1`.
- Model raw bytes: the exact independent model `MODEL` constant.
- Loader: the closed producer identity-loader record; no transformations,
  effects, extra assets or in-region continuation are admitted.
- A byte-pin contract is `trame.rv64i-byte-pin-contract/1`, with `package`,
  `source`, `abi` Artifact references and `asset`, `offset`, `length`. It binds a
  byte restriction within the enclosing independently checked pure region.
  Arbitrary standalone subregion behavioral contracts are unsupported. Pin bytes
  must be nonempty, disjoint, aligned and in-region; mismatches report the exact
  first byte offset, required byte and loaded byte, even for equivalent encodings.

Circuit/fault stages are excluded only with the exact profile-specific reasons in
the code. The returned `Checked.stages` contains seven bound reports, executable
inventory/witness pairs, full finite input counts, empty remaining obligations and
the explicit exclusions. Inventory/witness equality has already been checked
against independent decoded inventories, not inferred from submitted hit counts.
`Checked` has a private constructor. `revalidate` checks every retained raw closure
byte; `revalidate_request` also checks the exact request bytes. A new clobber list,
base, loader, map, model, contract or single code byte invalidates the old result.
Public report fields and serialized summaries are informational, not capabilities.

Objective, history, review, tools and supplementary evidence references are **byte
bound only** here. Their authority and semantic admission requirements are not
implemented by this component. Independent model approval is also external. A
successful technical check never produces `eligible`, `released`, a target Verdict
or a publication capability. The lead must combine this result with the approved
authority/admission implementation; empty or malformed authority records cannot
authorize release. Missing support stays unresolved at that outer boundary.

The CLI accepts `--bundle DIR` or `--request REQUEST DIR`, never executes the
candidate, and returns a private compact `trame.refinement-check/1` summary. Its explicitly
selected directory must contain regular non-link/reparse-point files, at most 256
objects and 64 MiB total, with at most 4 MiB per object. It never writes/replaces an
asset or follows a record-supplied path. Directory protection and isolation remain
the invoking supervisor's responsibility.

Reproduce from repository root with `CARGO_BUILD_JOBS=2`:

```powershell
cargo fmt --check --manifest-path progress/provisional/refinement/cuts-02/work/Cargo.toml
cargo test --locked --offline --manifest-path progress/provisional/refinement/cuts-02/work/Cargo.toml --target-dir .trame-build/cuts-02
cargo test --release --locked --offline --manifest-path progress/provisional/refinement/cuts-02/work/Cargo.toml --target-dir .trame-build/cuts-02
cargo clippy --locked --offline --all-targets --manifest-path progress/provisional/refinement/cuts-02/work/Cargo.toml --target-dir .trame-build/cuts-02 -- -D warnings
cargo run --release --locked --offline --manifest-path progress/provisional/refinement/cuts-02/work/Cargo.toml --target-dir .trame-build/cuts-02 -- --bundle progress/provisional/rv64i/select-02/work/candidates/split
```

The executable tests cover legal public branch/masked rewrites, the actual generic
export, wrong logical ticks at input 2049 (A32), equivalent encoding under an exact
pin (A33), closure byte substitution (A29 component), changed ABI/loader/clobbers
(A78), physical overrun retention (A05), and first ordered-event divergence (A06
component). A10 uses the accepted inventory's finite alignment component model:
proof of the missing unaligned class still cannot credit its concrete branch hit.
Actual UM-S I/O and alignment execution remain `systems-release` work. Physical
reports in the tests are explicitly synthetic, with no silicon/energy claims.

Unsupported: UM-S, other ISA profiles, rewrites outside the full-state relation, symbolic
proof kernels, nonidentity/relocatable loaders, OS/stack/wrappers, data memory,
arbitrary subregion contracts, circuit/fault/physical models, live trials and
authority/admission. No images, automated visual tests, hardware execution or
cleanup commands are used. Build outputs are confined to `.trame-build/cuts-02`;
retention/cleanup and normal task transfer remain lead-owned.

The twenty integration tests also cover 16 valid/33 malformed public compact ISA
vectors through both independent decoders; all compact resource errors retain
unresolved status. Wire controls reject duplicate decoded names, invalid Unicode,
UTF-8/BOM, suffixes, number overflow, fractions, exponents, signs, positional or
absent nullable fields, and generic-record source substitution. Signed-word
controls include retained -1/-2048 patterns, quoted numbers, u32 overflow,
out-of-range immediates and misaligned branches. CLI success and rejection
records are independently parsed as compact. Immutable public fixture inputs are
`implementation/wire/vectors/{isa.trc,contract.trc,split.trame}` and
`progress/provisional/isa-models/rvmodel-02/work/tests/lowering.trc`.

No fixture or frozen design byte was altered. Cleanup and durable retention are
lead-owned. Normal task
transfer, independent review, approved model and authenticated admission remain
required next steps. No acceptance or physical-performance claim is made.
