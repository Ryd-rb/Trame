# Trame standard library

[Compare capabilities and pick the next task](../progress/STDLIB.md) · [Find a Rust, C++ or Python name](CROSSWALK.md) · [Select only the functions you need](SELECTION.md) · [Look up a procedure’s provider files](PROVIDERS.md) · [Compare logical work](COSTS.md)

The implementations are compact UM-S source files. A caller supplies typed inputs, explicit storage and access rights. The algorithms have no hidden allocator. The library is under development. The independent interpreter checks library contracts on concrete inputs. Native clients exercise the same sources through the self-built compiler. Neither route grants release approval.

| Library | Useful operations | Trame source |
|---|---|---|
| [Scanning](bytes/README.md) | Bounded reads, horizontal whitespace, line endings, checked decimal and short words | [scan](bytes/scan.trame) |
| [Binary fields](binary/README.md) | Big/little-endian integers at widths 1–8 and canonical unsigned LEB128 | [endian](binary/endian.trame), [varint](binary/varint.trame) |
| [zlib and gzip](compression/FRAMES.md) | Incremental CRC-32 and Adler-32, checksum combination, header inspection, bounded member readers and writers | [checksums](compression/checksum.trame), [pack](compression/pack.trame), [unpack](compression/unpack.trame) |
| [Raw DEFLATE](compression/README.md) | Stored and fixed-code encoding, stored/fixed/dynamic decoding with bounded output | [deflate](compression/deflate.trame), [inflate](compression/inflate.trame) |
| [Base32 and chunked codecs](binary/BASE32.md) | Strict Base32 and Base32hex, integral chunk planning for three radices | [Base32](binary/base32.trame) |
| [Text-safe bytes](binary/ARMOUR.md) | Strict hexadecimal, padded and unpadded Base64 and Base64url, ASCII classes, case and trimming | [hex](binary/hex.trame), [Base64](binary/base64.trame), [ASCII](text/ascii.trame) |
| [Byte glob](bytes/GLOB.md) | Validated wildcard and class matching, slash policy, literal quoting, explicit work budget | [glob](bytes/glob.trame) |
| [Multiple byte patterns](bytes/MULTIMATCH.md) | Report all patterns ending together across chunk boundaries | [multimatch](bytes/multimatch.trame) |
| [Byte classes](bytes/SHIFT.md) | Carry a 64-bit prefix mask across chunks with overlapping or greedy hits | [shift](bytes/shift.trame) |
| [Repeat and join](bytes/PIECES.md) | Size exactly, then copy repeated bytes or join selected spans with separators | [pieces](bytes/pieces.trame) |
| [Literal patterns and fields](bytes/PATTERN.md) | Linear matching, sized literal replacement, forward/reverse fields, borrowed words and lines | [pattern](bytes/pattern.trame), [cursors](bytes/fields.trame) |
| [URI references](identifiers/URI.md) | Borrowed components, checked authorities, port conversion, query fields and reference resolution | [URI](identifiers/uri.trame), [resolve](identifiers/resolve.trame) |
| [Address values](identifiers/ADDRESS.md) | Strict IPv4 and IPv6, compressed and mapped text, network ranges and common prefixes | [IPv4](identifiers/ipv4.trame), [IPv6](identifiers/ipv6.trame), [prefixes](identifiers/network.trame) |
| [Identifiers and URI bytes](identifiers/README.md) | UUID text and layout, strict byte escapes and optional plus policy | [UUID](identifiers/uuid.trame), [percent](identifiers/percent.trame) |
| [INI configuration](records/INI.md) | Borrowed fields, full syntax check and first, last or unique value lookup | [INI](records/ini.trame) |
| [Records across reads](io/FRAGMENTS.md) · [Porting map](io/PORTING.md) | Borrow delimiter and line fragments, including split CRLF | [fragments](io/fragments.trame) |
| [Short transfers](io/PROGRESS.md) | Resumable reads and writes, interruption budget, partial data with terminal events | [memory port](io/memory_port.trame), [progress](io/progress.trame) |
| [Explicit flush](io/FLUSH.md) | Share an attempt budget between writes and a separately bound flush, without duplicate output | [memory flush](io/memory_flush.trame), [flush](io/flush.trame) |
| [Memory streams](io/README.md) | Explicit seek, bounded delimiter scans, exact or partial read/write, zero-filled growth | [cursor](io/cursor.trame), [transfer](io/stream.trame) |
| [Argument bytes](io/ARGUMENTS.md) | Argument vectors, end-of-options marker, short clusters, long values and explicit assignments | [arguments](io/arguments.trame) |
| [Lexical paths](filesystem/README.md) | POSIX and Windows anchors, components, extensions, joins and normalization without filesystem access | [paths](filesystem/path.trame) |
| [XML events](records/EVENTS.md) | Borrow UTF-8 names and attribute spans, pull tokens and check a bounded document subset | [names](records/xmlnames.trame), [events](records/xmlevents.trame), [document](records/xmldoc.trame) |
| [XML text](records/XML.md) | XML characters, text and attribute escaping, single-level references | [XML](records/xml.trame) |
| [HTTP/1.1 requests](protocol/HTTP.md) | ASCII request lines, borrowed fields and fixed-length framing under explicit quotas; no transport | [HTTP](protocol/http.trame) |
| [Stored ZIP32](archive/ZIPSTORE.md) | Validate complete directories with CRC and quotas; build a one-member archive without extraction | [ZIP records](archive/zipstore.trame) |
| [Archive records](archive/README.md) | Inspect regular files and directories under explicit quotas, write deterministic headers; no extraction | [ustar](archive/ustar.trame) |
| [Bounded CBOR](records/CBOR.md) | Deterministic integers, strings, arrays, increasing unsigned-key maps and booleans/null | [headers and strings](binary/cbor.trame), [scanner](records/cbor_scan.trame) |
| [JSON pointers](records/POINTER.md) | Encode one pointer token or select an exact borrowed value span after whole-document checks | [pointer](records/pointer.trame) |
| [JSON key policy](records/JSONKEYS.md) | Reject repeated decoded names per object with both original offsets | [jsonkeys](records/jsonkeys.trame) |
| [JSON](records/JSON.md) | Strict strings, exact token spans, nonrecursive document grammar with caller stack | [string](records/string.trame), [token](records/token.trame), [document](records/json.trame) |
| [UTF-8 cursors](text/SEEK.md) | Local byte cuts, reverse decoding and bounded scalar steps · [text porting map](text/PORTING.md) | [seek](text/seek.trame) |
| [Chunked CSV](records/CSVSTREAM.md) | Count rows or decode fields across fragments, with byte and column limits | [CSV stream](records/csvstream.trame) |
| [CSV fields](records/README.md) | Borrowed field scan, CRLF boundaries, doubled quotes, exact sizing, encode and decode | [CSV](records/csv.trame) |
| [Integer fields](text/PRESENT.md) and [messages](text/MESSAGE.md) | Signs, prefixes, alignment, explicit word indices, exact sizing and atomic capacity checks | [presentation](text/present.trame), [messages](text/message.trame) |
| [Scalar spans](text/RUNES.md) | UTF-8 fields, whitespace, slicing, trimming, padding and scalar reversal | [runes](text/runes.trame) |
| [Text](text/README.md) | Strict UTF-8 and UTF-16, resumable conversion, signed and unsigned integers in bases 2–36 | [UTF-8](text/utf8.trame), [UTF-16](text/utf16.trame), [convert](text/transcode.trame), [unsigned](text/integer.trame), [signed](text/signed.trame) |
| [Reproducible sampling](random/README.md) | Explicit PCG streams, jump ahead, bounded draws and resumable shuffle | [generator](random/pcg.trame), [sampling](random/sample.trame) |
| [Mixed signs](numbers/MIXED.md) | Checked, saturating and overflowing signed displacement of unsigned words | [mixed](numbers/mixed.trame) |
| [Periodic bits and powers](numbers/POWERS.md) | Repeat a low field, test multiples, divide exactly, saturate or wrap powers | [powers](numbers/powers.trame) |
| [Shift counts](numbers/SHIFTS.md) | Count checks, exact and wrapping shifts, signed distances and two-word funnels | [shifts](numbers/shifts.trame) |
| [Numbers](numbers/README.md) | Signed and unsigned checked arithmetic, saturation, rounding, integer roots, rotations, bit fields | [scalar](numbers/scalar.trame), [bits](numbers/bits.trame) |
| [Fixed point](numbers/FIXED.md) | Signed multiply-divide, exact rescaling, decimal arithmetic and text with nine rounding policies | [fixed](numbers/fixed.trame) |
| [Multiword arithmetic](numbers/LIMBS.md) | Compare magnitudes, chain addition and subtraction, scale, accumulate and divide without allocation | [limbs](numbers/limbs.trame) |
| [Exact arithmetic](numbers/ARITHMETIC.md) | Carry and borrow chains, wide multiply/divide, signed rounding, combinations and rational operations | [word](numbers/word.trame), [division](numbers/division.trame), [counts](numbers/combinatorics.trame), [ratios](numbers/ratio.trame) |
| [Months and annual rules](time/RECURRENCE.md) | Date ordinals, shifts, indexed weekdays and decoded annual transitions | [recurrence](time/recurrence.trame) |
| [TZif windows](time/TZIF.md) | Validate a finite zone history from bytes, size and fill explicit transition arrays | [tzif](time/tzif.trame) |
| [Zone transitions](time/ZONE.md) | UTC windows, local gaps and folds, ordered batch offsets over a caller-pinned schedule | [zone](time/zone.trame) |
| [Date and timestamp text](time/STAMP.md) | Gregorian dates, exact nanoseconds, signed offsets and unknown local offsets | [stamp](time/stamp.trame) |
| [Calendar and duration](time/README.md) | Gregorian days, ISO week dates, signed Unix time, fixed offsets and checked nanosecond arithmetic | [civil](time/civil.trame), [clock](time/clock.trame), [duration](time/duration.trame) |
| [Sequences](collections/README.md) | Vectors, stack, FIFO, double-ended queue and priority queue | [vector](collections/vector.trame), [deque](collections/deque.trame), [heap](collections/heap.trame) |
| [Layout and slicing](memory/LAYOUT.md) | Record and array padding, reservations, strided spans, intersections and signed slices | [layout](memory/layout.trame), [span](memory/span.trame), [slice](algorithms/slice.trame) |
| [Byte spans](memory/README.md) | Fill, disjoint copy, overlapping move, first/last search, counting and lexicographic comparison | [storage](memory/bytes.trame), [search](bytes/search.trame) |
| [Packed graph algorithms](algorithms/DENSE.md) | Reachability, strong components, ready sets and deterministic schedules | [dense](algorithms/dense.trame) |
| [Traversal](algorithms/ITERATE.md) | Chain and Cartesian positions, enumeration, zip longest, groups and positional combinations | [iterate](algorithms/iterate.trame) |
| [Direct-call policies](algorithms/WALK.md) | Resumable map/filter, stable compaction and early-stop folds with replaceable providers | [walk](algorithms/walk.trame), [policies](algorithms/policy.trame) |
| [Ranges and reductions](algorithms/README.md#ranges-and-reductions) | Chunk and window bounds, strict zip, checked sums, differences, extrema indices and progression fill | [views](algorithms/views.trame), [reduce](algorithms/reduce.trame) |
| [Slice algorithms](algorithms/README.md) · [Porting map](algorithms/SLICES.md) | Equal ranges, sorted prefix, reverse, rotate, adjacent deduplication, next permutation and in-place sort | [bounds](algorithms/bounds.trame), [sequence](algorithms/sequence.trame), [sort](algorithms/sort.trame) |
| [Column search](algorithms/COLUMNS.md) | Ascending and descending key cuts, duplicate ranges and ordered query batches | [columns](algorithms/columns.trame) |
| [Stable multi-key order](algorithms/RADIX.md) | Strided columns and incoming tie order, constant digits skipped | [radix](algorithms/radix.trame) |
| [Indirect order](algorithms/INDIRECT.md) | Stable row indices, top k, rank, selection, validation and keyed lookup | [indirect](algorithms/indirect.trame) |
| [Strided matrices](algorithms/MATRIX.md) | Validate views, transpose, broadcast, reverse axes and multiply by a vector with a checked prefix | [matrix](algorithms/matrix.trame) |
| [Modern Hangul](text/HANGUL.md) | Split syllables, combine jamo and compose pairs without tables | [hangul](text/hangul.trame) |
| [Grapheme boundaries](text/CLUSTER.md) | Unicode 17 extended rules over explicit property bytes, with streaming state | [cluster](text/cluster.trame) |
| [Signed fractions](numbers/FRACTION.md) | Exact arithmetic with cancellation before final range checks | [fraction](numbers/fraction.trame) |
| [Transfer preflight](devices/LOANS.md) | Check initialized ranges, loan conflicts, ticket order, cancellation and transferred prefixes | [loans](devices/loans.trame) |
| [Compute sizing](devices/DISPATCH.md) | Check resource requirements and partition u64 domains into bounded direct launches | [dispatch](devices/dispatch.trame) |
| [Procedure signatures](interfaces/SIGNATURE.md) | Inspect scalar types and named imports without loading code | [signature](interfaces/signature.trame) |
| [Machine records](records/COMPACT_SCAN.md) | Bounded inspection of canonical compact values, fields and array children | [compact scanner](records/compact_scan.trame) |
| [Compact text](records/COMPACT_TEXT.md) | Text tokens, canonical emission and decoded key comparison | [compact text](records/compact_text.trame) |
| [Path names](filesystem/NAMES.md) | Borrow suffix boundaries, plan a stem or suffix edit and preserve untouched bytes | [names](filesystem/names.trame) |
| [Relative paths](filesystem/BETWEEN.md) | Common directory prefixes, parent climbs and exact output sizing | [between](filesystem/between.trame) |
| [File planning](filesystem/FILES.md) | Mode parsing, required grants, transfer ranges and conditional publication decisions, no OS access | [files](filesystem/files.trame) |
| [Floating-point storage](numbers/WIDTHS.md) | Direct binary64 ↔ binary16/32 and bfloat16 ↔ binary32 bit conversions | [widths](numbers/widths.trame) |
| [Square roots](numbers/ROOTS.md) | Integer remainder rounding for binary32 and binary64 | [roots](numbers/roots.trame) |
| [Binary64 arithmetic](numbers/DOUBLE.md) | Round-to-nearest addition, subtraction, multiplication and division with explicit result flags | [double](numbers/double.trame) |
| [HTTP/1.1 responses](protocol/RESPONSE.md) | Request-aware message boundaries, length and chunked budgets, no payload reads | [response](protocol/response.trame) |
| [Chunk bodies](protocol/CHUNKS.md) | Borrowed payloads, complete framing bounds and write-only envelopes, no extensions or trailers | [chunks](protocol/chunks.trame) |
| [Integer conversions](numbers/CONVERT.md) | Signed and unsigned 64-bit integers to binary64 and back, explicit rounding and range checks | [convert](numbers/convert.trame) |
| [Integer probabilities](random/CHANCE.md) | Full-width uniform ranges, Bernoulli and weighted choices, reservoir sampling | [chance](random/chance.trame) |
| [Binary32 arithmetic](numbers/REAL.md) | Round-to-nearest addition, subtraction, multiplication and division with explicit result flags | [real](numbers/real.trame) |
| [Floating-point encodings](numbers/FLOATING.md) | Binary64 fields, ordering and numerical steps, binary16/32 round-to-even conversion | [binary64](numbers/binary64.trame), [half](numbers/half.trame) |
| [Test-only shrinking](testing/README.md) | Reproduce and reduce an integer counterexample with an explicit predicate and probe budget | [predicate](testing/probe.trame), [shrink](testing/shrink.trame) |
| [In-memory peers](protocol/FRAMES.md) | Partial delivery and half-close, explicit deadlines and length-prefixed messages | [peer](io/peer.trame), [frames](protocol/frames.trame) |
| [Records and tagged unions](memory/AGGREGATE.md) | Declared field positions and padded strides, checked tag widths and common payload offsets | [aggregate](memory/aggregate.trame) |
| [In-place slices](algorithms/SPLICE.md) | Size and replace a word range, even from its own original contents, or erase without order | [splice](algorithms/splice.trame) |
| [Reversible patches](algorithms/PATCH.md) | Capture changed words; apply or undo with explicit conflict checks | [patch](algorithms/patch.trame) |
| [Edit scripts](algorithms/EDITS.md) | Deterministic minimum-cost action witnesses, two scratch bits per comparison plus one row | [script](algorithms/edits.trame) |
| [Thresholded edit distance](algorithms/BAND.md) | Exact cost within k edits using a compact band and an exact cell budget | [band](algorithms/band.trame) |
| [Scoped polling](tasks/SCOPE.md) | Explicit wake and cancellation, bounded dispatch, pending, fail-fast and retirement | [scope](tasks/scope.trame) |
| [Work planning](algorithms/WORK.md) | Balanced and cyclic partitions, fixed reduction trees and compatible task masks | [work](algorithms/work.trame) |
| [Layout and navigation](application/README.md) | Weighted integer geometry, group and Tab stops, ordered press/release/cancel/retire decisions | [layout](application/geometry.trame), [navigation](application/navigation.trame) |
| [Diagnostics](diagnostics/README.md) | UTF-8/16 and scalar positions, threshold and redaction, bounded JSON event lines | [coordinates](diagnostics/source.trame), [events](diagnostics/event.trame) |
| [Bounded pair scans](algorithms/PAIRS.md) | Zip, unzip and filter by selector, with resumable item budgets | [pairs](algorithms/pairs.trame) |
| [Combination ranks](algorithms/CHOICES.md) | Jump to or rank a choice, with or without replacement, even for wide counts | [choices](algorithms/choices.trame) |
| [Positional permutations](algorithms/PERMUTE.md) | Direct placement, ranking, lexicographic advance and bit packing | [masks](numbers/mask.trame), [permutations](algorithms/permute.trame) |
| [Scatter and gather](io/VECTORS.md) | Validate, locate and transfer logical byte ranges without hidden storage | [vectors](io/vectors.trame) |
| [Span and scratch planning](memory/ARENA.md) | Split, disjointness and initialization checks, two-ended reservations, checked rewind | [arena](memory/arena.trame) |
| [Feature sets](packages/FEATURES.md) | Find the least required set for one build, denied bits, shortest reasons, conflicts and ready waves | [features](packages/features.trame) |
| [Offline versions](packages/README.md) | SemVer parts and ordering, bounded list selection with explicit prerelease and tie handling | [versions](packages/versions.trame) |
| [Message catalogs](locale/README.md) | Validate revision-zero MO bytes under row and length quotas, then borrow translations by key and form | [binary fields](locale/mo.trame), [lookup](locale/translations.trame) |
| [Decimal grouping](text/GROUPING.md) | Explicit primary, repeated and minimum group sizes, UTF-8 separator, canonical read/write | [grouping](text/grouping.trame) |
| [Exact variance and frequencies](algorithms/MOMENTS.md) | Merge u32 moments, return sample or population variance as a fraction, count modes and histogram bins | [moments](algorithms/moments.trame) |
| [Frequency weights](algorithms/FREQUENCY.md) | Exact weighted mean, source row at a repeated rank and inclusive quantiles without expanding rows | [frequency](algorithms/frequency.trame) |
| [Order statistics](algorithms/STATISTICS.md) | Nth selection, smallest k, exact quantiles, median, mean and checked product/dot | [select](algorithms/select.trame), [fold](algorithms/fold.trame) |
| [Word search](algorithms/OCCURRENCES.md) | Directional scans, repeated values and scratch-free contiguous matches | [occurrences](algorithms/occurrences.trame) |
| [Sequence matching](algorithms/SEQUENCES.md) | Earliest witnesses, stable partition, common subsequences and runs, budgeted edit distance | [subsequence](algorithms/subsequence.trame), [distance](algorithms/distance.trame) |
| [Ordered slices](algorithms/ORDERED.md) | Stable key/payload sort, multiset arithmetic, containment, mismatch, prefix/suffix tests and partition | [merge](algorithms/multiset.trame), [compare](algorithms/compare.trame), [pairs](algorithms/stable.trame) |
| [Ordered collections](collections/README.md) | Sorted set, lower bounds, ordered key/value lookup, packed bitset and set algebra | [set](collections/vector.trame), [map](collections/ordered_map.trame), [bitset](collections/bitset.trame) |
| [Hash maps](hash/README.md) | Bounded lookup, replacement, deletion and reuse, including collisions | [linear probing](hash/hash_map.trame), [separate chaining](hash/chain_map.trame) |
| [Trees](trees/README.md) | Range sums, point changes, ordered search, rotations and deletion | [Fenwick](trees/fenwick.trame), [segment](trees/segment_tree.trame), [treap](trees/treap.trame) |
| [AVL ordered map](avl/README.md) | Deterministic balancing, replacement, deletion, lower bound, rank and select | [AVL tree](avl/avl.trame) |
| [Graphs](graphs/README.md) | Validated compressed sparse rows, shortest unweighted distances, transitive closure and connectivity | [CSR](graphs/csr.trame), [bit matrix](graphs/dense_graph.trame), [union-find](graphs/union_find.trame) |
| [Indexes](indexes/README.md) | Longest-prefix match and exact retrieval, static leftmost range minima | [radix tree](indexes/radix_prefix.trame), [sparse table](indexes/sparse_min.trame) |
| [Weighted graphs](paths/README.md) | Checked shortest distances, predecessors, deterministic topological order and cycle diagnostics | [weighted CSR](paths/weighted_csr.trame) |
| [Robin Hood map](robin_map/README.md) | Open addressing with displacement tracking and backward-shift deletion | [robin_map](robin_map/robin_map.trame) |
| [B+ tree](bplus/README.md) | Fixed pages, ordered updates and inclusive range scans | [bplus](bplus/bplus.trame) |
| [Red-black set](red_black/README.md) | Balanced insertion, deletion and ordered search | [red_black](red_black/red_black.trame) |
| [Indexed min-heap](indexed_heap/README.md) | Configurable arity, reusable item IDs and decrease-key | [indexed_heap](indexed_heap/indexed_heap.trame) |
| [Patricia map](patricia/README.md) | Compressed binary trie with exact lookup and minimum and maximum keys | [patricia](patricia/patricia.trame) |
| [Rollback disjoint sets](rollback_dsu/README.md) | Connectivity with union by size, checkpoints and rollback | [rollback_dsu](rollback_dsu/rollback_dsu.trame) |
| [Directed adjacency lists](adjacency/README.md) | Dynamic edges and deterministic breadth-first traversal | [adjacency](adjacency/adjacency.trame) |
| [Rank and select](rank_select/README.md) | Static bit-vector index with prefix counts and position queries | [rank_select](rank_select/rank_select.trame) |
| [Interval tree](interval_tree/README.md) | Balanced half-open interval updates and overlap queries | [interval_tree](interval_tree/interval_tree.trame) |
| [Monotone queue](monotone_queue/README.md) | Streaming sliding minimum with earliest index on ties | [monotone_queue](monotone_queue/monotone_queue.trame) |
| [Device development model](../progress/provisional/devices/ports-01/work/INTERFACE.md) | GPIO, UART, timer, SPI, I²C, ADC and DMA with explicit device grants | [hardware](../progress/provisional/devices/ports-01/work/library/hardware.trame) |
| [Calibration](devices/README.md) | Gate a supplied estimate and uncertainty on its calibrated interval | [energy](devices/calibration.trame) |

## Use an operation

A call step names a site, its result bindings, the target function and its actual arguments. For example, a caller with a vector storage pointer `p`, capacity `c`, length `n` and element `x` can use this step after binding the vector functions.

```text
[append [[status u16] [length u64] [stored u64]] [call push] [p c n x]]
```

Check the returned status before relying on the result. The vector's `push` returns the new length when successful. A full buffer returns status 2 and preserves both length and storage. The [freight pricing example](../progress/provisional/self-host/compiler-01/work/cases/native/freight.trame) links three checked arithmetic procedures. See [the collection clients](../progress/provisional/self-host/compiler-01/work/cases/library) and [the scanner in the compiler](../progress/provisional/self-host/encoder-01/work/encoder.trame).

Use the [reconstruction campaign](../bootstrap/verify/README.md) for the independent library controls and the [native regression suite](../bootstrap/verify/library.trame). Individual CHECKS.md files preserve the original comparison commands. Their Rust sources and manifests belong to the [historical checkout](https://github.com/Ryd-rb/Trame/blob/38d482a31bf9d7e7791bc1f37767c46226208dfe/stdlib/README.md).

Read each module's contract before use. A valid scalar capacity cannot establish the real buffer length or confer a permission. Existing structures require their documented invariants. Hardware routines currently run against modeled ports. A DMA timeout leaves the device loan outstanding until a matching completion or confirmed cancellation and memory visibility.

## Measurements

[Paired Trame and Rust benchmarks](../benchmarks/collections/README.md) report both sizes, all comparisons and raw samples. The original benchmark used the same optimized host compiler on both sides. Timings are local development evidence. No physical target, safety proof or release approval follows from a benchmark.
