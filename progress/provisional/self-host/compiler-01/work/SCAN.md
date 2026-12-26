# Bounded file indexing · development contract 1

Use the same [UTF-8 library](cases/native/index-text.trame), [index
library](cases/native/index-flat.trame) and [line CLI](cases/native/index-lines.trame)
on the three development targets. The [second client](cases/native/index-points.trame)
counts Unicode scalar values instead. The portable input is an explicit
read-only **snapshot**, not an ambient OS directory handle. The issuer
supplies only authorized file bytes or refusal markers. No VM, checker,
compiler or product is authorized to search the host for matching paths.
This is not a general filesystem service, a lockfile resolver, or a
qualification of application parity.

| Development target | ID | In-package file |
|---|---:|---|
| `linux-x64-io/1` | 60 | program |
| `linux-arm64-io/1` | 61 | program |
| `windows-x64-io/1` | 62 | program.exe |

## Use

As for the [two-part example](STREAM.md), put originals in a fresh
directory and substitute each file's lowercase SHA-256. Retain the
pinned descriptor and original bytes. For the other client change the
last module and its pin, not the two library rows.

```text
!1 (format trame.sources/1 modules [[index-text.trame 'TEXT'] [index-flat.trame 'FLAT'] [index-lines.trame 'LINES']])
```

```text
tramec-native build index.trc --target linux-x64-io/1 --out intel
tramec-native build index.trc --target linux-arm64-io/1 --out arm
tramec-native build index.trc --target windows-x64-io/1 --out win
tramec-native check arm --expect PIN
tramec-native replay arm --out fresh --expect PIN
```

Use the **arm** build's external pin above; check the other packages
separately. No command here runs the result. For a minimal example,
grant the following hexadecimal bytes to stdin on an authorized runner:

```text
61 09 03 00 c3 a9 0a 62 09 00 ff
```

File `a` contains U+00E9 then LF. Access to `b` was refused. Expect
`61 09 31 0a 62 09 21 31 0a`: a line count of 1, then error !1.
With `-c`, change the 1 for file a to 3; with the second client it
is 2. The process returns 0 after handling all records, not after
reading all the issuer's files. Read both the status and the output.

## Flat snapshot protocol

* A snapshot is zero or more records, up to 4096 bytes total. Names
  are 1–6 lowercase ASCII letters in strict lexicographic byte order.
  No alias, path separator, traversal, suffix expansion or normalization.
  Each name is followed by TAB, then an unsigned LE 16-bit field.
  0 through 4096 grants exactly that many **raw** bytes immediately
  following it. 0xff00 denies access; 0xff01 reports exhausted capacity.
  Neither error has a payload. No other value is valid. The issuer
  sorts the explicit grants and checks names, duplicates, presence,
  individual and aggregate limits before emitting the snapshot.
  See [the Trame issuer and controls](../../../../../bootstrap/verify/cross-index.trame).
* Recheck order in the application with six base-32 digits, padding the
  right with zeros (a=1, z=26). Non-canonical names, lengths, order or
  truncated frames reject the stream (10). A rejected prefix is **not**
  a valid listing. No rollback: a name, TAB or earlier results may have
  been written. Never synthesize a terminator on error. No access to
  earlier content after a frame closes. The record parser keeps lengths,
  UTF-8 state and counts, not borrowed data or file handles.
* Emit the name, TAB, then a minimal unsigned decimal count or typed
  error and LF. Count raw LF (default or `-l`) or bytes (`-c`). The
  scalar-count client ignores this mode after argument validation.
  All three counts require well-formed UTF-8, including for bytes.
  Check continuation counts and boundaries, overlong encodings, surrogates
  and values above U+10FFFF. Accept embedded NUL. Consume the entire
  declared file before reporting !2 for malformed text. Emit !1 for
  denied and !3 for exhausted grants. Errors stay in name order.
  Each subsequent file starts with fresh UTF-8 state.

## General scan service

The [byte fold contract](STREAM.md) and [closed scalar rules](LINUX.md)
still govern any field not changed here. In particular use the same
argument parsing, blocking borrowed stdin and stdout, 64-byte reads,
one-byte excess probe, cancellation rules, terminal statuses, no native
callback stack, checked fuel and explicit per-invocation frames.
The evaluator owns the handles until teardown, including on failure.
There is no open, close, seek, path or implicit file lookup in generated code.

* Exactly one `ScanBytesV1` role, on the root. Reject other service
  roles including FoldBytesV1. The parameters are seven u32s: five state
  words (initially zero), symbol and mode. Return six u32s: five next
  state words and one action. Additionally admit **u32** operands for
  checked subtraction and unsigned less-than. Both use the wide operation
  on zero-extended operands. On borrow, fault 10 before commit. Otherwise
  the difference is at most 2^32−1. No change to either prior subset.
* Deliver each byte and then symbol 256 at EOF. After a successful call
  commit the five state words, then perform the action. 0..255 writes
  one raw byte. 256 writes nothing, 257 stops with process status 10.
  258..0xffffffef writes (action−258) as minimal unsigned decimal then
  LF; 0xfffffff0..0xffffffff writes ! and the low nibble as unsigned
  decimal then LF. Advance only by positive completions within the
  current write. On EOF success exit 0 without an extra write. On fault
  do not apply the current state or action. Prior effects are retained.
  At most 4097 invocations × 11 bytes = 45067 output bytes. No output
  grant is required for a workload which never writes.
* Bind twelve members with manifest `trame.scan/1` and target
  `!1 (format trame.pipe/1 id 60 profile linux-x64-io/1 grant stdio mode 365)`
  (substitute 61 and ARM64, or 62 and Windows **without** mode).
  Check the retained version, not a filename convention. Reproduce
  each deterministic member and the complete original input binding.
* Use the fold layout and first site E+0x500. G+88,92,96,100,104 hold
  the five state words, not G+20. Before entry initialize all seven
  16-byte cells (including high halves); after return copy the five
  low words from X and dispatch the action at X+80. The root branch is
  at E+919 on x64, E+892 on ARM64. Resume at E+924 or E+896 respectively.
  The output buffer ends at G+0x110b as before. Check the return to
  input after the final write, the no-output continuation and the
  rejection edge separately. Apply the full PE unwind/import and ELF
  loading rules. Do not treat producer maps or external bytes as an
  independent instruction or coverage verdict.
