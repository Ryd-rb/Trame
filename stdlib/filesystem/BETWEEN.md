# Directions between two paths

[between.trame](between.trame) calculates a lexical route from one directory to another location below the **same caller-chosen base**. No imports, allocation, mutation of the inputs or filesystem access. Compare [C++ lexical relative paths](https://eel.is/c++draft/fs.path.gen) and [Python relative_to](https://docs.python.org/3.15/library/pathlib.html#pathlib.PurePath.relative_to). This is a deliberately narrower syntax.

| Start directory | Target | Profile | Common components | Route |
|---|---|---|---:|---|
| `a/b/c` | `a/d` | POSIX | 1 | `../../d` |
| `a/b` | `a` | POSIX | 1 | `..` |
| `a` | `a/b` | POSIX | 1 | `b` |
| `a` | `ab` | POSIX | 0 | `../ab` |
| `a/b` | `a\b` | Windows | 2 | `.` |
| `a/b/c` | `a\x/y\z` | Windows | 1 | `..\..\x\y\z` |
| empty | empty | either | 0 | `.` |

## Inputs

Use initialized, readable byte sequences, not terminated strings. The empty sequence denotes the shared base. Otherwise require nonempty components with exactly one separator between them. Slash is always a separator. In the Windows profile backslash is also a separator and colon is forbidden. Reject NUL and components exactly `.` or `..`. Compare all other bytes literally, including case. No drive, share or anchor inference. See [lexical normalization](README.md) for a separate, in-place operation; validate its result before use.

`path_delta(base,n,target,m,windows) → status,same,up,start,size` reports the number of common leading components, number of climbs out of base, byte offset of the unmatched target suffix (m when empty) and exact output length. Each path is passed as a pointer followed by its byte length. Windows is a boolean, status u16 and all counts and offsets u64.

`path_between(base,n,target,m,windows,dst,cap) → status,size` writes exactly size bytes without a terminator. Each climb contributes a `..` component. Emit the suffix using native separators (backslash on Windows, slash otherwise). Identical locations give one dot. Inputs may overlap one another; the write-only destination must be disjoint.

## Refusals and bounds

* Before reading, require **3n + m + 1** to fit u64 (else 3). This conservative bound covers a three-byte climb per base byte, the entire target and the same-location case.
* Malformed syntax gives 4. Both errors clear all payloads. A short destination gives 2 with the exact required length. No writes on any refusal. Missing grants or uninitialized inputs can fault and are not ordinary refusals.
* The scans are linear in the input lengths with constant auxiliary space. Matching bytes advance the common prefix only at a component boundary or a matching end. The output is a description, **not** a path authorization: it may contain parent climbs and need not satisfy the input syntax.

[Native caller](../../bootstrap/verify/cases/between.trame) · [independent controls](../../bootstrap/recovery/trame/library_between_controls.trame) (`library-between stdlib`).
