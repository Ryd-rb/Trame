# Windows x64 development translation, version 1

The artifact is a PE32+ console program. All multibyte fields are little
endian. The checked representation is TCODE01 plus its site table and
original source spans. No target routine fetches or interprets TCODE.
Addresses below are RVAs, also file offsets in initialized sections.
Only the loader supplies the imported addresses. Direct code and data
references use signed rel32 measured from the following instruction.

## Closed program

Each function, block and site is in declaration order. A register and
a transfer cell each hold 16 bytes, low then high. Unused bits are zero.
A pointer holds the byte offset in the low word and the object ordinal
in the high word. Function entry and block entry are the first site.
The enclosing caller continuation is the next site. Every site is one
nonempty contiguous interval, starting at 0x5000 for the first site.
The range for false begins immediately after the true jump.

Use G = R15, V = R14, X = R13, F = R12. RBX holds remaining fuel,
EBP the current word. X is G+0x2000 (256 cells), F initially G+0x3010.
Each of 256 frames starting at G+0x3000 stores previous V and the
continuation address. The synthetic root returns to the adapter.
V initially G+0x10000 (65536 cells across live frames).
G+0 is the trace byte, G+8 the register end, G+16 the number of live
object descriptors. Starting at G+0x400 each 32-byte descriptor holds
the base address, byte size, initialization byte array address or zero
for initialized read-only inputs, then the granted alignment. These
loans are disjoint and live for one call. Only fixed startup and file
services may create them. A memory observation occupies five qwords
at G+0x40 in object, offset, width, low, high order.

Use near Jcc (0f 8x), JMP (e9), CALL (e8) for all transfers between
regions. Fault f jumps to 0x3000 + 16*f. The codes in order from 1
are image, limit, storage, type, identity, position, alignment, access,
uninitialized, integer, shift, boolean. Faults consume no tick.

* Begin each site with MOV EBP,word (bd imm32), TEST RBX,RBX (4885db)
  and JZ fault 2. A nonempty scalar or tuple write to V must first
  guard its exclusive end. LEA R11,[V+16*end] (4d8d9e disp32),
  CMP R11,[G+8] (4d3b5f08), JA fault 3. No guard for zero cells.
* Operands A, B and C respectively use low/high RAX/RDX, RCX/R8,
  R9/R10. Load low then high with MOV r64,[V+disp32] for a local,
  MOV r64,imm64 for a literal, including the zero high word. Write
  A with MOV [V+disp32],RAX and MOV [V+disp32+8],RDX. Stage in X
  identically using X as base. Displacements are always four bytes.
* Commit with DEC RBX (48ffcb), CMP byte [G],0 (41803f00),
  JE short +10 (740a), MOV ECX,kind (b9 imm32), CALL 0x4000.
  Kinds 0..4 are step, true, false, load and store.
* For an edge or call with 1..6 arguments, all locals, snapshot cell i
  in XMMi (i from zero) instead of X. On edges only, omit both moves
  when source slot s equals i. Load in argument order before frame
  setup or guarding. For bool and integers through 64 bits, MOVQ
  XMMi,[V+16*s] (f3410f7e) supplies the canonical zero high word,
  including for signed values. For pointers and 128-bit integers load
  both words with MOVUPS (410f10). Use ModRM 46+8*i and disp8 for
  s < 8, else 86+8*i and disp32. Guard the full count
  even for an identity edge. Store in order after the guard: MOVUPS
  [V+16*i],XMMi (410f11, ModRM 46+8*i and disp8). Include zero
  displacements. The frame sequence and guard preserve XMM0..5;
  no value is live across a trace or service call. Calls write a new
  V window even for equal slot numbers. All reads precede all writes,
  including cycles, repeated sources and both halves of a pointer.
  The emitter caches up to six validated 16-bit slot indices with one
  width flag apiece. Sizing reads each tag once even on fallback. The
  store mask has bit i for each moved cell and a sentinel at the tuple
  length; masks 0 and 1 select staging and the empty tuple respectively.
* Otherwise, including every return, stage every argument in order
  in X via A before writing V. After the guard
  copy nonempty tuples as follows. For 1..8 cells, copy each cell
  before the last in order via XMM0 with MOVUPS (410f1045 d, 410f1146 d),
  where d = 16*i is an explicit byte, even at zero. Store the last
  directly from RAX:RDX (498946 d, 498956 d+8). Staging leaves both
  halves live; neither the R11 guard nor the call frame setup changes
  them. The largest displacement is 120. X still holds every cell,
  including the root result. For 9..256 cells use MOV RSI,X (4c89ee),
  MOV RDI,V (4c89f7), MOV ECX,2*count and REP MOVSQ (f348a5).
  DF is clear throughout.
* An unconditional edge stages, guards, copies, commits and jumps to
  the target. An if loads A, TEST RAX,RAX (4885c0), JZ false, then
  emits true and false edge sequences in that order. Both edge
  commits have their own kind even when the targets coincide.
* A call stages its arguments, checks F below G+0x4000 (4d8d9f00400000
  4d39dc, JAE fault 3), saves V (4d893424), loads the following
  site's address in R11 (4c8d1d rel32), saves that address and advances
  F (4d895c2408 4983c410), advances V by 16 times the current local
  count (4981c6 imm32), then guards, copies, commits and jumps to the
  function's first block. Return stages, guards, copies, commits and
  pops (4983ec10 4d8b3424 41ff642408). At a root return X still holds
  the complete result tuple.
* Scalar sites guard the new local if any, load the operands, perform
  the operation below, store any result in V and commit. They fall
  through to the next site.

## Scalar operations

On input, signed values are also zero above their declared width.
Extension of A to signed 128 uses MOVSX RAX,AL/AX (480fbec0 or
480fbfc0), CDQE (4898), or no instruction for 64, then CQO (4899).
For B use 480fbec9, 480fbfc9, 4863c9 or nothing and 4989c8 49c1f83f.
128 needs no extension. Trimming to a width below 128 uses 83e001
for bool, 0fb6c0 for 8, 0fb7c0 for 16, 89c0 for 32, nothing for 64,
then 31d2. A checked narrower result saves the full A (4989c1 4989d2),
trims it, sign-extends A if the destination is signed, compares both
halves against the saved pair (4c39c8 JNE fault 10, 4c39d2 JNE fault 10)
and trims again for a signed destination. For a checked cast crossing
signs test the high sign first (4885d2 JS fault 10). Bits is identity.

Checked add, subtract and multiply below 128 operate at the declared
width. Prefix 16 with 66 and 64 with 48; no prefix for 8 or 32.
Add/sub use 01c8/29c8 (byte: 00c8/28c8). Multiply uses the implicit
accumulator form, f7e1 unsigned or f7e9 signed (byte: f6e1/f6e9).
Immediately branch to fault 10 on carry/borrow (unsigned) or OF
(signed). Neither the result store nor the commit precedes this test.
Add/sub preserve the zero bits above the operand. A successful unsigned
product has zero upper half; signed products may have sign bits there.
For either byte product use 0fb6c0 to discard AH; for larger signed
products use 31d2. No further normalization is needed.

For a local A and literal B the following forms replace both input
loads and the operation, after the same guard. Use explicit disp8
for slots below 8, else disp32. Retain the full store and commit.

* Checked add/sub through 64 bits, B in 0..127 or any byte operand:
  clear EDX (31d2), MOV RAX,[V+16*A] (498b /r), then ADD/SUB imm8
  (04/2c for byte; otherwise 83 c0/e8 with the same width prefixes).
  Only byte operations accept 128..255, since 83 sign-extends.
  Branch immediately on carry/borrow or signed overflow as above.
  The original unused bits in A stay zero, as does the upper word.
* Checked u64 multiply by B in 0..4294967295: MOV EAX,imm32 (b8)
  zero-extends the factor. MUL qword [V+16*A] (49f7 /4) reads the
  other operand and writes RDX:RAX. JC fault 10 rejects exactly a
  nonzero high word, leaving the full canonical cell on success.

At 128 bits checked add/sub use 4801c8 4c11c2 or 4829c8 4c19c2 then
the same fault branch. Wrapping forms at all widths use these pair
operations and trim only. Bitwise pair operations use 4821c8 4c21c2, 4831c8 4c31c2,
4809c8 4c09c2 and 48f7d0 48f7d2 respectively for and, xor, or and inv.
Only inv requires trimming. Select is 4885c0 490f44c9 4d0f44c2 4889c8
4c89c2.

For integer LT, EQ and LE through 64 bits, or bool EQ, with at least
one local, replace the paired operand loads and operation, but keep
the guard, full store and commit. Clear EAX and EDX (31c0 31d2).
Compare at operand width (bool uses a byte), so signed predicates
see the original sign bit. Literal bits above the type width are zero.

* If B is local, MOV RCX,[V+16*A] (498b /r) for local A, otherwise
  MOV RCX,imm64 (48b9). CMP C,[V+16*B] (3a byte, 3b otherwise).
* If B is a literal fitting in 0..127 or the comparison is byte sized
  with literal B, CMP [V+16*A],imm8 (80 /7 byte, 83 /7 otherwise).
  This avoids sign-extending 128..255 into a wider comparison.
  For other literals B, MOV RCX,imm64 then CMP [V+16*A],C (39).
* Prefix CMP with 41 for byte or dword, 6641 for word, 49 for qword.
  C is CL/CX/ECX/RCX for 8/16/32/64 bits. Use explicit disp8
  for slots below 8 and disp32 otherwise, including on MOV.
  SETcc AL (0f cc c0) uses 94 for EQ, 92/96 for unsigned LT/LE and
  9c/9e for signed LT/LE. The other 127 result bits are already zero.

For two literals, pointers or 128-bit operands retain the paired loads.
Equality XORs the two pairs, ORs halves (4809d0) and uses SETE.
For ordered integer comparisons sign-extend signed operands. LT subtracts
B from A then uses SETB or SETL. LE subtracts A from B (4829c1 4919d0)
then uses SETAE or SETGE. SETcc writes AL then 0fb6c0 31d2.

## Shifts, multiply and divide

Shifts first compare CL with the declared width (80f9 imm8 JAE fault 11).
ASR sign-extends A before shifting. Widths below 128 use SHL, SHR or SAR
on RAX by CL (48d3e0, 48d3e8, 48d3f8), then trim. At width 128,
TEST CL,64 (f6c140) JNZ large. Small SHL is 480fa5c2 48d3e0, LSR
480fadd0 48d3ea and ASR 480fadd0 48d3fa. JMP done. Large SHL is
4889c2 31c0 48d3e2, LSR 4889d0 31d2 48d3e8 and ASR
4889d0 48c1fa3f 48d3f8. The processor masks CL to six bits.

For multiply below 128, wrapping uses 480fafc1 then trim. Checked
multiply is specified above. For narrow division and
remainder test RCX (4885c9 JZ fault 10). Unsigned uses 48f7f1 then
4889d0 for rem and 31d2 for either. Signed extends both operands.
At 64 bits only, guard the minimum divided by negative one with
4883f9ff JNE safe, 49b9 imm64(2^63) 4c39c8 JE fault 10.
Then IDIV RCX (48f7f9), save remainder (4889d6), CQO (4899), check
quotient width even for rem. For rem use 4889f0 and trim.

Pair negation of A is 48f7d8 4883d200 48f7da and of B is 48f7d9
4983d000 49f7d8. At width 128 only, checked signed multiply and
signed division/remainder first save the quotient/product sign
(4989d3 4d31c3) and for rem save the dividend sign too (4889d6).
Take magnitudes with 4885d2 790a negate-A and 4d85c0 790a negate-B.
To restore the checked sign, 4d85db JNS positive, negate-A,
4889c1 4809d1 JZ done, 4885d2 JNS fault 10, JMP done,
positive: 4885d2 JS fault 10. For rem only, replace A with the
remainder (4c89c8 4c89d2), then if originally signed 4885f6 790a
negate-A. Thus the quotient must always fit.

* Pair multiplication saves A (4989c1 4989d2). For checked multiply
  reject two nonzero high halves (4d85d2 7409 4d85c0 JNZ fault 10).
  Form low product (48f7e1 4889c6 4889d7), then cross terms
  4c89d0 48f7e1 and 4c89c8 49f7e0 in order. After each cross term
  check 4885d2 JNZ fault 10 if checked, add 4801c7, then JC fault 10
  if checked. Finish with 4889f0 4889fa. Wrapping ignores signs.
* Pair division rejects zero (4989c9 4d09c1 JZ fault 10), then initializes
  remainder and counter (4531c9 4531d2 bf80000000). Repeat 128 times.
  The loop starts 48d1e0 48d1d2 49d1d1 49d1d2, JC subtract, 4d39c2
  JB next, JA subtract, 4939c9 JB next. Subtract is 4929c9 4d19c2
  0c01. Next is ffcf JNZ loop. All conditional jumps use rel32 except
  the explicitly encoded short branches.

## Objects and storage

All operations on pointers check object ordinal with 493b5710 JAE
fault 5, then locate the descriptor with 4989d3 49c1e305 4f8d9c1f00040000.
OFF uses 4801c8 4983d000 4d85c0 JNZ fault 6. Both OFF and POS use
493b4308 JA fault 6. POS clears EDX with 31d2.

An access of size N checks a nonwrapping end and alignment. Use
4989c1 4983c1 N JC fault 8, 4d3b4b08 JA fault 8, 49837b18 N
JB fault 7 and a8 (N-1) JNZ fault 7. Fetch the mark pointer
4d8b4b10 4d85c9. For reads JZ observed, for writes JZ fault 8.
Use 4d8d0c01 49ba 0101010101010101. Readiness is an exact comparison
with R10 at [R9] (453811, 66453911, 453911 or 4d3911 for 1, 2, 4
or 8 bytes), JNE fault 9. Stores instead use 458811, 66458911,
458911 or 4d8911. At width 16 use the 8-byte form followed by
4d395108 JNE fault 9 for a load or 4d895108 for a store.

Observed starts with 49895740 49894748 49c74750 imm32(N) 490303.
Load via 0fb600, 0fb700, 8b00, 488b00 or 488b5008 488b00.
For all but 16 bytes clear EDX (31d2). For bool only, 3c01 JA fault 12.
Record A with 49894758 49895760. Store via 8808, 668908, 8908, 488908
or 488908 4c894008. Record B with 49894f58 4d894760.
Memory observations are emitted only on commit. All guard failures
branch to the first failing fault with no partial logical transfer.

## PE container

The entire initialized file is zero by default, including slack in fixed
service regions. The only sections in the following order are .rdata
(0x1000, 0x1000 bytes, 0x40000040), .text (0x2000, unrounded virtual
length up to the exclusive end of the last site, 0x60000020), and
.data (next 4K boundary, no raw bytes or file offset, 0xc0000080).
File length is the RVA of .data. File and section alignment are both
0x1000. Initialized raw sizes round up to that alignment.
.data has 0x1000 bytes for the file service (one workspace base pointer
and zero padding), 0x210000 otherwise. The sparse file adapter below
supersedes the eager adapter; replay prior images against their revision.
The native file service requires the entry contract WinBuildV1 with
ten (ptr,u64) pairs returning (u8,u64,u64) and a unique WinFilesV1
contract with twelve ptrs returning four u64s. Both are exact decoded
contract IDs. Ordinary no-service console entries have no parameters
and zero or one scalar integer or bool result of at most 32 bits.

MZ at 0, e_lfanew 0x80 at 0x3c, PE signature at 0x80, machine 0x8664,
3 sections, zero timestamp, optional size 240, characteristics 0x22.
PE32+ magic 0x20b. Set code, initialized, and uninitialized sizes from
the above raw code, raw read-only, and virtual data sizes. Entry and
BaseOfCode are 0x2000, ImageBase 0x140000000. OS and subsystem versions
6.0. SizeOfImage ends at .data end, SizeOfHeaders 0x1000. Subsystem 3,
DLL characteristics 0x160. Stack and heap each reserve 0x100000 and
commit 0x1000. Sixteen directories. Only entries 1, 3, 5 and 12
are nonzero, respectively (0x1000,40), (0x1d00,36), (0x1c00,12),
(0x1200,8*(import count+1)). No other header bytes.

The one import descriptor has OriginalFirstThunk=0x1100, Name=0x1080,
FirstThunk=0x1200. DLL KERNEL32.dll. Both thunk tables are identical,
with 64-bit addresses of hint/name records at 0x1300+32*i, zero hints.
Order is ExitProcess, GetStdHandle, WriteFile, GetCommandLineW,
CreateFileW, ReadFile, GetFileInformationByHandle, GetFileType,
FlushFileBuffers, CloseHandle, CreateDirectoryW, MoveFileExW,
FindFirstFileW, FindNextFileW, GetLastError, FindClose. Use the first
three for no-service console programs. For the file adapter append
VirtualAlloc, AddVectoredExceptionHandler and VirtualFree (19 total).

Relocate a single entry VA at 0x1bf0 using the base block
(0x1000,12,0xabf0,0). Exception table entries are (0x2000,0x4000,0x1d40),
(0x4000,0x5000,0x1d60), (0x5000,textEnd,0x1d80). At 0x1d40 put
01100900 10c2 0cf0 0ae0 08d0 06c0 0470 0360 0250 0130 0000.
At 0x1d60 put 01040100 0462 0000. At 0x1d80 put 21000000 and the
first exception table entry verbatim. The body shares the adapter frame,
and the event writer has a separate frame with 56 bytes of stack.
For files only, directory 3 has size 48: split the event range at
0x4800 into two entries, both with unwind info 0x1d60. The second
is the page handler. The chained entry is unchanged.

For the file adapter, 0x1800 contains twelve records
(u32 data offset, u32 capacity in bytes, u64 alignment) as follows.
The corresponding marks are at the same offsets plus 0x11000000 in
the workspace G. Only the first ten objects are visible to the pure entry.

| Object | Offset | Capacity | Alignment |
|---|---:|---:|---:|
| source | 0x4640000 | 0x400000 | 1 |
| sizes | 0x4a40000 | 0x800 | 8 |
| scratch | 0x4a50000 | 0x6000600 | 8 |
| joined | 0xaa60000 | 0x400000 | 1 |
| code | 0xae60000 | 0x400000 | 8 |
| sites | 0xb260000 | 0x400000 | 1 |
| origins | 0xb660000 | 0x400000 | 8 |
| map | 0xba60000 | 0x1000000 | 8 |
| exe | 0xca60000 | 0x4000000 | 8 |
| build | 0x10a60000 | 0x100 | 8 |
| control | 0x210000 | 0x420000 | 8 |
| file | 0x630000 | 0x4000001 | 8 |

## Entry and event writer

All service regions use the instruction forms below. Unspecified bytes
are zero. OS calls are ff15 rel32 to the indexed IAT slot. The Windows
x64 caller reserves 104 bytes. No register spill is a guest allocation.

At 0x2000 push RBX RBP RSI RDI R12 R13 R14 R15 in order and 4883ec68.
For console load G via 4c8d3d rel32(data). For files reserve address
space only (not commit) through the end of the reset interval, store
G in R15 and .data and install the handler for the process lifetime:
31c9 ba0000a721 41b800200000 41b904000000 call VirtualAlloc
4885c0 JZ 0x2f30 4989c7 488905 rel32(data) b901000000
488d15 rel32(0x4800) call AddVectoredExceptionHandler 4885c0 JZ 0x2f30.
Both continue with 498d8700001100 49894708 4d8daf00200000,
b9f5ffffff call GetStdHandle 49894720. For console, 4d8db700000100 and
the root transfer below to the entry, returning to 0x2f00. For files,
4c8d1d rel32(0x1800) 498dbf00040000 b90c000000 then loop
418b03 4c01f8 48ab 4989c2 418b4304 48ab 498d8200000011 48ab 498b4308
48ab 4983c310 ffc9 JNZ loop. Set count and touch the directory-result,
control and path pages for OS access (49c747100c000000 31c0
41898700000800 41898700002100 41898700102100 41898700202100).
Call GetCommandLineW, 4889c6 498dbf00002200 b900800000 then loop
66ad 66ab 6685c0 JZ 0x2400 ffc9 JNZ loop JMP 0x2f20.

Root transfer is 4d8da710300000 4d897424f0 4c8d1d rel32(continuation)
4d895c24f8 48bb imm64(100000000000) JMP first site. At 0x2400 files
load the twelve base pointers in order with 4d8db700000100 4c89f7 31c9
then loop 31c0 48ab 89c8 48ab ffc1 83f90c JNE loop, then root transfer
to the service with 0x2600 continuation.

Only console programs use 0x2f00, with 418b4d00 for an integer or
31c9 for void, then JMP 0x2f10. 0x2f10 calls ExitProcess (noreturn).
Only file programs use 0x2f20 and 0x2f30 with b9 imm32(2 or 6)
then JMP 0x2f10.
Fault table slots are b8 imm32(code) JMP 0x3100.

The event writer at 0x4000 uses 4883ec38 458b4718 4f8d8c0700001100
81f9ff000000 JE flush, 89ca 89e8 48c1e138 4809c8 498901 4183c008
83fa03 JB publish. For i=0..4 copy each qword via 498b47 (64+8*i)
498941 (8+8*i), then 4183c028. Publish with 45894718 4181f800ff0f00
JB done. Flush is 498b4f20 498d9700001100 4c8d4c2430 48c744242000000000
call WriteFile 85c0 JZ failed 8b442430 413b4718 JNE failed
41c7471800000000. Done is 4883c438 c3. Failed is b906000000 call
ExitProcess. The tracing caller commits an end record before the final
flush. A short write is an I/O failure.

### Sparse workspace (file adapter only)

The single guest thread retains every checked object extent, permission,
initialization and observation rule. No new guest allocation operation.
On first CPU access commit only the 4 KiB page needed. Only read/write
access violations within the reservation qualify. Other exceptions
continue the search. Newly committed bytes are zero except control/file
marks, initialized to one over pages [0x11210000,0x15631000); padding
is unreachable. Precommit checked I/O buffers before the OS uses them.
Allocation failure exits 6. Process exit releases the reservation.

At 0x4800 use 4883ec38 488b01 8138050000c0 JNE 0x4900 83781802
JB 0x4900 4883782001 JA 0x4900 488b4828 4881e100f0ffff 4889c8
482b05 rel32(data) 483d0000a721 JAE 0x4900 4889442420 ba00100000
then COMMIT (41b800100000 41b904000000 call VirtualAlloc 4885c0
JZ 0x4920). Continue with 488b542420 4881ea00002111 4881fa00104204
JAE 0x48e0 48ba0101010101010101 b900020000. Loop: 488910 4883c008
ffc9 JNZ loop JMP 0x48e0. At 0x48e0 b8ffffffff 4883c438 c3.
At 0x4900 31c0 4883c438 c3. At 0x4920 b906000000 call ExitProcess.
In the adapter frame COMMIT instead branches to 0x2f30 on failure.

## Pure invocation

A service return is (action, first, second, third). Action 6 reads
source length, part count and stream flag. The selector at 0x2600
is specified below. Use G+40 for an active flag, G+48 for the fault
code. The control object receives status, part, length and completed
ticks in its first four qwords on success. A fault returns process exit
5 and any requested terminal record before exit.

At 0x2c00 check counts and marks. 498b7510 4881fe00004000 JA 0x2f20,
498b5520 4881fa00010000 JA 0x2f20, 498b4530 4883f801 JA 0x2f20.
Enable tracing with 418807. Check the source marks using
498bbf10040000 4889f1 b001 f3ae JNE 0x2f20. The zero-length case
is rejected before SCAS by 4885f6 JZ 0x2f20 immediately before
the mark check. Then 48c1e203 4885d2 JZ 0x2f20, 498bbf30040000
4889d1 b001 f3ae JNE 0x2f20. Set grants with 4989b708040000
49899728040000 31c0 49898710040000 49898730040000 49c747100a000000
41c6472801. Decommit the scratch-through-build mark range on each
pure invocation so it reads as fresh zeros without touching unused pages:
498d8f0000a515 ba0000020c 41b800400000 call VirtualFree 85c0 JZ 0x2f30.
Set V, the destination, descriptor cursor and index with
4d8db700000100 4c89f7 498db700040000 4531c9. Loop
31c0 48ab 4c89c8 48ab 488b4608 4183f901 JE words 4183f902 JE words
4183f904 JNE bytes. Words: 48c1e803. Bytes: 48ab 31c0 48ab 4883c620
41ffc1 4183f90a JNE loop. Root transfer to entry returning to 0x2e00.
0x2e00 is 31c0 JMP 0x3100.

0x3100 in a console program is b905000000 JMP 0x2f10. With file
service use 41807f2800 JE 0x3160 41894730 41803f00 JNE 0x3200
JMP 0x3180. 0x3160 is b905000000 JMP 0x2f10.
0x3180 uses 41837f3000 JNE 0x3160 41c60700 41c6472800 49c747100c000000
498dbf00002100. For i=0..2 emit 498b45 (16*i) 48ab. Then 48b8
imm64(100000000000) 4829d8 48ab JMP 0x2400. The source and sizes
remain immutable until process exit.

0x3200 uses 458b4718 4b8dbc0700001100 48ba imm64(0xff00000000000000)
4809d0 48ab 48b8 imm64(100000000000) 4829d8 48ab 41837f3000
JNE fault. Normal: 48c7c0ffffffff 48ab b803000000 48ab. For i=0..2
emit b8 imm32(type 3,6,6 respectively) 48ab 498b45 (16*i) 48ab
31c0 48ab. Then 4183c068 JMP flush. Fault: 89e8 48ab 31c0 48ab
4183c020. Flush: 45894718 b9ff000000 CALL 0x4000 JMP 0x3180.
Console programs omit all service-only regions.

## File operations

The two NUL-terminated UTF-16 paths occupy 4096 bytes each at
G+0x211000 and G+0x212000. Only the service can request these operations.
The stdout operation is distinct from a staged file. All OS errors close
the process, relinquishing any open handle. The service uses a private
quiescent parent. The input directory and all its ancestors must remain
fixed by the caller. Open a file only once and consume the retained bytes.

* 0x2600 checks the two last words (664183bffe1f210000 JNE 0x2f20,
  664183bffe2f210000 JNE 0x2f20) then 498b4500. In action order 0..9
  use 4883f8 imm8 JE destination. Destinations are 0x26c0, 0x2700,
  0x2800, 0x2a00, 0x2a40, 0x2800, 0x2c00, 0x2b00, 0x2aa0 and 0x2e40. JMP 0x2f20.
  0x26c0 uses 418b4d10 JMP 0x2f10. Path loads P and Q below mean
  498d8f00102100 and 498d9700202100. A required nonzero BOOL is
  checked with 85c0 JZ 0x2f30. A valid file handle requires
  4883f8ff JE 0x2f30 4889c5. All OS calls use the fixed IAT.
* Read at 0x2700 uses P ba00000080 41b801000000 4531c9
  48c744242003000000 48c744242800002000 48c744243000000000 call
  CreateFileW, check handle. 4889e9 call GetFileType 83f801 JNE 0x2f30.
  4889e9 498d9700010000 call GetFileInformationByHandle, require BOOL.
  41f7870001000010040000 JNZ 0x2f30 4183bf2801000001 JNE 0x2f30
  4183bf2001000000 JNE 0x3160 418bb724010000 4881fe00000004 JA 0x3160
  493b7510 JA 0x3160 JMP 0x3400. At 0x3400 use 498d8f00006300
  8d5601 COMMIT then 4889e9 498d9700006300 448d4601 4c8d4c2438
  48c744242000000000 call ReadFile, require BOOL. 39742438 JNE 0x2f30
  JMP 0x29c0.
* Write at 0x2800 uses 498b4510 4883f80c JAE 0x2f20 48c1e005
  4d8d9c0700040000 498b7520 498b5d30 4889f2 4801da JC 0x2f20
  493b5308 JA 0x2f20 4885db JNZ marks 49837d0002 JNE 0x2f20
  JMP ready. Marks uses 498b7b10 4885ff JZ ready 4801f7 4889d9
  b001 f3ae JNE 0x2f20. Ready uses 490333 49837d0005
  JE 0x28e0 P ba00000040 4531c0 4531c9 48c744242001000000
  48c744242880000000 48c744243000000000 call CreateFileW, check handle,
  JMP 0x2900. 0x28e0 loads stdout with 498b6f20 JMP 0x2900.
  0x2900 uses 4885db JZ 0x2940 4889f1 4889da COMMIT JMP 0x2940.
  0x2940 uses 4889e9 4889f2 4989d8 4c8d4c2438 48c744242000000000
  call WriteFile, require BOOL. 395c2438 JNE 0x2f30 4889de 49837d0005
  JE 0x2a80 4889e9 call FlushFileBuffers, require BOOL, JMP 0x29c0.
  0x29c0 uses 4889e9 call CloseHandle, require BOOL, JMP 0x2a80.
  An empty member such as the static schedule's events.bin still requires
  a valid object and a bounded offset. Only action 2 may submit an empty
  interval. There are no initialization bytes to scan. Use the same
  [fresh file creation](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew),
  [exact write count](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-writefile),
  flush and close checks as for every other member.
* 0x2a00 uses P 31d2 call CreateDirectoryW, require BOOL, 31f6
  JMP 0x2a80. 0x2a40 uses P Q 41b808000000 call MoveFileExW,
  require BOOL, 31f6 JMP 0x2a80. Reply at 0x2a80 is
  49c7870000210000000000 4989b708002100 JMP 0x2400.
* 0x2aa0 uses P 498d9700000800 call FindFirstFileW, check handle.
  418bb700000800 4889e9 call FindClose, require BOOL, JMP 0x2a80.
  This returns attributes, including directory and reparse bits.
* 0x2b00 counts directory entries excluding dot and dot-dot with
  P 498d9700080000 call FindFirstFileW, check handle, 31f6.
  Loop: 664183bf2c0800002e JNE count 664183bf2e08000000 JE next
  664183bf2e0800002e JNE count 664183bf3008000000 JE next.
  Count: ffc6 81fe01010000 JA 0x3160. Next: 4889e9 498d9700080000
  call FindNextFileW 85c0 JNZ loop, call GetLastError 83f812 JNE
  0x2f30 4889e9 call FindClose, require BOOL, JMP 0x2a80.
* Optional attributes at 0x2e40 use P 498d9700080000 call FindFirstFileW
  4883f8ff JE 0x2e80 4889c1 418bb700080000 call FindClose, require BOOL,
  JMP 0x2a80. At 0x2e80 call GetLastError 83f802 JNE 0x2f30 beffffffff
  JMP 0x2a80. Only file-not-found permits omission of an optional guide.
  Target 6 still limits the manifest to 64 modules.

## Finite targets and proposal evidence

`build SOURCE --target PROFILE --out NEW` accepts a single `!u1` source on
`um16/1`, `rv64i/1`, `x86-64/1`, `aarch64/1` and `web-um16/1`. Their
numeric identifiers are 1 through 5 in that order. The three M2 profiles
also accept `--plan PLAN` after the destination. The input descriptor
retains that exact compact `rivo.m2/1` plan. Omission selects base 65536
with no pins. M2 regions end at the exclusive address and have the private
chapter 06 calling convention. Never launch them as OS functions. W1 exports
only `run` for prevalidated u16 inputs. All profiles use the same local
publication, byte comparison and optional independent manifest pin.

The finite directory in manifest order contains `sources.bin`, `lengths.bin`,
`source.um16`, `post.um16`, `paths.bin`, `costs.bin`, `map.bin`, the target
(`program.um16`, `code.bin` or `program.wasm`), `build.bin`, `input.trc`
and `manifest.trc`. With no M2 plan, UM16 and W1 retain
`!1 (format trame.single/1 target PROFILE)` in input.trc. The first six
u64le fields in build.bin are the byte counts of members 2 through 7
(zero based), followed by the identifier. The source length vector has one
element. The source image must match original text. W1 and UM16 retain the
identity post program.

The caller grants byte alignment for source and history output. In the
driver, build both histories in aligned scratch bytes [2097152,4194304)
and the source at 4194304 with capacity 264. Earlier scratch bytes remain
available to search and validation. Copy exactly the reported source
length and both complete histories to their byte buffers only on success.

All fields below are unpadded u64le except for the specified byte strings.

* paths.bin holds two tables in source and post order. Each contains one
  pair per input in ascending order, a mask of PCs visited and a mask of
  br0 PCs where zero was taken. The forward-only graph reconstructs the
  ordered trace even on equal-destination arms. Charge original rows only.
* costs.bin begins with two 136-word tables in the same order. Their headers
  hold row count, sum of row ticks, maximum ticks, br0 mask, all-sites mask,
  ordinary or nonzero mask, zero-arm mask and reserved zero. Two 64-word
  arrays give first ordinary or nonzero witness per PC and first zero-arm
  witness per PC. 65536 denotes absence. Require every applicable witness.
* M2 adds the candidate count (1 through 9) and winning zero-based index.
  Each entry has five fields giving post image byte length, total post
  ticks, peak live-in cell count ignoring dead pure writes, map byte length
  and target byte length, then those three strings in that order. Candidate
  zero is the original. Starting there, replace the incumbent only if
  neither target byte count nor aggregate ticks increases and at least one
  decreases. The selected bytes and spans must be the outer subjects.
  A verifier must check every retained proposal, including its whole-input
  equivalence, byte constraints, costs, native register use and control.
  In particular, the logical return tick comes from the original history
  even for a longer branch-free post. Reconstruct the original steps for
  each input, preserve the triple at that return and account for post
  steps separately. A slow proposal can lose on aggregate cost while
  still requiring full translation checks. See the [original cut
  convention](../../../../../bootstrap/rivo/opt/INTERFACE.md#rewrites-and-observations).
* map.bin lists maximal spans as triples of post PC, inclusive byte start
  and exclusive end. PC 64 owns setup. UM16 assigns the header to setup
  and four bytes per PC. W1 setup includes the open blocks. Each PC
  includes its closing end. The M2 packed strategies use four setup
  instructions then one span per row with return jumps included. A folded
  Arm guard has ten instructions with owners 0, comparison, branch, three
  at the first fallthrough PC, fallthrough return, three at the first taken
  PC. A folded x86 guard has owners branch, fallthrough return including
  jump, and taken return. A straight-line x86 leaf may begin with an
  initial zero in ESI owned by setup. It skips dead writes, moves and
  shift-zero aliases. Each emitted definition owns its projections. The
  final three result moves belong to the return.

Search allows eight edits in addition to the original. It reuses the
Trame flow, rewrite, frontier, strength and driver policy operations. A
work list orders simplification, two-arm masking, strength reduction and
legal adjacent swaps. Register facts at a join survive only by agreement.
Dropping an assignment redirects every incoming edge to the next surviving
row. Optional failures leave the original available. The selector checks
every pin at final instruction boundaries and retries the packed strategy
on a folded pin conflict. The original candidate must satisfy the pins.
A pin matching only an optimized alternative cannot rescue the original. The RV, Arm and Intel modules share one global
link namespace with the pinned hash library. Only conflicting helper
names and matching development registry entries have been qualified.
Historical receipts retain their original identities.

Control word 18 gives an optional plan argument ordinal. Phase 12 reads
that descriptor. Status 89 reports divergent encoding, 90 missing original
coverage, 91 a rejected plan or baseline emission, 92 failed post replay,
and 93 a profile outside the selected input scope. The compiler creates
private proposals. Independent replay is compulsory for verification.


## Structured CPU source

`!k2` uses the public revision 2 layout rules. Parameter aliases i, b, m
and r expand to i32, bool, buf and view respectively. Use i32 by default.
Full spellings are valid. A result can be i32, bool or void (v). Buffers
also satisfy view arguments. Neither kind escapes or gets reassigned.
Reserved function names are let set if for while ret put get add sub mul
addw subw mulw muldiv div rem and or xor bits hex shl lsr asr lt le gt ge
eq ne select inv neg abs min max. Source identifiers contain 1..64 ASCII
letters, underscores and digits, with no initial digit. No shadowing,
recursion, implicit returns or unreachable statements. Limits are 1024
functions, 64 parameters and 64 active levels including the current call,
96 live bindings including hidden loop bounds and 128 blocks per function.
Check at most 8192 preceding sites before a statement or non-hex composite
expression and at most 64 operands. Both source and expansion fit 4 MiB.

Expand to the identical module and entry, functions in declaration order,
with contract names obtained by appending `_contract`. In signatures, both
buffer kinds become ptr and void denotes an empty tuple. Binder names,
block names and unique site names are local. Correspondence follows
definitions across every use and edge, including cold arms. Each primitive
or terminator costs one completed tick on success. Constants, hex,
references and lexical binding updates have no operation of their own.
Evaluate all operands left to right exactly once before emitting these
sequences. Types are i32 and bool except where indicated.

* neg a uses checked sub 0 a. abs a emits that same sub, then lt a 0,
  then select with the comparison, difference and a in that order.
* min and max use lt a b and then select, with value pair a b for min
  and b a for max. Use eq then inv for ne, lt b a for gt and le b a for ge.
* shl, lsr, asr use a u8 literal if the original count was a natural
  literal below 32. Reject larger natural literals. All other counts,
  including references, require a preceding cast u8.
* bits emits cast u8 then shl of i32 one for each operand in order,
  including literals. After every shift except the first, emit or of
  the accumulated mask and new flag. Reject natural positions above 31.
  Constant-table bits fold completely using only literal positions or
  references to plain natural literals in the same map.
* muldiv casts all three operands to i64 in order, then uses mulw on
  the first two, div by the third and cast i32.
* get and put use cast i128 on the index, mulw by i128 four, off from
  the base and load i32 or store i32 respectively. Store data is
  evaluated before the addressing sequence.
* Other operations emit one matching UM-S primitive or direct call.
  Wrapping and shift surface forms use their expanded primitive names.

Entry parameters retain declaration order. Every other block takes the
full environment in bytewise source-name order, retaining the current
value for each destination key. An if transfers to two fresh blocks.
For one arm the false block is the continuation, receiving a go from
a falling true arm. With an explicit else, both falling arms use go
to a separate fresh continuation over the pre-branch environment. Omit
that block when both arms return. A loop transfers by go to a fresh head.
For a for loop evaluate both bounds before binding counter n and hidden
upper bound #n. Head and body include these two immutable bindings. Head
evaluates lt n #n or the while condition and branches to the body or a
fresh exit over the preceding environment. A falling body increments n
by checked add of one for a for loop, then uses go back to the head.
Lexical names declared inside a branch or body expire on exit.

Target 7 (`kernel/1`) retains the original source and single positive
length. Member 2 is the expanded UM-S, followed by its portable words,
sites, origins and map. Map columns 5, 6 and 7 are zero. Member 7 is
`signatures.trc` with exact compact shape
`!1 (format trame.kernel/1 signatures [[NAME [TYPE ...] [TYPE ...]] ...])`
in function order and expanded types, single spaces and no final newline.
Build lengths match Windows units with final tag 7. A Windows build of
a standalone kernel applies the ordinary Windows backend to its expansion.


## Monitored x64

Target 6 retains `rivo.sys-x64/1` from the existing monitor contract.
The build input can be a single module or a `rivo.systems/1` directory
of at most 64 modules. The latter requires an exact directory count and
each module pin. Control words 19 through 21 hold the optional job argument,
directory flag and job length. Phases 20 through 24 read attributes, the
manifest, the entry count, each original module, then the job. The source
partition binds all module bytes in dependency order. A directory retains
its original manifest in input.trc. Single files use the ordinary target
descriptor. Source in the image record binds input.trc.

Members 2 through 7 are linked.trame, job.trc, sites.trc, result.trc,
map.bin and code.bin. Build lengths use bytes, then tag 6. Keep the root
header, initial whitespace and final suffix. Separate the emitted
non-import declarations by one space. Preserve root definition names and
replace dependency definitions and their bound uses with distinct aliases
outside that namespace. Resolve against decoded names and exact contracts.
The full site record and job result still carry original names. Map rows
are eight little-endian u64 fields in source order without wrapper sites.
Use module ordinal, local declaration ordinal including imports, block
ordinal, site ordinal within the block including the terminator, opening
bracket offset in that module, code begin, code end and direct effect mask.
Ordinals start at zero. Check all source ranges against decoded byte
boundaries. The complete object is a monitor input only.

Without --job, job.trc and result.trc both contain the exact four bytes
`!1 ~`. An explicit job must satisfy `rivo.job/1`. Re-execution uses
the saved job, including its original spelling. Every run stages operands
before transfer and records only completed sites. Return the original
buffers on a fault. Reject a sparse final mask even on rollback. Status
94 covers bundle identity, 95 module limits, 96 malformed invocations or
module identity, 97 invalid declarations or wrapper collisions, 98
unrepresentable state or exhausted space and 99 an unsupported monitor
shape or internal encoding refusal. Graph errors use 100 plus the original
guest code. The monitor has its own legacy fuel, depth, shape and transport
limits, independent of the enclosing compiler.


## Graphics

Target 9 (`graphics/1`) takes one `!g2` source. The four compact records
and two binaries following the ordinary single source and length are
bindings.trc, entries.trc, functions.trc, reads.trc, map.bin and graphics.spv.
Use byte counts followed by 9. Record layouts, in original order, use
expanded type names, single spaces and no final newline.

```text
!1 (bindings [[words NAME COUNT] [image NAME] ...] format trame.bindings/1 name MODULE)
!1 (entries [[vertex NAME] [fragment NAME] ...] format trame.entries/1)
!1 (format trame.functions/1 functions [[NAME [TYPE ...] RESULT] ...])
!1 (format trame.reads/1 reads [[ENTRY BINDINGMASK] ...])
```

Reads are transitive and bit i denotes binding i. Each function and then
each stage adapter has one 4×u32le map row. Fields are function ID, source
byte at the fn or stage head, first SPIR-V word of Function and first
word past FunctionEnd.

SPIR-V 1.3, tool and schema zero, exact exclusive ID bound. Require only
Capability Shader, ExtInstImport GLSL.std.450 at ID 1, MemoryModel Logical
GLSL450, EntryPoint records, ExecutionMode records, decorations, globals,
then functions. No debug or other instructions. Types are Void, Bool, Int
32 signed, Float 32, Vector of 2..4 floats, Image of float 2D with flags
0 0 0 1 and format Unknown, SampledImage, Array, Struct, Pointer and
Function. Allow scalar Constant, ConstantTrue, ConstantFalse and global
Variable of the stated types. Reuse identical scalar constants, signatures,
pointer types and simple types. Use fresh array and struct per word
binding. Decorations are DescriptorSet 0 and Binding in source order.
Use UniformConstant for sampled images. A StorageBuffer struct is Block
with member zero at Offset 0, NonWritable. Its fixed-length array uses
ArrayStride 4. No other members. Only the explicit adapter ports have
BuiltIn, Location or Flat.

Function control zero, FunctionParameter in order, Label before the
body, ReturnValue at every source return and FunctionEnd. Exact ordered
operands, recursively left to right. Constants have exact binary32 or
integer bits. Earlier direct FunctionCall only. Spend one expansion step
per statement, expression and unrolled iteration, at most 65536. Before
each such step the next ID must be below 500000. Maximum depth 32,
32 operands or parameters, 128 live names, 256 functions, 16 bindings
and 1..32 distinct entries.

* Vector lane x y z w selects 0 1 2 3 via CompositeExtract. Multiple lanes
  use VectorShuffle with the same vector twice, then the indices. Multiple
  constructor operands use one CompositeConstruct in order with the exact
  total width. A single operand of matching width is its own result.
  Broadcast an f32 to N lanes with CompositeConstruct of N copies. After
  evaluating all operands broadcast scalars in order to the largest
  floating width, rejecting different nonscalar widths.
* Boolean inv uses LogicalNot. Allow LogicalAnd, LogicalOr, LogicalEqual
  and LogicalNotEqual (ne and xor). Signed word operations are SNegate,
  IAdd, ISub and IMul for wrapping forms, BitwiseAnd, BitwiseOr,
  BitwiseXor, IEqual, INotEqual, SLessThan, SLessThanEqual, SGreaterThan,
  SGreaterThanEqual and extended SMin and SMax. No integer div or rem,
  checked integer add, sub or mul in graphics. Mask a shift count by
  BitwiseAnd with integer 31 immediately before ShiftLeftLogical,
  ShiftRightLogical or ShiftRightArithmetic.
* Float arithmetic uses FAdd, FSub, FMul, FDiv and FNegate. Scalar ordered
  comparisons use FOrdEqual, FOrdNotEqual, FOrdLessThan, FOrdLessThanEqual,
  FOrdGreaterThan and FOrdGreaterThanEqual. Dot and extended Length
  require vectors and yield f32. Other permitted extended math is FAbs,
  RoundEven, Floor, Ceil, Fract, Sin, Cos, Exp2, Sqrt, FMin, FMax, Pow,
  Step, SmoothStep, FMix and FClamp. sat adds broadcast zero then one
  before FClamp. ConvertSToF takes i32. Before ConvertFToS use
  FOrdGreaterThanEqual(x,-2147483648.0), FOrdLessThan(x,2147483648.0),
  LogicalAnd of those booleans, Select of x or +0.0, then convert.
* Eager scalar Select takes a bool and matching pair. For vector select
  emit CompositeExtract left, CompositeExtract right, scalar Select per
  lane in order, then CompositeConstruct from those results.
* Word reads emit ULessThan(index,count), Select(check,index,0),
  AccessChain(buffer,0,safe), Load(pointer), Select(check,loaded,0).
  Sampling evaluates f2 UV then f32 level, loads the combined sampler,
  then ImageSampleExplicitLod(sampler,uv,Lod,level) returning f4.
* Conditional control emits SelectionMerge(end,0), BranchConditional
  (test,yes,no), Label yes with its body then Label no with its body.
  Each nonreturning arm terminates with Branch end. Always emit both
  arms even for a missing else. At least one arm continues. Label end
  uses the sole incoming value directly when one arm returns. For two
  falling arms emit Phi(left,leftFinalLabel,right,rightFinalLabel) for
  each distinct pair of IDs in bytewise variable-name order, retaining
  only prior variables. Unroll literal ranges with 1..64 iterations,
  upper bound at most 2147483647. Bind the counter to each successive
  i32 literal. Carry only the enclosing names. Reject unconditional
  return in the unrolled body and assignments to counters.
* Adapters are void with no parameters, one Label. Vertex ports in order
  are Input VertexIndex and InstanceIndex (i32), Output Position (f4),
  Output flat i32 at Location 0. Load the two inputs in order and Store
  instance to the flat output. Fragment ports in order are Input FragCoord
  (f4), Input flat i32 Location 0, Output f4 Location 0. Use OriginUpperLeft.
  Load FragCoord, VectorShuffle with itself and 0,1 then Load the flat
  input. Both wrappers FunctionCall the named function on the two values,
  Store its f4 result to the output, Return and FunctionEnd. No other
  stores, memory references, entry interfaces or decorations.


## Compute and device applications

Target 10 (`device/1`) takes the revision 2 closed device application.
Source parts are the main !d2, its !k2 or !c2 modules in kernel order and
the !g2 shader. See the [public device contract](../../../../../bootstrap/gpu/COMPUTE.md).
The graphics module has the same correspondence as target 9. Each
specialized compute entry has its own SPIR-V module. Preserve declaration
order, followed by TrameDraw only if there are dynamic draws. Module
transport uses a u64le byte count and the exact binary for each entry.
No optional flags change source or target semantics.

Use the graphics header and section order with these changes. Require
Shader, then Int64 only if used. Void is ID 1, signed i32 ID 2, Bool ID 3,
vector of three i32 ID 4, math import ID 5 and signed i64 ID 6 when used.
Allocate further IDs from 7. A single GLCompute entry and LocalSize record
use the original entry name and declared local sizes. Its only interfaces
are the used Input i32 vectors in ascending BuiltIn order. Enumerants
24, 26, 27 and 28 denote groups, group, local and gid. Load the vector
then CompositeExtract a literal axis 0..2 per use. Every object reference
binds exactly one declared slot, including unused declared accesses.
Storage is the same fixed array in a block as for graphics. NonWritable
only for read-only bindings. Shared is a Workgroup array without block
or decorations. One Private i32 variable per invocation holds fuel.
Require the private command block at binding count of public storage.
No other storage. Its length is 897 words, fault at 896.

Check complete module syntax and declaration contracts. Resolve constants
from all imports and label IDs. Only earlier direct calls, specialized
by source function and ordered buffer slots. Start with the void,
parameterless c2 entry. Pop pending specializations last-in first-out.
Queue each new specialization once on first use while walking arguments
and bodies left to right. Maximum 1024 specializations and 4194304 words
of functions. Scalar parameters survive in original order. Remove all
buffer arguments from runtime signatures. A view can use a writable
buffer. Any repeated slot in one call must have only view parameters.
An explicit k2 helper cannot call a c2 function. Only the original entry
can see named external storage. Constants, locals and visible storage
cannot shadow one another. Keep at most 128 names in the lexical scope
and 64 parameters or operands. Require at most 262144 preceding body
words before each statement.

* Each function begins with the typed parameter list, Label then all
  Function variables of this specialization in encounter order. A scalar
  parameter, let or counter gets a variable and a Store of its initializer.
  Each scalar reference emits Load. Set uses Store. No pointer alias for a
  buffer argument. Require Return or ReturnValue of the declared type on
  every path and no statements after a terminal statement. FunctionEnd
  follows. An if uses both arms as for graphics. Branch to merge from
  each falling arm. Emit Unreachable at merge only if both arms return.
* Fault(valid,bit) is SelectionMerge(end,0), BranchConditional(valid,end,bad),
  Label bad, AccessChain(private,0,896), AtomicOr(ptr,1,0,bit), Branch end,
  Label end. In these instructions constants are IDs unless an operand
  is specified as literal in SPIR-V. Bound(v,max,bit) uses ULessThanEqual
  then Fault then Select(valid,v,0).
* Get, put and atomics evaluate operands once. Use ULessThan(index,count),
  Select(valid,index,0), SelectionMerge(end,0), BranchConditional(valid,
  yes,bad), Label yes, AccessChain(storage,0,safe) or AccessChain(shared,
  safe). Load, Store, or the matching AtomicIAdd, AtomicSMin, AtomicSMax,
  AtomicOr, AtomicAnd or AtomicXor. Scope 2 shared or 1 storage, semantics
  zero, discard atomic result. Branch end. Label bad emits the private
  AtomicOr sequence for bit 1 and Branch end. Label end. A read ends
  with Phi(value,yes,0,bad). No invalid access redirects a write.
* Use ordinary scalar operations and constants as in CPU and graphics.
  Wrapping arithmetic uses i32 directly. Checked add, sub, mul SConvert
  both to i64 then operate and narrow. Narrow(x) uses SConvert to i32,
  SConvert back to i64, IEqual(wide,x) then Fault for bit 2. Neg and abs
  check INotEqual(x,INT_MIN), Fault for bit 2 and SNegate. Abs follows
  with SLessThan(x,0) and Select(sign,neg,x). Min and max use SLessThan
  then Select. Division and remainder guard INotEqual(b,0) and LogicalOr
  of INotEqual(a,INT_MIN) and INotEqual(b,-1), LogicalAnd, Fault for bit
  2 and Select(valid,b,1) before SDiv or SRem. Muldiv SConverts a and b,
  uses the nonzero guard alone on c, SConverts the safe divisor then
  IMul, SDiv and narrow. Shifts require Bound(count,31,2). Bits begins
  at zero and uses this guard, ShiftLeftLogical of one, then BitwiseOr
  for every position, including the first. Reject bare counts above 31.
  Popcount uses BitCount and firstbit uses FindILsb. Inv of i32 uses Not.
* Ordinary loop order is Branch head, Label head, LoopMerge(end,next,0),
  Branch check, Label check. Evaluate the while test, or use Load and
  SLessThan(counter,limit) for a for loop with pre-evaluated bounds.
  Load fuel, INotEqual(fuel,0), LogicalNot(test), LogicalOr(done,remains),
  Fault for bit 4, LogicalAnd(test,remains), BranchConditional to body or
  end. Label body, ISub(fuel,1), Store, nested body, Branch next on fall.
  Label next, for loops Load and IAdd one then Store counter. Branch head,
  Label end. Counters are immutable in source.
* Barrier is ControlBarrier(2,2,0x148). The entry stores remaining fuel
  after reserving every syncFor bound. If shared exists then clear it.
  Read local x,y,z in order. Use IMul(z,dy), IAdd(base,y), IMul(row,dx),
  IAdd(offset,x). Initialize a counter to this lane. Branch head, Label
  head, Load counter, ULessThan(i,length), LoopMerge(end,next,0),
  BranchConditional to body or end. Label body, Select(inside,i,0),
  AccessChain(shared,safe), Store zero, Branch next, Label next, IAdd(i,
  threads), Store counter, Branch head, Label end and barrier.
* SyncFor uses ULessThan(flag,length), Select(inside,flag,0), AccessChain
  to shared, counter initialized at zero. Branch head, Label head, barrier,
  Load flag, INotEqual(value,0), Load counter, ULessThan(i,bound),
  LogicalAnd(within,enabled), barrier, LoopMerge(end,next,0), conditional
  branch to body or end. Label body, direct uniform body without return,
  Branch next, Label next, IAdd(i,1), Store counter, Branch head, Label end.
* Launch evaluates each dimension then immediately applies Bound with
  bit 8. Store all three through private access chains at 3 times the
  launch index plus 0..2. TrameDraw reads distinct needed bindings in
  name order. Each dynamic pass in order uses the ordinary checked load
  then Bound(count,limit,16). Store vertices, count, zero and zero at
  3 times launch count plus 4 times pass index. Local size 1,1,1. No
  other command access. Preserve the public unconditional-producer and
  synchronization rules.


### Application graph and payload

The CLI accepts a directory with main.trame, then the named kernels
in order, the named graphics module and the optional surface README.trame.
Append the exact player.trame as the final source part. Look it up beside
the compiler unless the build specifies `--player PATH`. Bind all parts
in sources.bin and lengths.bin. Use the same single-profile input.trc
record as other targets. Replay never looks for a file outside the package.

Device requires exactly name title kernels graphics memory images labels
report entries indirect startup frame loop. Surface (target 11, `surface/1`)
replaces report entries indirect startup frame with init check bench proofs
state. It uses only !k2 kernels and optionally a final !b2 project guide.
Require original sibling module names, distinct case-insensitive file stems
including the root and shader, 1..64 kernels, and 4 MiB kernel aggregate.
The name of each kernel and shader agrees with its stem. Use the same ASCII
identifier rule as kernels. The title is 1..128 UTF-8 bytes without control
characters. Every module contributes to one set of constant names, including
the distinct zero-based label indices. A module's constants are visible
throughout the kernel set. Resolve constant bit positions through plain
natural constants. A separate global function table requires unique names,
entry in its own k2 file, and earlier functions for calls. No c2 entry key.
Binding names of any entry must be distinct from all constant names and each
other. Locals and parameters cannot shadow constants.

* Labels are at most 256 rows of ID, text (1..192 noncontrol UTF-8 bytes),
  nominal size 6..96 and regular or bold. One events slot of 6160 words
  is mandatory. A single metrics slot of four words per label and one
  atlas are required exactly when there are labels. Only words are writable.
  The device excludes shared as an array name. Report names one writable
  public array of 1..256 words. Public limits follow the device and surface
  guides. Up to 12 images. Screen and atlas have just a name. Texture
  adds width and height in 1..4096 and levels from 1 through one plus
  floor(log2(max(width,height))). Use display only for the implicit final
  target. Images and arrays have unique disjoint names. Every shader binding
  resolves by name, kind and exact word extent.
* Poll of the events buffer comes first, present last, at most 64 commands
  between them and at most 32 draws. On the device all commands are draws.
  Surface-only CPU commands precede all draws. Follow the public device and
  surface draw syntax. Require opaque first production before blending and
  at least one display pass. Blend only onto display and no offscreen pass
  after display. Only a previously available, currently unattached image
  may be sampled, considering both stages. Atlas starts available. Vertices
  3..65535 divisible by three, static instance count or dynamic maximum
  1..65536. Dynamic counts require blend or retain. Dynamic pass indices
  are dense over dynamic draws in pass order. Resolve word offsets from
  natural numbers or natural-valued constants.
* Each launch row is name and three maxima, all in 1..INT_MAX. Names
  distinct from each other and all storage. At most 256 slots, every
  slot consumed. At most 256 unique entries, reserving TrameDraw. Every
  entry must be used. No empty frame. Direct dimensions 1..INT_MAX.
  Check each dimension times its local dimension at most INT_MAX for
  both forms. Single means local size 1,1,1 and only direct invocations
  of 1,1,1 groups across both phases. Repeat 1..1024 with nonempty body.
  Enforce 4096 expanded commands per phase before implicit TrameDraw.
  Each phase starts without any ready indirect commands. Every via must
  use a slot already produced and cannot itself produce that slot.
* Members 2..7 are the native runtime subject linked.trame, code.words,
  sites.tsv, origins.bin, map.bin and program.exe. Use the same length units
  as Windows and final tag 10 or 11. The native executable contains a
  read-only .app section. No bytecode or source interpreter is installed.
  Its payload is u64le plan byte count, plan bytes, u64le graphics byte
  count, graphics SPIR-V, then the length-prefixed compute modules on
  device only. Length words need no alignment. The section virtual size
  includes the 0x6000-byte service table below and exactly the payload
  length. Trailing file padding is zero.


### Plan encoding

The plan is an array of little-endian u64 words. Records below are
concatenated with no gaps, in source order. Ordinals in records begin at
zero. An absent optional slot and the display target use 4294967295. Each
name uses 9 words, title 17, label text 25, all decoded UTF-8 bytes with
a zero terminator and zero fill. Flags are zero or one.

1. Header of 32 words. Magic 0x314e414c50415254, target, total plan words,
   public storage count, events slot, optional metrics slot, optional report
   slot, image count, label count, binding count, draw count, launch count,
   compute module count including any TrameDraw, startup count, frame count
   including any implicit dispatch, dynamic count, state mask, then offsets
   in words for storage, images, labels, bindings, draws, launches, modules,
   startup, frame and the surface extension. Last five words are zero. On
   device the extension offset equals total words and state mask is zero.
   Follow with application name and title. First table starts at word 58.
2. Storage rows of 2 words are kind (0 words, 1 events, 2 metrics) and
   length. Images use 4 words for kind (0 screen, 1 texture, 2 atlas),
   width, height, levels. Last three are zero except for textures. Labels
   use 27 words, text then size and bold flag. Bindings use 2 words for
   image flag and public slot or image index.
3. Draw rows of 28 words are vertex name, fragment name, target, vertices,
   count or limit, blend flag, retain flag, instance slot, instance offset,
   cache slot, cache offset and optional dynamic index. An absent pair has
   absent slot and zero offset. On surface the dynamic index is absent.
4. Launch rows are just the three maxima. Module rows of 14 words are
   name, local XYZ, shared words and int64 flag. Dispatch rows of 5 words
   are module ordinal, group XYZ or maxima, then private word offset for
   indirect or absent for direct. Implicit TrameDraw is a final direct
   frame command of 1,1,1 groups.


### Surface extension and native runtime subject

Both application profiles append the original installed `player.trame` as
the last source part, after any guide. Require this immutable support
source to be the exact independently pinned bytes. It is also an ordinary
compiler input. Runtime-only services are available only in the two
application targets. Device linked.trame is this exact source. Surface
inserts the CPU expansion immediately after the opening declarations
bracket of this source. Prefix each CPU function and its contract with
`K_`, including call targets. Keep the CPU declaration order across
modules. Use the same expansion and scope rules as kernel/1 and the
original globally merged constants and label ordinals. All remaining
runtime bytes are unchanged. The resulting single linked module is the
subject of the words, sites, origins and map. Application calling
conventions never apply to a plain Windows translation.

Surface has no compute records. All four offsets from modules through
extension point past the last draw. Header dynamic count is zero. At
the extension offset use 8 words for CPU function count, command count,
predicate count, project verification count, absolute word offsets of
commands, predicates and project rows, and reserved zero.

Commands appear as init, check, bench, then the CPU frame commands before
the draws. Use kind 0, function ordinal, arity then pairs of parameter
type and payload. The type codes are bool 1, buf 2, i32 10 and view 13.
Payload is a Boolean 0 or 1, a natural up to INT_MAX including constants,
or a public buffer slot. All loans in one command are disjoint. Only
writable buffers can be passed as buf. Init and frame results are void,
check and bench return i32. Idle and quit have three words, kind 1 or 2,
slot and offset. State mask bits identify distinct writable slots, at
least one. Frame commands are in source order.

Each of 1..64 distinct predicates has a 12-word row, function ordinal,
arity, case count, total UM-S ticks and eight extents, padded with zero.
Follow the [finite contract](../../../../../bootstrap/finite/README.md)
including pure transitive closure, both arms, source and serialized
evaluations and exact native replay. Require positive axes at most
8388608. At most 8388608 total tuples. Stop at a billion UM-S ticks
and independently at four billion source work units. No declaration
may bypass the corresponding obligations by being unused.

Without a guide the project row count is zero. Otherwise the optional
README.trame is !b2 with exactly name target entry sources requires build
play notes verify. Bind name, windows-x64-vulkan13, main and the exact set
of linked application file stems without guide or runtime. See the
[surface guide](../../../../../bootstrap/surface/README.md) for prose,
workload and replay requirements. Each project row is seed, case, steps
and expected sum, sign-extended to u64 bit patterns. Reject negative zero,
sums outside [INT_MIN*steps, INT_MAX*steps] and duplicate first triples.

Compute globals bind only granted public arrays in entry reads then writes
order with their application slot indices. Follow by private block,
optional shared array and fuel. Builtins are declared on first demand
and sorted only for the entry interfaces. Initialize fuel before clearing
shared and source locals. For launch, evaluate X and bound it, then Y
and bound it, then Z and bound it before the three consecutive stores.
TrameDraw declares fuel but never initializes or references it.

### Player observations

Supply the checker with an independently selected, frozen player.trame
path. Reject any other bytes as a runtime part. Product-local claims about
this identity have no authority. The ordinary surface program supports
`--witness` and `--trials` with stdout exclusively for binary observations.
Start with
the graphics module length as LE32 and the bytes. A sample is result LE32
then remaining fuel LE64. An emission adds each state slot's raw words in
increasing public slot order. Fresh grants start zero with only the documented
events words set. Charge actual completed CPU kernel ticks only. A check
runs with a copy of the initialized state and its effects do not survive.
Use exact end-of-stream checks. Validate traces, workload sums and native
predicates separately from physical device checks. No image observations.

Fresh allocation is all slots zeroed. Put [1920,1080,8333,seed] at
events word 0 and [1,0,0,0,case] at 11. Always use 8000000000 ticks for
init, 64000000000 for check, 4000000000 for each bench or frame. Init
emits result 0. Frame result is present 1, idle 2 or quit 3. Each frame
shares one fuel budget across its calls and stops at the first nonzero
idle or quit test. There is no render or other implicit device work.

* Witness uses seed 6221105 and case 0. Emit init then emit check using
  the copy. For i=0..5 inclusive, mutate accumulated live events. For
  i<4 set [i,i%3] at 14 and 8334 at 2 then emit bench. For i=4 set
  [0,0] at 0. For i=5 set [1920,1080] at 0, 16 at 4, 1 at 12 and
  [9,0,0,0,0,0] at 16. In each iteration then emit frame.
* Trials starts afresh for each project row. Emit init. For i from zero
  to steps exclusive set i at events 14, then bench. Emit on every
  120th step and the final step, otherwise sample only. Require sum of
  signed results equal to the expected i64. After these steps set events
  2 successively to 0,1000,8333,16667,50000 and emit frame each time.
* In the linked module insert exactly one ASCII space before each CPU
  declaration and append the unchanged runtime suffix starting with LF.

### Native predicates

`--predicates` emits only binary data. For each predicate in plan order
emit function ordinal, arity and case count as three LE64, then visit all
tuples with the **first** axis changing fastest. For every tuple emit its
Boolean return as LE32 and completed ticks for that call as LE64. End each
claim with total ticks as LE64. There is no header or trailer. Require true
for each invocation, exact fuel and case correspondence, successful process
exit and EOF. Limit total predicate work to 1000000000 ticks. `--check`
requires the same native replay and totals without that stream and checks
the isolated application result. The ordinary source evaluator visits the
same domain with the last axis changing fastest.

### WinPlayerV1 service and import policy

Only use this profile for the exact player and optional scoped CPU
insertion. Its first runtime function, immediately after all CPU functions,
is WinSubmitV1 (ptr to u64). Redirect jumps for calls to that function
through 0x2400, then resume at its unmodified first site. The entry
WinPlayerV1 consumes three ptr arguments and returns a u32. All CPU
callees must be earlier CPU definitions. They receive only the buffer
grants in their commands. They cannot call the player or the service.

Take the basic console layout. Use four sections, inserting read-only
.app before .data (flags 0x40000040). Let E be the exclusive last guest
site end, B the next 4096 boundary at or after E+768, Z the total
payload length including the plan length prefix. The .text virtual end
is E+768, the raw end B. The exception table ends the chained guest
range at E. The two callbacks in the extension are leaf functions.
.app starts at B, virtual length 0x6000+Z, raw length rounded to 4096,
file offset B. File length ends at its raw end. Initialized data size is
0x1000 plus that raw length. Data size is 0x1c210000. The six imports are
ExitProcess, GetStdHandle, WriteFile, GetCommandLineW, LoadLibraryExW
and GetProcAddress, in that order. Unused and padding bytes are zero.

At B write the ordered LE32 entry RVAs of each CPU function. At B+0x1000
write one 64-byte record per service below, indexed from zero. Each has
one byte of library ordinal followed by its NUL-terminated ASCII symbol.
At B+0x5000 put the five fixed library names in 64-byte slots as UTF-16LE
(kernel32.dll, user32.dll, gdi32.dll, xinput1_4.dll, vulkan-1.dll). Use SYSTEM32 search only.
Classes 5 and 6 use vkGetInstanceProcAddr and vkGetDeviceProcAddr,
respectively. Payload begins at B+0x6000.

```text
1 DefWindowProcW
4 vkGetInstanceProcAddr
4 vkGetDeviceProcAddr
0 WriteFile
0 QueryPerformanceCounter
0 QueryPerformanceFrequency
0 GetSystemTimePreciseAsFileTime
0 Sleep
0 GetLastError
0 CreateFileW
0 CloseHandle
0 FlushFileBuffers
0 GetStdHandle
0 CreateDirectoryW
0 CreateMutexW
0 ReleaseMutex
0 GetTickCount64
1 MessageBoxW
1 SetProcessDpiAwarenessContext
1 LoadCursorW
1 RegisterClassW
1 GetSystemMetrics
1 CreateWindowExW
1 ShowWindow
1 DestroyWindow
1 IsIconic
1 GetClientRect
1 PeekMessageW
1 TranslateMessage
1 DispatchMessageW
1 GetActiveWindow
1 GetPointerInfo
1 ScreenToClient
1 GetMessageExtraInfo
1 SetCapture
1 TrackMouseEvent
1 ReleaseCapture
1 UpdateWindow
1 SetWindowTextW
1 InvalidateRect
1 GetDC
1 ReleaseDC
2 CreateCompatibleDC
2 DeleteDC
2 CreateDIBSection
2 SelectObject
2 DeleteObject
2 CreateFontIndirectW
2 SetBkMode
2 SetTextColor
2 GetTextExtentPoint32W
2 TextOutW
2 GdiFlush
2 GetTextMetricsW
3 XInputGetState
4 vkCreateInstance
4 vkEnumerateInstanceLayerProperties
4 vkEnumerateInstanceExtensionProperties
5 vkDestroyInstance
5 vkCreateWin32SurfaceKHR
5 vkDestroySurfaceKHR
5 vkCreateDebugUtilsMessengerEXT
5 vkDestroyDebugUtilsMessengerEXT
5 vkEnumeratePhysicalDevices
5 vkGetPhysicalDeviceProperties
5 vkGetPhysicalDeviceFeatures2
5 vkGetPhysicalDeviceQueueFamilyProperties
5 vkGetPhysicalDeviceSurfaceSupportKHR
5 vkGetPhysicalDeviceSurfaceCapabilitiesKHR
5 vkGetPhysicalDeviceSurfaceFormatsKHR
5 vkGetPhysicalDeviceFormatProperties
5 vkGetPhysicalDeviceMemoryProperties
5 vkEnumerateDeviceExtensionProperties
5 vkCreateDevice
6 vkDestroyDevice
6 vkGetDeviceQueue
6 vkDeviceWaitIdle
6 vkQueueWaitIdle
6 vkCreateSwapchainKHR
6 vkDestroySwapchainKHR
6 vkGetSwapchainImagesKHR
6 vkAcquireNextImageKHR
6 vkQueuePresentKHR
6 vkQueueSubmit
6 vkCreateImage
6 vkDestroyImage
6 vkGetImageMemoryRequirements
6 vkBindImageMemory
6 vkCreateImageView
6 vkDestroyImageView
6 vkCreateBuffer
6 vkDestroyBuffer
6 vkGetBufferMemoryRequirements
6 vkBindBufferMemory
6 vkAllocateMemory
6 vkFreeMemory
6 vkMapMemory
6 vkUnmapMemory
6 vkCreateSampler
6 vkDestroySampler
6 vkCreateShaderModule
6 vkDestroyShaderModule
6 vkCreatePipelineLayout
6 vkDestroyPipelineLayout
6 vkCreateGraphicsPipelines
6 vkCreateComputePipelines
6 vkDestroyPipeline
6 vkCreateDescriptorSetLayout
6 vkDestroyDescriptorSetLayout
6 vkCreateDescriptorPool
6 vkDestroyDescriptorPool
6 vkAllocateDescriptorSets
6 vkUpdateDescriptorSets
6 vkCreateCommandPool
6 vkDestroyCommandPool
6 vkAllocateCommandBuffers
6 vkFreeCommandBuffers
6 vkResetCommandBuffer
6 vkBeginCommandBuffer
6 vkEndCommandBuffer
6 vkCmdPipelineBarrier2
6 vkCmdCopyBuffer
6 vkCmdCopyBufferToImage
6 vkCmdFillBuffer
6 vkCmdBlitImage
6 vkCmdBindDescriptorSets
6 vkCmdBindPipeline
6 vkCmdDispatch
6 vkCmdDispatchIndirect
6 vkCmdBeginRendering
6 vkCmdEndRendering
6 vkCmdSetViewport
6 vkCmdSetScissor
6 vkCmdDraw
6 vkCmdDrawIndirect
6 vkCreateFence
6 vkDestroyFence
6 vkWaitForFences
6 vkResetFences
6 vkCreateSemaphore
6 vkDestroySemaphore
6 vkCreateQueryPool
6 vkDestroyQueryPool
6 vkCmdResetQueryPool
6 vkCmdWriteTimestamp2
6 vkGetQueryPoolResults
6 vkGetShaderInfoAMD
6 vkGetPipelineExecutablePropertiesKHR
6 vkGetPipelineExecutableStatisticsKHR
6 vkGetPipelineExecutableInternalRepresentationsKHR
6 vkResetCommandPool
5 vkGetPhysicalDeviceMemoryProperties2
```

### Player service encodings

Use the console startup, including event and fault routines, with entry
destination 0x2100 and integer result. Apply the following additional
regions, leaving holes zero. In the byte expressions, ^x means rel32 to
x, !n calls the ordinary kernel32 IAT slot n, %v/4 writes LE32 v,
and #again identifies the loop head. The syntax op?x means emit the
one-byte or little-endian two-byte opcode followed by rel32 to x.

Symbols are base B, plan B+0x6008, size Z-8, wnd E, debug E+512, entry
the actual wp_main first site, resume the unredirected wp_reply first
site, functions CPU count, symbols B+0x1000, libraries B+0x5000, count
152. The callback labels one, queue and store are E+128, E+160 and E+256.
control, defproc and counter are data RVA plus 0x210000, 0x5000 and
0x210308 respectively. A zero target means RVA zero.

```text
0x2100
498db700002100 498dbf00040000
4889f0 48ab 48898680000000 b800000006 48ab 498d870000210e 48ab b808000000 48ab
488d05 ^plan 48ab 48898688000000 b8 %size/4 48ab 31c0 48ab b808000000 48ab
498d8700002106 48ab 48898690000000 b800000008 48ab 498d8700002114 48ab 488986b8000000 b808000000 48ab
49c7471003000000 498b4720 48898698000000 488d05 ^wnd 488986a0000000
488d05 ^debug 488986a8000000 488d05 ^0 488986b0000000
49c7461801000000 49c7462802000000 498dbf0000210e b90000000e b001 f3aa
!3 4889c6 498dbf00002200 b900800000 #again 66ad 66ab 6685c0 840f?0x2300 ffc9 850f?again e9?0x3100

0x2300
48bbffffffffffffffff e9?entry

0x2400
498db700002100 488b6e08 4885ed 840f?0x2a00 4883fd01 840f?0x2900 4883fd02 840f?0x2940
4883ed10 4881e5fffdffff 4881fd %count/4 830f?0x3100 498b84ef00500000 4885c0 850f?0x27a0
488d3d ^symbols 4889e8 48c1e006 4801c7 0fb607 48ffc7 83f805 840f?0x2720 83f806 840f?0x2750
498b8cc700410000 4885c9 850f?0x2700 49898718010000 48c1e006 488d0d ^libraries 4801c1 31d2 41b800080000
!4 4885c0 840f?0x27a0 4889c1 498b8718010000 49898cc700410000 e9?0x2700

0x2700
4889fa !5 e9?0x2780

0x2720
488b8e40010000 4889fa 498b8708500000 4885c0 840f?0x27a0 ffd0 e9?0x2780

0x2750
488b8e48010000 4889fa 498b8710500000 4885c0 840f?0x27a0 ffd0 e9?0x2780

0x2780
498984ef00500000 e9?0x27a0

0x27a0
f6460902 850f?0x27c0 4885c0 840f?0x3100 e9?0x2800

0x27c0
4885c0 0f95c0 0fb6c0 e9?0x2e00

0x2800
488d7c2420 4989f3 488d7630 b909000000 f348a5 4c89de
488b4e10 488b5618 4c8b4620 4c8b4e28 ffd0 e9?0x2e00

0x2900
488b4e20 4881f900000008 870f?0x3100 488b7e10 488b7618 f3a4 31c0 e9?0x2e00

0x2940
488b4e20 4881f900000008 870f?0x3100 488b7e10 8a4618 f3aa 31c0 e9?0x2e00

0x2a00
488b86c0000000 483d %functions/4 830f?0x3100
4883bec800000040 870f?0x3100 4d8d9f00400000 4d39dc 830f?0x3100 4d8d9e10040000 4d3b5f08 870f?0x3100
49899f00010000 488b9ed0000000 4d893424 4c8d1d ^0x2d00 4d895c2408 4983c410 4983c610
498dbf60040000 498db700082100 b980000000 f348a5 49c7471023000000
498b8fc8002100 4801c9 498db700042100 4c89f7 f348a5
4c8d1d ^base 418b0483 4c8d1d ^0 4c01d8 ffe0

0x2d00
49c7471003000000 49899fd0002100 498b9f00010000 498b4500 e9?0x2e00

0x2e00
49898700002100 e9?resume

wnd
83fa14 840f?one 83fa10 840f?queue 83fa1f 840f?queue 83fa1c 840f?queue 81fa15020000 840f?queue 81fa4c020000 840f?queue 83fa02 840f?queue ff25 ^defproc

one
b801000000 c3

queue
4c8d1d ^control 418b8300030000 3d00040000 820f?store 49c783000004001f000000 b801000000 e9?store

store
4189c2 ffc0 41898300030000 49c1e205 4d01d3 41899300000400 4d898308000400 4d898b10000400 31c0 c3

debug
f048ff05 ^counter 31c0 c3
```

At the runtime boundary object 0 is 96 MiB of initialized player
memory C. Object 1 is immutable plan plus length-prefixed modules.
Object 2 is 128 MiB of initialized public buffer storage D. Marks for
C and D have corresponding offsets plus 0xe000000. C word 0 receives
the return value. Word 1 requests a CPU invocation (0), disjoint byte
copy (1), byte fill (2) or a closed call (16+index, add 512 for a
presence probe). Words 2..14 hold integer and pointer arguments. All
pointers originate in the pinned runtime and permitted service replies.
Only WinPlayerV1 has this service. It never uses an input-provided
address or call selector. The loader restricts DLL resolution to
System32. Resolve an extension only after binding the associated Vulkan
resolver. Words 16..23 hold C, plan, D, standard output, window procedure,
validation callback, image base, D marks. Words 24..26 hold CPU ordinal,
arity and remaining fuel. Words 40 and 41 are Vulkan instance and device.
Word 442 selects the output handle. Start on word 19. For option errors,
validation failures, device faults and probe pipeline diagnostics, use
GetStdHandle with STD_ERROR_HANDLE, then restore word 19. A short write
or clock failure sets word 28 and fails the invocation. The fault line
is 37 bytes including the LF, with an unsigned 32-bit mask in eight
lowercase hexadecimal digits after 0x. Measure each successful compute
pipeline from shader creation through module release on the actual
serial worker, using the same clock as the host probe.
The validation report counter is at C+0x308. Reject any report during a
validation run.

C+0x400 has 64 pairs for arguments, C+0x800 has 32 descriptors for CPU
buffers (ordinals 3..34). Only the disjoint grants of the current
command may be passed. Unused descriptors are empty. A view has a null
marks address. The service checks ordinal, arity, register and frame
space, sets CPU fuel and a synthetic return, pushes the arguments and
jumps directly to the indexed entry. Restore fuel, descriptors and
caller at CPU return. Any guest fault aborts. The initial command
line is at C+0x10000. Synchronous messages use C+0x300 for count and
C+0x40000 for up to 1024 32-byte records of message and both parameters.
Queue overflow emits cancel first. Unused fields in a cancel are ignored.


### Optional device editor binding (trame.local-review/1)

This is a separate **development export** of an already checked
`device/1` application. It is not a new spelling for any original
member. Keep the original program, all 11 members and source-bound
checks unchanged. Neither the portable compiler nor an application can
grant this capability. Select an additional trusted editor executable
by explicit host option only. Pin the whole file; accept lengths N from
1 through 2097152. The editor must support the local protocol in the
[surface contract](../../../../../bootstrap/surface/README.md).

The final checker command is
`application-feedback DIRECTORY PLAYER DESCRIPTOR PRODUCT EDITOR EXPORTED`.
Require the full `application-bound` check with those first four paths,
the installed review-capable player and target 10. Use an independently
selected editor and compare **every** byte of EXPORTED. The unique export
is the original checked PE with just these changes:

* Let B be its .app file offset, P=B+0x6008, L its original file length,
  A its original SizeOfImage, R=N rounded up to 4096. Add a fifth,
  initialized, read-only, non-executable section. Change NumberOfSections
  at 134 from 4 to 5; increase SizeOfInitializedData at 160 and
  SizeOfImage at 208 by R. Fill the formerly zero 40 bytes at 552
  with the section header: name `.review` followed by NUL, LE32 N,
  A, R, L, twelve zero bytes, LE32 0x40000040. Append the exact N
  editor bytes at L followed by R-N zeros. No existing RVA moves.
* Replace zero plan words 30 and 31 by A and N respectively, LE64.
  Do not admit a player-selected address or use this as a normal product.
* Extend only the closed call selector bound at 0x2436 (LE32 152 to
  168) and populate the following previously zero service rows, in
  the ordinary 64-byte format at B+0x1000 beginning with row 152.
  All other code, data, holes, padding and existing symbols stay exact.

```text
6 vkCmdCopyImageToBuffer
0 GetModuleFileNameW
0 ReadFile
0 GetFileSizeEx
0 CreatePipe
0 SetHandleInformation
0 SetNamedPipeHandleState
0 GetFileType
0 InitializeProcThreadAttributeList
0 UpdateProcThreadAttribute
0 DeleteProcThreadAttributeList
0 CreateProcessW
0 WaitForSingleObject
0 GetExitCodeProcess
0 GetFileInformationByHandle
0 GetFinalPathNameByHandleW
```

Only interactive device play can check a companion or request transfer;
a missing seal, probe or missing byte match must not enable anything.
Keep the controller bit of input word 13. Give a pointer begin or F8
press eight packets including the press to authorize one retired request
(last report word 0x80000000 and zero quit word). Acknowledge cancellation
or completion once and require request deassertion before accepting
another. Copy only on a transfer-capable surface, after successful
acquisition and at most 33554432 texels. Wait for the submission fence
before reading coherent memory. Never send or store a frame automatically;
the locally trusted editor owns consent. Recheck the exact editor with a
write/delete-denying open through process creation. The editor receives
only its input pipe and null outputs, not the player or device handles.

The display rows end at C+0xd0000 (4096 rows of ten words at C+0x80000).
Reserve C+0xd0000..0x100000 exclusively for review. The first seven
words are enabled, transfer available, remaining gesture lifetime, handled,
acknowledgment, armed and retired request. Words 8..12 own the transient
buffer. Word 16 starts file scratch. Words 32..66 hold pipe handles,
inheritance lists, process state and the local header. The two 32768-unit
UTF-16 paths start at C+0xd1000 and C+0xe1000. Compare 16384-byte chunks
at C+0xf1000 and C+0xf5000. The process attribute list is bounded to
4096 bytes at C+0xf9000. The anonymous pipe uses synchronous, nonblocking
writes. Retry a partial write from its first unsent byte and continue to
pump the application window while the editor is in control.

## Scheduled systems

Target 8, `systems/1`, is a private UM-S interpreter and static graph
product. Use a single original compact `!s1` module, or the closed
`rivo.systems/1` multi-module profile of target 6 with up to 256 modules.
The latter keeps its scalar registry restrictions and cannot add services.
No host service, native refinement or proof authority follows from a job.
Keep every original declaration, including unused functions, in the check.
Preserve the single module exactly as linked.trame. Use target 6's
linkage for a directory. Members 3 through 7 are job.trc, sites.trc,
result.trc, map.bin, events.bin. All lengths are bytes, build tag 8.
A static build without a job retains the exact four bytes `!1 ~` in
job.trc and result.trc and zero event bytes. It can infer defined
signatures and local handles, but never an unbound external contract.
A job supplies a private closed invocation. Run only after successful
static binding. Refuse publication on any diagnostic, incomplete run,
schedule refusal, exhausted resource or logical fault.

The sites record uses exact bare identifiers, single spaces and no
trailing newline. One row per step and terminator across all declarations
in original order. Map records are exactly eight u64 little-endian words
per site. All ordinals below start at zero unless marked otherwise.

```text
!1 (format trame.sites/1 sites [[MODULE FUNCTION SITE] ...])
[module ordinal, local declaration ordinal including imports, block ordinal,
 ordinal in block, opening bracket offset in module, byte past closing
 bracket in module, resolved global declaration ordinal plus one or zero,
 direct effect mask]
```

Resolve call, global, spawn and each service reference including ticket
operations and try_alloc. Preserve RIVO mask bits 1 load, 2 store,
4 global, 8 stack, 16 task, 32 channel, 64 cell. Add 128 pool, 256
window, 512 port, 1024 device transfer. A procedure call inherits the
callee summary through the transitive fixed point. Its own direct mask
is zero. Operation identity for dynamic events is the global site ordinal
plus one. Branch decisions use 1 first, 2 second, 0 otherwise.

The job has this exact field order. Every bracketed plural below is a
list of the indicated rows, which may be empty. Use the existing compact
wire spelling, field separation, complete-input requirement and bounds.
Natural fields are canonical u64. Hex strings are quoted lowercase
address-order bytes, empty where allowed. A value is a pair [LOW HIGH]
of raw u64 limbs. Scalars are zero-extended bit patterns at their declared
width. Pointer LOW is offset and HIGH is the one-based allocation ID.

```text
!1 (format trame.run/1 args [VALUE ...] objects [OBJECT ...] contracts [CONTRACT ...] channels [CHANNEL ...] services [SERVICE ...] ports [PORT ...] schedule [CHOICE ...] fuel N)
OBJECT   = [ALIGN 'bytes' 'marks']
CONTRACT = [NAME KIND AUTHORITY LENGTH 'sha256' [IN ...] [OUT ...] MASK [TAKE ...] [GIVE ...] [BIND ...]]
TAKE or GIVE or channel RULE = [BASE INDEX OFF LEN LOW HIGH EXP DISPOSE]
BASE     = arg | result | static
OFF, LEN = [constant N] | [arg INDEX]
BIND     = [PORTNAME read|write INTEGER_TYPE]
CHANNEL  = [FUNCTION_DECL SITE_ORDINAL [RULE ...]]
SERVICE  = [pool DECL BYTE_CAPACITY FAILURE_STATUS]
         | [window DECL OBJECT_ID ADDRESS OBJECT_BEGIN LENGTH]
         | [device DECL]
PORT     = [DECL PORTNAME read|write LOW HIGH]
CHOICE   = [task ACTOR STATUS]
         | [complete DECL TICKET STATUS COUNT 'bytes']
         | [visible DECL TICKET]
         | [timeout DECL TICKET]
         | [cancel DECL TICKET]
         | [cancelled DECL TICKET]
```

Every initial object has positive size, valid power-of-two alignment
and one mark byte 00 or 01 per byte. Create initial objects first, then
statics in declaration order. The root task, actor zero, owns initial
and static grants. No initial handles. Match every contract name exactly
once to kind fn, procedure, pool, window or device, a nonempty identifier
authority, positive artifact length, 32-byte digest, exact chapter 13
type lists in compact spelling and allowed inclusive effects. This is
a private model identity. No verification or trust in an actual artifact
is inferred. Service contracts have empty type and rule lists. Port
bindings are unique per device. No unused contract, duplicate service,
unbound import or undeclared operation. Foreign procedure execution
requires a selected transition relation and is unsupported in this model.

A rule selects the referenced entry argument, result (GIVE only), or
static by declaration ordinal. Add OFF to its logical pointer, take
positive LEN bytes, transfer reduced share (LOW + HIGH*2^64)/2^EXP with
EXP at most 127 and optional whole disposal right (0/1). Argument-derived
quantities require u64. Transfer only on the indicated edge. Entry grants
are supplied directly to the root. Defined calls and spawn transfer TAKE
to the new frame. Return and join transfer GIVE to the caller. A channel
row identifies the global declaration and global creation site. Its
rules refer to the payload tuple. No row means no transferred grants.
Post transfers to the channel and take receives exactly that publication.
Every transfer is atomic. Before debiting a holder, validate the credit
and reserve room for any growth after merging its segments. A same-holder
transfer must prove the debit even though its net change is zero. Reject a
memory access, retirement or submission that overlaps any outstanding
loan to the same object. Treat the two endpoints as a half-open interval.
Completion and visibility alone do not release that loan. Update pool
usage, disposal rights and ticket state only after the operation succeeds.
Prevent disposal loss, retained rights at frame
exit and stack escape. Frame stack storage requires full recovery.
Cell and channel identities, nonroot task numbers and tickets start at one
and never repeat. The task group cannot leak handles.


Use global declaration ordinals throughout the job. A pool capacity
counts live bytes. Failure status is a nonzero u16. A window is a
positive nonwrapping alias of an existing interval. Two aliases of
the same physical byte must agree. Ports follow the explicit FIFO.
Task choice STATUS is zero except for an explicit try_alloc failure,
which must equal the pool's failure status. Allocation success requires
capacity. A pending transfer may time out without changing rights.
Request cancellation once while pending. Acknowledgement completes with
status 2 and zero bytes. Completion while cancellation is pending is
also allowed. Otherwise completion uses the specified u16 and transferred
count, bounded by the loan. Supply exactly that many bytes for inbound,
none for outbound. Only the inbound prefix is updated and initialized.
Visibility requires completion and precedes finish, which alone restores
rights. Interrupts or other external choices require a separate profile.

An empty schedule selects the sole enabled task at each step and refuses
ambiguity or deadlock. A nonempty schedule is exhausted exactly, one
choice per completed tick. Require all ports consumed, no outstanding
tasks, channels or tickets, and a completed root. Fuel 1..100000000,
at most 1000000 events, 256 parameters or transferred values, 65536
active registers, 256 tasks, 256 frames per task, 4096 allocation,
cell, ticket and channel identities each. Implementation memory pools
are bounded independently. Exhaustion gives an unresolved result.
These limits do not widen any existing monitor profile.

```text
!1 (format trame.result/1 returns [[LOW HIGH] ...] ticks N)
```

events.bin concatenates one record per completed tick. Word fields and
value limbs are little-endian u64. No padding between records. Header
fields are tick (one-based), actor (MAX for external), operation, decision,
count of values, byte count. Follow with pairs LOW HIGH then raw bytes.
For a step use the result tuple. For a transfer use all destination
values, including the prepended try_alloc value. For call and spawn use
the argument tuple (append the new actor number as an additional pair for
spawn). For return use the returned tuple. For post use the whole input
tuple including tx. Store and io_write use the whole input tuple.
Load prepends its input pointer before the result. Free and write use
their whole input tuple. Submit prepends its input tuple before its
ticket. Finish prepends the ticket before the result tuple. Join and
take likewise prepend the consumed handle. Read and cas prepend all
inputs before the results. External operation numbers after the final
site are complete, visible, timeout, cancel and cancelled in that order.
Use [ticket,device declaration] then [status,count] for each, status and
count zero for all except complete and cancelled (2,0). Only external
complete has trailing bytes. The event, original site, selected rule,
bound definition, entering state and schedule must reconstruct every
effect, including identical writes, exact grants, implicit reclamation,
release and acquire edges. A record alone never authorizes a transition.


Handles have their one-based identity in LOW and zero in HIGH. A channel's
tx and rx share one identity. The root entry has empty TAKE and GIVE
lists and implicitly returns all original initial and static shares.
Neither caller storage nor statics have a transferable disposal right.
Dispose every pool object before root exit. Ordinary completion and
acknowledged cancellation both require a distinct visibility choice.
Even in a directory all site and declaration ordinals use the cumulative
original order, counting imports as declarations.


All masks are in 0..2047. Service masks must also allow the direct
bit for every referenced service operation, including cold sites.
An optional field immediately before schedule is
`faults [[MODEL DECL PORTNAME BIT] ...]`. MODEL is a nonempty identifier.
Rows are unique and refer to declared read ports and in-range bits.
The corresponding external choice `[flip MODEL DECL PORTNAME BIT]`
requires that exact authorization and matching next queued read. It
toggles that one logical bit in the queued value, without consuming the
read, changing rights or accessing any physical hardware. Use external
operation number six after the final site. Record [device declaration,
bit index], [old low,old high], [new low,new high], no trailing bytes.
The ordered choice supplies the model and port identity.


## Development exercise vectors

The unprivileged `exercise compiler.trc CASES.trc` command runs
producer unit vectors on functions from the independently parsed source
tree. No case is an admission rule or an independent expected verdict.
A successful exercise requires exact result values and full written
region equality for every row, with no logical fault.

```text
!1 (format trame.cases/1 calls [[NAME [ARG ...] [REGION ...] [ARG ...]] ...])
ARG = N | + | - | [ptr REGION_INDEX BYTE_OFFSET] | [u128 LOW HIGH] | [i128 LOW HIGH] | [TYPE BITS]
REGION = [words [N ...] [N ...]] | [bytes [N ...] [N ...]]
       | [words [N ...]] | [bytes [N ...]]
```

All N, LOW, HIGH and BITS fields are u64 naturals. A bare N denotes
u64. TYPE covers the other integer types through 64 bits, with unsigned
bit patterns that fit the width. Region indices start at zero. Each row
starts fresh with the declared initial contents. Two-item regions are
read-only. A third item grants writes and supplies the complete expected
contents of the same size. Words are aligned to 8, bytes to 1. No alias
between distinct regions. Empty lists are permitted. Limit each region
to 4 MiB, each call to 1000000 ticks. These public developer cases
cannot change the checker, expected results of independent checks or
installed inputs.

Job execution stores up to 12566528 bytes of logical objects and
as many initialization marks. Limit the live grant table to 262144
segments, active and retained call values to 131072 triples in total,
published channel payloads to 1048576 values over the run and the port
transcript to 65536 rows. These private storage limits complement the
tick and register bounds above. Exceeding any limit leaves the build
unresolved. Use refusal 199 for output space, 200 for a malformed job,
201 and 202 for binding and effect checks, 203 through 206 for objects,
services, ports and declared faults, and 207 through 211 for execution
and result limits. The four-byte empty job applies only to static builds.

Pair the development jobs in `cases/systems` with the original
`examples/put.trame`. The two valid jobs cover a six-tick store into an
uninitialized byte and the three-tick outside branch. The shortened
budget, missing store effect, one-past store and nonexisting actor must
all prevent publication. The digest in these inputs identifies a
one-byte public placeholder (ASCII a) for the private model only.
`cases/zuno/runtime.trc` covers both limbs of a predicate input,
timestamp wrap and carry, window placement and rank boundaries.

For device players, `--lifecycle` requires a rendered probe of at least
six submissions with workload and validation enabled. Preserve each
scripted packet. At submissions 1 and 4 use zero extent, at submission 3
request one less column (minimum one), and otherwise restore the client
size. Keep compute buffers across target rebuilds and drain before
retiring presentation resources. Exercise negative feature, storage and
allocation limits with the same checks as device selection. Also require
rejection of the all-bits host memory filter on a real four-byte storage
buffer and drop it before any binding. Check validation after the attempt.
Report heap usage where VK_EXT_memory_budget is available. These samples
do not establish a peak. Keep this probe separate from measured runs.

## Browser application package

Target 12, `web-app/1`, uses the chapter 14 web-mailbox/1 binding.
Accept a single original compact !w1 source for finite rules. For a
module use the original !w1 and one pinned !s1 source in that order.
Use the normal single input descriptor with target web-app/1 for rules.
Members 2 through 7 in order are linked.trame, program.wasm, sites.trc,
index.html, map.bin and adapter.js. All lengths are bytes, build tag 12.
Keep generated browser assets as outputs. No browser process, JavaScript
engine or external linker participates in building them.

Use at most 256 pages, 4096 queue slots, commands, tickets, nodes,
capabilities, routes and steps each, 253 state cells, 65536 expanded
sites and 4 MiB each of source, expansion, Wasm, page and adapter.
Check every cold expression. Validate all seven required observables,
canonical scalar input types and all declared scopes. The local adapter
has no external service grant. Deny requests through the regular
completion path. Require unique guard partitions over the projected
domains of cells and arguments read by guards. A stronger state invariant
requires a separate proof if this sufficient check fails. The private
checker bounds enumerated guard valuations at one million. Retain the
UM-S steps even for constant operands and unselected rules.

### Finite expansion

Use the following spelling, without layout other than one ASCII space
between siblings, and with no final LF. Consecutive indices start at zero.
Function, parameter, result and site names have prefixes f, p, v and s.
Use block b. The contract matching fN is cN. Each step has exactly one
result vN for site sN. The terminator has the next site index. Use
canonical unsigned decimal in single quotes and [bool +] or [bool -].

```text
!s1 (name Web entry f0 decls [[fn f0 [u32 u16 ...] [u32] c0 [[b [[p0 u32] [p1 u16] ...] [[s0 [[v0 bool]] [eq] [p0 [u32 '0']]] ...] [sN ret [...]]]]] ...])
```

Intern event names by first occurrence, capability result events first,
then each route ok and its bad event if present. Shared names have one
payload type and the union of their payload domains. Function f0 takes
u32 event, u16 argument (zero if absent), then state cells in order. Its
u32 choice starts at literal zero. For each rule in order emit event
equality with the literal event ordinal, the guard, and of these two,
then select between the one-based rule ordinal and the previous choice.
Return the final choice. Functions f1 through fR, one per rule, take the
same arguments. Lower writes in source order using only incoming cells,
then return the entire updated state tuple in declaration order. Next
place all emit commands, one function per command in rule and list order,
then the view commands. These take just the state tuple, returning bool
for the three Boolean operations, u16 otherwise. The dispatcher commits
one tuple and materializes commands using those results in order.

Emit operators after their operands, always left to right. Constants and
cell reads use operands directly, as does a u16 argument. Each bool arg
use emits eq of p1 and u16 one. Negation is inv. Other ordinary operators
use the original spelling. Decimal, hex4 and rgb565 keep the underlying
u16 operand for their format, literal text uses u16 zero. Compare colors
and identical numeric formats by eq of the operands. Literal-to-literal
comparison returns the constant bool for exact decoded scalar equality.
To compare one literal with a formatted number, use eq of the numeric
operand and the parsed u16 if the literal is canonical for the format.
Otherwise use constant false. Preserve both operand computations.

For decimal D against hex4 H in either order, emit le(1000,D),
le(D,9999), and of these results. For k in 1000,100,10,1 emit div(D,k)
then rem(quotient,10) for each digit. Start the accumulator with the
first digit. For each later digit emit mulw(accumulator,16) then
addw(product,digit). Finish with eq(accumulator,H) and and(inRange,equal).
Use u16 throughout the arithmetic. This handles shared spellings without
granting a string runtime.

### Physical rules

Use the standard version 1 Wasm header and only sections 1,3,5,7,10 in
that order. Use shortest unsigned LEB except signed LEB for i32.const.
One type per function in function order. Every value is i32. A function
references its own type index. A fixed min/max memory of the declared
page count is the only memory. Export memory then dispatch under those
two names. Use one i32 local group for the declared extra locals, or no
groups if empty. No imports, custom sections, tables or other bytes.

First place all N expanded functions in order. Each has one extra local
per step. Emit local.get (index among parameters then temporaries) or
i32.const for each operand in order, the i32 operation, then local.set
to the result index. inv uses eqz. Compare unsigned. Mask wrapping
arithmetic with const 65535 and before the set. For select load the
condition, if empty, load yes, set the result, else, load no, set the
same result, end. Use Q = const 52429 mul const 10 shr_u const 9 shr_u,
which divides any u16 by ten exactly. For div load the numerator then
apply Q zero through three times according to the constant denominator
1,10,100,1000. For rem load the numerator twice, Q, const 10 mul sub.
The return site loads its operands in order and ends the function with
0x0b. Use target 8 sites.trc and its 64-byte rows on the expanded bytes
as the prefix of map.bin. Append one pair of LE64 offsets per site in
order, begin and exclusive end within its function's instructions after
the local declaration vector, including the final end in the ret site.

Below, C(x), G(x) and S(x) mean i32.const, local.get and local.set.
Use unsigned compares and logical right shifts, empty signature on
every if and loop. L and W are i32.load and i32.store. B, H and P are
load8_u, load16_u and store8. Use alignment exponent zero and offset
zero except where an explicit nonzero offset is specified. Stack
abbreviations describe exact instruction sequences. No implicit folds.
I and O are the input and output bounds. A is I+O rounded up to four.
Keep the phase at A, state cell j at A+4+4*j, then ticket slots at T
immediately after the last state cell, four bytes per ticket. Check
extent against page count. Unused slots contain zero. Use fresh opaque
callback identities on every allocation, independent of the wire number.

Function N takes one capability ordinal and returns a wire ticket.
One extra local i at index 1. Scan for the lowest available slot. The
slot records the capability ordinal plus one. C(0) reports exhaustion.
A slots address instruction sequence ADDR(i) is G(i) C(4) mul C(T) add.

```text
loop
  G(1) C(tickets) lt if
    ADDR(1) L eqz if
      ADDR(1) G(0) C(1) add W
      G(1) C(1) add return
    end
    G(1) C(1) add S(1) br 1
  end
end
C(0) end
```

Function N+1 is the dispatcher (four inputs, four results). It has
9+C extra locals for C cells. Indices 4..12 are event, argument, choice,
cursor, ticket, value, length, digit, redraw. Cells start at 13.
FAIL(s) means if C(s) C(I) C(0) G(3) return end. OK means
C(0) C(I) C(0) G(3) return. For an immediate required total size n,
SIZE(n) means G(2) C(n) eq eqz FAIL(1). STATE loads G(13+j) in order.
ARGS means G(4) G(5) STATE. Dispatch code in order follows.

```text
G(1) FAIL(1)
G(2) C(8) lt FAIL(1)
C(I) G(2) lt FAIL(1)
C(0) L G(0) eq eqz FAIL(1)
C(4) L G(2) C(8) sub eq eqz FAIL(1)
C(I) S(7)
G(0) C(1) eq if
  SIZE(8) C(A) L FAIL(1)
  C(1) S(12)
  for each cell j: C(initial) S(13+j)
  C(A) C(1) W
else
  G(0) C(4) eq if
    SIZE(8)
    C(A) L C(1) eq C(A) L C(2) eq or eqz FAIL(1)
    C(A) C(3) W OK
  end
  G(0) C(3) eq if
    SIZE(8) C(A) L C(2) eq eqz FAIL(1) C(A) C(1) W OK
  end
  C(A) L C(1) eq eqz FAIL(1)
  G(0) C(2) eq if SIZE(8) C(A) C(2) W OK end
  for each route: ROUTE(ok) then ROUTE(bad) if defined
  for each capability: COMPLETE
  G(4) eqz FAIL(1)
  G(4) C(1) sub S(4)
  for each cell j: C(A+4+4*j) L S(13+j)
  ARGS call 0 S(6)
  G(6) eqz FAIL(2)
  for each rule r (one-based):
    G(6) C(r) eq if
      ARGS call r
      for each cell j in reverse: S(13+j)
      C(redraw) S(12)
    end
end
for each cell j: C(A+4+4*j) G(13+j) W
for each rule r with nonempty emit:
  G(6) C(r) eq if
    for each emitted command: COMMAND
  end
G(12) if
  for each view command: COMMAND
end
C(0) C(I) G(7) C(I) sub G(3) end
```

ROUTE is G(0) C(tag) eq if SIZE(n) C(event+1) S(4) PAYLOAD end.
Use the chapter 14 tags. For activation and bad, n=8 and omit PAYLOAD.
For a u16, n=10 with C(8) H S(5). For toggle, n=9 with C(8) B S(5)
C(1) G(5) lt FAIL(1). COMPLETE for capability j follows.

```text
G(0) C(65536+j) eq if
  SIZE(14)
  C(8) L S(8) G(8) eqz FAIL(1) C(tickets) G(8) lt FAIL(1)
  C(12) H S(5) C(5) G(5) lt FAIL(1)
  G(8) C(1) sub S(8)
  ADDR(8) L C(j+1) eq eqz FAIL(1)
  ADDR(8) C(0) W C(event+1) S(4)
end
```

COMMAND has its own function f and output tag t. Let h be 16 for
copy, 12 otherwise. NEXT(k) means G(7) C(k) add S(7). BYTE(value)
means G(7) value P NEXT(1). Generate this sequence.

```text
STATE call f S(9)
LENGTH
C(I+O) G(7) G(10) add C(h) add lt FAIL(2)
if copy only: C(destination) call N S(8) G(8) eqz FAIL(2)
G(7) C(t) W
G(7) G(10) C(h-8) add W(offset 4)
G(7) C(destination) W(offset 8)
if copy only: G(7) G(8) W(offset 12)
NEXT(h)
CONTENT
```

LENGTH for fixed outputs is C(size) S(10), using 1 for bool, 3 for
fill, 7 for color text, 4 for hex4 and the exact decoded UTF-8 byte
count for literals. For decimal use C(1) S(10) then for j=1..4 use
C(10^j-1) G(9) lt if C(j+1) S(10) end. Content is as follows.

* Boolean uses BYTE(G(9)). Literal uses BYTE(C(b)) per UTF-8 byte.
* For decimal j=4 down to 0, emit G(9), Q repeated j times, S(11),
  BYTE(G(11) G(11) Q C(10) mul sub C(48) add). For each j>0 put the
  whole digit including S(11) inside C(j) G(10) lt if ... end.
* HEX(x) means x C(15) and S(11) BYTE(G(11) C(48) add C(9) G(11) lt
  C(7) mul add). For hex4 emit HEX(G(9) C(k) shr_u) for k=12,8,4,0.
* For red, green and blue in order, use k=11,5,0 and w=5,6,5.
  Emit G(9) C(k) shr_u C(2^w-1) and S(11), then G(11) C(8-w) shl
  G(11) C(2*w-8) shr_u add S(10). For fill emit BYTE(G(10)) after
  each such channel. For color text begin with BYTE(C(35)), then use
  HEX(G(10) C(4) shr_u) HEX(G(10)) after each channel.
* Enforce combined command count and conservative output capacity per
  rule plus its redraw, and separately for the initial view. A decimal
  contributes up to five bytes. Check ticket capacity before committing
  any external command batch. On status 2 contain failure and dispose.

### Browser adapter binding

The local web environment serves exactly the checked package from a
dedicated secure origin with no transformations, service worker, other
scripts, extension privileges or fallback paths. Use text/html for
index.html, a JavaScript media type for adapter.js, and exactly
application/wasm for program.wasm. Make the static files immutable
and use the named UTF-8 bytes. Expose no granted external capability.
Only the explicit same-origin program load is required. Instantiation
comes after an exact byte-length and SHA-256 comparison. A new closure
binds each instance. Every new request has a distinct object, which
must still be the current slot owner at callback entry. Reservation
persists until delivery or cleanup. Denial uses a microtask. No host
request bytes leave the closure.

Both page and adapter use LF, including a final LF. Use this exact
page. It leaves the application root empty on loading failures.

```html
<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Trame</title>
<style>
:root{color-scheme:light dark;font:112.5%/1.5 system-ui,sans-serif}
body{margin:0 auto;padding:clamp(1rem,5vw,4rem);max-width:48rem}
main,section,li{display:grid;gap:1rem}
input,button{box-sizing:border-box;font:inherit;max-width:100%;padding:.55rem .85rem}
button{cursor:pointer}canvas{max-width:100%;height:auto}
[aria-invalid=true]{outline:3px solid #de5700}
:focus-visible{outline:3px solid #579fea;outline-offset:3px}
output,div{overflow-wrap:anywhere;white-space:pre-wrap}
</style>
<script defer src="adapter.js"></script></head>
<body><p id="notice" role="status">Loading Trame application...</p><main id="root"></main></body></html>
```

The following adapter has one substitution. Replace @DATA@ with

```text
[pages,queue,input,output,commands,tickets,wasmLength,"wasmSha256",[[kind,parent,width,height,[scalar,...]],...],[[source,trigger,bad],...],[port,...]]
```

Use no whitespace, lower-case hex digest and canonical unsigned decimal.
In order from 1, node kinds are input, button, output, status, canvas,
group, list, item and check. Parent is zero for root or one plus the
earlier node index. Scalars are Unicode code points of the exact label,
in order. Source is a zero-based node index. Trigger numbers from 1
are commitHex4, inputU16, activate, toggle, text, resize, focus, submit,
key, pointer, composition. Bad is 1 for a fallible route, 0 otherwise.
Port kinds from 1 are copy, download, fetch and store. This closed
binding gives source text no script or markup interpretation.

```js
"use strict";
(()=>{
const [pages,limit,input,output,maximum,slots,length,hash,nodes,routes,ports]=@DATA@;
const root=document.getElementById("root"),notice=document.getElementById("notice");
const controls=[],fifo=[],pending=new Map(),instance={},decoder=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});
const encoder=new TextEncoder(),listeners=new AbortController(),observers=[];
let wasm,sequence=1,live=true,running=false,ready=false,paused=false,users=0,closing=false;
let background=false,wantPause=document.hidden;
function need(ok){if(!ok)throw Error("Contract");}
function stop(message){
 if(!live)return;
 live=false;ready=false;listeners.abort();
 for(const observer of observers)observer.disconnect();
 observers.length=0;pending.clear();fifo.length=0;controls.length=0;
 root.replaceChildren();notice.textContent=message;
}
function fail(){stop("The application stopped safely. Reload to restart.");}
function listen(target,event,action){
 target.addEventListener(event,e=>{if(live)try{action(e);}catch{fail();}},{signal:listeners.signal});
}
function data(bytes){return new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);}
function pair(x,y){
 for(const n of [x,y])need(Number.isInteger(n)&&n>=0&&n<=4294967295);
 const b=new Uint8Array(8),v=data(b);
 v.setUint32(0,x,true);v.setUint32(4,y,true);return b;
}
function word(n){
 need(Number.isInteger(n)&&n>=0&&n<=65535);
 return Uint8Array.of(n&255,n>>>8);
}
function denied(request){
 if(!live||request.instance!==instance||pending.get(request.ticket)!==request||request.queued)return;
 request.queued=true;
 const b=new Uint8Array(6),v=data(b);
 v.setUint32(0,request.ticket,true);v.setUint16(4,1,true);
 fifo.push([65536+request.port,b,request]);drain();
}
function decode(b,disposing){
 const v=data(b),items=[],fresh=new Set();
 for(let i=0;i<b.length;){
  need(items.length<maximum&&i+12<=b.length);
  const t=v.getUint32(i,true),n=v.getUint32(i+4,true),id=v.getUint32(i+8,true);
  need(n>=4&&n<=b.length-i-8&&t>=1&&t<=11&&(!disposing||t===11));
  const value=b.slice(i+12,i+8+n);
  if(t<=6){
   need(id<nodes.length);
   const k=nodes[id][0];
   need([[],[3,4],[1],[1],[5],[1,2,9],[9]][t].includes(k));
   if(t<=2)items.push([t,id,decoder.decode(value)]);
   else if(t===4){need(value.length===3);items.push([t,id,value]);}
   else{need(value.length===1&&value[0]<=1);items.push([t,id,value[0]]);}
  }else if(t===11){
   need(id<ports.length&&value.length===0);items.push([t,id]);
  }else{
   need(ports[id]===t-6&&value.length>=4&&pending.size+fresh.size<slots);
   const ticket=data(value).getUint32(0,true);
   need(ticket!==0&&!fresh.has(ticket)&&!pending.has(ticket));fresh.add(ticket);
   const bytes=value.slice(4);
   if(t===7)decoder.decode(bytes);
   if(t===9)need(bytes.length===0);
   items.push([t,id,{instance,port:id,ticket,bytes,queued:false}]);
  }
  i+=8+n;
 }
 return items;
}
function apply([t,id,v]){
 if(t===11)return;
 if(t>=7){
  pending.set(v.ticket,v);
  queueMicrotask(()=>{try{denied(v);}catch{fail();}});return;
 }
 const e=controls[id];
 if(t===1)e.textContent=v;
 if(t===2)e.value=v;
 if(t===3)e.setAttribute("aria-invalid",String(!!v));
 if(t===4){
  const c=e.getContext("2d");need(c&&!c.isContextLost?.());
  c.fillStyle="rgb("+v.join(",")+")";c.fillRect(0,0,e.width,e.height);
 }
 if(t===5&&v)e.focus();
 if(t===6)e.checked=!!v;
}
function send(tag,payload=new Uint8Array()){
 const memory=wasm.memory.buffer,n=payload.length+8;
 const view=new Uint8Array(memory,0,n);
 need(memory.byteLength===pages*65536&&n<=input);
 view.set(pair(tag,payload.length));view.set(payload,8);
 const r=wasm.dispatch(tag,0,n,sequence);
 need(Array.isArray(r)&&r.length===4&&r.every(Number.isInteger));
 const [status,offset,size,reply]=r.map(x=>x>>>0);
 need(wasm.memory.buffer===memory&&reply===sequence&&offset===input&&size<=output&&(!status||!size));
 const copied=new Uint8Array(memory,input,size).slice();sequence=(sequence+1)>>>0;
 if(status===1&&tag>=256&&tag<65536){notice.textContent="Input rejected.";return;}
 need(status===0);
 const commands=decode(copied,tag===4);
 for(const command of commands){if(!live)return;apply(command);}
}
function drain(){
 if(!ready||running||!live)return;
 running=true;
 try{
  while(live){
   if(closing){send(4);stop("");break;}
   if(paused!==wantPause){send(wantPause?2:3);paused=!paused;continue;}
   if(paused||!fifo.length)break;
   const [tag,b,request]=fifo.shift();
   if(request){
    need(pending.get(request.ticket)===request&&request.queued);pending.delete(request.ticket);
   }else users--;
   send(tag,b);
  }
 }catch{fail();}finally{running=false;}
}
function route(i,b){
 if(!live||closing)return;
 if(users>=limit){notice.textContent="Queue full. Try again.";return;}
 const bad=b===null||b.length+8>input;
 need(!bad||routes[i][2]===1);
 fifo.push([256+i*2+Number(bad),bad?new Uint8Array():b,null]);users++;drain();
}
function scalar(s){
 if(typeof s!=="string"||s.length+8>input)return null;
 for(const c of s){const v=c.codePointAt(0);if(v>=55296&&v<=57343)return null;}
 return encoder.encode(s);
}
function bind([id,kind],i){
 const e=controls[id],push=b=>route(i,b);
 if(kind===1)listen(e,"change",()=>push(/^[0-9a-fA-F]{4}$/.test(e.value)?word(parseInt(e.value,16)):null));
 if(kind===2)listen(e,"input",()=>push(/^(0|[1-9][0-9]{0,4})$/.test(e.value)&&Number(e.value)<=65535?word(Number(e.value)):null));
 if(kind===3)listen(e,"click",()=>push(new Uint8Array()));
 if(kind===4)listen(e,"change",()=>push(Uint8Array.of(+e.checked)));
 if(kind===5)listen(e,"input",x=>{if(!x.isComposing)push(scalar(e.value));});
 if(kind===6){
  const observer=new ResizeObserver(()=>{if(live)try{push(pair(e.clientWidth,e.clientHeight));}catch{fail();}});
  observers.push(observer);observer.observe(e);
 }
 if(kind===7){listen(e,"focus",()=>push(Uint8Array.of(1)));listen(e,"blur",()=>push(Uint8Array.of(0)));}
 if(kind===8)listen(e,"keydown",x=>{if(x.key==="Enter"&&!x.isComposing)push(scalar(e.value));});
 if(kind===9)listen(e,"keydown",x=>push(scalar(x.key)));
 if(kind===10)listen(e,"pointerdown",x=>{
  const r=e.getBoundingClientRect();
  const a=Math.floor((x.clientX-r.left)*e.width/r.width),b=Math.floor((x.clientY-r.top)*e.height/r.height);
  push(a>=0&&a<e.width&&b>=0&&b<e.height?pair(a,b):null);
 });
 if(kind===11)listen(e,"compositionend",x=>push(scalar(x.data)));
}
function mount(){
 const tags=["","input","button","output","div","canvas","section","ol","li","input"];
 for(const [kind,parent,width,height,codes] of nodes){
  const e=document.createElement(tags[kind]),label=codes.map(c=>String.fromCodePoint(c)).join("");
  e.setAttribute("aria-label",label);
  if(kind===1)e.placeholder=label;
  if(kind===2)e.textContent=label;
  if(kind===4){e.setAttribute("role","status");e.setAttribute("aria-live","polite");}
  if(kind===5){e.width=width;e.height=height;e.textContent=label;listen(e,"contextlost",fail);}
  if(kind===6)e.setAttribute("role","group");
  if(kind===9)e.type="checkbox";
  (parent?controls[parent-1]:root).append(e);controls.push(e);
 }
 routes.forEach(bind);
}
function visibility(){wantPause=background||document.hidden;drain();}
async function start(){
 listen(document,"visibilitychange",visibility);
 listen(window,"pagehide",e=>{
  if(e.persisted){background=true;visibility();}
  else{closing=true;if(ready)drain();else stop("");}
 });
 listen(window,"pageshow",()=>{background=false;visibility();});
 const response=await fetch("program.wasm",{cache:"no-store",credentials:"omit",mode:"same-origin",redirect:"error"});
 need(response.status===200&&response.headers.get("content-type")==="application/wasm");
 const bytes=await response.arrayBuffer();need(bytes.byteLength===length);
 const digest=new Uint8Array(await crypto.subtle.digest("SHA-256",bytes));
 need(Array.from(digest,x=>x.toString(16).padStart(2,"0")).join("")===hash);
 const result=await WebAssembly.instantiate(bytes,{});
 if(!live)return;
 wasm=result.instance.exports;mount();notice.textContent="";
 running=true;send(1);running=false;ready=true;drain();
}
start().catch(fail);
})();
```

### Module-form browser applications

Supply the original !s1 as `--module PATH` on a web-app/1 build of
a module-form !w1. Retain the two positive lengths, !w1 then !s1,
and exactly `!1 (format trame.web-source/1 target web-app/1)` as the
input descriptor. Require the module artifact's exact length and SHA-256
and its role name per chapter 14. Preserve the submitted !s1 as
linked.trame, including whitespace. Use the same physical site map and
section conventions as the rules binding, without a generated pick
function. A module remains subject to independent review of its entire
contract, including error relations, progress and host authority.

Resolve all five hook names to definitions with the specified
[ptr u32 ptr u32] -> [u16 u32] type. Retain the module's own entry.
Embedded source instructions use bool, u8, u16, u32 and ptr. Support u64
positions and i128 displacements via the checked small range below.
Allow one bounded static, direct earlier-defined calls, typed parallel
edges and loops. No imports, stack objects, linear handles or services
within the physical Wasm subset. Keep unsupported lowering unresolved.
For each function accept up to 256 parameters and results, at most
4096 local values in any block including parameters, at most 64 active
calls and up to 16384 functions. All constants, parameters and results
including cold sites have to fit this subset.

Also admit input text on committed input, canvas resize, focus on
focusable controls, submit on Enter, key on focusable controls,
canvas pointer down and completed input composition. Each of these has a
bad event except focus. Map the exact client rectangle to the declared
canvas by scaling and rounding down. Use all chapter 14 capability
kinds. This development adapter has no grants. It returns denials with
a fresh allocation identity, including on wire ticket reuse. A completion
presented to the module must match the pending request before entry.
Require complete to return exactly that validated record for step.
Use only display commands from view and release commands from dispose.

Use one type per function, user functions in declaration order excluding
the static, then the address, division, transfer and dispatch functions.
Each user signature gains one trailing i32 fault result, zero on return.
With N user functions, the signatures of the last four are (3,1),
(2,2), (3,1) and (4,4) in parameter and result counts. Export the
last under dispatch. Use the same opcode notation and shortest LEB rules.
An i32 constant above 2147483647 uses its negative signed interpretation.

Keep A from the finite layout. The words at A+0,4,8,12,16,20,24
are phase, remaining steps, input length, initialized output prefix
length, physical output base, output capacity and read-only state flag.
Reserve A+28. Put the static at U=A+32 and a same-size rollback region
immediately after it. Use size D=0 and alignment 1 for an absent static.
Static size is at most 131072 and align at most 16. Require both regions
inside memory. Mailbox allocations are separate with logical alignment
four. Wasm accesses use alignment hint zero even for aligned objects.

Encode a pointer as object*33554432 + offset. Object 0 is input, 1
output and 2 static. Offset 0..length inclusive. No pointer conversion.
Restrict all u64 and i128 values to 0..16777216 and
-16777216..16777216 respectively. Only use these for literals, position,
address formation, checked casts, selects, transfers and equality.
Preserve the exact encoded identity for equality. All access sites call
function N with pointer, width and writing flag. Width zero checks
position only. Return -1 on denial. Output writes can extend the
initialized prefix without a gap. Reading beyond the prefix fails.
Static stores are forbidden during view.

```text
address locals 3..6: object, offset, limit, base
G(0) C(25) shr S(3)
G(0) C(33554431) and S(4)
G(4) G(1) C(1) sub and G(1) eqz eqz mul if C(-1) return end
G(3) eqz if
  G(2) if C(-1) return end
  C(A+8) L S(5)
else
  G(3) C(1) eq if
    C(A+20) L S(5) C(A+16) L S(6)
    G(1) if
      C(A+12) L G(4) lt if C(-1) return end
      C(A+12) L G(4) G(1) add lt if
        G(2) eqz if C(-1) return end
        G(4) G(1) add G(5) le if C(A+12) G(4) G(1) add W end
      end
    end
  else
    G(3) C(2) eq eqz if C(-1) return end
    C(alignment) G(1) lt if C(-1) return end
    G(2) C(A+24) L and if C(-1) return end
    C(D) S(5) C(U) S(6)
  end
end
G(5) G(4) G(1) add lt if C(-1) return end
G(6) G(4) add end

division locals 2..4: quotient, remainder, i
C(32) S(4)
loop
  G(4) C(1) sub S(4)
  G(3) C(1) shl G(0) G(4) shr C(1) and or S(3)
  G(1) G(3) le if
    G(3) G(1) sub S(3)
    G(2) C(1) G(4) shl or S(2)
  end
  G(4) br_if 0
end
G(2) G(3) end

transfer(dst,src,count) local 3: i
loop
  G(3) G(2) lt if
    G(0) G(3) add G(1) G(3) add B P
    G(3) C(1) add S(3) br 1
  end
end
C(0) end
```

The division loop shifts in precisely the original numerator bits and
only subtracts a positive denominator. Its remainder before subtraction
never exceeds the prefix of the numerator consumed so far. The transfer
helper is used only for disjoint or forward-safe copies.

For a user body let M be the largest parameter-plus-local count
of any one block, P its input arity and R its return arity. Use M-P+5
extra locals, with pc=M, X=M+1, Y=M+2, Z=M+3 and V=M+4. ABORT
means R copies of C(0), C(1) return. GUARD means if ABORT end.
Use a single loop, then ABORT end after closing the loop. For each
source block in order put G(pc) C(blockOrdinal) eq if ... end inside
the loop. Map each site from its fuel prefix through its last own
instruction, excluding the enclosing block scaffolding. Fuel prefix is
C(A+4) L eqz GUARD C(A+4) C(A+4) L C(1) sub W.

Use local.get at the block-local ordinal or an exact i32.const for
each value. For ret load the values in order, then C(0) return. For
go load all edge values, set destination parameters in reverse order,
then C(destinationBlockOrdinal) S(pc) br 1. For if load the condition
and use if ... else ... end with the same edge sequences using br 2.
For call load all operands, call the function index, GUARD, set
the result locals in reverse order. For global use C(67108864) and
set the result. For all other steps load each operand in order and
immediately set it into X, Y, Z respectively. Use these sequences
then set the result once, except for a store. BITS is the input bit
width and MAX is its full low mask. MASK means C(MAX) and.

```text
add     G(X) G(Y) add S(V) G(V) G(X) lt GUARD C(MAX) G(V) lt GUARD G(V)
sub     G(X) G(Y) lt GUARD G(X) G(Y) sub
mul     G(Y) if C(MAX) G(Y) call N+1 S(Z) S(V) G(V) G(X) lt GUARD end G(X) G(Y) mul
addw    G(X) G(Y) add MASK
subw    G(X) G(Y) sub MASK
mulw    G(X) G(Y) mul MASK
div     G(Y) eqz GUARD G(X) G(Y) call N+1 S(Z) S(V) G(V)
rem     G(Y) eqz GUARD G(X) G(Y) call N+1 S(Z) S(V) G(Z)
and/or/xor/eq/lt/le   G(X) G(Y) corresponding i32 op
inv     G(X) C(MAX) xor
shl     G(Y) C(BITS) lt eqz GUARD G(X) G(Y) shl MASK
lsr     G(Y) C(BITS) lt eqz GUARD G(X) G(Y) shr
bits    G(X)
select  G(X) if G(Y) S(V) else G(Z) S(V) end G(V)
off     C(16777216) G(X) C(33554431) and G(Y) add lt GUARD
        G(X) G(Y) add S(V) G(V) C(0) C(0) call N C(-1) eq GUARD G(V)
pos     G(X) C(33554431) and
load    G(X) C(bytes) C(0) call N S(V) G(V) C(-1) eq GUARD
        G(V) memory-load
store   G(X) C(bytes) C(1) call N S(V) G(V) C(-1) eq GUARD
        G(V) G(Y) memory-store
```

Append S(V) C(1) G(V) lt GUARD G(V) to a Boolean load. For bool,
BITS=1, MAX=1 and memory width is one. Use zero-extending i32 loads
and stores of the exact byte width. For cast, if source is i128 and
target is different, first emit C(16777216) G(X) lt GUARD. Unless
both are i128, emit C(targetMax) G(X) lt GUARD, using 16777216 for
either bounded wide target. Finish every cast with G(X). Keep bits only
for ordinary equal widths. No arithmetic with either wide type.
Only use represented i32 shift counts, all in range.

The dispatcher uses no extra import for checked copies. COPY(d,s,n)
means the three argument expressions then call N+2 then S(10).
Return helper failures to the caller before resuming the adapter.
Check every cold function and the exact operation and effect inventory
in the original module, including input and output types of all blocks.

Module dispatcher has 8 additional locals, indices 4..11. Use
4=accepted, 5=status, 6=used, 7=total, 8=redraw, 9=cursor, 10=scratch
and 11=record length. Define RUN(hook,n,d,c,r) below with literal
instruction sequences n,d,c and constant r. CHECK requires zero status.
REJECT restores the state on status 1 before returning zero bytes.

```text
RUN:
  C(A+8) n W C(A+12) C(0) W C(A+16) d W C(A+20) c W C(A+24) C(r) W
  C(0) n C(33554432) c call hook FAIL(2) S(6) S(5)
  C(A+12) L G(6) lt FAIL(2)
CHECK:
  G(5) FAIL(2)
REJECT:
  G(5) C(1) eq if
    G(6) FAIL(2)
    COPY(C(U),C(U+D),C(D))
    C(1) C(I) C(0) G(3) return
  end
  CHECK
```

Generate the dispatch prefix through the five header checks exactly as
for rules, stopping before C(I) S(7). Then emit the following. A static
is initialized in original byte order, including zero bytes. Omit the
initialization stores if there is no static. Input acceptance is
conditioned on admission by the sealed adapter. Its scalar encoding,
exact sequence, ticket lifetime, viewport and denial checks remain
mandatory, even when the dispatcher also checks a record.

```text
C(A+4) C(1000000) W
G(0) C(1) eq if
  SIZE(8) C(A) L FAIL(1)
  for each static byte j: C(U+j) C(value) P
else
  G(0) C(4) eq if
    SIZE(8)
    C(A) L C(1) eq C(A) L C(2) eq or eqz FAIL(1)
    RUN(dispose,G(2),C(I),C(O),0) CHECK
    C(A) C(3) W C(0) C(I) G(6) G(3) return
  end
  G(0) C(3) eq if SIZE(8) C(A) L C(2) eq eqz FAIL(1) C(A) C(1) W OK end
  C(A) L C(1) eq eqz FAIL(1)
  G(0) C(2) eq if SIZE(8) C(A) C(2) W OK end
  for each route: EVENT(ok) then EVENT(bad) if defined
  for each capability j:
    G(0) C(65536+j) eq if
      SIZE(14) C(8) L eqz FAIL(1) C(12) H C(1) eq eqz FAIL(1)
      C(1) S(4)
    end
  G(4) eqz FAIL(1)
end
COPY(C(U+D),C(U),C(D))
G(0) C(1) eq if
  RUN(init,G(2),C(I),C(O),0)
else
  C(65535) G(0) lt if
    RUN(complete,G(2),C(I),C(O),0) CHECK
    G(6) G(2) eq eqz FAIL(2)
    C(0) S(9)
    loop
      G(9) G(6) lt if
        G(9) B C(I) G(9) add B eq eqz FAIL(2)
        G(9) C(1) add S(9) br 1
      end
    end
  end
  RUN(step,G(2),C(I),C(O),0)
end
REJECT
G(6) eqz FAIL(2)
C(I) B S(8) C(1) G(8) lt FAIL(2)
G(6) C(1) sub S(7)
COPY(C(I),C(I+1),G(7))
G(8) if
  RUN(view,C(0),C(I) G(7) add,C(O) G(7) sub,1) CHECK
  C(I) G(7) add S(9) G(7) G(6) add S(7)
  loop
    G(9) C(I) G(7) add lt if
      C(I) G(7) add G(9) C(8) add lt FAIL(2)
      C(6) G(9) L lt FAIL(2)
      G(9) L(offset 4) S(11)
      C(I) G(7) add G(9) sub C(8) sub G(11) lt FAIL(2)
      G(9) C(8) add G(11) add S(9) br 1
    end
  end
end
C(A) C(1) W C(0) C(I) G(7) G(3) end
```

EVENT means G(0) C(tag) eq if SHAPE C(1) S(4) end. SHAPE is
SIZE(8) for activation and every bad route, SIZE(10) for commitHex4
and inputU16, SIZE(9) C(1) C(8) B lt FAIL(1) for focus and toggle,
SIZE(16) for resize and pointer, and empty for the four text forms.
Apply the common command batch checks after copying the entire result.
Fault returns consume any earlier private writes in the failed instance
and require immediate containment and teardown, disallowing reuse.

The module's private synchronous call convention lends the current
input, output and static access rights to each direct callee for the
duration of that call. Suspend caller access until return. The lender
recovers the same rights together with the updated output initialization
prefix. No callee may retain a grant, dispose an object or escalate the
read-only restriction during view. The static rollback copy stays
inaccessible to user code. The adapter owns the three lifetimes and
ends both mailbox loans before the next dispatch.

For a u64 position or i128 displacement outside the declared module
subset, a failed physical bound guard produces a contained profile fault.
A claim of unrestricted UM-S equivalence needs an additional proof that
all reachable operands and results stay in range. For a module binding,
the UM-S site inventory numbers its single original part zero, with
static declarations in source order. The outer application binds this
part at partition index one by its own length and digest.

## Development stage zero package

The temporary bridge supplies only its already installed inputs and the
seven fully initialized outputs to pack_installed. This Trame function
copies the original compiler descriptor into a new control loan and
runs the same make_package as the native command. The source, lengths,
seven members and original descriptor enter as read-only data. Read the
returned manifest from the initialized prefix at offset 32768, at most
4096 bytes. No successor depends on this bridge. Large observations
cover the entire build_exe call. Digest writing remains outside the
pure call just as it does for the native adapter.

## Protected command client

The separate target `client/1` has build.bin tag 13. It uses the same
11 files as windows-x64, including code length in words and exact original
input.trc. The only admitted descriptor is in this order

```
!1 (format trame.client/1 service ~ modules [
 [stdlib/bytes/scan.trame 'lowercase-64-hex-digits']
 ...
])
```

Source rows and their pins use trame.sources/1 rules. The service is
absent by default. To choose a service at installation time replace
`~` by `['C:\\fixed\\service.exe' 'lowercase-64-hex-digits']`.
The decoded path is absolute with a drive letter, backslashes, no empty
components, no dot or parent segments, no trailing space or dot in a
component, no control or Windows reserved path punctuation, and a final
.exe suffix (ASCII case insensitive). The path contains at most 32766
UTF-16 units. No command, working directory or environment variable
selects a service. The checker requires the externally selected complete
client descriptor, including the approved source pins and service binding.
An input descriptor supplied solely inside the package has no authority.
The producer additionally binds the source and length table by digest
before enabling this ABI. There is no service selection for ordinary
windows-x64 programs.

The unique entry `cl_main [ptr ptr u64] [u32] WinClientV1` receives
writable C, an immutable exact copy of input.trc and its length. Calls
to the unique `cl_request [ptr] [u64] WinRequestV1` redirect to 0x2400.
The ordinary body resumes at its original first block. Translation,
map, locations, zero fill and unwind are as for the console target. Use
four sections. Round text end up to a page as base. Put .bind at base
with virtual size of the descriptor, raw size rounded to a page, flags
0x40000040. Initialized data size includes .rdata and .bind. Put
uninitialized .data of size 0x8210000 at file end. Set import directory
size to 60 and IAT size to 232. Kernel32 imports by slot follow

```
0 ExitProcess
1 GetStdHandle
2 WriteFile
3 GetCommandLineW
4 GetCurrentDirectoryW
5 GetCurrentProcessId
6 GetSystemTimeAsFileTime
7 GetTickCount64
8 GetFileAttributesW
9 CreateFileW
10 ReadFile
11 GetFileInformationByHandle
12 GetFileType
13 CloseHandle
14 GetLastError
15 CreatePipe
16 SetHandleInformation
17 CreateProcessW
18 PeekNamedPipe
19 WaitForSingleObject
20 GetExitCodeProcess
21 TerminateProcess
22 Sleep
23 InitializeProcThreadAttributeList
24 UpdateProcThreadAttribute
25 DeleteProcThreadAttributeList
```

Use the ordinary import layout except for slot 23, whose hint and
name start at 0x1800, leaving the usual slot 23 name area zero.
Slot 26 is null. Put bcrypt.dll at 0x1090 with descriptor at 0x1014
(OFT 0x11d8, first thunk 0x12d8) and BCryptGenRandom in slot 27.
Use console startup with target 0x2100, scalar return. The following
templates use ^ for rel32, % for a sized little-endian integer,
! for an ordinary import call, # for a label and ? for rel32 following a little-endian opcode
integer. In particular 840f and 850f encode 0f 84 and 0f 85. Here size is the number of bytes of the descriptor,
entry is cl_main and resume is cl_request.

```
0x2100
498db700002100 498dbf00040000
4889f0 48ab 48898680000000 b800000004 48ab 498d8700002104 48ab b808000000 48ab
488d05 ^base 48ab b8 %size/4 48ab 31c0 48ab b801000000 48ab
49c7471002000000 498b4720 48898688000000
49c7461801000000 49c74620 %size/4 498dbf00002104 b900000004 b001 f3aa
!3 4889c6 498dbf00002200 b900800000 #again 66ad 66ab 6685c0 840f?entry ffc9 850f?again e9?0x3100
0x2400
498db700002100 488b06 4883f81b 870f?0x3100 4883f81a 840f?0x3100 4c8d1d ^0x1200 498b04c3
488d7c2420 4989f3 488d7628 b906000000 f348a5 4c89de
488b4e08 488b5610 4c8b4618 4c8b4e20 ffd0 48894670 !14 48894678 e9?resume
```

C at G+0x210000 has 64 MiB with all bytes initialized and marks at
G+0x4210000. C words 0, 1..10, 14, 15, 16, 17 hold import number,
arguments, result, last error, C address and stdout. Command line
starts at C+0x10000. The same fuel account covers the whole invocation.
This development transport assumes a trusted installation directory,
OS process and file services, and an independently approved service.
A service-free build must refuse protected commands. Testing a
separately pinned protocol fixture grants no protected trial authority.

## Named scheduled invocation

For a single original module only, job format `trame.run/2` accepts
`!1 (format trame.run/2 entry NAME args ...)`. The remaining fields
and limits are exactly those of `trame.run/1`. The chosen identifier
has to resolve to a defined function in that module. This selects only
the invocation root, including its inputs and empty TAKE and GIVE.
Validate the original source entry too. Preserve every declaration,
service check, site and origin, even outside the call graph. Reject
a directory, import, static, unknown entry or mixed versions. A named
job grants no additional permissions. This allows running each public
library routine against its original source identity.

## RV64I selection and refinement subjects

`build FILE --target rv64-lab/1 --out NEW [--plan PLAN]` consumes one
original !u1 file and a compact record. The default bytes are
`!1 (base '0000000000010000' format trame.rv64/1 pins [] profile generic)`.
Base and sorted [offset hex] pins follow rivo.m2/1 with whole instructions
and exact final bytes. Allowed profiles are generic, reference, mask,
short-branch, short-mask and powers. Any unrecognized or inapplicable choice
fails. All modes require every source and native site and decision to have
a witness. This is a private producer boundary with no execution grant.

The eleven-member envelope uses target 14. Slots 2 through 7 contain
`selection.trc`, `cuts.trc`, `target-cuts.trc`, `binary-cuts.trc`,
`claims.bin`, `code.bin` with lengths in bytes. Claims contain six
successive uint64 little-endian lengths each immediately followed by its
exact bytes. The order is `producer-replay.trc`, `loader.trc`, `package.trc`,
`bundle.trc`, `source.trame`, `portable.trc`. Each member is at most 4 MiB,
the aggregate at most 16 MiB. Source.trame is byte-identical to sources.bin
except for powers, which applies the existing portable power-of-two pass
and writes one !u1 instruction per LF-terminated line. The four named
.trc slots, code.bin and first five claims form the ten-file select-02
bundle. The selection has no internal pins. All outer pins are mandatory
and each travels as a specific byte contract in refinement requests.
Portable.trc has the same inclusive intervals as target-cuts.trc, the
two original portable histories per row and ordered terminal r-register
names. The powers relation requires complete equality at every tick.

The generic selector uses the packed lanes, prologue and byte spans of
select-02. Powers uses that same selection on the rewritten source. The
other choices use empty lane and span lists. They require a straight
prefix of exact copies, constants, input comparisons (ule or ult) and
constant-minus-input terms, ending in br0 on input <= b with b < 65535.
Two straight returns must yield (0,input,b-input) and (1,0,0) respectively.
Short forms require b <= 2048. All six modes retain the selected UM16
tuples. Producer replay retains maximal identical joint histories,
smallest witnesses, no missing observations and no unexecuted sites.
Evidence overflow is unresolved. The independent replay binds the actual
typed and binary stages, original, post, loader, contract, pins and model
using the public [bundle](../../../rv64i/select-02/work/INTERFACE.md)
and [request](../../../refinement/cuts-02/work/INTERFACE.md) contracts.
As elsewhere, protected eligibility remains outside these private checks.

## Bounded monitored fixed points

These private commands keep the earlier scalar experiments separate from
standalone PE self-hosting. Neither maps monitored code into the process.
They use the same eleven-file envelope as rivo.sys-x64/1 with two changes.
Slot 2 is `evidence.trc` and `map.bin` contains the exact site map first
(64 bytes per non-wrapper site), followed by the complete linked source
formerly in slot 2. All six product lengths count bytes. The exact
rivo.systems/1 manifest is input.trc. Frame means the manifest then each
source in order, each preceded by its own unsigned LE64 byte length.

* `fragments --out NEW` reads emit.trame beside the program.
  `build FILE --target rivo.fragments/1 --out NEW` selects it explicitly.
  Target 15 admits only bootstrap/rivo/sys/emit.trame pinned at
  29765eaee355121b3ad6564a33bc698665f8b2d85b07c58575a4c15351cea6db.
  The compact manifest uses one module SysEmitter, filename emit.trame and
  its declared signature, sorted keys without trailing whitespace.
  Job and result are `!1 ~`. Generation zero uses the installed Trame
  evaluator. Each of three successor generations obtains every requested
  instruction fragment by running the prior decoded code with three u64
  arguments, no buffers and 256 ticks per invocation. Compare complete
  code, full site manifest and fixed source inputs. Evidence uses sorted
  keys (format rivo.fragments/1 frame FRAME_SHA generations
  [[0 CODE_SHA SITES_SHA CODE_SHA] [1 ...] [2 ...]] host
  [binding lowering relocation services interpreter] scope
  instruction-templates tools EMITTER_SHA). Only equal generations share
  the final retained assets.
* `bootstrap S --job JOB --out NEW` and
  `build S --target rivo.chain/1 --out NEW --job JOB` use target 16.
  A single-file source expands to a canonical rivo.systems/1 manifest with
  unit.trame, the source module name and sorted unique signatures. A directory
  preserves its original manifest. The ordinary rivo.job/1 grants exactly
  two buffers. The first is the full initialized frame (at most 2 MiB),
  completely readable and immutable. The second starts empty with full
  positive write capacity. All existing monitor bounds remain in force.
  Three monitor invocations must succeed with identical complete results,
  each producing the entire compiler in the initialized output prefix.
  Re-decode and run those actual bytes for the next invocation. Evidence
  is the original compact rivo.chain/1 manifest. Each of the three rows is
  [SITES_SHA JOB_SHA RESULT_SHA DEPS_SHA], where the exact dependency
  record is `!1 (files [] format rivo.deps/1)` and source is the digest
  of input.trc. Independently validate the observation against both
  source and final bytes. A repeated wrong result is insufficient.

The original seed pins at bootstrap/rivo/seed/pins.trc remain separate
from producer claims. The archived multi-directory layout can be restored
by expanding each equal row into its own copy of the exact bound bytes.
These fixed points confer no broader correctness or release authority.

## Public control bindings

The RV request model has exactly the following ASCII bytes, with no LF.

`trame.rv64i.register-model/1;isa=20260120;rv32i=2.1;rv64i=2.1;le;ialign=32;no-memory;no-traps;identity-loader`

The environment, observations and features files are respectively
`trame.rv64i-pure-region-environment/1`,
`trame.um16-full-logical-observations/1` and
`trame.rv64i-base-register-features/1`, also without LF. The ABI lists
only scratch clobbers [5 6 7 13 14 15 16 17 28 29 30 31]. Selection lists
all clobbers including each output 10, 11 and 12 once. Source and preopt
refer to the original, postopt to source.trame, target to selection.trc
and binary to package.trc. The final two stage rows are exactly

```
(artifact ~ exclusion 'Pure register CPU region without circuit implementation' stage circuit)
(artifact ~ exclusion 'Healthy RV64I model without fault inputs' stage faults)
```

The public test request builder is New-RegionRequest in
bootstrap/verify/region.trame. The source/preopt and preopt/postopt edges
use portable.trc, identity-source/1 in trame.rv64i-finite-proof/1
unless the latter is rewritten, then full-state-u16/1 in
trame.rv64i-finite-proof/2. Target and binary edges use their own cuts,
exhaustive-u16/1 and version 1. No public attachment authorizes release.

The device controls use cases/ports/gpio.trc and its PortsModel binding.
Seven-bit I2C addresses shift left one bit for write. Status 1 denotes
ACK, any other status denotes NACK (return 2). An invalid address returns
1 without a port transaction. ADC channels 0 through 15 are valid. Invalid
channels return (1,0) before any port transaction. Busy returns (2,0).
For the GPIO fault case the entry is alarm, arguments empty, ports
[[0 input read 0 0]], faults [[Model1 0 input 7]] and schedule
[[flip Model1 0 input 7] [task 0 0] [task 0 0] [task 0 0] [task 0 0] [task 0 0]].
All other fields match the original job.

## Supplied monitored code

For target rivo.sys-x64/1 alone a further `--image FILE` after
`--job JOB` supplies up to 4 MiB of raw monitored code. The monitor
demands byte equality with fresh emission from the independently selected
sources, then decodes that supplied file into a fresh execution table
before interpreting it. A mismatch returns diagnostic 229 and the first
different offset. Retain the supplied bytes as code.bin. A replay without
that option regenerates the same package. The separate invocation log
binds the actual predecessor used by a bootstrap or seed run. The file
is never loaded as an executable by the operating system.

## Deterministic powers profile

Follow the [portable rule](../../../../../bootstrap/portable/README.md)
after full UM16 validation. Walk once in ascending PC order with r0 unknown
and r1 through r15 known zero. Forget all facts immediately before any
direct branch or jump destination, including PC 0 if targeted. br0 preserves
fallthrough facts. jmp and ret clear all. Read operands before changing
their destination. A const records zero, 2^k for k in 0..15, or unknown.
A mov copies its source fact. All other data instructions except mulw
clear their destination fact, including an original shl.

For mulw d b c, either known zero rewrites to const d 0. Otherwise select c
if known, then b if known, else leave the instruction unchanged. A selected
factor 2^0 writes mov d OTHER, a higher power 2^k writes shl d OTHER k.
Fact propagation uses the original multiplication. Either known zero
gives zero, two powers add exponents (sum ≥16 gives zero), all other
products are unknown. Retain every PC and all other instructions. Render
canonical !u1, one LF after the header and after each instruction, one
space before each unsigned decimal operand. Check both this selection
and independent complete-state equivalence.

## Device root and surface feedback

An optional `--unit NAME` for device/1 selects NAME.trame as the first
source file, with `!1 (format trame.device/1 unit NAME)` as input.trc.
Use an unquoted ASCII identifier of 1..64 bytes and exclude Windows
device names. Check distinct sibling names case insensitively against
that selected stem. A kernel named main can be used if the root changes.
The default descriptor still selects main. This changes no device plan.

Surface/1 can instead take `--train FILE` or `--tune FILE`. Both files
use compact wire grammar in the stated key order and become input.trc.
Either application option may follow `--player PATH` or appear on its own.

```text
!1 (format trame.training/1 runs [[SEED CASE STEPS] ...])
!1 (format trame.feedback/1 source 'SOURCE' sizes 'SIZES' runs [[SEED CASE STEPS SUM] ...] branches [[YES NO] ...])
```

All numeric tokens are unsigned. The first two are the raw bits of i32
values. Use 1..16 runs with 1..4096 steps each, at most 8192 total.
SUM is the u64 bit pattern of the sum of signed i32 benchmark results.
SOURCE and SIZES are the 64 lowercase hex digits of SHA-256 for the
original sources.bin and lengths.bin, including the player. Always
quote both. The rows of branch counts are ordered by ascending word
offset of every if in a CPU kernel function (including predicates, no
player instructions). Allow at most 65535 rows. The total counts must
fit in 8 billion per run plus 4 billion per step. The ordinary 4 MiB
and 250000 value limits apply. Feedback selects placement only and
supplies no proof of the branch outcomes or program behavior.

For both variants use the ordinary surface plan with header words 27..30
set to mode (1 training, 2 tuned), branch count, run count and original
plan word count. Append 128 ASCII bytes SOURCE then SIZES, without
quotes, then four LE64 words per run, with zero SUM for training.
Update total plan words. All other fields except predicate result ticks
are unchanged. Predicate replay uses the same canonical code words.

* Training emits the ordinary if, with `49 ff 87 disp32` (INC qword
  [G+disp32]) inserted first on each arm. The displacement is 0x1a10000
  plus 16 times the zero-based branch ordinal, plus 8 for the false arm.
  This is the player's zero-initialized memory at C+0x1800000. These
  private counters affect no application storage, registers or ticks.
  The training executable accepts only `--train` and never uses probe
  storage. It resets the application for every supplied row, calls init
  and then bench with the same events, indices and budgets as --profile,
  accumulates both counts and emits the feedback record to stdout.
  No timing is part of this mode.
* Tuned code reverses the physical order of the two arms exactly when
  NO exceeds YES. Use JNZ true after TEST and put the complete logical
  false arm (commit kind 2) first and the true arm (kind 1) second.
  Equal counts retain the original layout. No counters remain. In both
  variants the physical split in map.bin denotes the start of the second
  sequence, including any counter. All edges and location bindings stay
  associated with the same original logical arms. The tuned executable's
  extra `--train` command repeats all selected workloads and checks all
  sums. Ordinary candidate checks still apply to this final executable.
  Training counts remain separate from any performance measurements.

### Monitored fragment requests and canonical evidence

The target 16 evidence is exactly
`!1 (format rivo.chain/1 generations [ROW ROW ROW] source SOURCE_SHA)`.
Substitute a bracketed row as defined above for each ROW. All digests in
both evidence formats are 64 lowercase hex characters, quoted with a pair
of ASCII apostrophes exactly when the first digit is 0 through 9. Use
single ASCII spaces as shown and no trailing newline.

For target 15 the key is (op,a,b), three u64 arguments in that order.
Each component fits one byte. Zero a and b unless specified below. Use
the exact instruction forms in the monitored ABI above. The request
covers every fragment needed for the complete code including cold sites,
both conditional arms, entry and fuel wrappers. Direct branches and calls
are host relocations. No fragment request supplies a branch displacement.
The following numbers define the protocol.

* 0 sets the status slot to the supplied imm32, zero in the entry wrapper
  and one for the final fuel fault. 132 tests fuel, 133 updates fuel and
  ticks. 134 loads RAX from a local disp32, 135 stores it at disp32 and
  136 loads imm64. Stage each operand from low to high, both halves,
  with a load then store per half. 137 tests the staged branch condition.
  138 returns. The general template 131 (call with a rel32 field) is
  unnecessary for this request set because the host relocates calls.
* 1 through 25 are add sub mul addw subw mulw div rem and or xor inv shl
  lsr eq lt le asr cast bits select off pos load store in order.
  a is the first argument type and b the result type (stored type for
  store), numbered from zero in order bool ptr u8 u16 u32 u64 u128 i8
  i16 i32 i64 i128. The field receives the destination offset.
  For operations 9 through 11 and 15 through 17 on a in {0,2,3,4,5}
  use the inline two-fragment form, otherwise the monitor service.
* 128 rebinds a block, 129 prepares a call (a and b are input and output
  counts), 130 returns. The field holds a count for 128 and 130 or the
  first destination offset for 129. In a service the EAX immediate
  encodes op + 256*a + 65536*b. The EDX immediate is the patch field.
* The five results are length u64, little-endian bytes u128, field offset
  u64, field width u64 and tail u64. Require 1..16 bytes, a width of
  0, 4 or 8, an in-range zero field and zero padding. An absent field
  has offset and width both zero. A single part
  returns tail 0. For a pair the first part has no field, returns 139
  and is followed by key (139,original op,0). The second must end the
  sequence and its field receives the patch. Insert the supplied field
  value little-endian. Reject every malformed or incomplete response.
  A distinct key may be reused only within the same predecessor image.

### Explicit authored source conversion

`migrate PATH` accepts a single legacy !k1, !g1, !a1 or !b1 source and
writes revision 2 UTF-8 with a final LF to stdout on success. A caller
must check the process exit before accepting stdout. Use distinct files.
No build accepts an implicit conversion. The original source contracts
in bootstrap/source/README.md govern the spellings, nesting and packing.
The old compact reader checks the complete tree, decodes the names and
sorts map keys in Unicode scalar order. It retains all original values.
The emitted source is reparsed by the ordinary revision 2 parser, with
every name, scalar, list element and nested record compared structurally.
A malformed legacy value gives code 231, a capacity limit gives 232 and
a failed round trip gives 233. The separate read-only verifier can compare
original and converted files with `migration OLD NEW`.

`syntax PATH` checks the selected revision 2 grammar directly, including
the compute and device profiles. Success is silent with exit zero. Both
commands consume a single bounded snapshot, without package creation or
execution. Syntax alone confers no semantic admission.

For a training player the full trame.feedback/1 response has no final LF.
A tuned player's successful `--train` response is exactly the ASCII text
`training matched` followed by one LF. It retains no instrumentation.
The independent application-training check recomputes sums and branch
counts from the immutable sources before accepting either form of tuning.

## Compact transport and finite observations

The following private development commands take a single existing file.
They use the same named file adapter as migration. They issue no authority
for release, acceptance, identity or execution by a protected service.

* `canonical FILE` structurally decodes exactly one version 1 compact value
  and emits the canonical bytes to stdout. Only the dedicated source
  headers can express UM16, UM-S and web application sources. Reject
  duplicate decoded keys, invalid UTF-8, unsigned overflow, invalid
  separators, more than 128 open containers and trailing values. Sort
  named fields by the decoded scalar sequence and apply compact escapes.
  The UM16 grammar allows one mnemonic and up to three unsigned fields
  per line. Instruction admission is a separate step.
* `encode-um16 SOURCE` returns the exact 8+4N bytes after admitting every
  row, operand and edge, before contract or coverage checks.
* `observe SOURCE` and `observe IMAGE --binary` produce the chapter 07
  replay stream. Binary input is independently framed by length, rendered
  from each four-byte instruction, re-encoded and compared at every byte
  before execution. This includes reserved fields and unreachable words.
  Each fresh run uses the initialized UM16 register file. In strictly
  increasing unsigned input order, write a little-endian u16 input, three
  little-endian u16 output words, one tick byte and exactly that many
  (PC, outcome) byte pairs. The forward-only control flow puts these in
  increasing PC order. Outcome codes are 0 next, 1 zero, 2 nonzero,
  3 jump, 4 return. The capacity is 65536 times 137 bytes. No file header,
  footer or textual terminator is present.
* `run-um16 SOURCE K` emits the single row with canonical decimal K
  between 0 and 65535. Bad command shapes or inputs outside this range
  are usage errors. Invalid compact data has diagnostic 234 and rejected
  executable UM16 subjects have diagnostic 235.

The producer streams are observations only. The public exchange exercise
requires complete independent execution of five bound subjects under both
contracts. It compares all replay bytes and the frozen stage records.
The separately pinned public verdict must still refuse release. See
`bootstrap/verify/exchange.trame` for the process and corruption controls.

## UM16 proposals and private preflight

`propose CONTRACT` attempts direct generation. `propose CONTRACT --partition`
is a distinct attempt. Both emit canonical !u1 source only after producer
preflight. Neither invokes a worker or chooses a repair on behalf of a
protected job. A controller charging attempts must do so before dispatch.

The compact contract is a closed chapter 02 record. Decode all terms,
including unselected arms. Enforce 255 nodes over all outputs, 32 nodes on
any path including predicates and the complete 65536-input domain. Evaluate
signed mathematical integers with normalized sign and 64-bit limbs. Each
literal or input contributes fewer than 2^16 in magnitude. For two
nonempty subtrees, sums, differences and products fit within the sum of
the corresponding bit bounds. The largest arithmetic subtree has at
most 127 active leaves because two other outputs are required and
combining two values costs one operator. This leaves ample room in the
64 limbs for carries and trimming. Evaluate only the chosen
arm of a conditional. Reject any output outside u16.

The direct route assigns r0 to k and r15 to zero. Allocate r1 through
r14 monotonically. Share identical dominating expressions. For one
common outer comparison checkpoint the pool and expression table before
emitting either of the mutually exclusive arms. Private candidate words
are always printed, parsed again and checked against the exact arithmetic.

The partition route records mathematical decisions at each input. When
they change, build the selected arithmetic DAG, fold constant residues and
identity operations and merge equal adjacent DAGs. Keep at most 17
regions. Emit balanced comparisons at the actual inclusive endpoints,
using a direct zero branch for an endpoint of zero. Trim unreachable DAG
nodes and reuse a temporary only after its last read. A failed fold,
substitution or rewrite cannot relax a single output or timing constraint.

`preflight CONTRACT --source PROGRAM [--tests FILE]` checks supplied !u1
source. Tests are an ordered compact array of closed records with an
`input` word and `expected` triple. Confirm them against the exact terms,
then run them in order before full replay. Success emits the complete
binary observation stream. For either proposal or supplied source,
compare a separately decoded binary against the source result, tick count,
PCs and branch outcomes on every input. Require all PCs and all labeled
outcomes, even when both successors are the same. The check is additional
producer evidence. Separate inventory, challenger, intent, review, charge,
admission and publication requirements remain in force.

Diagnostic 236 indicates invalid contract shape, 237 a term limit, 238
an out-of-range contract result, 239 a proposal resource limit and 240
an unsupported direct form. Codes 241 and 242 indicate result or tick
mismatch with return PC and input. Code 243 reports the first missing
site or outcome, 244 and 245 are malformed or contradictory ordinary
regressions, and 246 indicates internal translation disagreement.
Bounded search exhaustion leaves the obligation unresolved.

## Contract witnesses

`audit-contract CONTRACT` evaluates the mathematical contract on all
65,536 inputs. For every conditional term in source order, record the
least input reaching each arm. An unevaluated arm has no witness. The
default compact result is a list of ordinary regression records in
increasing input order, with duplicate inputs removed. Include 0, 1
and 65535 even when there are no conditionals. `--rows` instead emits
the complete compact array of triples indexed by input. A missing arm
on the entire domain leaves the obligation unresolved at diagnostic
247 with the first affected term index.

With `--tests FILE` confirm each supplied example against the contract,
reset the branch witnesses and reevaluate only those inputs. Require a
nonempty list covering both outcomes of every conditional. Diagnostic
248 identifies an omitted arm by term index. Success returns the compact
Boolean `!1 +`. This authoring check leaves the independent semantics,
meaning, challenge and stage replay obligations in force.

## Finite specialization

`specialize SUBJECT --values VALUES [--mode observe|batch|guarded]
[--binary] [--probe K]` reads a UM16 program or, with `--binary`, a
complete little-endian UM16 image. The compact input list preserves
duplicate words and order. The list alone has a limit of 1,000,000 rows
and 6,000,005 bytes. A probe requires guarded mode. The default is
observation. Source and list hashes bind their exact original bytes.

The compact private `trame.scope-proposal/1` result includes the canonical
source, original-to-worker correspondence as ordered pairs of worker and
original PCs, original PCs omitted from the sample with their least
outside input, and single-outcome branch PCs with the removed label and
its least witness. A missing witness is null. The global dead-PC bitmap
uses bit zero for PC 0. Global missing branch outcomes on reached PCs
are listed separately. Every original input is evaluated before any
specialization. Observation leaves the whole program intact. A globally
missing site or outcome requires source repair and blocks reduction.

A candidate retains the original instructions visited in scope, remaps
every jump and changes single-outcome branches into explicit one-tick
jumps including fallthrough. The compiler reparses the worker, compares
all encoded instructions and reconstructs the original path including
folded outcomes. Batch replay consumes the original ordered rows.
Guarded replay dispatches on the same immutable k that it executes for
all 65,536 inputs and uses the general version on the complement. With no
reduction there is no guard. The worker and map are technical evidence
only. A null release field is mandatory. Diagnostic 249 identifies a bad
projection, 250 rejects ineligible reduction and 251 indicates a failed
correspondence.

Use the separate checker with `scope observe CONTRACT SOURCE VALUES`
for general inputs or `scope MODE CONTRACT SOURCE VALUES WORKER MAP`
for a batch or guarded variant. The worker is an ordinary compact
program and MAP is the compact sequence of PC pairs. The private
[exercise](../../../../../bootstrap/verify/scope.trame) includes the
read-only Windows SQLite projection, duplicate rows, stale values,
altered maps, coincident targets and the original public database.
No specialization is eligible for ordinary M1 release.

## W1 offline preview

`preview SOURCE --template FILE` (file operation 33) runs the complete
`web-um16/1` path and returns a single offline HTML document on stdout.
The template selects one immutable host. In `preview.html.in` replace
[6247,6256) with standard padded base64 of the entire emitted module,
without line breaks. The 7261-byte template has SHA-256
`208b78acdc3c78c8d4ca89e4a8701d0b14ee0b04b6761c356cde1204dd171a01`.
The optional workshop in the original `browser/Colorfield.html` replaces
[8792,9224) by the same rule. It requires the exact 164-byte
`examples/rgb565.trame` with SHA-256
`09857dbd9b42c73ede1449151ac27551e41c607cada18fd01dd2d88031d215a0`
and the 20369-byte original document with SHA-256
`0cdb689d9610ad4e028b65821325ac6671bc6e9d53fb337ca3b8cf858e94d57d`.
Reject other templates and workshop source mismatches (252, part 1).
The checked export verifies the named input against the complete W1
product and the transport against its module, again on the staged
file. This authenticates neither a browser nor its display. The workshop
is for manual use only.
