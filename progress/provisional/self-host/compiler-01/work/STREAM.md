# Bounded byte-fold CLI · development contract 1

This is a new application service, **not** a library, ABI or permission
added to an old target. The two [closed profiles](LINUX.md) still only
exit. The Windows application and compiler, WinBuildV1, WinFilesV1,
installed groups and protected client are unchanged. No check, replay
or ordinary build runs the result. See the [frozen service inventory](../../../../../bootstrap/verify/streams.trc)
and the [private evaluator interface](../../../../../bootstrap/verify/CROSS.md).

| Development target | ID | In-package file | Adapter |
|---|---:|---|---|
| `linux-x64-in/1` | 50 | program | static x86-64-v1 ELF64 |
| `linux-arm64-in/1` | 51 | program | static Armv8.0-A A64 ELF64 |
| `windows-x64-in/1` | 52 | program.exe | Windows x64 console PE32+ |

## Use the same library on the three targets

Put the public [library](cases/native/tally-byte.trame) and
[entry](cases/native/index-stdin.trame) in order in a fresh directory.
An `index.trc` using sibling files has the following form. Replace both
placeholders with the corresponding lowercase SHA-256 values of the
unchanged originals. Keep the originals and the exact descriptor.

```text
!1 (format trame.sources/1 modules [[tally-byte.trame 'LIBRARY'] [index-stdin.trame 'ENTRY']])
```

```text
tramec-native build index.trc --target linux-x64-in/1 --out intel
tramec-native build index.trc --target linux-arm64-in/1 --out arm
tramec-native build index.trc --target windows-x64-in/1 --out win
tramec-native check arm --expect PIN
tramec-native replay arm --out fresh --expect PIN
```

Use the **arm** build's external pin for the last two operations; check
each other product with its own pin. Use the same profile and mode on
an authorized isolated evaluator. Given the five bytes `61 0a 62 0d 0a`,
the index entry with no argument or `-l` counts LF and produces `32 0a`;
`-c` counts bytes and produces `35 0a`. No implicit decoding, CR folding,
trailing-record increment or extra stdout/stderr. Empty input counts
zero. This is a reusable stream tally, **not** a directory indexer. Paths,
environment, file enumeration, allocation, clocks, child processes,
networking and arbitrary calls are unavailable. A file must be opened
by the evaluator and explicitly granted as a stream, not by the program.

## Contract

The last module selects the one `FoldBytesV1` function. It must take
`[u32 u64 u64]` and return `[u32]`. Reject missing, misplaced or repeated
roles, any Windows service role and unsupported operations even in an
unused declaration. The [closed scalar rules](LINUX.md#limits-and-semantics)
apply to every callback, including initialization, zero high halves,
simultaneous transfers, arithmetic and pre-commit faults. No observable
state across invocations other than the explicit inputs. The **only**
library capability is this pure byte-fold adapter. No dynamic options.

1. Accept no user argument or exactly one of the ASCII tokens `-l`
   (mode 0, also default) and `-c` (mode 1). On Linux require argc 1
   or 2 and compare the entire second byte string including its NUL.
   On Windows parse [GetCommandLineW](https://learn.microsoft.com/en-us/windows/win32/api/processenv/nf-processenv-getcommandlinew):
   a nonempty executable token, either quoted without internal quotes
   or unquoted without space, tab or quote. Then skip spaces or tabs.
   Any supplied flag is unquoted and must end at NUL. No expansion.
   Invalid command: status 6, no stream operations.
2. Start state zero. A grant is a borrowed blocking synchronous byte
   stream for each of stdin and stdout. No other handle or descriptor
   may be used. The evaluator binds the input bytes and handle lifetimes
   until process teardown. Use regular files or byte pipes, no terminals,
   overlapping operations or code-page conversion.
3. Request min(64, 4096 − accepted) bytes; positive short reads commit
   exactly their length. Zero means EOF. At 4096 bytes probe for one more;
   if present return 9 before offering that byte or EOF to the function.
   A failed read returns 7. A whole successful read is consumed even if
   a subsequent callback faults within it.
4. For each octet in order then EOF (symbol 256) invoke the entry with
   state, symbol and mode. Each call starts at the same root with 65,536
   ticks and the original frame and register bounds. Commit the returned
   state only on success. A logical fault keeps its first word PC, kind
   and remaining fuel, exits 5 and emits nothing. At most 4097 calls.
5. On successful EOF, encode the last u32 in minimal decimal ASCII and
   append LF. Advance only by positive completions ≤ remaining bytes.
   Output failure or no progress: 8. Effects already committed are not
   rolled back. Status 0 means all 2–11 bytes were accepted, not durable
   storage. A result of 5 therefore differs from a fault.
6. No retry on interrupted system calls or cancellation. A signal
   (including SIGPIPE), external timeout, failed launch, debugger break
   or truncated observation is **not** a program status. No handler,
   unwinding through guest callbacks or synthesized diagnostic.

Use the twelve members, original binding, build words, map format,
workspace and pin procedure of [the closed contract](LINUX.md), with
the payload name from the table. The manifest format is
`trame.stream/1`, not `trame.elf/1` or `trame.private/1`. The exact
target record is `!1 (format trame.fold/1 id 52 profile windows-x64-in/1 grant stdio)`
or, on Linux, `!1 (format trame.fold/1 id 51 profile linux-arm64-in/1 grant stdio mode 365)`
(with matching ID and name for 50). No final newline. The target record
does not itself authorize a grant.

## Required byte and machine checks

The [Linux loader and register rules](LINUX.md) apply to the two ELF
images with the following changes. The adapter now reads argc and, for
argc 2, argv[1] through NUL. It never writes the stack. Use 4 KiB
pages. One RX adapter occupies offsets 0x000..0x4ff relative to entry
E (file offset 0x1000 or 0x2000 on Windows). Zero all gaps. The first
mapped site is at E+0x500, not the closed first site. Root return at
E+0x80 saves the whole result before considering further input. Fault
helpers at +0x90, +0xa0, +0xb0 and +0xc0 lead to +0xd0. At +0xf0
terminate. At +0x100 parse the command, +0x240 read, +0x300 step,
+0x390 format. Check every fixed transfer and thunk independently,
then the dynamic jump from the callback adapter to the declared root.
Verify error branches and all continuations even if no successful run
takes them.

G, V, X and the frame area have the closed layout; PE uses the same
fresh 0x110000-byte data area. G+16/20 are u32 accepted count/state;
+24/28 are u32 chunk cursor/length; +32 is u64 mode. Win32 uses +48/56
for input/output handles and +64 for returned length. +68 stores the
read request. x64 uses +72/80 for output cursor/remaining. Input is
at +0x1000 (64 bytes); output ends at +0x110b exclusive. Before every
call place three full cells in V, reset X staging logically, fuel and
PC and install the synthetic frame. Prove overwritten-before-use of
all recycled locations. No implicit reliance on incoming scratch values.

* Linux: use v6.12 [x86-64](https://github.com/torvalds/linux/blob/v6.12/arch/x86/entry/syscalls/syscall_64.tbl)
  or [generic A64](https://github.com/torvalds/linux/blob/v6.12/include/uapi/asm-generic/unistd.h)
  syscall numbering. [read](https://man7.org/linux/man-pages/man2/read.2.html)
  0/63, [write](https://man7.org/linux/man-pages/man2/write.2.html)
  1/64 and exit 60/93 only. File descriptor, address and length are
  in RDI/RSI/RDX or X0/X1/X2. Check the signed return or exclude all
  negative values by an unsigned comparison with a known small bound.
* Added x64 forms include guarded byte/word comparisons, loads,
  zero extension, RIP-relative fields, INC/DEC, CMOVA, tests and
  signed/unsigned near branches. Decimal conversion divides EDX:EAX
  by 10 with EDX explicitly zero, places the remainder plus 48 from
  right to left, and repeats only on nonzero quotient.
* Added A64 forms include loads at SP, byte loads and stores, registers
  W0..W4/X0..X4 and W8, immediate/shifted comparisons, ADDS/SUBS,
  UDIV and MSUB for quotient and remainder. Only defined flags cross a
  conditional transfer. W writes zero the high half. No guest stack.
* PE: use the [Windows headers](TARGET.md#pe-container) with six KERNEL32
  imports in order: ExitProcess, [GetStdHandle](https://learn.microsoft.com/en-us/windows/console/getstdhandle),
  [WriteFile](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-writefile),
  [ReadFile](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-readfile),
  GetLastError, GetCommandLineW. Use -10 and -11 as DWORD selectors.
  A failed ReadFile with ERROR_BROKEN_PIPE (109) denotes pipe EOF;
  other failures stop. NULL or invalid handles do not grant access.
  One [unwind range](https://learn.microsoft.com/en-us/cpp/build/exception-handling-x64?view=msvc-170)
  (E, textEnd, 0x1d40); use the first prologue record only. Push
  RBX, RBP, RSI, RDI, R12..R15, subtract 104, CLD. Keep RSP aligned
  with shadow space. Use RCX/RDX/R8/R9 and a NULL fifth argument
  at RSP+32. No native frame changes in callback code. Imported
  addresses come only from the loader. No CRT, trace writer, file
  opener or installation rights.

The evaluator must retain the exact workload, stdout bytes, exit kind
and status, not a decoded text approximation. Only the independent
checker can establish that all instructions, guards, service transitions
and logical events refine the source. Keep that verdict, coverage,
native qualification and release pending.
