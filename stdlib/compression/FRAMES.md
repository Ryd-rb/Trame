# Checksums, zlib and gzip

Start with [raw DEFLATE](README.md) for the bare block format. Select only the functions you need with a [pinned plan or bundle](../SELECTION.md). The [checked caller](../../bootstrap/verify/cases/compression.trame) shows split checksums, both formats and refusal after a damaged trailer.

| Need | Providers before caller |
|---|---|
| Checksums only | [checksum](checksum.trame) |
| Write an envelope | [endian fields](../binary/endian.trame), checksum, [deflate](deflate.trame), [pack](pack.trame) |
| Inspect or decode | endian fields, checksum, [inflate](inflate.trame), [unpack](unpack.trame) |

These are whole-module dependencies. For example, a projection of `zlib_header` needs only `read_be` and its own dependencies. It does not import compression, CRC, a dictionary service, files or a clock. To decode a file containing several gzip members, process one member at a time with fresh output history. Budget **total** output and member count and advance the input only on success. A zero-byte output may be valid. A zero-byte input is not a member.

## Incremental checksums

`p` is a readable, initialized byte span of length `n:u64`. Empty updates do not touch it. All state values are u32. These non-cryptographic checksums can detect accidental changes; they do not establish origin.

* `crc32_update(prior,p,n) → crc`: [gzip CRC-32](https://www.rfc-editor.org/rfc/rfc1952.html#section-8), initial **0**. Pass the previous return value unchanged. The low nibble of each partial remainder contributes four XOR terms. The reflected polynomial 0xedb88320 is divisible by eight, so in the four-bit step each bit mask 1, 2, 4 or 8 multiplies the same coefficient 0x1db71064 without overflow. Two steps consume one byte, no table.
* `adler32_update(prior,p,n) → (s,value)`: [Adler-32](https://www.rfc-editor.org/rfc/rfc1950.html#section-2.2), initial **1**. The first sum is in the low 16 bits, the sum of sums in the high 16. Reduce modulo 65521 at most 4096 bytes apart; even the second sum stays below 2³² before reduction.
* `adler32_combine(left,right,right_bytes:u64) → (s,value)`: concatenate two independently initialized checksums without rereading either input. For left sums (a,b) and right sums (c,d), return (a+c−1, b+d+right_bytes×(a−1)) modulo 65521. Reduce the byte count first. Supply the actual right length; it is not recoverable from the checksum.

Both Adler calls return u16 status 0 on success or 3 with value zero, before access, if any supplied 16-bit sum is ≥65521.

## Writers

`zlib_write` and `gzip_write` both take `(p,n,q,c,policy:u8)` and return `(s:u16,size,kind:u8)`. Use the same input bound, disjoint write-only output, policies and selected kinds as `deflate_raw`. Lengths and capacities are u64 bytes. Success (0) writes exactly the returned length. A short buffer (2) returns the same size and kind without writes. A bad shape or policy (3) returns zero payloads before access.

* [zlib](https://www.rfc-editor.org/rfc/rfc1950.html): add **6** bytes to the raw bound or exact size. Header 78 01, 32 KiB window, no dictionary; big-endian Adler-32 trailer.
* [gzip](https://www.rfc-editor.org/rfc/rfc1952.html): add **18** bytes. Fixed ten-byte header 1f 8b 08 00 00 00 00 00 04 ff. No time, filename or platform dependency. The little-endian trailer holds CRC-32 and uncompressed size modulo 2³².

## Readers

All four reject `n > 2305843009213693951` with 3 and zero payloads before access. Zero denotes success. A header call needs only the indicated header bytes, no payload or work area. Failure clears all header payloads. Treat file text, flags and timestamps as data, never as extraction permissions.

* `zlib_header(p,n) → (s,window,level:u8)` checks the two-byte DEFLATE method, window (256..32768) and modulo-31 header rule. Returns the window in bytes and the two-bit level hint. A valid header requesting a preset dictionary is unsupported (5); stop before its dictionary ID.
* `gzip_header(p,n) → (s,start,mtime:u32,flags:u8)` checks magic, method and reserved flags. It bounds any opaque extra field using XLEN, skips optional NUL-terminated name and comment, verifies FHCRC if present and returns the raw body offset. No names are copied, interpreted or opened. MTIME is the unmodified field.
* `zlib_read(p,n,q,c,work,sc)` and `gzip_read(p,n,q,c,work,sc)` return `(s,used,written)` for **one** stream or member. Use the same byte-aligned disjoint spans and scratch as `inflate_raw`. Output needs read as well as write permission for history and the final checksum. Parse the header, then decode with the declared window (32768 for gzip). Only after the raw end marker require a complete, matching trailer. Success counts the whole envelope, not any trailing bytes.

Statuses 1 and 2 retain the raw scratch and capacity rules; 4 means malformed or truncated input; 6 means an incorrect FHCRC, trailer checksum or original size. Any failed read returns used=0 and leaves the exact complete-token prefix in `q[0,written)`, even the entire decoded body on a trailer failure. Discard that output. No trailer check grants permission to exceed capacity. Missing rights or uninitialized reads are memory faults, not format statuses.
