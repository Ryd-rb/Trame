# Linux · musl startup, closed programs

These two experimental Linux targets use dynamic linking. They support
one libc entry point and one callback, not a C frontend, general FFI,
static musl, glibc, a foreign linker or a native compiler.

Use the [two ordered modules](LINUX.md#reproduce-the-ordered-input).
In an empty work area:

```text
tramec-native build choose.trc --target linux-x64-m/1 --out intel
tramec-native build choose.trc --target linux-arm64-m/1 --out arm
tramec-native check intel --expect INTEL_PIN
tramec-native replay arm --out fresh --expect ARM_PIN
```

Check and replay each output with its own externally retained manifest
digest. No build, binding check or replay runs the program or loads libc.

| Target | ID | Machine | Required PT_INTERP | Relocation |
|---|---:|---|---|---|
| linux-x64-m/1 | 94 | 62 (x86-64) | /lib/ld-musl-x86_64.so.1 | R_X86_64_GLOB_DAT (6) |
| linux-arm64-m/1 | 95 | 183 (AArch64) | /lib/ld-musl-aarch64.so.1 | R_AARCH64_GLOB_DAT (1025) |

## What changes from the static profiles

Keep the [Linux closed](LINUX.md) twelve members in order, input and
map bindings, limits, allowed operations, type checks, helper addresses,
staged transfers, fuel, logical faults and exit status. Use manifest
`trame.musl/1` and `!1 (format trame.closed/1 id 94 profile linux-x64-m/1 mode 365)`
or `!1 (format trame.closed/1 id 95 profile linux-arm64-m/1 mode 365)`.
No service, source-level argument, I/O, thread, unwinding or host import
other than musl startup. The full logical u32 and the first fault are
not recoverable from the exit status.

Require the matching [musl 1.2.4](https://musl.libc.org/releases.html)
dynamic loader and libc **in one file**. The [test inventory](../../../../../bootstrap/verify/musl.trc)
binds the two runtime binaries separately. The loader itself resolves
`libc.so`. Do not search the build host or use the system default.
One thread, unprivileged process, 4 KiB pages, one program path as argv[0],
no other arguments, empty environment, no preload, path overrides, inherited
capabilities or user data. The Linux initial stack, auxv, interpreter,
libc initialization, TLS, relocation, page protection, termination and
their OS effects are runtime dependencies, not Trame instructions.
Keep them in the platform evidence; do not infer them from a static ELF
run. No other dependency, external symbol, PLT, constructor, destructor,
lazy binding, dynamic loading request, or TLS reference in the payload.

## File contract

Follow the [ELF program headers](https://gabi.xinuos.com/elf/07-pheader.html)
and [dynamic tags](https://gabi.xinuos.com/elf/08-dynamic.html) with the
[profile ISAs and Linux baseline](LINUX.md#elf64). ELF64 LE ET_EXEC,
base B = 0x400000, no sections, entry B + 0x1100, eight 56-byte headers at
offset 64. File offsets in bytes. E = last site's exclusive end,
0x1200 < E ≤ 67,104,768 (a multiple of four on AArch64). D = E rounded up to 4096. File length D + 4096,
including the entire relocation page. The 0x110000-byte zero-initialized
workspace G starts at B + file length. Addresses are B + offset except
the zero-address stack. All unassigned fields and padding are zero.

| i | Header | Offset | File bytes | Memory bytes | Flags | Alignment |
|---:|---|---:|---:|---:|---|---:|
| 0 | PHDR | 64 | 448 | 448 | R | 8 |
| 1 | INTERP | 512 | 25 or 26 incl. NUL | same | R | 1 |
| 2 | LOAD | 0 | 4096 | 4096 | R | 4096 |
| 3 | LOAD | 4096 | E − 4096 | same | RX | 4096 |
| 4 | LOAD | D | 4096 | 0x111000 | RW | 4096 |
| 5 | DYNAMIC | D | 176 | 176 | RW | 8 |
| 6 | GNU_STACK | 0 | 0 | 0 | RW | 16 |
| 7 | GNU_RELRO | D | 4096 | 4096 | R | 1 |

* 576: string table NUL, `libc.so`, NUL, `__libc_start_main`, NUL.
  608: two Elf64_Sym records. Null symbol; then name offset 9, global
  function, default visibility, undefined, zero value and size.
  672: SysV hash words 1, 2, 1, 0, 0.
* 704: one Elf64_Rela. Offset B + D + 256, symbol 1, architecture type
  above, explicit addend zero. The slot is zero on disk. The loader
  resolves the symbol before entry and makes the whole page read-only.
* 736: the 32 raw SHA-256 bytes of the architecture's single combined
  interpreter and libc, in digest order. The exact path and digest bind
  the whole minimal target sysroot. The evaluator must check this **before**
  entry. The OS does not enforce this field on its own.
* D: Elf64_Dyn pairs NEEDED 1, HASH B+672, STRTAB B+576, SYMTAB B+608,
  RELA B+704, RELASZ 24, RELAENT 24, STRSZ 27, SYMENT 24, FLAGS 8
  (BIND_NOW), NULL 0. No writable code and no executable writable page.

## Entry and callback

The entry passes main (B+0x1140), argc, argv and three null pointers
to [musl startup](https://git.musl-libc.org/cgit/musl/tree/src/env/__libc_start_main.c?h=v1.2.4)
using the corresponding external ABI. The startup call must not return;
an unexpected return traps, never a successful exit. Libc calls main
with argc, argv, envp. Main ignores them, saves the private convention's
callee-saved registers, then branches to the existing closed entry at
B+0x1000. No nesting on the native stack in the site code. At B+0x1080
return the low byte in EAX or W0. At B+0x10d0 record the fault and
select 5. Both paths jump to B+0x1180 to restore the native frame and
return to libc. Libc terminates the process. Map site offsets start at
0x1200, 256 bytes later than in the static programs.

* System V AMD64: clear RBP, read argc and argv from the initial stack
  into ESI and RDX, align RSP down to 16, call through RIP-relative
  memory. RDI, RCX, R8, R9 carry main and the null arguments. Push RBX,
  RBP and R12–R15 (48 bytes), pop in reverse order. DF is clear on
  return. RET consumes the libc-supplied callback return address.
* AAPCS64: clear X29 and X30 at entry. X0 is main, W1 argc, X2 argv,
  X3–X5 zero. Load the GOT slot through X16, BLR X16. Main saves X29/X30
  then X19–X26 in a single 80-byte frame, maintains the 16-byte aligned
  SP and frame chain, restores the pairs and returns via X30. X18 and
  X27–X28 are untouched. No optional vector, pointer-authentication or
  branch-target extension is required by these bytes.

## Independent handoff

The [comparison contract](../../../../../bootstrap/verify/CROSS.md)
does not vouch for the loader, ISA or proof. For both originals and
replays independently validate every field, extent, mapping, privilege,
symbol binding and relocation; prove entry assumptions, saved registers,
stack bounds, callback restoration, terminal outcomes and every
[logical site, arm and helper](LINUX.md#evidence-boundary). Include
runtime assumptions and physical effects. Keep impossible coverage,
independence and unavailable native hardware explicit. No qualification,
installation, protected service or release follows from these controls.
