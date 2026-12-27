# Lexical paths

See [the porting map](PORTING.md) to choose between a path operation and a host service. For compound extensions and renaming components without an OS call, use [name edits](NAMES.md).

Treat initialized caller bytes as text **syntax**, not a filesystem. No imports, locale, system calls, symlink resolution, device access or string allocation. A lexical filter never authorizes a path. Case, encoding, names reserved by an OS and storage rights remain the caller's concern.

Choose the profile with a boolean `w` on **each** operation. Slash is always a separator; Windows (`w=true`) also recognizes backslash. Components are opaque bytes, not necessarily UTF-8. Offsets and capacities are u64 bytes, ranges half-open, success status u16 zero. Import `NAME procedure NAME_contract` from [path.trame](path.trame) or [project a subset](../SELECTION.md). Readable bytes must be initialized. Missing grants are faults. There is no trailing terminator.

| Operation | Return after status |
|---|---|
| `path_prefix(p,n,w)` | Anchor kind (u8) and end, including any separators belonging to the anchor |
| `path_part(p,n,at,w)` | Start, end of next nonempty component, cursor after its separator run. Begin at the anchor end to skip it. The cursor itself is literal; no automatic drive handling. Dots are components. |
| `path_split(p,n,w)` | Parent end, final component start, extension dot or final end, final end. Skip trailing separators; strip separators before the leaf without shortening the anchor. A final dot counts only if preceded somewhere in the leaf by a non-dot. |
| `path_relative(p,n,w)` | Boolean: nonempty, no anchor, no NUL, no component exactly `..`, and on Windows no colon. A literal `.` is allowed. |
| `path_join(p,n,q,m,w,dst,c)` | Exact length of left plus right, inserting one native separator only between nonempty inputs if needed. No separator after a bare drive like `C:`. Preserve all bytes. Require NUL-free left and either empty or accepted relative right. |
| `path_normalize(p,n,w)` | Reduced length in the same readable/writable buffer. Preserve the exact anchor. Drop empty and `.` components. Parent pops the previous ordinary component; at the boundary, discard excess parents on rooted paths, keep unresolved parents on relative paths. Join remaining components with one native separator. No final separator beyond the anchor; no components means just the anchor, possibly empty. Tail unspecified. |

Anchor kinds: **0** unanchored, **1** slash root, **2** Windows ASCII-letter drive and colon only (drive-relative), **3** Windows drive root, **4** Windows UNC server/share. Rooted anchors include the separator run after the root, drive or share. In Windows syntax exactly two leading separators introduce UNC; require a nonempty server and share with one separator between them. Neither may be `.`, `..` or `?`. No extended namespace syntax. In POSIX syntax all leading slashes form one anchor and colon and backslash are ordinary. NUL is ordinary for lexical splitting and normalization only; do not pass it on to a host. Revalidate after a transformation: for example reducing `./C:foo` can expose a new anchor.

**Refusals.** Payloads zero unless specified. Malformed anchor syntax returns **4** (except `path_part`, which never parses an anchor). The join also returns 4 for a rejected operand. An exhausted part cursor returns **1** and (n,n,n); splitting an anchor without a leaf returns 1 and four copies of the anchor end. Cursor past n or a join for which n+m+1 would exceed u64 gives **3** before reading, even if a separator might not be needed. Supply a disjoint writable destination; inputs may overlap. Short capacity returns **2** with exact required size. No writes on any refusal.

**Examples.** Split `/opt//.config.toml/`: parent `/opt`, leaf `.config.toml`, extension `.toml`. A leaf `.env` has no extension. On Windows `C:log` is drive-relative, not rooted. Normalize `a/../../b` to `../b`, but `/a/../../b` to `/b` on POSIX. Nothing here resolves a real parent directory.

All operations take at most linear work and constant auxiliary space. The cursor advances past at least one byte on success. Normalization uses the written prefix as a component stack. A preceding ordinary component found by backward search is removed once; a retained unresolved parent has only two bytes. A new component never starts to the right of its original location, so a forward copy cannot destroy unread input.

Run `library_cases library-paths stdlib` for the [independent contract checks](../../bootstrap/recovery/trame/library_control_main.trame). A [native caller](../../bootstrap/verify/cases/paths.trame) normalizes a path, checks the right operand, queries a join's size, appends, then splits the result.
