# Inspect a ustar archive without extracting it

[ustar.trame](ustar.trame) reads 512-byte records in caller memory. It does **not** open files, decompress a stream, follow links, allocate an index or apply permissions or ownership. This is a deliberately small profile of the [POSIX ustar interchange format](https://manpages.opensuse.org/Tumbleweed/man-pages-posix/pax.1p.en.html). For a compressed input, separately bound the decompressed bytes, e.g. with the [gzip member reader](../compression/FRAMES.md).

## Read

* `tar_next(p,n,i) → s, kind, next, size, k, h` checks the header starting at byte `i` of the `n` bytes at `p`. No address alignment is required. On success resume at absolute offset `next`. Kind 1 is a regular file, 2 a directory. The name occupies `[i,i+k)`. If `h > 0`, prepend the `h` bytes at `i+345` and a slash. File data occupies `[i+512,i+512+size)`. The reader checks the extent **including padding** but does not touch the contents or padding. Their initialization remains the caller's responsibility before use.
* Kind 0 is the two-block zero terminator, not an empty file. Here `size = k = h = 0`, `next = i+1024`. Stop iterating. Any trailing data is unexamined.
* `tar_inventory(p,n,entries,bytes) → s, end, count, total` scans from 0 to the first complete terminator with at most `entries` members (including directories) and `bytes` total unpadded data bytes. Returns the offset after the terminator, member count and total. It checks each record including its extent before charging the quotas. Thus it can inspect one additional header to distinguish the end from an excess member. Constant auxiliary space; work grows with the number of headers, not the sizes reported in them.

For example, one 3-byte file and the terminator require 2048 bytes. The first call at 0 returns `next = 1024`, not 515. Inventory with limits 1 and 3 returns `(0,2048,1,3)`; with a data limit of 2 it refuses. An empty archive needs 1024 bytes even with both limits 0.

## Profile

Require `ustar` and NUL, version `00`, a size of eleven octal digits plus NUL and a six-digit octal checksum followed by NUL and space. Sum unsigned header bytes with the checksum field replaced by eight spaces. This is not authentication. Accept type byte NUL or `0` for files, `5` for directories of size zero. Reject links, devices, pax extensions and other kinds. Remaining metadata participates in the checksum but is otherwise opaque; it is not validated for use.

A name uses 1–100 bytes; a prefix uses 0–155. Pad unused field space with zero bytes. Check each piece separately: printable ASCII excluding colon and backslash, slash-separated components, no absolute path, empty component, `.` or `..`. Only a directory **name** may end with one slash. This is lexical validation, **not permission to extract**: names can still collide, denote reserved files or encounter filesystem links. Duplicates are not detected.

## Write

`tar_header(p,k,r,h,dir,size,mtime,q,c) → s, need` reads a name and optional prefix from `p,k` and `r,h` using the rules above. Use `dir` for a directory; `size` and Unix seconds `mtime` must fit in 33 unsigned bits. Supply disjoint **read/write** output `q` of `c` bytes; no initial contents required. This emits exactly one header, type `0` or `5`, mode 0644 or 0755, numeric owner and group zero, other text and device fields empty. The caller must append the body, pad it to a multiple of 512, then terminate the archive with two zero blocks.

All counts and offsets are `u64`, kind `u8`, directory flag `bool`, status `u16`: 0 success, 1 incomplete input, 2 short output, 3 invalid metadata, 4 malformed or unsupported record or path, 5 quota exceeded. Check `i ≤ n` first. The writer checks field lengths, size, time and directory shape before capacity, then checks path text before any write. Read refusals zero all payloads; write refusals preserve output. `need` is 512 on success or short output, otherwise 0. Memory faults remain faults.

[Native caller](../../bootstrap/verify/cases/ustar.trame) · [independent controls](../../bootstrap/recovery/trame/library_ustar_controls.trame) (`library-ustar stdlib`).
