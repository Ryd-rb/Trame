# Store and inspect ZIP32 members

Use [endian fields](../binary/endian.trame), [checksums](../compression/checksum.trame) and [zipstore.trame](zipstore.trame), in that order. The size calculation needs neither provider. The writer does not need the reader, or vice versa. There is no allocator, extraction, filesystem lookup or implicit decompressor.

This is a **strict, single-disk, stored-only** subset of the [ZIP specification §§4.3.7, 4.3.12 and 4.3.16](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT). Compare [Python’s stored mode](https://docs.python.org/3.15/library/zipfile.html#zipfile.ZIP_STORED). A supported member is just a name and a byte string. Metadata here does not identify a safe destination or establish an ordinary file type. Never apply the supplied attributes or use an archive name as permission to create a file. CRC-32 is **not authentication**.

## Calls

Status is u16. Counts, limits and byte positions are u64. Give stable initialized readable inputs (overlap permitted) and separate disjoint write-only output. Invalid access or uninitialized bytes can fault. The writer performs all ordinary refusal checks before storing. Success is **0**; refusal payloads are zero except for the required size on a short write.

| Call | Returns after status |
|---|---|
| `zip_size(m,k)` | Bytes needed for a single m-byte name and k-byte body |
| `zip_write(name,m,data,k,dst,cap)` | Required bytes; on success write one complete archive |
| `zip_catalog(p,n,limit,budget)` | Total entry count and sum of payload sizes |
| `zip_member(p,n,limit,budget,index)` | Absolute name start, name length, absolute data start and data length for a zero-based ordinal |

### Writing one file

The size is 98 + 2m + k. Return **3** for m outside 1..65535 or a total above 4294967294, before access. Next refuse an invalid name with **4**, then insufficient capacity with **2** and the exact size, without reading the data. Success uses method 0, version needed 10, creator 20 (DOS), zero flags and attributes and the DOS epoch, 1980-01-01 at midnight. No trailing bytes or terminator.

For example, name `a/b` and body `123456789` require 113 bytes. With budgets of one entry and nine data bytes the catalog reports (0,1,9) and member zero gives (0,30,3,33,9). Start a new lookup only against unchanged bytes.

### Reading a catalog or member

Both calls validate the **whole** archive. A later error defeats an earlier match. A valid archive without the requested member returns **1**. Duplicate names are allowed; ordinal lookup prevents implicit replacement. The 22-byte empty archive is valid. Work is linear in archive bytes per call, with constant auxiliary space. Repeating a lookup for every ordinal rechecks all data each time.

1. Return **3** before access for n > 4294967294. Otherwise require a complete end record in the final 22 bytes, no comment, disk fields zero, equal entry counts below 65535 and an exact directory end. A count above limit then gives **2**.
2. Walk the directory and local records together. Require their signatures, contiguous extents, correct offsets, identical repeated fields and names, no prefixes, gaps or overlaps, and no bytes left in either region. Require extraction version 10..20, flags 0 or 2048, method 0, equal sizes, no extras, disk changes, comments, descriptors or encryption. Ignore creator and attributes; repeated time and date must agree but are otherwise opaque.
3. For each member, after its header, bounds and name checks, refuse a body larger than the **remaining aggregate byte budget** with **2**, before reading that body. Otherwise verify its CRC-32. Any malformed or unsupported record gives **4** when encountered. No ZIP64 or compressed streams.

Both readers and writer require printable ASCII names without colon or backslash. Separate nonempty components with a slash. Neither dot nor double dot is a component. No leading or trailing slash. This is a lexical constraint only; platform aliases and collisions remain possible.

The maximum-length name control uses a separate evaluator session with a budget of 4,194,304 source ticks per call. Ordinary sessions retain 1,000,000. The 65,535-byte write took 3,999,318 source ticks on the checked development evaluator. This is not a wall-time measurement or an application limit. Only source memory faults, not a depleted budget, can satisfy the access-denial controls.

[Native caller](../../bootstrap/verify/cases/zipstore.trame) · [independent controls](../../bootstrap/recovery/trame/library_zipstore_controls.trame) (`library-zipstore stdlib`).
