# Windows ARM64 · closed development contract 1

Use the [same two originals and ordered descriptor](LINUX.md#reproduce-the-ordered-input).
In an empty work area:

```text
tramec-native build choose.trc --target win-arm64-c/1 --out arm
tramec-native check arm --expect PIN
tramec-native replay arm --out fresh --expect PIN
```

Substitute the external manifest digest (lowercase SHA-256). No command
executes the application. This is a private producer, not an installed
toolchain, library, ARM64EC or MSVC target. No SDK, system linker or
assembler is used. Use the existing [private campaign](../../../../../bootstrap/verify/CROSS.md)
for workloads, evaluator admission and status, not the protected route.

## Contract

* Exact profile `win-arm64-c/1`, tag **70**. Reuse the [closed scalar
  subset](LINUX.md), original source binding, twelve-member ordering,
  limits, fault priority, ticks and maps. No folded or scanned I/O:
  also refuse the FoldBytesV1 and ScanBytesV1 roles anywhere. Use
  `program.exe` instead of `program`, manifest `trame.woa/1` and
  `target.trc` exactly `!1 (format trame.closed/1 id 70 profile win-arm64-c/1)`.
  No ELF permissions, callbacks, arguments, inherited input, exception
  handling, tracing or environment access. A successful root supplies
  a single u32; pass its **low byte** to ExitProcess. On fault store the
  kind and instead pass 5. Exit status cannot establish the logical value.
* Windows on Arm, 64-bit little-endian, 4 KiB pages, ARMv8-A base integer
  instructions. Use the [A64 ISA revision](LINUX.md#linux-arm64-c1),
  Microsoft [ARM64 conventions](https://learn.microsoft.com/en-us/cpp/build/arm64-windows-abi-conventions?view=msvc-170),
  [exception rules](https://learn.microsoft.com/en-us/cpp/build/arm64-exception-handling?view=msvc-170#pdata-records),
  [PE format](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format)
  and [ExitProcess](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-exitprocess).
  The platform entry is a single **leaf**. Leave SP (16-byte aligned),
  X18, X19–X30 and SIMD state untouched. No native calls, spills or
  prologue: omit the exception directory, .pdata and .xdata. All
  logical calls use explicit checked frames and ordinary branches. The
  only external transfer is the terminal tail branch to the resolved
  function. A stack change, link-register write or use of a saved register
  invalidates this unwind contract.
* PE32+ console, preferred base 0x140000000, machine 0xaa64, file and
  section alignment 4096. NX, dynamic base and high entropy. Header at
  file offset 128, headers page R. All backed RVAs equal file offsets.
  Page 1 .rdata R, .text RX starting at E=8192, .data RW zero fill at
  the page-rounded file end G for 0x110000 bytes. No overlays, mutable
  code, shared sections, delay imports, other relocations, TLS or
  extra data directories. Import directory: 40 bytes at 4096, one
  KERNEL32.dll name at 4224, ILT 4352, IAT 4608, hint 0 and ExitProcess
  at 4864. Terminate descriptor, tables and names. The RVA 7168
  relocation block for page 4096 has size 12 and two DIR64 entries.
  Apply the load delta exactly once to both 64-bit pointers: RVA 7144
  to G, RVA 7152 to E+128. Resolve and protect the IAT before entry.
  Preserve the 64-bit address even when loaded above 4 GiB.
* Use X2=G, X3=staging (G+0x2000), X4=register base (G+0x10000),
  X5=exclusive bound (G+0x110000), X6=next frame (initial G+0x3010),
  X7=frame limit (G+0x4000), X8=remaining fuel, X12=current word PC.
  X0, X1, X9, X10, X11 as in Linux A64. Initialize these persistent
  values, fault storage and synthetic root frame without assuming initial
  GPRs or NZCV. W writes zero upper halves. Keep the 16-byte cell layout,
  high-half clearing, flag and commit discipline and signed imm26 rules.
  Use ADRP X11 and ADD X11,X11 for forward continuations, both at and to
  aligned instruction boundaries: target page minus instruction page in
  0..1048575, then unsigned target low 12 bits. No one-past-code returns.
  Compute using RVAs because every admitted load base is page aligned.
* Load both relocated addresses with 64-bit literal LDR. The root
  branch is at E+52, first site at E+256. Normal exit E+128,
  fuel, storage, arithmetic and shift helpers E+144,160,176,192.
  Fault handler E+208 stores W0 to G then selects W0=5. Common tail at
  E+216 uses literal LDR X16 of the IAT entry and BR X16. No fallthrough.

## Independent handoff

The checker owner must bind every original and both packages independently,
reconstruct every mapping and relocation from bytes, validate loader and
import assumptions, and prove the leaf discipline at **every** instruction,
including error paths. Recover the branch, staging and fault effects,
logical calls, returns and all unreachable-arm obligations. Do not copy
the producer's map or use a simulator as an instruction proof. Analyzer
coverage, matching Windows loader behavior, physical qualification,
installation and release are separate gates.
