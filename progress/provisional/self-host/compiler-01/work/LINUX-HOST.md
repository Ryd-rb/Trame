# Native Linux development host · 1

This **development-only** target builds the actual [compiler](../../../../../compiler.trc)
or an explicit two-entry service program. It is not the installed request
client. Use a private, quiescent, disposable work directory with only
permitted inputs and a bounded evaluator. A service program has real I/O
authority within that directory. Never run untrusted output on the host.

## Build and check

1. From a checked development compiler in an exact frozen checkout, use
   `tramec-native build compiler.trc --target linux-x64-host/1 --out A`.
   Keep the reported manifest pin and the original source bindings.
   Use `check A --expect PIN` and `replay A --out AA --expect PIN`.
   Admit the actual bytes separately; compilation never launches them.
2. Transfer A, the same source list and all the originals with their relative
   paths. Verify their hashes on a Linux x86-64 guest. Do not mount the
   Windows host. Grant execute permission (0555) only to the admitted
   `A/program`. It is static ELF64, not a PE or a launcher.
3. In that private root run `A/program --print host`, then
   `A/program build compiler.trc --target linux-x64-host/1 --out B`.
   Require identical twelve-member packages, freshly check and replay
   the Linux build using the original pin and compare every member.
   Repeat with B producing C. Use the actual B or C to build applications,
   still naming the desired target explicitly. No interpreter, assembler,
   linker, libc, SDK or external compiler is used to compile or run them.

## Contract

* The exact name is `linux-x64-host/1`, ID 110, not a variant of
  [closed Linux](LINUX.md). Same twelve names, order, original-source
  binding, build units, explicit pin and replay rules. Manifest format
  `trame.hostelf/1`; exact target record (no newline):
  `!1 (format trame.files/1 id 110 profile linux-x64-host/1 root cwd mode 365)`.
  Mode is a grant for the receiving evaluator, not an automatic chmod.
* Require the existing [typed x64](TARGET.md) entry WinBuildV1 and one
  WinFilesV1 with the exact input and output types. Those are protocol
  names, not system calls. A non-entry, paired WinPlayerV1/WinSubmitV1
  with the existing signatures may occur as plain typed procedures
  (the compiler contains the player source). No GPU dispatch, runtime
  callback or service import is provided. Reject lone, malformed or
  repeated roles, client/request roles and both stream contracts.
  All functions, including unused declarations, go through native
  indexing, shape checks and both passes of the checked x64 lowering.
* Reuse the closed ELF64 headers with x86-64 machine 62, entry 0x401000
  jumping to file offset 0x2000, RX through the last site and a
  zero-filled RW segment of 0x21a70000 bytes at the next 4 KiB boundary.
  Non-executable stack. No interpreter or dynamic linking. No W+X.
  The data segment itself is G. Keep the same descriptors, value tuples,
  checked sites starting at 0x5000, faults, fuel, traces, action numbers
  and pure invocation as in TARGET.md. The control and file marks start
  initialized, others zero. Reset scratch through build marks using
  MADV_DONTNEED only on that anonymous writable page interval. The Linux
  adapter places 110 at control byte 65528 before the first service call.
  Control input begins at byte 65536.
* Linux x86-64, 4096-byte pages. The [adapter](linux_host.trame)
  uses the [kernel syscall ABI](https://man7.org/linux/man-pages/man2/syscall.2.html).
  Accept 1–12 nonempty printable ASCII arguments, up to 1900 bytes each;
  reject double quotes and backslashes. Quote each argument for the shared
  scanner. Convert internal UTF-16 paths to ASCII with slash separators.
  Use relative paths without empty, dot, dot-dot or drive components.
  No mutation of ancestors, concurrent writers, aliases or special files.
* Reads are bounded regular single-link files, exact sizes with an extra
  EOF byte checked. [openat2](https://man7.org/linux/man-pages/man2/openat2.2.html)
  requires BENEATH, NO_XDEV, NO_MAGICLINKS and NO_SYMLINKS. Classify
  attributes from the opened descriptor. Optional absence requires ENOENT.
  Count directory records without dot or dot-dot. Unsupported OS operations
  fail; no legacy open or overwrite fallback.
* Output is one new directory name in the current directory. Create
  `NAME.pending` exclusively, constrain new files to that stage, check
  object, extent and initialization before output, flush and close
  regular files. Publish only that stage to NAME using
  [renameat2](https://man7.org/linux/man-pages/man2/renameat2.2.html)
  with RENAME_NOREPLACE. An unsuccessful attempt may leave an unpublished
  stage for inspection. No crash durability claim. Stdout is separate.

The [private campaign](../../../../../bootstrap/verify/CROSS.md) checks
a small two-entry subject, Windows body comparison, negative controls
and exact replay. Full self-build, OS execution and an independently
authored Linux checker are distinct requirements. No qualified host,
independent Linux verdict, installation or publishing authority follows.
