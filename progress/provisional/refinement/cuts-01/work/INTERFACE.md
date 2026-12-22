# Independent finite RV64I refinement checker

**Owner cutover decision:** all JSON-compatible source/record decoders in this
provisional tree are legacy evidence only. They are not the live Trame format.
The lead is specifying the new compact format. No competing syntax is introduced
here. This tree must not transfer to the live implementation until its input ports
are replaced with independent decoders for that approved compact format and all
relevant byte bindings, proof/cut parsers and regressions are revalidated. The
retained JSON artifacts below preserve replay of the frozen historical design.

Owner `sol-cuts`; provisional task `refinement`, reservation `cuts-01`.
This is a technical development checker, without eligibility, admission, independent
role authentication, live-trial or publication authority. No producer implementation
or JavaScript oracle was read or linked. Imported checker-side implementations are
`trame-isa-models` from `isa-models/rvmodel-01/work`, accepted `trame-checker-core`,
and test-only accepted `trame-inventory`.

`selection::check_bundle(&Closure) -> Result<Checked>` consumes the exact private
producer-data format documented by select-01. It binds every bundle subject before
parsing, independently converts typed IR into the installed checker model, decodes
the actual loaded image, verifies its identity-loader semantics and ABI, checks
all three exported cut files against one another, and independently replays all
65,536 inputs at both symbolic and final-byte stages. Producer replay summaries,
cell maps, source spans and descriptive semantics strings are diagnostic data,
never semantic proof premises. Entry-to-exit finite cuts establish the supported
pure-region relation independently. Arbitrary initial scratch noninterference,
full-width output equality, protected-register preservation, acyclic progress,
every-byte decoding, and actual source/native inventory coverage are checked by
the independent model. Source JSON is independently parsed by checker-core, then
encoded from its checked instruction fields into the independent model's UM16 port.

The exact generated public split bundle is retained under `fixtures/generated/`.
It has 376 code bytes with SHA-256
`7f7d3d2c60b2f7cfe9c101afdb0c1db4ffa6585935a1a4fddf8337cec656b7d8`.
The original temporary bundle was
`C:/Users/rydda/AppData/Local/Temp/trame-rv64i-select01-417726b532b74e11b4b55840898ed041`.
These are public development artifacts, not hidden trial data.

`check_request(raw, &Closure) -> Result<Checked>` checks the **finite technical
portion** of the chapter-15 `trame.target-request/1` extension. Closed, versioned
Request, Plan, Package, Maps, Stage, Asset, Pin and Relation shapes reject unknown,
missing and positional fields. Duplicate decoded keys, including escaped aliases,
floats/exponents, negative zero, invalid UTF-8, trailing data and noncanonical IDs
are rejected before identity-sensitive parsing. Byte counts/digests are recomputed
over the original byte copies. The default JSON nesting bound and 4 MiB record cap
are enforced. Artifact names only index an explicit in-memory closure; no input
URL/path is fetched.

The request has exactly seven ordered stages. Source/preopt/postopt must have equal
independently decoded instructions; each is exhaustively checked separately against
the actual frozen contract. Nonidentity portable rewrites remain unsupported. Four
ordered adjacent relations bind exact stage artifacts, cuts and proof artifacts.
The private proof syntax is a closed object with `format`, `from`, `to`, `cuts`,
`method`; format is `trame.rv64i-finite-proof/1`. Methods are `identity-source/1` for
the first two relations, and `exhaustive-u16/1` for the native relations. Methods
are obligations to recompute, not trusted certificates. Portable cut output labels
must name the actual terminal UM16 registers. Native labels must be x10,x11,x12.
Target cut locations are instruction indices; binary cut locations are byte offsets.
Both decision labels survive even at coincident destinations.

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
candidate, and returns a private `trame.refinement-check/1` summary. Its explicitly
selected directory must contain regular non-link/reparse-point files, at most 256
objects and 64 MiB total, with at most 4 MiB per object. It never writes/replaces an
asset or follows a record-supplied path. Directory protection and isolation remain
the invoking supervisor's responsibility.

Reproduce from repository root with `CARGO_BUILD_JOBS=3`:

```powershell
cargo fmt --check --manifest-path progress/provisional/refinement/cuts-01/work/Cargo.toml
cargo test --locked --offline --manifest-path progress/provisional/refinement/cuts-01/work/Cargo.toml --target-dir .trame-build/cuts-01
cargo test --release --locked --offline --manifest-path progress/provisional/refinement/cuts-01/work/Cargo.toml --target-dir .trame-build/cuts-01
cargo clippy --locked --offline --all-targets --manifest-path progress/provisional/refinement/cuts-01/work/Cargo.toml --target-dir .trame-build/cuts-01 -- -D warnings
cargo run --release --locked --offline --manifest-path progress/provisional/refinement/cuts-01/work/Cargo.toml --target-dir .trame-build/cuts-01 -- --bundle progress/provisional/refinement/cuts-01/work/fixtures/generated
```

The executable tests cover legal public branch/masked rewrites, the actual generic
export, wrong logical ticks at input 2049 (A32), equivalent encoding under an exact
pin (A33), closure byte substitution (A29 component), changed ABI/loader/clobbers
(A78), physical overrun retention (A05), and first ordered-event divergence (A06
component). A10 uses the accepted inventory's finite alignment component model:
proof of the missing unaligned class still cannot credit its concrete branch hit.
Actual UM-S I/O and alignment execution remain `systems-release` work. Physical
reports in the tests are explicitly synthetic, with no silicon/energy claims.

Unsupported: UM-S, other ISA profiles, nonidentity portable rewrites, symbolic
proof kernels, nonidentity/relocatable loaders, OS/stack/wrappers, data memory,
arbitrary subregion contracts, circuit/fault/physical models, live trials and
authority/admission. No images, automated visual tests, hardware execution or
cleanup commands are used. Build outputs are confined to `.trame-build/cuts-01`;
retention/cleanup and normal task transfer remain lead-owned.
