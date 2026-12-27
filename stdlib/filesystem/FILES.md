# Planning a file operation

[files.trame](files.trame) separates mode syntax, required rights, open decisions, byte ranges and conditional publication. Select just the calculations you use. The module has no imports. **It cannot open, inspect, write, close or publish a file.** Status 0 means the supplied observations fit the policy, not that an operation happened.

A root is the identity of a caller-supplied directory. All observations must come from the provider that actually owns the handle. Numbers alone confer no authority. A provider must reject stale or untrusted requests, enforce the grant, resolve only the intended entries, and perform each promised comparison and effect atomically or refuse it. A check followed by an unconditional open or rename is not equivalent. Opening by text name alone does not meet this contract.

## Choose a mode

`file_mode(p,n) → s,flags` parses 1–3 initialized bytes at p. The first byte is one of the following. After it accept nothing, `b`, `+`, `b+` or `+b`. The plus enables both reading and writing. All transfers here are binary; `b` does not switch on a text codec. Length outside 1…3 gives status 3 before any access; other spellings give 4. No terminator or destination. Missing read or initialization rights are faults.

| Mode | Flags | If missing | If present and regular |
|---|---:|---|---|
| r | 1 | Refuse | Read |
| w | 42 | Create | Truncate |
| x | 26 | Create exclusively | Refuse |
| a | 14 | Create | Write at end |

Compare [Python open](https://docs.python.org/3.15/builtins/functions.html#open), [C++ file modes](https://eel.is/c++draft/filebuf.members) and [Rust OpenOptions](https://doc.rust-lang.org/stable/std/fs/struct.OpenOptions.html). These are Trame rules, not a binding to a host library.

`file_rights(flags) → s,needed,access` accepts a bit mask instead of text. Unknown flags, no access, a modifier without write, exclusive without create, or truncate combined with append or exclusive give 3. Exclusive append is allowed. Check all requested rights, even for an effect needed only when a file is absent.

| Bit | Open flag | Required grant |
|---:|---|---|
| 1 | Read | Read |
| 2 | Write | Ordinary write **unless** append |
| 4 | Append | Append instead of ordinary write |
| 8 | Create if missing | Create |
| 16 | Exclusive | No extra right; requires create |
| 32 | Truncate | Truncate right **16** |

The grant mask is separate: 1 read, 2 ordinary write, 4 append, 8 create, 16 truncate, 32 lookup, 64 publish, 128 replace. There is no implied right. Every open needs lookup. Only the read and selected write bits survive in `access`. For example `ab+` gives flags 15, requires rights 45 and returns access 5: read and append, not ordinary write.

## Validate an observation

`file_open_at(root,version,allow,flags,seen_root,seen_version,kind,bytes) → s,action,access,pos,length`

Status, mode flags, grant masks, access, kind and action are u16. Counts, positions, identities and versions are u64. On every refusal all **payloads** are zero. Version 0 is legal. The identities must be stable and the version must change whenever any relevant observation changes; do not reuse it across outstanding requests.

1. Status 3: bad flags, zero root identity on either side, unknown rights, kind outside 0…4 or a nonzero size for an absent file.
2. Status 5: directory or version changed. Status 6: insufficient rights.
3. Kind 0 is missing: return 1 unless creation requested. For a present entry, exclusive gives 2 before considering type. Only kind 1 (regular) is supported. Kind 2 directory, 3 link or 4 other gives 7.
4. Action 1 opens at the observed length, 2 creates with length zero, 3 truncates to zero. Initial position equals length for append, zero otherwise.

`file_range(access,writing:bool,bytes,pos,n) → s,start,count,next,length` plans one transfer. Access must be 1, 2, 3, 4 or 5 (else 3) and permit this direction (else 6). A read begins at pos, clipped at EOF even when pos is already beyond it. A write begins at pos or, for append, at the observed end regardless of pos. Overflow of start+n on write gives 4. Only a **nonempty** write can extend the length. The provider owns any hole policy. Recompute from actual progress on short transfers; see [bounded retries](../io/PROGRESS.md).

## Conditional publication in one directory

`file_publish_at(root,version,allow,owned,expected,seen_root,seen_version,temporary,links,target) → s,action`

Use an owned, prepared temporary regular file. The last three fields are observations of its current identity, its link count and the current destination identity. Use zero for an absent entry. The provider is responsible for type, durability, cleanup and handle lifetime. Never delete an entry merely because its **name** matches a former temporary.

* Return 3 for a zero root, zero owned identity, unknown grant bits or inconsistent presence of temporary and link count. Then check directory and version (5). Require lookup and publish, plus replace if expected is nonzero (6).
* Require temporary = owned (5), exactly one link and a destination different from the temporary (7). Thus a changed or aliased temporary cannot be used to approve replacement.
* With expected = 0 require an absent destination (else 2), action 1: publish without replacement. With expected nonzero require that **exact** current identity (else 5), action 2: replace conditionally. If the provider cannot offer the requested atomic semantics, it must refuse.

All operations are constant space and bounded work; only mode parsing touches caller memory. No portable OS backend or symlink safety is inferred.

[Native caller](../../bootstrap/verify/cases/files.trame) · [independent controls](../../bootstrap/recovery/trame/library_files_controls.trame) (`library-files stdlib`).
