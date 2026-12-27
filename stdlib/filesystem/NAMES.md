# Change a name without touching a filesystem

[Names](names.trame) extends [lexical splitting](README.md) with a suffix chain and a single splice. Pick **what** to replace; do not strip an arbitrary number of trailing bytes. The operation never opens, moves, resolves or authorizes a file. See [path porting decisions](PORTING.md) for differences from host libraries.

## Inspect without copying

`path_names(p,n,w) → s,leaf,first,last,end,count` accepts a pointer, byte length and Windows-profile bool. Status s is u16. All offsets, lengths and counts are u64. Offsets are absolute from p.

On success (0), [leaf,end) is the last component, skipping trailing separators. Every dot in the component **after at least one non-dot** starts a suffix. First and last are the extreme dot positions; both equal end if there are none. Count includes every such dot. The prefix is [leaf,first), the stem [leaf,last). A trailing dot can therefore be a suffix by itself.

| Leaf | Prefix | Stem | Suffixes in order |
|---|---|---|---|
| `out.tar.gz` | `out` | `out.tar` | `.tar`, `.gz` |
| `.config.toml` | `.config` | `.config` | `.toml` |
| `..a.b` | `..a` | `..a` | `.b` |
| `item..` | `item` | `item.` | `.`, `.` |
| `...` | `...` | `...` | none |

Iterate without re-splitting: begin at first; while i < end, use [find_byte](../memory/README.md) on (p,end,i+1,46). The returned index j ends this suffix. Borrow [i,j) and set i = j. The final j is end. A caller that needs only the last dot can use `path_split` alone. The extra count starts with that known last boundary: no second scan for an unsuffixed leaf, and no rescan of the last suffix itself.

Inspection treats even NUL as data. Return 1 when there is no leaf (including empty or just an anchor), 4 for malformed UNC. Nonzero status clears all payloads.

## Plan, then optionally materialize

`path_edit_plan(p,n,w,mode:u8,q,m) → s,begin,stop,needed` replaces [begin,stop) with the m literal bytes at q. The result is **exactly** the source before begin, the replacement, then the source from stop through n. This preserves the anchor, repeated separators and every trailing separator. No dot is inserted automatically.

| Mode | Replace | Example with `a/out.tar.gz//` |
|---:|---|---|
| 0 | Entire leaf | `new` → `a/new//` |
| 1 | Stem, keeping the last suffix | `new` → `a/new.gz//` |
| 2 | Last suffix | `.xz` → `a/out.tar.xz//` |
| 3 | Whole suffix chain | `.zip` → `a/out.zip//` |
| 4 | Nothing; append at end of leaf | `.sig` → `a/out.tar.gz.sig//` |

Modes 2 and 3 insert at the leaf end if no suffix exists. An empty replacement removes the requested suffixes. A splice does not force the resulting bytes to parse as the same number of suffixes: leading and consecutive dots still follow the inspection rule.

Apply these checks **in order**:

1. Mode outside 0–4 gives 3 without reading either input. Otherwise inspect as above, propagating its failure.
2. Reject a leaf exactly `.` or `..`, or NUL anywhere in the original, with 4. The parent spelling is not sanitized.
3. Compute kept = n − (stop − begin). If m exceeds MAX − kept, return 3 before reading q.
4. Reject with 4 any replacement containing NUL or a separator, or a colon in Windows mode. Modes 0–1 require a nonempty replacement other than `.` and `..`. In modes 2–4 a nonempty replacement must start with a dot. Only modes 2 and 3 permit an empty replacement.

On success, needed = kept + m. Plan refusals zero all payloads. `path_edit(p,n,w,mode,q,m,dst,cap) → s,needed` runs the same checks, then returns (2,needed) for insufficient space, otherwise (0,needed). It writes only on success, exactly [0,needed), no terminator or destination read. All work is linear in input plus output length, using constant local space.

The two readable inputs may overlap, including a replacement borrowed from the original name. Supply a separate writable destination and keep inputs stable. Missing grants remain memory faults. Choose [providers](../PROVIDERS.md): the writer adds [byte copying](../memory/bytes.trame); inspection and planning do not. [Native caller](../../bootstrap/verify/cases/names.trame) · [independent controls](../../bootstrap/recovery/trame/library_names_controls.trame).
