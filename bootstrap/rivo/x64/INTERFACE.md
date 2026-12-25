# rivo-x64

A development producer for M2 x86-64/1. This is a fixed-base, little-endian instruction region in 64-bit mode. Never call it as a native function. No executable mapping, data memory, stack, wrapper, services, extensions, checker link or approval.

## Use

Use the checked export command with target `x86-64/1`. For a separate, static comparison run the [Trame disassembly probe](tests/disasm.trame) from the repository root:

```text
disasm TRAMEC-NATIVE COMPILER-SHA256 LLVM-OBJDUMP TOOL-SHA256 NEW
```

Select both tools by path and independent digest. The probe builds split and packed programs, checks the original UM16 bytes and wraps each region in a single non-executed COFF section. It compares all instruction addresses, bytes and normalized mnemonics from the recovery decoder with the LLVM listing. It keeps both products and logs under the new private directory. This is not a second application checker. Run `disasm --controls` to exercise listing errors without invoking either tool.

## Predecessor interface

The following describes the retired bootstrap API. Use `--legacy` as the last probe argument with the original `rivo-x64` executable instead of the current compiler to require the original producer rows as well.

U contains only source.trame, its exact source.um16, post.trame and plan.trc. The caller supplies post.trame even for identity. The compact plan is, for example,

```text
!1 (base '0000000000010000' format rivo.m2/1 pins [[15 '89fa']] profile x86-64/1)
```

The example binds the public split MOV. Use [] for no pins. Sorted pins cover whole consecutive instructions. The producer selects a deterministic form and checks the final bytes after layout. It does not search for alternative pin satisfactions. An incompatible pin rejects that candidate. Addresses include the exclusive end and must stay in one canonical 48-bit range. No address arithmetic wraps.

The CLI reports one compact (code detail status) record. Exit 0 means successful emission, 4 rejection, 5 unresolved and 6 I/O failure. OUT consists of code.bin, target.trc and map.trc. The hashes bind the supplied bytes including spelling. Positive contiguous spans use post PCs and 64 for setup. The owner of a fused sequence is the branch or return that consumes it. Other post PCs remain visible in the finite cuts. A fresh sibling directory is renamed on success. Use a trusted parent without concurrent writers, aliases, device paths or mount changes. Regular files must have one link. This is a private transaction, with no crash recovery or adversarial filesystem isolation.

## Selection and encoding

The library sequence is `plan(Inputs)?.select(Selection::Auto)?.seal()?.submit()?`. The established Bootstrap::interpret validates both source programs and binds the original image, including unreachable rows. Its 32 KiB and 250,000 step development budgets still apply inside the 4 MiB transport cap. Host budget failures are unresolved. Only the installed modules are executable by the compiler.

* `select.trame` lowers one validated row with the last-row predicate into at most 15 eight-byte records in a disjoint 128-byte write grant. Each record holds kind, width, destination, source and a little-endian u32 operand. The closed mapping lives in Inst::from_guest. The return pointer delimits completed records. The entry cannot read the scratch. The host owns prologue and labels.
* R8 through R11 contain four lanes each. For cell i the bank is 8 + floor(i/4), shift is 16 times (i mod 4). Copy RDI using a 32-bit write, zero the other banks. Each extracted operand is shifted and masked. A and B temporaries are RAX and RDX. With old and new projected to 16 bits, XORing the shifted difference old XOR new into the bank replaces exactly one lane. All reads precede the store. RAX, RDX and RCX receive independent projections from immutable banks on return. No move cycle can arise.
* `Auto` first tries a symbolic unsigned guard with two straight-line return arms. It propagates literals, copies and bound-minus-input values, requiring the active input bound to exclude subtraction underflow. `Packed` forces the general path. `ReverseCopy` requests the other register MOV direction on a matching guard. Neither source hashes nor fixture inputs participate in selection.
* For an unpinned single block ending in one return, `Auto` next tries a register selector. A backwards liveness pass removes unobserved pure writes. It retains all source and post rows for coverage and original ticks. EDI holds the input and ESI supplies the initial zero when needed. Live computed cells share R8D through R11D until the last use of each alias. The three dedicated return registers avoid copy cycles. Any control flow outside the guard or lack of a free scratch register retains the packed fallback. Pinned plans keep their previous selection.
* Arithmetic modulo 2^32, bitwise operations and left shift produce the correct low 16 bits even if the high bits are unknown values from prior arithmetic. Logical right shift, comparisons and whole-register returns consume exact zero-extended values. A register tracked as potentially wide is projected with `movzx r32,r16` at these uses. Both input operands remain defined. The checker still replays all 65,536 inputs and all 64 bits of each return. The selector adds no stack, spill memory or executable mapping.
* `pack.trame` places REX.W/R/B, low-byte prefixes, opcode bytes, ModRM and little-endian immediate fields in a u64 and returns the length. Modes 0, 1, 2 mean no register field, register-direct ModRM and opcode plus register. The Rust bridge supplies the opcode table, operand direction and field constraints. Both modules have explicit signatures in guest.rs, no imports, and a 1,024-step limit per invocation. Cached definitions are immutable. Each run has fresh state.
* Layout uses fixed rel32 for general selection and checked rel8 for the bounded guard. A placeholder pass determines offsets. The second pass computes target minus next instruction in wide signed arithmetic and verifies unchanged length. Each edge must be forward to a boundary or the unique end.

Public `encode_rr(op: &str, width: u8, dst: u8, src: u8) -> Result<Vec<u8>, String>` accepts mov/add/sub/and/or/xor/cmp/test/imul, widths 32 and 64, architectural registers 0 through 15, destination first. `branch(cc: Option<u8>, delta: i32) -> Result<Vec<u8>, String>` emits E9 or 0F 80..8F followed by signed rel32. Both are pure, with separate M2 policy. Pass the functions as pointers to packet 07. The two checkers must remain independent.

## Evidence and limits

Submission::evidence() and cut(i) return compact bytes. The example saves them outside OUT. Typed records give mnemonic, form, width and operands. Labels map post PC to target index and byte offset. Fixups give instruction index, destination index, next byte, destination byte, displacement width and forward delta. Lanes give cell, register and shift. The guard keeps only RDI live until return materialization. The state checker propagates definite byte and full definitions by intersection and requires an adjacent dominating flag producer. A 32-bit write defines all bits. SETcc defines just the low byte. All allowed writes are inventoried. Non-arithmetic flags are untouched.

The stage order is source, preopt (identity), postopt, typed target and decoded binary. Each first-witness pair holds the smallest ordinary/fallthrough and zero/taken inputs, with null for an inapplicable slot. All sites and both outcomes must execute. A complete acyclic history follows uniquely from its ordered branch outcomes. Equal adjacent histories are grouped into inclusive ranges. Each cut stores original tags 0 next, 1 zero, 2 nonzero, 3 jump, 4 return, plus post history and native triples. Only original steps charge ticks. Empty events are mandatory. The output comparison uses all 64 bits. No circuit, faults, instruction timings or hardware measurements are claimed. The producer's diagnostic decoder, execution model and reports are fallible development controls. Formal chapter 15 requests, independent decoding, checked correspondence, authenticated proof and publication remain external.

## Port boundaries

The typed scalar machine has no file-open, directory commit or process operation. The rejected open_file module in the registry test is a minimal probe. It also lacks host-owned variable-length vectors and a built-in compact record or SHA-256 service. Fixed grants, typed signatures, file services and the existing compact and hash libraries isolate those responsibilities. A future Trame port can replace the symbolic guard pass, relocation pass and diagnostic replay individually. The three selection strategies, displacement endpoints, public mutations, all-register byte control, closed-directory tests and path histories supply parity checks. These passes remain Rust stage zero. The absence of high-level primitives does not establish that they cannot be ported with explicit buffers.

Run `cargo test --manifest-path bootstrap/rivo/x64/Cargo.toml --release --locked --offline --test peer leaf_costs -- --nocapture` to compare the packed and automatic selections. The five workloads cover integer bit-field extraction, wrapping polynomial arithmetic, aliased shifts, comparisons after wraparound and copy propagation. The counts measure actual encoded bytes and modeled target instructions per input. They do not measure elapsed time.

Set RIVO_VERIFY to an absolute peer executable and RIVO_VERIFY_SHA256 to its independently trusted digest. Set RIVO_CASE to a fresh absolute case path. The ignored installed_checker test uses separate arguments `check U OUT` by default, using the independent verifier CLI. Override RIVO_VERIFY_ARGS with a trusted whitespace-separated template containing U and OUT and optionally REPORT. No values are sourced from the subject. It requires success on the public split and the five unpinned leaves, plus rejection after separate code, target and map corruptions of the split. Run both tests with `--test peer -- --include-ignored --nocapture` in place of `--test peer leaf_costs -- --nocapture`. A passing fixture is never a hidden trial.
