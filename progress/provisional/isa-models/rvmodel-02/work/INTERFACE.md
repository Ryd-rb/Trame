# Independent RV64I checker model

The lead maintains `rvmodel-02` for `isa-models` using the previous model from `sol-rvmodel`.
This crate is checker-side development against public fixtures. It has no release,
acceptance, native execution or physical measurement authority. No producer or
JavaScript oracle implementation was read or imported.

`check(&Subject) -> Result<Report>` independently decodes the UM16 source and loaded
RV64I bytes, validates the symbolic target stream, proves its supported entry-state
reduction, and enumerates all 65,536 inputs separately at both native stages.
Every row must match actual source histories and both native histories. The source
history fixes logical ticks; native instruction counts do not supply logical time.
All result bits must agree, without output narrowing. Source and native instruction
and decision inventories must have concrete witnesses, including both labels when
conditional successors coincide. Reports retain the smallest input per outcome.

`Subject` binds exact UM16 source bytes, typed target instructions, the whole code
package, correspondence rows, and logical tick bound. `Package` requires profile
`rv64i/1`, exact `MODEL`, one code asset, aligned nonwrapping fixed base, entry byte
zero, exclusive end equal to content length, declared scratch clobbers, pins and
the effective identity-loader result. The latter must equal the submitted image.
Pin ranges must be positive, disjoint, contained and instruction aligned. A pin
mismatch reports the exact differing byte offset and both encodings.

`Report::revalidate(&Subject)` compares the complete typed binding, so a change to
bytes, loader result, ABI, model, base, maps or source invalidates reuse. The report
also records loaded-image SHA-256. A report is an in-process development result,
not an authenticated eligibility capability. The surrounding checker must bind
all raw protocol artifacts before parsing and authenticate provenance separately.

`rv::decode` structurally decodes every byte without a symbolic listing.
`rv::validate` checks typed instructions, immediate encodability, forward aligned
successors and ABI. `rv::evaluate` validates before returning full-width outputs
and byte-offset/edge steps for one u16 input. Direct symbolic destinations are
relative-region byte offsets, including the exclusive end; no symbolic labels
are silently resolved here. Symbolic and decoded streams may differ physically;
their own independently replayed row histories must both agree with the source.

The supported instructions are LUI; ADD/SUB, AND/OR/XOR, SLT/SLTU, SLL/SRL/SRA;
ADDI/ANDI/ORI/XORI/SLTI/SLTIU/SLLI/SRLI/SRAI; BEQ/BNE/BLT/BGE/BLTU/BGEU; and
JAL with x0 as destination. Only full 64-bit register writes are admitted. Regions
have 1..16,384 instructions. The fixed ABI outputs are x10,x11,x12; permitted
declared scratch is x5..x7,x13..x17,x28..x31. Other writes are rejected, providing
preservation of arbitrary protected registers structurally. x0 is always zero.
Incoming x10 is zero-extended u16; all other readable state is unknown until
initialized. Full-register initialization guarantees intersect at every predecessor.
This is a sufficient noninterference rule; even self-XOR of unknown state is refused
until a separate algebraic independence rule exists.

`source::Program::decode` and its `run` implement all sixteen UM16 instructions
independently, with complete byte and successor validation. This is source-to-target
equivalence against a supplied source, not a proof that a new human objective was
formalized correctly. The tests additionally check the public split objective over
the complete domain and run all 16 positive and 33 malformed immutable ISA vectors.

`compare_observations` compares ordered logical events first, then full output,
ticks and termination; it reports the first differing event. Supplied physical
report data (provenance, cycles, energy, estimate exceedance) is retained separately
and does not itself fail equal logical observations. Its tests use synthetic data.
The M2 execution model has no data memory, I/O, exceptions or implicit effects.

Model semantics pin: `trame.rv64i.register-model/1`, `MODEL` in `src/lib.rs`.
Normative project sources are design revision 1.4 chapters 02, 06 and 15. Architecture
references are RISC-V Unprivileged ISA 20260120, RV32I 2.1 and RV64I 2.1:
[RV32I](https://docs.riscv.org/reference/isa/v20260120/unpriv/rv32.html) and
[RV64I](https://docs.riscv.org/reference/isa/v20260120/unpriv/rv64.html).
The latter URL failed twice through the web tool; the official version 2.1 text
was also consulted at the pinned [20240411 RV64I edition](https://docs.riscv.org/reference/isa/v20240411/unpriv/rv64.html).
Manual browsing informed implementation; it did not approve this new model.

Unsupported: other CPU profiles, complete RV64I, compressed and optional extensions,
loads/stores, indirect/linking transfers, stack/OS/wrappers, relocatable base domains,
nonidentity loaders, UM-S effects/scheduling, physical CPU/fault models, and public
request/package wire parsing. Unsupported instructions/profiles fail closed; this
crate's diagnostics are local errors, not a complete target verdict status engine.
Independent model review, blocked `trial` dependency and normal task claim/transfer
remain required before integration or task acceptance.

Reproduce from repository root with `CARGO_BUILD_JOBS=3` and toolchain 1.98.1:

```powershell
cargo fmt --check --manifest-path progress/provisional/isa-models/rvmodel-02/work/Cargo.toml
cargo test --locked --offline --manifest-path progress/provisional/isa-models/rvmodel-02/work/Cargo.toml --target-dir .trame-build/rvmodel-02
cargo test --release --locked --offline --manifest-path progress/provisional/isa-models/rvmodel-02/work/Cargo.toml --target-dir .trame-build/rvmodel-02
cargo clippy --locked --offline --all-targets --manifest-path progress/provisional/isa-models/rvmodel-02/work/Cargo.toml --target-dir .trame-build/rvmodel-02 -- -D warnings
```

The model uses `sha2=0.10.9`. Tests use the independent compact decoder in `trame-checker-data` and
`tempfile=3.27.0`, with transitive checksums in Cargo.lock. Synthetic file tests use
tempfile. No tests render images or invoke an assembler, candidate machine code,
real CPU runner or browser. Build outputs remain for lead retention/cleanup.

## Adjacent UM16 stages

`source::Program::lockstep(other, input)` compares two decoded programs
for one input. Each starts from its own 16-register state. Each tick
must agree on the PC, actual decision outcome, next PC or ordered return
registers, and all 16 post-state values. This includes overwritten and
unused values. The first differing tick names the input, source PC and
either the differing control decisions or the first differing register.
Successful comparison returns the common path and triple.

The caller still owes independent parsing of every stage, full enumeration,
complete outcome coverage, exact ticks, contract evaluation and all cut
bindings. A successful single-input comparison alone does not rule out
dead suffixes. The RV64I decoder, installed instruction meanings and
public model identity are unchanged.
