# B03 - direct LLVM control 1

One Windows x64 DLL for the [B01](../B01/README.md) clients. Handwritten
IR from the client contracts and public examples, not compiler output,
translated Rust or a wrapper around another implementation. No opponent
artifacts or timings used. This is an **untimed development control**.
B04 supplies the common transport; B07 must check matched work and costs
before freezing any comparison. No Trame replay, custody, parity or
independent acceptance is claimed here.

## Rebuild and replay

[control.trc](control.trc) binds files as name, byte length, SHA-256.
Per [queue policy](../../../PERFORMANCE.md#worker) the experiment stays
local. Obtain the four `local` files and `Library/bin` with its notices
(`info/licenses`) from `private/B03` in the retained author worktree.
Use a fresh `private/B03` in the review worktree; verify pins first.
Do not run in the author's directory. Without these inputs hold the
comparison; Git alone does not include them.

AMD Ryzen AI Z2 Extreme, Windows x64. LLVM 19.1.7 optimized build
(conda-forge win-64 llvm-tools-19.1.7-h2a44499_0, libzlib-1.3.1-hcfcfb64_0,
zstd-1.5.7-hbeecb71_0), MSVC x64 link from VS 2022 Build Tools.
PowerShell 7.7 and CPython 3.12.16 via uv are only local test drivers,
not dependencies of Trame or the DLL. In that private directory run
`pwsh -NoProfile -File verify.ps1 replay` with a fresh alphanumeric tag.
It checks CPUID and OS AVX2 support, then runs this recipe in a fresh
directory with a byte copy of control.ll:

```text
opt -mtriple=x86_64-pc-windows-msvc -mcpu=x86-64-v3 -passes=default<O3> -verify-each control.ll -o opt.bc
llc -mtriple=x86_64-pc-windows-msvc -mcpu=x86-64-v3 -O3 -filetype=obj opt.bc -o control.obj
link /nologo /dll /noentry /nodefaultlib /Brepro /out:control.dll control.obj
```

From its listing subdirectory capture binary stdout of
`llvm-objdump -d --no-show-raw-insn --x86-asm-syntax=intel ../control.dll`
and `llvm-objdump -p ../control.dll` as listing.log and exports.log.
Compare **all** product and check pins; process success alone is not
a pin check. No static imports, two exports. Instruction witnesses
(hex RVAs, not source-level guesses):

* 234c wrap and subtract, 22c7 child loads and unsigned heap comparison,
  1f72 folded product and division before probing, 1842 recursive AVL
  descent and 1abc rotation link stores.
* 3623 POPCNT, 3863 TZCNT, 31f3 LZCNT, 332b nibble reversal shuffles,
  2f04 MOVBE, 395f-3976 packed count with scalar tail at 3a22.
* 2820 four-key equality and mask, 28e6 byte comparisons and movemask,
  2b90 state mask and unsigned distance selection, 29b0 page compares.
  1550 widened pixels, 15c6 rounded shift, 15dc pack. 3cab packed
  squares, 3cff scalar multiply, 3db3/3dd4/3ddd write, flush and close.

## ABI for matched replay

`i32 run(op,n,q,A,na,B,nb,Y,ny,S,ns)` uses Win64, pointers A/B/Y/S,
other arguments u64. Counts are exact element counts. A and B are
initialized read grants, Y write, S private zeroed read/write backing.
Unused pairs are null,0. Require disjoint live allocations, validated
rights, marks, domain, schedules and B01 residues **at the host boundary**;
never derive pointers or callbacks from packet data. Private backing
(including AVL links) is never serialized. Reset and cleanup are charged.
The DLL checks bounded dimensions, counts, nonempty pointers, address
wrap, natural alignment and operation codes. Return 0 for a delivered
batch, 1 for invalid arguments (discard entire batch, including any
partial writes). This is not a packet validator. Gate on full v3 before
loading; unsupported hosts have no downgrade.

All elements u64 except as noted. Positive n <= 65536; q positive.
Use B01 sizes and counts, not arbitrary values within the safety caps.

| op | n, q and input | Y |
| --- | --- | --- |
| 0..5 | n words A, q=1; popcount, trailing zeros, width, reverse bits, swap bytes, total popcount | n words except one for total |
| 6 | n words A, q keys B | q triples (miss,n,index or n) |
| 7 | q arrays of n distances A and states B | q triples (present,index,distance) |
| 8 | q strings of n bytes A | q lengths |
| 9 | n <= 60 keys at word 8 of 68-word A, q pairs B (key,upper) | q bounds |
| 10 | n <= 2048 columns, q <= 17 rows of u16 A | same shape u16 |
| 11..14 | deque, heap, hash, AVL; n <= 1024, q <= 8192 command triples A | q result quads |

For 6..9 q <= 128. Arrays are contiguous; use separate q=1 calls in
order for the four odd-stride extra choose/prefix inputs so each has
its own prescribed residue. No alignment padding is read. For 11..14
S holds n, n, 3(n+1), 7n words respectively. Each call starts empty.
Commands are (code,key or priority or index,value), zero unused fields.
Codes: 0 initial hash clear, 1 push/put, 2 peek/get, 3 pop/remove,
4 rank, 5 select, 6 lower bound. No implicit inserts or skipped misses.
Status 0 succeeds, 1 empty/missing, 2 full. Return in command order:

* Deque/heap: (status,length,value,0), including pushed value.
* Hash: (status,added,old or returned value,0); clear yields zeros.
* AVL: (status,returned key,value or rank,length); key only for
  get/select/bound. New puts and missing payloads return zero.

`i64 squares(src,dst,input,ni,output,no,api)` takes two valid UTF-16
NUL-terminated paths, two disjoint byte workspaces with u64 sizes
131135 and 262268, and a trusted pointer table in order CreateFileW,
ReadFile, WriteFile, FlushFileBuffers, CloseHandle (synchronous Win32).
Use an immutable ordinary input file and a fresh destination. Return
record count, -1 invalid length, -2 host failure before output creation,
-3 incomplete destination (retain and report), -4 invalid workspace.
Read through EOF, saturating at one excess byte and draining into
workspace; reject before create. Retry positive short transfers, fail
zero-progress writes. No success before flush and close.

## Bounds and checks

No source noalias, inbounds, nowrap, poison or undefined-zero promises.
All dynamic element products follow dimension caps; largest q*n scan
has 128*65536 elements. Word shifts are fixed; zero counts defined.
Full 4-word/32-byte groups only, scalar remainders. Minimum distance and
first index reduce separately with an absent index above every valid
one, including when every distance is maximum. Image edges replicate
before indexing; interior reads x-1 through x+1 only. Numerator at most
524284. File squares fit u32. Hash probes stop at a virgin slot or one
cycle; reuse a tombstone only after checking for updates. Heap reads
a right child only if present. AVL takes nodes from its bounded free
list, repairs heights and subtree counts after mutations and rotations,
and never uses a supplied node ID.

Check records give suite, calls, rejected calls and SHA-256 of concatenated
successful observations (original A, B and full Y bytes for memory,
delivered destination bytes for files). These are **author regressions**:
before each valid call derive results using scalar operations, independent
containers, sorted keys, bisect, heap and byte conversions. Compare bytes
directly, not by digest. No reuse of results by the control.

* rows: all r0..r98 and disjoint extra proxies (sizes in matrix order):
  113,145,529,273,545,545,1057,4129,13,65535,1057 (file in files).
* edge: [public examples](../B01/vectors.trc), protected end pages,
  canaries, lengths 1..69, zero, unsigned extremes, cross-lane ties,
  duplicate endpoints, empty/full containers, tombstone reuse and mixed
  mutations. Reject unknown operations, illegal modes, short counts,
  null or misaligned nonempty grants and out-of-range dimensions.
* files: real files including empty and odd, oversized even input,
  short workspace, missing input, existing destination, successful short
  transfers, failed read/write, stalled write, flush and both close
  failures. Fault callbacks instrument actual handles.

Initial verification refused two switch-edge PHIs; use unique loop
preheaders. The next run exposed a missing u32 test packer. Fixed both;
also moved dispatch outside the word loops, used four independent
minimum lanes and split image edges for vectorization. Two final builds reproduced the product pins. The final
expanded suites ran concurrently after link. No timing, strongest-variant
selection or certification follows from these checks.
