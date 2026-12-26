# Closed Linux process · development contract 1

This is a producer contract and public handoff, **not** an independent
verdict. Only the local development command selects this product. There
is no host toolchain, libc, SDK, linker, FFI, unwind support, library,
interpreter, dynamic linking, TLS, arguments, inherited input, trace I/O
or installation/export authority. One thread. The OS service is exit only.
The [campaign plan](../../../../../bootstrap/verify/cross.trc) is frozen
with the selected compiler inputs.

## Selection and original binding

* `build SOURCE --target linux-x64-c/1 --out NEW` (tag 40, machine 62).
  Or `build SOURCE --target linux-arm64-c/1 --out NEW` (tag 41, machine 183).
  No options or aliases. Commands 17–33 are not build tags. Development
  extensions are outside the client selection; legacy names and numeric
  identities, the finite region profiles and WinBuildV1 are unchanged.
* `check DIR --expect PIN` and `replay DIR --out NEW --expect PIN`
  require the original external manifest SHA-256 (lowercase hexadecimal).
  The pin is a caller trust input, not a proof. Compare original members
  and freshly derived bytes before publishing a replay. Retain the source
  binding separately; do not extract a new trust input from a suspect copy.
  Never execute a payload during build, check or replay.
* Exact directory of **twelve** files. Manifest order: `sources.bin`
  (concatenation), `lengths.bin` (one positive LE u64 byte length per part),
  `linked.trame`, `code.words` (TCODE01), `sites.tsv`, `origins.bin`,
  `map.bin`, `program`, `build.bin`, `input.trc`, `target.trc`, then
  `manifest.trc`. Do not change the eleven-member historical reader.
  The manifest uses the existing exact file-row encoding over the first
  eleven members, then `] format trame.elf/1 target PROFILE)`. No newline.
  Target record: `!1 (format trame.closed/1 id 40 profile linux-x64-c/1 mode 365)`.
  Or `!1 (format trame.closed/1 id 41 profile linux-arm64-c/1 mode 365)`.
  Mode means 0555 on the receiving evaluator, not Windows permissions.
  No target substitution. Unknown versions, counts, IDs, extra fields,
  mismatched profile, spelling, length, order or byte must fail.
* Input is the original ordered trame.sources/1 descriptor, including all
  whitespace, names and pins, or `!1 (format trame.single/1)` for a single
  physical module. Use the existing relative paths; no duplicate or
  case-alias paths. The last module selects the root. Resolve contracts
  against earlier definitions only. Validate every original and the
  complete linked source, including unused functions and both arms.
  The work buffers, site and origin formats are as for the original
  [driver](driver.trame). Build words: linked bytes, code **words**,
  site bytes, origin bytes, map bytes, file bytes, numeric tag. Map rows:
  TCODE word PC, original module (zero based), original byte start and
  exclusive end, opcode, file start, exclusive end, false-arm start or 0.
  Each field LE u64. No host paths, times, random values or mutable pins.

## Reproduce the ordered input

The [Programs group](../../../../../bootstrap/verify/CROSS.md) creates
`recovery/xc-choose.trc` from the exact public [halve](cases/native/halve.trame)
and [choose](cases/native/choose.trame) bytes. To try the development
compiler manually, work in a **separate** empty directory. Copy those
two files there unchanged, preserving their paths relative to the repo
root. Create `choose.trc` there with the following ASCII line (no BOM or
final newline), checking both SHA-256 values first. Never edit a campaign
session to try another build.

```text
!1 (format trame.sources/1 modules [[progress/provisional/self-host/compiler-01/work/cases/native/halve.trame '560ad6a350ee81eddaaffba91c8afa6b5ee00de9cf01a50f9ddceb100ed16c57'] [progress/provisional/self-host/compiler-01/work/cases/native/choose.trame '9b54d5898cbad11a4ed1ab8cb360960fbc93a6f90a0a45625677f90b34131d0d']])
```

```text
tramec-native build choose.trc --target linux-x64-c/1 --out intel
tramec-native build choose.trc --target linux-arm64-c/1 --out arm
```

Keep each reported manifest pin with its target and original files. Use the
`check` and `replay` commands above with that pin and fresh replay paths.
Only an explicitly admitted evaluator may run a sealed product.

## Limits and semantics

At most 256 modules, 4 MiB each for combined source, descriptor, linked
source, code, sites and origins; 16 MiB map, 64 MiB payload including
padding. Workspace for preparation: 12,583,104 u64 words. Entry [] → [u32].
Refuse WinBuildV1, WinFilesV1, WinClientV1, WinRequestV1, WinPlayerV1
and WinSubmitV1 roles anywhere. No service imports, effects or pins.
After the source checks, require a complete typed TCODE01 walk; no
unchecked use of offsets. Types 1,3,5,6 (bool,u8,u32,u64); literals and
locals only. Tags 3 ret, 4 go, 5 if, 8 checked u32 add, 9 checked u64
sub, 17 u32 lsr by u8, 23 unsigned u64 lt and 33 internal direct call.
The qualified call carries the function ordinal; every other operation
above is unqualified. No signed or 128-bit operations.

One tick per completed site, no tick on fault. Test fuel (initial 65,536)
first. Stage transfers in order before writes; calls check frame space
then tuple storage, scalar sites check storage then arithmetic. Storage
faults before logical commit. No visible partial destination or call.
At most 256 live frames including root, 65,536 live register cells
and 256 cells per tuple. Each cell has two LE u64 halves with unused bits
zero. Data is fresh zero-filled storage: G+0 fault word (initially 0),
+8 exclusive register bound, +0x2000 transfer X, +0x3000 frames (saved V,
continuation), +0x10000 register area V. F points past the top frame.
No native stack access, hidden allocation or external writes. Calls
advance V by the caller's live local count times 16. Returns copy into
that base then restore V; root returns to a terminal adapter with the
full u32 in X. On faults preserve current TCODE word, remaining fuel
and kind (2 limit, 3 storage, 10 integer, 11 shift) separately from the
process exit. Exit low byte on success, 5 on fault. Never use an exit
code as a logical observation or coverage witness.

## ELF64

Use [gABI ELF 4.3 draft §7](https://gabi.xinuos.com/elf/07-pheader.html),
Linux v6.12 UAPI ELF and syscall numbers, and the ISA notes below as
the producer baseline. Record the actual runner and loader independently.
4 KiB pages only. LE, ELFCLASS64, System V OSABI 0, version 1, ET_EXEC,
e_machine per profile, entry 0x401000, e_phoff 64, e_ehsize 64,
e_phentsize 56, e_phnum 4. No section table, flags or other headers.
Zero all unspecified fields and padding. No relocations. Let D be the
last site's exclusive end rounded up to 4096. Check lengths, offsets,
alignment, address space and destination reach before sealing. File size
D. For the three PT_LOADs p_vaddr=p_paddr=0x400000+offset, p_align=4096.

| order | type | flags | offset | filesz | memsz |
|---|---|---|---:|---:|---:|
| 0 | LOAD | R | 0 | 4096 | 4096 |
| 1 | LOAD | RX | 4096 | end−4096 | end−4096 |
| 2 | LOAD | RW | D | 0 | 0x110000 |
| 3 | GNU_STACK | RW | 0 | 0 | 0 |

GNU_STACK type 0x6474e551, align 16, addresses zero. No WX page.
Map order follows all functions, blocks and sites without gaps starting
at file offset 0x1100. Two passes must agree on every interval and arm.
Helper starts: entry 0x1000, return 0x1080, faults 2/3/10/11 at 0x1090,
0x10a0, 0x10b0, 0x10c0 respectively, common fault exit 0x10d0. Padding
is not an entry. Resolve branches only to typed destinations, including
the next site for a continuation, never an arbitrary byte.

### linux-x64-c/1

Baseline x86-64, no extensions. [psABI revision e1ce098](https://gitlab.com/x86-psABIs/x86-64-ABI/-/tree/e1ce098331da5dbd66e1ffc74162380bcc213236)
for process entry, **not** a foreign call ABI. Keep RSP unchanged.
Exit: EAX=60, EDI=status, SYSCALL, no fallthrough; RCX and R11 clobbered.
Initialize DF with CLD. LEA RIP-relative G=R15 and root continuation,
X=R13, V=R14, F=R12=G+0x3010. Initialize register end, fault and synthetic
root frame explicitly. EBX fuel, EBP current PC. MOV, LEA, TEST, CMP,
XOR and direct near JMP/Jcc; all rel32 offsets measured after the field,
within the 64 MiB file and bounded data model. For operand pairs, staging
and writes use the [scalar cell forms](TARGET.md#closed-program) only.
RAX/RDX and RCX/R8 hold zero-extended pairs. No Windows address, service,
trace test or event call. Guard writes with LEA R11 exclusive end,
CMP [G+8], JA storage. Nonempty transfers copy X to V using RSI/RDI,
ECX=2×cells, REP MOVSQ. Commit is DEC RBX. Distinct edge sequences
remain distinct even with the same destination. Calls save V and
RIP-relative continuation, advance F and V; return pops the frame and
jumps through its saved continuation. Arithmetic forms: ADD EAX,ECX or
SUB RAX,RCX then JC integer; CMP ECX,32 then JAE shift before SHR EAX,CL;
CMP RAX,RCX then SETB AL and MOVZX EAX,AL. Zero high halves.
All live flags are defined at their point of use; other incoming state
must be proved irrelevant, not assumed zero.

### linux-arm64-c/1

AArch64 little-endian, Armv8.0-A A64 base integer instructions, **4 KiB
pages only**, EM_AARCH64. Pin [Arm DDI 0602 (2024-12)](https://developer.arm.com/documentation/ddi0602/2024-12/),
[AAELF64 and AAPCS64 2025Q1](https://github.com/ARM-software/abi-aa/releases/tag/2025Q1)
and the Linux v6.12 generic UAPI. No extensions, veneers, literal pools,
external ABI calls or platform-specific registers. Leave X18, X29, X30
and the 16-byte aligned process SP untouched. X19=G, X20=X, X21=V,
X22=register bound, X23=F, X24=G+0x4000 (frame bound), X25=fuel,
X26=current PC. Initialize the fault, bound and synthetic root frame
explicitly. X0 and X1 hold zero-extended low halves; X9 is an exclusive
end, X10 a local address and X11 a continuation. Every W write clears
bits 32–63. High halves in memory are zero; loads need only the low half.
Little-endian aligned 64-bit LDR/STR and STP/LDP, ADD/SUB (X), no native
stack spills. MOVZ and MOVK use two W instructions for addresses, PC
and offsets, four X instructions for values; no unreachable high bits.
The file and workspace limits keep every address below 2³².

Every instruction and branch target is four-byte aligned. Direct B uses
(target − address of B) / 4 in signed imm26 (−2²⁷ to 2²⁷−4 bytes).
Conditional transfers use B.cond +8 to skip one B. Only consume freshly
defined flags. Test X25 against zero before any effects; commit by
subtracting one. Stage in X, guard X21 + 16×count ≤ X22 (add live
locals to count on calls), then copy with scaled offsets ≤4088. For
calls first require F < X24, store V and absolute continuation at F,
advance F and V and branch directly. Pop, restore and BR X11 on return.
Transfers never depend on the caller's link register. ADD uses ADDS W
and faults on carry; SUB uses SUBS X and faults on borrow. LSR uses
LSRV W only after checking the count <32. LT uses CMP X and CSET W,LO.
Scalar writes use STP X0,XZR at [X9,−16]. Success loads the low byte
with LDRB W0,[X20]. Faults store the kind (STR W0,[X19]) and select
W0=5. Exit via W8=93, SVC #0. No continuation after termination.

## Evidence boundary

The checker owner must bind externally supplied originals and independently
reconstruct loader ranges, instruction forms, initial-state independence,
all commits, arms, calls, continuations, faults, progress and terminal
observations from the original **and** replay. Producer determinism and
private evaluator observations are separate. The literal-true choose
has no admissible false-arm hit. No coverage waiver, installation,
protected check, performance qualification or release follows.
