# RIVO-04 · UM16 to A64

This is a private producer for the little-endian, fixed-base, register-only
`aarch64/1` profile in chapters 06 and 15. Run from the Trame repository root.
Use the normal checkout of the pinned tree with the locked producer dependencies.

```sh
export CARGO_TARGET_DIR="$PWD/.trame-build/rivo-arm"
M=bootstrap/rivo/arm/Cargo.toml
cargo build --manifest-path "$M" --release --locked --offline --bins --examples
"$CARGO_TARGET_DIR/release/rivo-arm" emit U OUT
"$CARGO_TARGET_DIR/release/examples/evidence" U EVIDENCE
```

Append .exe on Windows. The last line is an optional separate reconstruction.
Use fresh sibling directories under a private, quiescent parent controlled by
the trusted harness. Keep U immutable. Exclude concurrent writers, mount changes,
special devices and filesystem aliases. Supply explicit paths without `..`.
The reader checks each directory component, exact entry set, regular files,
links, input lengths, bytes and a second snapshot. Fresh installation stages
files in an exclusively created sibling, then renames that directory on the same
volume. Linux uses NOREPLACE and Windows cannot replace a directory by this
rename. This assumes ordinary local filesystem semantics, no hostile races or
power loss. It provides no production admission, durability or recovery protocol.

## Closed port

U contains four files. Both sources are exact compact `!u1` text. The original
is source.trame with matching source.um16 bytes. Supply post.trame explicitly,
even for identity. The fourth file, plan.trc, is an ordinary compact record.
For the public examples/split.trame, the following binds the branch.

```text
!1 (base '0000000000010000' format rivo.m2/1 pins [[8 a8000054]] profile aarch64/1)
```

Require a 16-digit lowercase hex string and an aligned, representable exclusive
end. Each pin is [offset hexString], in strictly increasing order without
overlap. The positive length and offset are multiples of four. Compare every
byte of the final region. A failure reports the first offending pin including
its offset and both encodings when present. The selector tries the packed
alternative on a folded pin conflict. A rejection applies to the candidates
tried, with no claim about the existence of other encodings.

OUT contains code.bin, target.trc and map.trc only. The first is raw executable
text for an identity loader with no continuation included. **Never invoke it
as an OS function.** The target rows give byte offsets, architectural names
and memory-order hex. The map binds the four exact input digests. Its spans
are [postPc begin endExclusive] with 64 reserved for the prologue. A fused
group is attributed to its first contributing row. See the separate symbolic
stream, fixups, eliminated post PCs and full logical paths for reconstruction.

Stdout is one compact record (code, detail, status). Exits are 0 ok, 4 reject,
5 unresolved and 6 io. The first source diagnostic includes the position
defined by encoder-01. The 4 MiB transport cap, 32 KiB interpreted source
limit and 250,000-step per-invocation budget of the existing compiler remain
distinct. Unsupported interpreter resources produce unresolved. No file
submitted in U supplies executable modules, system commands or tool paths.

## Selection and relocation

The development model rivo.arm.base/1 targets the base A64 integer subset
using DDI0487 M.c and its 2026-06 A64 collateral as reference. Only the
listed forms and explicit 16-bit mask are produced. The 2026-12 A64 data
release is preview quality. The errata comparison is partial. No reviewed
processor-specific errata set or physical machine claim is included.

Bootstrap::interpret compiles each exact source on the installed typed machine.
Its all-row validation includes nonexecuted rows and forward-only successors.
Only its validated four-byte words (header removed) can enter arm.trame.
The compile-time bytes, module name, declaration count, entry names, signature
registry in src/guest.rs, type check and isolated grants define the installation.
The four entry contracts take (input pointer, element count, output pointer)
and return the number of completed elements. Every call starts with fresh state.
Faults discard the entire private grant.

* fold recognizes two terminating straight-line successors of a test of input
  versus a literal. It walks values through assignments, independent of cell
  names, bound, input bytes and return permutation. Abstract values 0..65535
  are literals, 65536 is the original input and 65537 is bound minus input.
  Sentinel 65538 disables subtraction recognition. The difference is admitted
  only along the successful unsigned <=, < or == edge, which precludes borrow.
  Sixteen scratch words at offsets 80..207 are initialized and reset between
  arms. Zero returned rows requests ordinary selection. Ten returned rows use
  W3 for the bound and read the original W0 before replacing it. The compare
  feeds an adjacent inverse B.cond. All other source shapes use lower.
* lower maps cell c to X(3 + c/4), bits 16(c mod 4) through 16(c mod 4)+15.
  ORR W3,WZR,W0 and three MOVZ zeroes define every bit before a merge.
  UBFM X with r=16j, s=r+15 extracts a zero-extended lane. BFM X with
  r=(-16j mod 64), s=15 writes precisely that lane. All operands are extracted
  into W7 and W8 before merging W9. Each packed cell is therefore preserved
  across every alias partition except the intended write. Parallel returns
  extract from X3..6 into disjoint X0..2, including repeats. Early returns
  jump to the unique end. No register spill, CPU stack, data access or helper
  exists in the region.
* resolve indexes group starts in a 65-word table after the private output.
  It writes the exclusive end separately, skips prologue owners and fixes
  all branch descriptors in a second pass. Uninitialized label reads fault.
  Rust independently derives first occurrences while projecting the span
  ledger and compares every resolved descriptor before assembly.
* assemble receives resolved descriptors and writes u32s with the machine's
  explicit little-endian store. A descriptor is eight bytes in order, tag, d,
  n, m, imm16 LE, owner16 LE. Op in src/isa.rs defines the tags. For register
  forms d,n,m are Rd,Rn,Rm, MADD fixes Ra=WZR. MOVZ uses imm with hw=0.
  Bitfields and AND-immediate use imm as immr and m as imms. N is one for
  X bitfields and zero for W forms. CSINC holds the inverted condition in imm.
  CBZ uses d as Rt and B.cond uses d as condition. Branch imm names a post PC
  or 64 for the exclusive end, resolved to a byte offset before assembly.
  Unused fields are zero. No assembled byte is supplied to the guest.

Layout has fixed widths. Resolve labels to the first instruction of a group.
There are at most 4+5×64 instructions and at most 1,296 bytes. Check signed
19/26-bit limits on (destination − branch PC)/4 in widened arithmetic,
including both alignment checks, before narrowing. Acyclic M2 admits only
positive differences, so the guest subtracts then shifts by two. Signed
negative extremes are exercised separately. No instruction depends on the
chosen base once the loaded range has been checked.

W writes clear high halves. ADD, SUB and MADD are computed modulo 2^32
then masked with AND #65535 (N=0, immr=0, imms=15). Low 16 bits commute
with reduction modulo 2^32. UBFM W uses (s,31) for right shift and
((-s mod 32),31-s) for left, including s=0. Only SUBS writes flags.
CSINC Wd,WZR,WZR uses HS, HI or NE so its increment yields exactly LO,
LS or EQ respectively. NZCV never crosses a call or intervening writer.
ZR is valid only in the selected operand classes. The logical immediate
destination is always W9, never the SP encoding. The producer's restricted
byte reader rejects noncanonical and unsupported forms, including reserved
fields. A forward pass intersects guaranteed whole-register and NZCV
definitions at every join. It checks all implicit reads, including the old
BFM destination. Writes are confined to X0..15 and NZCV. The VM neither
models nor modifies protected state outside this set.

## Evidence and limits

Run the evidence example on the same immutable U and check all three output
hashes before consuming evidence.trc and the ordered cuts-NNNN.trc shards.
Each shard covers at most 128 inclusive intervals. Adjacent equal paths are
coalesced, with distinct tags retained even when both successors coincide.
The original rows contain [lo hi sourceSteps postSteps sourceTicks].
Preopt is the exact original machine image with the source path checked for
identity. postTarget and targetBinary carry the chapter 15 five-column
projection. Native locations are indices then byte offsets. Each report's
hits are [location tag count smallestInput] with 0 next, 1 taken, 2 fallthrough,
3 jump and 4 return or end. The writes mask uses bit i for Xi and bit 16
for NZCV. Fixups are [branchByte postLabel destinationByte]. Cost is unmeasured.

The producer runs all 65,536 inputs across source, preopt, postopt, symbolic
target and decoded image. It compares all 64 bits of every output, checks
reachable sites and both outcomes and retains original logical ticks including
ret. The pure source has no other I/O effects. A postopt path can be shorter.
The physical instruction count never determines logical time. The two native
runs use different scratch poisons after the structural independence check.
The stage models share producer code. This is diagnostic evidence only.
A separately authorized checker must recover and verify the actual loaded
semantics, observations, cuts, model, image and typed artifact independently.
A positive private invocation grants no chapter 15 or 18 verdict.

The VM has bounded pointer grants and no ambient file, process or hashing
services. Rust handles those services, strict ordinary record projection,
layout cross-checks and evidence collection. The isolated host replay keeps the
65,536-input screen outside the guest fuel bound. Even a one-step replay
loop with four completed operations per input exceeds 250,000 steps. The
canonical UM16 producer in tests, independently decoded operands, exact
hand-assembled regression and optional LLVM test are controls for future
ports. No runtime assembly, Node oracle, generated Rust backend or checker
internal is used.

## Process checks

With the environment and build above, run these additional commands on the
reference host. In PowerShell set variables via $env:NAME, use full executable
paths and obtain digests with Get-FileHash. The external LLVM directory must
contain llc, llvm-objcopy and llvm-objdump with AArch64 support. No tool path
comes from U.

```sh
cargo test --manifest-path "$M" --release --locked --offline
RIVO_LLVM_BIN=/trusted/llvm/bin cargo test --manifest-path "$M" --release --locked --offline --test port cross_llvm -- --ignored --nocapture
cargo test --manifest-path "$M" --release --locked --offline --test port real_hard_link -- --include-ignored
export RIVO_VERIFY="$CARGO_TARGET_DIR/release/examples/peer_double"
export RIVO_VERIFY_SHA256="$(sha256sum "$RIVO_VERIFY" | cut -d' ' -f1)"
cargo test --manifest-path "$M" --release --locked --offline --test port installed_peer -- --ignored --nocapture
```

The example double tests argv and response handling with an explicit public
digest. It supplies **no peer evidence**. For the actual combined test replace
both variables with the independently installed absolute path and externally
trusted lowercase digest, then repeat the last command. The packet supplies
no peer argv for 05. Integration uses `rivo-verify check U OUT`, separate
arguments, a compact three-field response and statuses 0 then 4. It first submits the
untouched public candidate and then a privately mutated copy of its code
in the disposable test directory. A missing peer leaves this check open.


## Chapter 15 producer records

The optional export also writes target-plan.trc, target-package.trc,
target-maps.trc, the seven ordered Stage records, typed.trc and their auxiliary
records. It binds the actual loaded pin bytes, essential ABI, fixed base,
identity loader, observations and code. Reference names resolve only in
the retained U, OUT and EVIDENCE snapshots. Use the complete byte count
and digest to resolve each role in a trusted store. Do not follow names
as arbitrary filesystem paths.

For each of four adjacent relations, its cut index lists the shards in
order and names one array within each. Concatenate those arrays. The
sourcePreopt and preoptPost rows supply original and optimized UM16 paths
with actual return register labels. The postTarget and targetBinary rows
use the native ABI labels. This indexing keeps records within the transport
limit for alternating paths. The finite replay references specify obligations
and witnesses. A checker must independently reconstruct every interval and
approve the versioned extension syntax and semantics before use.

handoff.trc records unresolved obligations. A coordinator still needs to
bind the authorized run, objective, history, contract, review, model and
tools into trame.target-request/1, resolve the seven Stage values from the
listed references, and obtain an independent check. U contains none of those
authority records. The export never fabricates them, a proof verdict or an
approval. The three closed OUT files have the same shapes with or without
this optional export.
