# Porting path operations

Map a name to a **job**, not to a promise of equivalent behavior. [Lexical operations](README.md) work on a caller's bytes. [Open and publication plans](FILES.md) need facts supplied by the caller; they do not execute filesystem effects. A name absent from a column might be a free function, trait, inherited operation or another module.

## What this covers

Snapshot on 2026-12-27. The 27 rows below place **184 names across five surfaces**, including methods that are not stable or are not portable. The same spelling on two receiver types counts twice. Overloads count once. These refine [C09 and D02](../../progress/STDLIB.md#capability-matrix-and-task-list), not additional top-level inventory entries.

* **Rust:** Methods sections on [Path](https://doc.rust-lang.org/stable/std/path/struct.Path.html) (43) and [PathBuf](https://doc.rust-lang.org/stable/std/path/struct.PathBuf.html) (22), excluding inherited listings, constructors and trait sections. The index includes nightly-only entries. In this snapshot those are Path's `absolute`, `as_path`, `normalize_lexically` and the six trailing-separator methods across both types. The PathBuf method `as_path` is separate.
* **C++:** [working-draft path class](https://eel.is/c++draft/fs.class.path), 50 named member functions. No constructors, destructor, operators, constants or types. A draft inventory, **not** a C++23 implementation checklist.
* **Python 3.15:** documented [PurePath](https://docs.python.org/3.15/library/pathlib.html#pure-paths) (22) and [Path](https://docs.python.org/3.15/library/pathlib.html#concrete-paths) (47) methods and attributes, no inherited duplicates. Excludes PathInfo members and [os.path](https://docs.python.org/3.15/library/os.path.html).

## Operation map

| Job | Rust Path | Rust PathBuf | C++ path | Python PurePath | Python Path | Trame decision |
|---|---|---|---|---|---|---|
| Owned storage | `into_path_buf` `to_path_buf` | `capacity` `clear` `into_boxed_path` `leak` `reserve` `reserve_exact` `shrink_to` `shrink_to_fit` `try_reserve` `try_reserve_exact` | `assign` `clear` `swap` | — | — | Caller owns storage and passes its byte bound. There is no growable path object, allocator or implicit copy. |
| Native text | `as_mut_os_str` `as_os_str` `as_path` | `as_mut_os_string` `as_path` `into_os_string` | `native` `c_str` `native_encoded_string` | `parser` | — | The width and character set are not guessed. Keep bytes and a profile together. A slice is not NUL terminated. |
| String conversion | `to_str` `to_string_lossy` | `into_string` | `string` `wstring` `u8string` `u16string` `u32string` | — | — | Choose [UTF validation or conversion](../text/README.md) explicitly. No OS string or locale conversion. |
| Presentation | `display` | — | `display_string` `generic_string` `generic_display_string` `generic_native_encoded_string` `generic_wstring` `generic_u8string` `generic_u16string` `generic_u32string` | `as_posix` | — | Preservation, separator conversion, escaping and lossy human display are different policies. Human display is not a storage key. |
| Empty and anchored | `has_root` `is_absolute` `is_empty` `is_relative` | — | `empty` `root_name` `root_directory` `root_path` `relative_path` `has_root_name` `has_root_directory` `has_root_path` `has_relative_path` `is_absolute` `is_relative` | `drive` `root` `anchor` `is_absolute` | — | Test length and `path_prefix`. Drive-relative and drive-rooted are distinct. `path_relative` is **stricter** than negating an absolute test. |
| Iteration | `components` `iter` | — | `begin` `end` | `parts` | — | `path_part` returns byte spans and a cursor. Begin after the anchor to exclude it. There are no path objects. |
| Parent or ancestry | `ancestors` `parent` | `pop` | `parent_path` `has_parent_path` | `parents` `parent` | — | Read `path_split` repeatedly, shortening to parent end. Stop on no leaf, not on a fixed point. |
| Leaf and suffix | `file_name` `file_prefix` `file_stem` `extension` | — | `filename` `stem` `extension` `has_filename` `has_stem` `has_extension` | `name` `stem` `suffix` `suffixes` | — | `path_split` plus [first, last and count](NAMES.md). Keep a dot in the suffix, or skip it deliberately. |
| Terminal separator | `has_trailing_sep` `trim_trailing_sep` `with_trailing_sep` | `pop_trailing_sep` `push_trailing_sep` `set_trailing_sep` | — | — | — | A successful split gives the final component end. Compare to n and preserve the anchor. No automatic append. |
| Rename a component | `with_file_name` | `set_file_name` | `remove_filename` `replace_filename` | `with_name` `with_stem` | — | [Plan a leaf or stem change](NAMES.md) and write into a new buffer. Truncate at leaf start to retain only its parent spelling. No host rename. |
| Suffix change | `with_added_extension` `with_extension` | `add_extension` `set_extension` | `replace_extension` | `with_suffix` | — | [Replace one suffix, replace the full chain, or append](NAMES.md). Use a literal leading dot; remove with an empty replacement. |
| Join and concatenate | `join` | `push` | `append` `concat` | `joinpath` `with_segments` | — | `path_join` refuses a rooted right side rather than silently discarding the left. Raw concatenation belongs to [byte spans](../bytes/PIECES.md). |
| Compare or strip | `ends_with` `starts_with` `strip_prefix` `trim_prefix` | — | `compare` | `is_relative_to` | — | Compare whole components. On the [shared-base subset](BETWEEN.md), zero climbs identifies a prefix. Raw byte comparison alone is not component order. |
| Normalize | `normalize_lexically` | — | `make_preferred` `lexically_normal` | — | — | `path_normalize` may remove components. It is not a spelling-only slash conversion and cannot resolve a link. |
| Relative route | — | — | `lexically_relative` `lexically_proximate` | `relative_to` | — | `path_delta` counts climbs and sizes the route. `path_between` writes it. No fallback to a different root. |
| Path patterns | — | — | — | `full_match` `match` | — | [Byte glob](../bytes/GLOB.md) does not by itself define recursive component matching, case rules or directory traversal. |
| URI conversion | — | — | — | — | `from_uri` `as_uri` | [Percent encoding](../identifiers/README.md) is not file URI conversion. Authority, drive and encoding policies are separate. |
| Environment | `absolute` | — | — | — | `absolute` `home` `expanduser` `cwd` | Require an explicit current directory and home policy. No implicit environment or working directory in lexical operations. |
| Resolve or read link | `canonicalize` `read_link` | — | — | — | `resolve` `readlink` | Needs a granted host operation. The link text can be relative; resolution is different from reading it. |
| Stat and existence | `metadata` `symlink_metadata` `exists` `try_exists` | — | — | — | `stat` `lstat` `exists` `samefile` `info` | Report errors separately from absence. Decide whether to follow a link and when observed metadata expires. No OS lookup here. |
| Entry kind | `is_dir` `is_file` `is_symlink` | — | — | — | `is_file` `is_dir` `is_symlink` `is_junction` `is_mount` `is_socket` `is_fifo` `is_block_device` `is_char_device` | A [file plan](FILES.md) takes a supplied kind, not physical metadata. Additional kinds need explicit provider semantics. |
| Stream contents | — | — | — | — | `open` `read_text` `read_bytes` `write_text` `write_bytes` | `file_mode`, `file_rights`, `file_open_at` and `file_range` plan access. [I/O](../io/README.md) uses an explicit provider; no ambient path opening. |
| Enumerate | `read_dir` | — | — | — | `iterdir` `glob` `rglob` `walk` | Grant a directory before reading entries. Define ordering, recursion, cycles, cancellation and ownership of each handle. |
| Create and link | — | — | — | — | `touch` `mkdir` `symlink_to` `hardlink_to` | Creation flags are only requests. Directory creation and links need separate permissions and failure recovery. |
| Copy or move | — | — | — | — | `copy` `copy_into` `rename` `replace` `move` `move_into` | `file_publish_at` models a conditional publication decision. No copy, cross-device move, durability or atomic rename guarantee. |
| Remove | — | — | — | — | `unlink` `rmdir` | Distinguish removing a link from its target. Removing a directory needs a separate effect. |
| Owner and permissions | — | — | — | — | `owner` `group` `chmod` `lchmod` | An application grant mask is not the system access policy. No implicit identity discovery or mode change. |

## Migration checks

1. **Keep the trailing separator.** On `a/b/`, the [C++ generic filename](https://eel.is/c++draft/fs.path.decompose) is empty. Trame's split locates `b` and reports its end before the last slash. Require end = n if a terminal separator is disallowed.
2. **Choose the dot.** `out.tar.gz` has the first prefix `out` and final stem `out.tar`. These correspond to different [Rust queries](https://doc.rust-lang.org/stable/std/path/struct.Path.html#method.file_prefix). [Python suffixes](https://docs.python.org/3.15/library/pathlib.html#pathlib.PurePath.suffixes) include the dots. Trame ignores every leading dot up to the first non-dot and counts a final dot after it. Probe `.config.toml`, `..a`, `a..b`, `a.` and `...` separately.
3. **Choose the grammar before joining.** In Windows mode `C:x` is drive-relative, `C:/x` is drive-rooted and `/x` has a root but no drive. A POSIX colon is data. Never choose a profile just by looking for one separator.
4. **Do not authorize on a spelling.** `a/../b` can normalize to `b` lexically. A symlink can change where traversal leads. A shared string prefix such as `a` in `ab` is not a directory boundary. Test separately for root identity, grants, links and changes since observation.
