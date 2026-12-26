# Standard library: coverage and work queue

Goal: let an agent assemble **one small, auditable program** or a rich application from the same library. Compare jobs, not symbol counts. A capability requires a callable public contract, a supported target, resource bounds, negative cases and replay. A similar compiler helper, test model or third-party package does not count.

## Baseline and comparison method

Audit of [c3779df](https://github.com/Ryd-rb/Trame/tree/c3779df/stdlib) before these additions: 33 tracked `.trame` modules, 337,652 source bytes, 453 `fn` declarations **including private helpers**, two procedure imports (both `byte_at`). Reproduce with `git ls-tree -rl c3779df -- stdlib` and `git grep -ho '\[fn [a-zA-Z0-9_]*' c3779df -- 'stdlib/*.trame'`. The [original independent inventory](../bootstrap/recovery/trame/library_inputs.trame) is not a wildcard; additions need their own cases. The [kit](../bootstrap/verify/installation.trame) also supplies a separate device module. Kit contents ≠ executable contents.

* **Rust:** [stable std](https://doc.rust-lang.org/stable/std/) (1.101 at survey), [core](https://doc.rust-lang.org/stable/core/), [alloc](https://doc.rust-lang.org/stable/alloc/), primitive methods, [collections](https://doc.rust-lang.org/std/collections/) and [slices](https://doc.rust-lang.org/std/primitive.slice.html). Separate language/tooling from libraries; experimental APIs and crates are not stable std.
* **C++:** [C++23 baseline, N4950](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2023/n4951.html), [header index by edition](https://en.cppreference.com/w/cpp/header.html), [working draft clause map](https://eel.is/c++draft/library). **26** denotes newer design targets, not a claim about a particular vendor. Include inherited C facilities where they solve a job.
* **Python:** [3.15 library](https://docs.python.org/3.15/library/), [built-ins](https://docs.python.org/3.15/library/functions.html), [module index](https://docs.python.org/3.15/py-modindex.html), [version changes](https://docs.python.org/3.15/whatsnew/3.15.html). Include optional/platform modules as conditional adapters, not guaranteed imports on every build.
* **Trame:** inspect [sources](README.md), [target contracts](../progress/provisional/self-host/compiler-01/work/TARGET.md), [host-only facilities](../bootstrap/host/PROFILE.md), [checker scope](../bootstrap/recovery/README.md) and [prior Rust gap analysis](../progress/RUST-PARITY.md). This is a family-level audit, not an exhaustive list of overloads, a binding to another language's ABI, or a release verdict.

## Architecture

1. **Pure**: integer/scalar functions, then borrowed buffers. No ambient imports, allocation, OS, tables, locale, initialization hooks or threads. Fixed-width concrete APIs first. Caller supplies capacity, live prefix, scratch and rights. Validate shape before access; state aliasing, alignment, invalidation, ordering, tie policy, overflow and any partial writes. No hidden resize. Keep existing result conventions.
2. **Resources**: explicit arenas, tables, streaming state and typed handles. Separate sizing, initialization, operation and retirement. A calculator can be linked without its table generator; a decoder without its encoder; a parser without a filesystem. Return required size or precise failure position. No automatic allocator or runtime fallback.
3. **Effects**: separate host providers, direction and rights per interface. A clock value is not a clock grant. Parsing an address is not socket authority. A file path is not a root handle. Model failure, interruptions, cancellation, progress and ownership before claiming a live backend. Keep private `!s2` tools out of `!s1` application code.
4. **Build only**: specialized instances, generated tables, contracts, mocks, oracles, proofs, reporting and measurements stay outside runtime inputs. No registration constructors, global package feature union, implicit DLL selection or download. No proof erasure by sampling. Every generated input is a new subject.
5. **Selection**: nothing by default. Choose whole modules in an ordered `trame.sources/1` descriptor or [project named functions](SELECTION.md). Review the exact transitive declarations, external contracts and both source identities. Include each provider explicitly before its caller. Reject a changed plan; never substitute a broader implementation silently. Include all branches of each retained function. This is source composition, not a compiler licence to discard existing code. Compiler support, target glue, physical imports and packed data require independent final-product accounting.

Rust separates allocation from its core, but [Cargo features can unify](https://doc.rust-lang.org/cargo/reference/features.html#feature-unification). C++ [freestanding](https://eel.is/c++draft/compliance) constrains availability, not final bytes. Python's optional imports are useful ergonomics, not a static closure. Prefer explicit, reviewable source lists over promising zero cost from import syntax.

## Capability matrix and task list

**Trame column** includes the initial work below; the audit count above stays pinned to its original revision. **Partial** means the named subset only. **Host/model** identifies reusable ideas, not a public API. **Gap** means no general equivalent identified in the audited public library. A dash in a comparator means no close standard counterpart relied on here, not impossibility. Each ID is a work item; execution order and delivered subsets follow the tables.

### Values, memory and reusable algorithms

| ID / job | Rust | C++ | Python | Trame subset → work |
|---|---|---|---|---|
| A01 Select a minimal executable | core/alloc/std, cfg | freestanding, headers, modules | imports, optional extensions | Partial: [named closure, pinned plan, dependency reasons, operation/import and source budgets](SELECTION.md) → cross-module and physical product budgets |
| A02 Errors and absence | Option, Result, Error, panic | optional, expected, exception, error_code | exceptions, traceback, sentinel | Partial: status tuples/faults → typed result families, causes, position and cleanup; never conflate refusal with trap |
| A03 Products and variants | tuples, enum, traits, Any | tuple, pair, variant, any, type traits, concepts | dataclasses, enum, typing, namedtuple | Gap in reusable generic layer → closed sum/product layouts, reflection descriptors, ordered comparisons |
| A04 Function composition | Fn traits, closures | invoke, bind, function, move_only_function | functools, operator, contextlib | Gap → direct-call policies, folds, partial application, bounded cache with explicit keys |
| A05 Views and lifetimes | slices, borrow, Cow, Pin | span, string_view, mdspan, reference_wrapper | memoryview, array, slice | Partial: ptr/length, grants → checked subviews, stride/layout, disjoint splits, lifetime and overlap witnesses |
| A06 Memory operations | ptr, mem, MaybeUninit | uninitialized algorithms, align, endian, bit_cast | bytearray, buffer protocol | Partial: [byte fill, disjoint copy, overlapping move, compare](memory/README.md) → typed strides, initialization ranges, checked size/alignment |
| A07 Ownership and allocation | Box, Rc, Arc, Weak, Cell | RAII, smart pointers, allocators, pmr | gc, weakref, context managers | Model: regions, explicit rights → caller arenas, fixed pools, reversible reservations, owned/shared tiers, teardown |
| A08 Integer and bit primitives | checked/wrapping/saturating, bytes | bit, numeric_limits, gcd, midpoint, ratio | int, math, operator | Partial: [numbers](numbers/README.md) → floor/Euclidean pairs, combinations, carry/borrow, endian conversion, widths |
| A09 Floating point and exact numbers | f32/f64 methods | cmath, complex, cfenv, numbers | arbitrary int, Decimal, Fraction, complex, math, cmath | Gap → exact ratios/fixed point first; separately specify rounding, NaNs, exceptions, subnormals, transcendental accuracy |
| A10 Random sampling | explicit external engine choice for distributions | engines, distributions, shuffle, sample | random, statistics | Gap → versioned reproducible state, split streams, unbiased ranges and shuffles; keep OS entropy separate |
| A11 Traversal | Iterator, DoubleEndedIterator, windows | iterators, [ranges](https://eel.is/c++draft/ranges), generator | [itertools](https://docs.python.org/3.15/library/itertools.html), generators | Partial: [chunks, stepped windows and zip bounds](algorithms/README.md#ranges-and-reductions) → bounded cursors, chain, enumerate, zip longest, group, map/filter, take/drop |
| A12 Lookup | partition_point, binary_search | [lower/upper/equal_range](https://eel.is/c++draft/alg.sorting) | [bisect](https://docs.python.org/3.15/library/bisect.html) | Partial: [duplicate range and sorted prefix](algorithms/README.md) → reverse/key variants |
| A13 Reordering | reverse, rotate, dedup | [rotate](https://eel.is/c++draft/alg.rotate), [unique](https://eel.is/c++draft/alg.unique), [permutation](https://eel.is/c++draft/alg.permutation.generators) | reversed, groupby, permutations | Partial: [in-place reversal/rotation, run dedup, next distinct ordering](algorithms/README.md) → positional permutations, filtered compact and shuffle |
| A14 Sorting and selection | stable/unstable sort, nth | sort, stable_sort, partial_sort, nth_element | sorted, list.sort, heapq | Partial: [bounded worst-case in-place sort](algorithms/README.md) → stable scratch sort, top-k, partial order, key/index sort |
| A15 Scans and reductions | fold, scan, sum, product | [numeric operations](https://eel.is/c++draft/numeric.ops), iota | sum, prod, accumulate, reduce | Partial: indexed sums, [checked sum, extrema, prefix/inverse and iota](algorithms/README.md#ranges-and-reductions) → dot, checked products, deterministic parallel reductions |
| A16 Sequence algebra | split, starts_with, find | partition, merge, includes, set operations | membership, difflib, heapq.merge | Partial: bitset algebra → sorted multiset merge/intersection/difference, subsequences, partition and mismatch |
| A17 Statistics and arrays | iterators, slices | valarray, mdspan, SIMD/linalg (26) | [statistics](https://docs.python.org/3.15/library/statistics.html), array | Gap → histograms, exact median/quantiles, moments, strided matrices; explicit arithmetic policy, no silent reassociation |

### Collections and graph workloads

| ID / job | Rust | C++ | Python | Trame subset → work |
|---|---|---|---|---|
| B01 Sequences | Vec, VecDeque, LinkedList | array, vector, deque, list, forward_list, inplace_vector (26) | list, tuple, deque, array | Partial: [bounded](collections/README.md) → spans, drain/splice, ordered erase vs swap-remove, growable adapter, stable handles |
| B02 Maps and sets | BTreeMap/Set, HashMap/Set, Entry | map/set, multi, unordered, flat, node handles | dict, set, frozenset, frozendict, defaultdict, OrderedDict | Partial: many trees/maps → consistent iteration/ranges, entry, split/join, immutable and multikey, load policy |
| B03 Counting and priority | BinaryHeap | stack, queue, priority_queue | Counter, ChainMap, heapq | Partial: heap, indexed heap, monotone queue → heapify/meld, top-k, counted bags, layered lookup |
| B04 Succinct indexes | slices, collections | bitset, vector<bool> | int bit operations, bisect | Partial: rank/select, bitset, radix, sparse minima, interval tree → range iteration, packed serialization, checked rebuild |
| B05 Graphs | — | — | graphlib.TopologicalSorter | Partial: [CSR, connectivity](graphs/README.md), [paths](paths/README.md), rollback → SCC, spanning forest, DAG scheduling, deterministic witnesses |
| B06 Structured updates | iterators, ownership moves | extract/merge, stable nodes | copy, collections, shelve | Partial: rollback DSU → bounded change sets, apply/invert, versioned snapshots, conflict checks |

### Bytes, text, data and local computation

| ID / job | Rust | C++ | Python | Trame subset → work |
|---|---|---|---|---|
| C01 Bytes and codecs | ascii, byte slices, from_*_bytes | byte, bit, spanstream | bytes, struct, binascii, codecs | Partial: [scanner](bytes/README.md), [search](memory/README.md), [endian fields and canonical varints](binary/README.md) → ASCII classes/case, hex/base-N |
| C02 Unicode and strings | str, char, String, OsStr, CStr | string, string_view, char_traits, text_encoding (26) | str, unicodedata, string, textwrap | Partial: [strict UTF-8 scalar I/O and valid prefix](text/README.md) → UTF-16, borrowed splits, optional normalization/grapheme tables |
| C03 Parse and format | FromStr, [fmt](https://doc.rust-lang.org/std/fmt/) | charconv, format, print | int, format, repr, pprint | Partial: decimal16, [checked u64 bases 2–36](text/README.md) → signed limits, widths, no-write sizing, schema-guided messages |
| C04 Search and matching | str patterns | regex, searchers | re, fnmatch, glob, difflib | Gap → literal search, bounded automata, explicit Unicode and work limits; glob traversal separate |
| C05 Structured records | — | — | json, csv, tomllib, configparser, plistlib | Host: compact/JSON → public bounded tokenizer, CSV, JSON, config, schemas, strict duplicate and nesting rules |
| C06 Markup and messages | — | — | html, xml, email, MIME, codecs | Gap → escaping, entity limits, incremental event readers, multipart, no implicit fetch |
| C07 Compression and archives | — | — | zlib, gzip, bz2, lzma, zstd, zipfile, tarfile | Gap → streaming codecs and container indexes with quotas, disallow implicit extraction and path escape |
| C08 Persistence | file traits | streams, filesystem | sqlite3, dbm, shelve, pickle | Host: SQLite use → typed rows, transactions, tagged safe data, explicit migrations; no executable object decoding by default |
| C09 Paths | Path, OsString | filesystem::path | pathlib, os.path, ntpath, posixpath | Host: path helpers → pure component cursors, drives/roots, joins and relative checks; no claims about symlinks from text |
| C10 Time and units | Duration, Instant, SystemTime | [chrono](https://eel.is/c++draft/time), calendars, zones | datetime, time, calendar, zoneinfo | Model: ticks, timer → checked duration, civil days, ISO week/offset, separate pinned timezone data and live clocks |
| C11 Identifiers and addresses | net address types | — | uuid, ipaddress, urllib.parse | Gap → IP/network parse and format, URI components, percent coding, UUID layout vs generation |
| C12 Locale and media | Unicode scalar operations | locale, facets | gettext, locale, wave, colorsys | Gap → optional data packs, message catalogs and pure color/unit transforms; keep UI and effects separate |

### Explicit services, tooling and execution

| ID / job | Rust | C++ | Python | Trame subset → work |
|---|---|---|---|---|
| D01 Streams | Read, Write, Seek, BufRead | streambuf, fstream, spanstream, syncstream | io, fileinput, mmap | Host: WinFiles → memory cursor first, then short IO, flush, seek, scatter/gather, bounded pipes, mapped lifetimes |
| D02 Files and directories | fs, metadata, File | filesystem, C file layer | os, pathlib, tempfile, shutil, filecmp, stat | Host: tools → root-relative handles, directory iterators, link policy, atomic replace, cleanup |
| D03 Processes and terminal | env, process, Stdio, IsTerminal | system, getenv, signals, cstdio | subprocess, argparse, shlex, getpass, curses, platform | Host: launcher → pure argv/options first, explicit streams, environment, jobs, signals, limits and terminal services |
| D04 Diagnostics | Error, backtrace, dbg | source_location, stacktrace, contracts (26) | logging, warnings, traceback, contextvars | Partial: sites and fault records → typed diagnostic sinks, redaction, structured fields, tracing off by default |
| D05 Synchronization | Mutex, RwLock, Condvar, OnceLock, atomics | [thread](https://eel.is/c++draft/thread), atomic, latch, barrier, semaphore | threading, queue | Model: cells/shares → checked synchronization, lock order, wake/lifetime rules, scoped jobs, atomics profile |
| D06 Async and parallel | Future, Waker, scoped threads, mpsc | future, stop_token, coroutines, execution (26) | asyncio, concurrent.futures, multiprocessing, sched | Model: tasks/channels → bounded executor, backpressure, cancellation, deterministic scheduler and reductions |
| D07 Network and IPC | TCP/UDP, OS extensions | — for portable sockets | socket, selectors, ssl, IPC, socketserver | Gap → explicit endpoint/transport grants, partial transfers, deadlines, isolated DNS, platform TLS provider |
| D08 Internet protocols | — | — | http, urllib, email, FTP, IMAP, SMTP, XML-RPC, webbrowser | Gap → incremental message framing before transports, quotas and cancellation; no implicit launch |
| D09 Trust services | hash traits, RandomState | hash, random_device | hashlib, hmac, secrets, ssl | Host: pinned digest/signature tools → typed bindings to established providers, explicit entropy/keys, known-answer and denial controls |
| D10 Interop | ffi, repr, OS extensions | C compatibility, ABI facilities | ctypes, platform modules | Host: narrow adapters → versioned layouts, ownership and unwind boundaries, per-target provider inventory |
| D11 Hardware and accelerators | arch, SIMD intrinsics | bit, SIMD (26), execution policies | platform-specific modules | Model: [devices](../progress/provisional/devices/ports-01/work/INTERFACE.md), [GPU](../bootstrap/gpu/COMPUTE.md) → capability discovery, verified fallback, explicit queues/loans and completion |
| D12 Applications | — for GUI | — for GUI | tkinter, turtle | Partial: separate Web/surface profiles → event, layout, accessibility, lifecycle and resource contracts; manual visuals only |
| D13 Test and profile | test harness, assertions, time | assertions, chrono, diagnostics | unittest, doctest, mock, pdb, profiling, timeit | Host: campaign and recovery → public deterministic test DSL, shrink/replay, allocation and cost budgets; build-only |
| D14 Program services | modules, macros, type metadata | constexpr, traits, reflection (26) | ast, tokenize, inspect, dis, importlib, sys, code, types | Host: source maps, compiler → read-only typed introspection, parsing and explicit plugin contracts; no ambient eval |
| D15 Packages and resources | Cargo outside std | build tools outside library | venv, ensurepip, zipapp, importlib.resources | Partial: ordered pins → offline version resolution, lock and license manifest, reproducible table packs, no installer in applications |

## Implementation order and gates

1. **Selection + array primitives** (A01, A12–14). Ship independently selectable operations, keep the full-source clients. An empty program selects no library. A checked freight client must not pull the rest of scalar arithmetic. Exercise duplicates, all-equal, sorted, reverse, extrema, malformed shape, missing grants, short storage and changed plans. Check linked definitions and whole artifacts, not just exit codes.
2. **Low-dependency building blocks** (A05–06, A08, A11, A15–16, C01–03). One isolated module per cohesive operation group. Reconcile text and binary round trips including all truncations, exact lengths, overflows and no-write failures. Prove progress and offset bounds for every cursor. Keep text tables opt-in.
3. **Practical compositions** (B01–06, C04–05, C09–11, D01/03 pure parts). A file indexer should process caller-provided chunks with stable tie rules before adding a single file or terminal grant. Add differential workloads against simple independent models. For data structures require [paired comparisons](../progress/0005-library-measurement.md).
4. **Language and resource gates** (A02–04, A07, A09–10, A17, D04/10/13–15). Specify concrete instantiation, lifecycle, diagnostics and failure policy before generalizing. Reuse an existing helper only after separating its authority and validating a public contract. Test distinct consumer projects, body changes, stale pins and dependency conflicts.
5. **Providers and heavier formats** (C06–08, C12, D01–12). Work from a pure state machine to modeled services to granted target providers. Include cancellation, retries, fault injection, resource retirement, stale tables and denied capabilities. No import may switch on a facility for an unrelated consumer.

**Borrow selectively:** [Go binary](https://pkg.go.dev/encoding/binary) and [io](https://pkg.go.dev/io) for composable byte-order and bounded stream adapters; [Zig allocator choices](https://ziglang.org/documentation/master/#Choosing-an-Allocator) for explicit storage; [.NET spans](https://learn.microsoft.com/en-us/dotnet/standard/memory-and-spans/) for non-owning slices; [Java time](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/time/package-summary.html) for separating instants, durations and civil dates; [WASI](https://wasi.dev/) for explicit grants. Go further with invalidation witnesses for views, per-operation scratch bounds, deterministic replay of partial IO, per-function code-size attribution and machine-checkable **negative** dependency lists.

**At every checkpoint:** freeze a coherent change with its tests and caller. Run affected independent checks in parallel within resource limits, then integrate and replay the exact result. Compare code bytes, logical work and scratch separately. Measure physical time only under isolated matched workloads. Record failures and costs, improve the slowest evidenced step, and reuse only identical input/tool closures. No item is complete merely because the same name exists.
