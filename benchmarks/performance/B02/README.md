# B02 · Windows x64 Rust controls

Seven development controls reproduce all 110 [B01](../B01/README.md)
workload shapes in two invocation forms with two changing inputs apiece
(3,080 exact-result checks). Extra sizes are disjoint proxies, not sealed
sizes. These are dry runs, not qualified P02 boundary measurements.
Do not use the historical checksum executable or the checked-cost build
as a substitute for the fastest valid full-result control.

## Builds and code quality

[Pins](pins.trc) bind the sources, tools, profiles, executable bytes,
complete linked disassemblies and imports. Variant fields are ID, CPU
policy, codegen units, LTO, overflow checks, PE bytes and the three SHA-256
identities. The separate incumbent section refers to the unchanged
[P03](../P03/README.md) executable/source closure: rustc 1.99.1, LLVM 23.1.1,
opt-level 3, one codegen unit, panic abort, +popcnt. Its mixed-language
driver emits checksums and has an older timing boundary; no B01 timing
credit transfers.

New builds use rustc 1.98.1 and its LLVM 22.1.8 tools, MSVC linker
14.44.35228.0 and Windows SDK 10.0.26100.0 on the Ryzen AI Z2 Extreme
(Windows build 26300). All use opt-level 3, panic abort, `/Brepro`, no
debuginfo and the MSVC ABI. The wrapper is built at x86-64 baseline. It
checks CPU and OS vector state before entering the separately compiled
kernels, including for the +popcnt variant; no silent host downgrade.
Kernels use x86-64-v3 or baseline +popcnt. No Rust IR feeds the direct
LLVM control. The local build inventory pins the actual Rust libraries,
MSVC and SDK library inputs and executable tool bytes.

[Listings](listings.tsv) compare linked instruction counts and binary
size, plus build durations from the two-worker build (not clean compile
benchmarks). In the thin-LTO PE, the first-match body uses `vpcmpeqq` /
`vmovmskpd` at VA 0x140007c00/06. The prefix uses `vpcmpeqb` /
`vpmovmskb` at 0x1400094d6/e2. Both read only complete in-bounds lanes at
natural alignment and fall back for the scalar tail; the +popcnt build
uses scalar scans. Count uses nibble shuffles and a POPCNT tail; stencil
packs widened interior sums with `vpackusdw` and handles the edges
separately. The frontier preserves first ties at unsigned MAX and
returns the empty triple without a sentinel collision. Collection and
ordered queries are real data-dependent operations, not input-pattern
formulas. File imports include create, read, write, flush and close.
The inventory found no ZMM or mask-register operands; this scan does
not by itself qualify every reachable library path for P02.

One and eight codegen units without LTO gave identical PE size and the
same listed instruction counts. Thin LTO reduced PE bytes by 2,560 and
fat LTO by 13,824 versus one-unit/no-LTO. Profile training was separate
from both the replay and prepared timing requests; it covered all 110
development shapes, two inputs each. Merged LLVM counters include 221
wrapper entries (220 requests plus admission). Thin-LTO PGO reduced PE
bytes by 1,536 compared with untrained thin LTO; retain both. The
overflow-checked thin build changes some vectorization and is a
**checked-cost diagnostic**: client obligations are unchanged, but
arithmetic uses Rust overflow checks in addition to the baseline's
slice/shape checks. It is not a TrameVM fuel/site/trace implementation.

No elapsed-time ranking was made. `quiet CLAIM` refused B02 because it
has no live timing reservation. The prepared development comparison
was not executed. Keep the valid alternatives for B07/B08 selection
under the common boundary; neither a size delta nor a variant's name
selects the denominator.

## Development interface

B04 owns the common outer transport, process and clock. The local
single-round entry is `control KIND N Q RESIDUE` with exact stdin
payload and full stdout result. Use little-endian u64 words except
prefix bytes and compute u16 pixels. Q is operation count for
collections, query count for scans/page, one for word/count clients,
and row count for compute (17 in the matrix). Ordinary arrays are
aligned to 0 modulo 32; extras use the B01 residue. Word and byte
input arrays are copied from framing into bounded initialized slices.
The collection caller owns a zeroed aligned grant of n, n, 3(n+1) or
7n words for deque, heap, hash or AVL respectively. The kernel checks
exact collection grant length and residue. Hash uses folded
multiplicative probing with tombstones; AVL uses key, value, left,
right, height, size and reserved word, with freed slots linked for
reuse. Indices never escape. Scratch initialization, copies and
receipt encoding are chargeable; no workload result survives a round.

| Kind | Payload | Output in operation order |
|---|---|---|
| deque, heap | Q pairs (op,value): 0 push, 1 pop, 2 heap peek; unused fields zero | (status,len,value) |
| hash_map, avl | Q triples (op,key,value): 0 put, 1 get, 2 remove, 3 hash clear, 4 AVL rank, 5 AVL select (index in key), 6 AVL lower bound; unused fields zero | Hash: (status,added,old), (status,value), (status,value), (status) respectively. AVL: (status,len,old), (status,key,value), (status,len,removed), (status,rank), (status,key,value), (status,key,value) |
| bit operations, count | N words | N widened results, or the sum for count |
| find | N words, Q keys | (miss,N,index), where miss uses index N |
| choose | Q consecutive pairs of N-word distance and state arrays | (found,index,distance), empty is (0,0,0) |
| skip_horizontal | Q N-byte inputs | first non-horizontal index, or N |
| bound | 68 words, then Q (key,mode) pairs | rank, mode 0 lower or mode 1 upper |
| compute | Q rows of N u16 pixels | same shape and width |

Collection status 0 succeeds, 1 is empty/missing and 2 is full; read
failures report zero payload. `control file INPUT OUTPUT` reads through
EOF and checks the length before create-new output. It writes every
square as u32 little-endian, flushes, syncs and closes before returning
the u64 record count. Exit 2 rejects shape, 3 invalid input, 4 host I/O
before fresh output is opened, 5 possibly incomplete output and 6
unsupported ISA. An incomplete file is never a successful delivery.
The private dev-block and dev-files commands repeat rounds in one
process with fresh grants and destinations. Their products were replayed
but they are not the P02 resident timing interface.

## Reproduction and limits

[Cells](cells.tsv) binds the two development inputs and expected output
bytes for every shape. All seven replayed on both wrapper forms; hashes
were recorded **after** exact byte comparisons, not used as the
acceptance condition. File digests are for the complete destination
(record counts checked separately). Prefix, stencil and file outputs
were also derived from the previously reviewed B01 vector evaluator;
other generated rows use author-written development expectations and
published exact vectors. A separate reviewer must derive expectations
without using candidate answers; public vectors do not establish
independence for every generated row or private confirmation custody.

Additional checks per executable: published toy results, collection
overflow/empty and churn cases, truncation, suffix, invalid opcode/mode,
wrong dimensions or residue, odd/oversized input files, an existing
destination and fabricated full outputs (including a same-sum image).
The checked build also exercised actual buffer residues and injected
short transfers, flush and sync failures. OS-level flush/close failure
and denied hardware admission were not reproduced on this host.

The private `b02-51` handoff retains the pinned source and exact
commands, listings and development evidence. Use the private
`build.py base`, `dev.py train`, `build.py pgo`, `dev.py verify` and
`replay.py` entry points; pass a fresh output directory and do not
give the oracle author the producer sources or its verdict.
No Trame build inputs changed; C0–C3 and the installation replay are
unaffected. No final P02 calibration, independent LLVM comparison,
confirmation, parity or release claim.
