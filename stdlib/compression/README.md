# Raw DEFLATE

For checksums or envelopes see [zlib and gzip](FRAMES.md).

Two independent, [selectable](../SELECTION.md) modules. No imports, heap, static tables, IO or stream object. Import `NAME procedure NAME_contract`. All results begin with a u16 status. Lengths and positions are u64 bytes. Input [0,n) is initialized and readable. Grant only the stated output and work permissions in **disjoint**, byte-aligned buffers. Memory violations are faults, not ordinary refusals.

These operate on [RFC 1951](https://www.rfc-editor.org/rfc/rfc1951.html) blocks, **not** the zlib, gzip or ZIP containers. No dictionary, checksum, authentication or filename handling. Set an application-specific output budget independently of the size of the compressed data. Treat partial results as untrusted until the complete message and any required enclosing checks pass.

## [Encode](deflate.trame)

| Call | Returns after status |
|---|---|
| `deflate_bound(n,policy:u8)` | capacity bound |
| `deflate_raw(p,n,q,c,policy:u8)` | exact size, selected kind:u8 |

Require n ≤ 2049638230412172399 (9n+17 fits) and a policy below. Otherwise status 3, zero payloads before access. Zero means success. On insufficient capacity, status 2 with the **same** size and kind as success, no stores. Success writes just the result at q; no output reads, scratch or terminator.

| Policy | Result | Capacity bound |
|---|---|---|
| 1 | Stored blocks, maximal 65535-byte chunks; one empty block for empty input | n + 5 × max(1, ceil(n/65535)) |
| 2 | One fixed-code block | ceil((9n+10)/8) |
| 0 | Choose the shorter; ties use fixed | Minimum of those two bounds |

Stored sizing reads no input. Fixed and automatic selection first walk the bytes to determine exact cost. At each position encode up to 258 repetitions of the previous byte at distance one when there are at least three. Otherwise emit a single literal. Length 258 uses symbol 285. Add one header, the end symbol, then zero padding. A literal costs at most nine bits; a run costs at most eighteen bits for at least three bytes. Even when a short lookahead fails, it inspects at most three bytes. Work is linear, with constant state. This is a deterministic encoder for simple runs, **not** a general longest-match search or a claim of optimal compression.

## [Decode](inflate.trame)

`inflate_raw(p,n,q,c,work,sc) → (s,used,written)` decodes one complete stream. Success (0) reports whole input bytes consumed, including the last partial byte, and exact output size. Ignore padding bits and leave any trailing bytes unread. Require used=n yourself for a single-stream record. Output is writable and may be read back only from the prefix already produced. There is no implicit history before that prefix.

* 3: n exceeds 2305843009213693951; reject before access so the bit cursor and rounding stay representable.
* 1: a dynamic block needs **1056 scratch bytes** after its header. Fixed and stored blocks need none. Scratch is read/write, initially uninitialized; used contents are unspecified, even after errors.
* 4: malformed or truncated block, invalid prefix code, or impossible match.
* 2: the next complete output token does not fit. The whole stored block, a literal or a length/distance pair is one token. Validate that token before testing its output space. Do not write part of it.

On any refusal used=0 and written counts the complete prefix already produced. No bytes after that prefix are changed. This is not a continuation token: retry from the original input with enough space, not from an inferred bit position.

`inflate_limited(p,n,q,c,work,sc,window)` uses the same contract with an explicit u64 history limit. Require 1..32768 or return status 3 before access. A match distance beyond this bound gives 4 before the capacity check, even if the buffer contains enough history. This enforces smaller window declarations without changing how much output is retained. The raw entry uses 32768.

The decoder accepts stored, fixed and dynamic blocks, including overlapping copies and references across blocks within 32768 bytes. It decodes the code-length sequence continuously across the two alphabets. Require a complete code-length tree, an end marker in the literal alphabet, and no oversubscribed tree. Literal and distance alphabets may use a single one-bit code; an empty distance alphabet is legal only without matches. Reject reserved symbols in the data. In addition to code 285, accept 284 with extension value 31 as a compatibility spelling for length 258.

**Work bound.** Dynamic blocks temporarily use lengths [0,320), insertion offsets [320,352), literal or code-length counts and symbols [352,960), and distance counts and symbols [960,1056). Two-byte entries are assembled explicitly. Count codes by length, check remaining slots at every depth, then insert symbols in increasing order. Decode by subtracting each level's assigned prefix count before descending; at most 15 bits per symbol. Each block consumes at least a header. Output copying is forward so new bytes become available to later overlapping repetitions. Total work is linear in input plus output with bounded per-block setup.
