# Which standard-library job does this belong to?

Use the ID to find the [Trame implementation, gap and delivery order](../progress/STDLIB.md#capability-matrix-and-task-list). Below, a name gets **one primary home** so omissions are visible. Search for a spelling here, then look up its job in the capability matrix. For example, `algorithm` is filed under A14, but its work spans lookup (A12), reordering (A13) and sequence algebra (A16) too. A blank home does **not** imply a language lacks the feature. Rust slice sorting belongs to A14 even though the `slice` module is filed once under A05.

For a second level of detail see the [integer](numbers/PORTING.md), [iterator](algorithms/PORTING.md), [slice](algorithms/SLICES.md), [stream](io/PORTING.md), [path](filesystem/PORTING.md) and [text](text/PORTING.md) porting maps. Their detailed comparisons are separate from the six indexes below.

## What was counted

Snapshot of the public indexes on 2026-12-26. These are **661 index entries across six inventories**, not 661 comparable features, implemented APIs or claims of complete parity. The units matter. For example, Python's `list` appears as a built-in, Rust's `slice` appears as both a primitive and a module, and a C++ header can expose many templates. Names shared across inventories count separately.

| Surface | Count | Boundary |
|---|---:|---|
| [Rust std modules](https://doc.rust-lang.org/stable/std/#modules) | 78 | Top-level module rows: 52 ordinary, 12 deprecated, 14 experimental. Include nested APIs under the parent. See also [core](https://doc.rust-lang.org/stable/core/) and [alloc](https://doc.rust-lang.org/stable/alloc/) for deployment boundaries, not extra counts. |
| [Rust primitives](https://doc.rust-lang.org/stable/std/#primitives) | 27 | 25 ordinary index rows and two experimental rows. A method can have different stability from its parent. |
| [Rust macros](https://doc.rust-lang.org/stable/std/#macros) | 46 | 39 ordinary, one deprecated, six experimental. Compiler hooks may need compiler work, not a runtime library. |
| [C++23 N4950](https://timsong-cpp.github.io/cppwp/n4950/headers) and [working draft](https://eel.is/c++draft/headers) | 117 | Union of the two library header tables in each edition. N4950: 86 C++ + 21 C facility headers. Draft: 94 + 21. Intersection: 105. The two directions of change are below. Not vendor availability. |
| [Python 3.15 module index](https://docs.python.org/3.15/py-modindex.html) | 320 | Include indexed submodules separately. Of these, 24 are removed notices, one is marked deprecated, and 295 are other index rows, including platform, test and optional modules. |
| [Python built-ins](https://docs.python.org/3.15/library/functions.html) | 73 | Callable entries from the built-in functions table including constructors. [Methods of built-in types](https://docs.python.org/3.15/builtins/stdtypes.html) inform the roadmap, not a second count. |

Reproduce by name, not page line number: take the three Rust sections through the next heading, union the two C++ header tables by spelling across editions, and take one row per indexed Python module and one name per built-in. Check both directions of set difference and duplicates **within each inventory**, including the segregated rows at the end. Use the surveyed editions; rolling indexes change. This excludes language keywords, compiler-only operations absent from these indexes, third-party packages, individual methods, overloads, and internal or unindexed modules. It is not a count of the full surface of any language.

## Reading the map

* Rust names are `std` modules unless prefixed with **types:** or suffixed by `!`. C++ names omit angle brackets. Python built-ins have `()`.
* In each family, **acceptance probes** describe work to require before broadening that contract. They are not test results. A probe complements branch, error, permission, binding, target and replay checks; it does not replace them.
* Do not copy ambient authority along with convenience. A pure byte parser does not grant filesystem access. Scheduling is not permission to start a thread. Runtime introspection need not imply execution of source. Use [explicit inclusion](SELECTION.md) for each application.

## A · Values, memory and reusable algorithms

| Work item | Rust | C++ | Python |
|---|---|---|---|
| **A01** Select a minimal executable | `prelude`; `cfg!` `cfg_select!` `env!` `option_env!` | `version` | — |
| **A02** Errors and absence | `error` `option` `result` `panic`; **types:** `never`; `compile_error!` `panic!` `todo!` `unimplemented!` `unreachable!` | `expected` `optional` `exception` `stdexcept` `system_error` `cerrno` | `contextlib` `errno` `warnings`; `sentinel()` |
| **A03** Products and variants | `any` `clone` `cmp` `convert` `default` `marker`; **types:** `bool` `tuple` `unit`; `matches!` | `any` `compare` `concepts` `initializer_list` `tuple` `type_traits` `typeindex` `typeinfo` `utility` `variant` | `abc` `annotationlib` `dataclasses` `enum` `types` `typing`; `bool()` `classmethod()` `isinstance()` `issubclass()` `object()` `property()` `staticmethod()` `super()` `tuple()` `type()` |
| **A04** Function composition | `ops`; **types:** `fn` | `functional` | `functools` `operator`; `callable()` |
| **A05** Views and lifetimes | `borrow` `pin` `slice`; **types:** `array` `reference` `slice` | `span` `mdspan` | `array`; `memoryview()` `slice()` |
| **A06** Memory operations | `mem` `ptr`; **types:** `pointer` | `cstring` | — |
| **A07** Ownership and allocation | `alloc` `boxed` `cell` `rc` | `memory` `memory_resource` `new` `scoped_allocator` | `gc` `weakref` |
| **A08** Integer and bit primitives | `num`; **types:** `i8` `i16` `i32` `i64` `i128` `isize` `u8` `u16` `u32` `u64` `u128` `usize` | `bit` `limits` `cstdint` `cinttypes` `climits` | `math.integer`; `abs()` `divmod()` `int()` `pow()` |
| **A09** Floating point and exact numbers | `f32` `f64`; **types:** `f32` `f64` | `complex` `numbers` `ratio` `stdfloat` `cfloat` `cfenv` `cmath` | `cmath` `decimal` `fractions` `math` `numbers`; `complex()` `float()` `round()` |
| **A10** Random sampling | — | `random` | `random` |
| **A11** Traversal | `iter` `range` | `iterator` `ranges` `generator` | `itertools`; `enumerate()` `filter()` `iter()` `map()` `next()` `range()` `zip()` |
| **A12** Lookup | — | — | `bisect` |
| **A13** Reordering | — | — | `reversed()` |
| **A14** Sorting and selection | — | `algorithm` | `sorted()` |
| **A15** Scans and reductions | — | `numeric` | `all()` `any()` `max()` `min()` `sum()` |
| **A16** Sequence algebra | — | — | — |
| **A17** Statistics and arrays | — | `valarray` | `statistics` |

### A · Acceptance probes

* **A01** Reject an extra provider, a one-byte budget overrun or a changed helper. Recheck the approved binary, not just roots.
* **A02** Distinguish a missing value, malformed input, exhausted storage and a fault. Preserve the first cause when cleanup also fails.
* **A03** Specify tag, alignment, payload, equality and ordering. Exercise all variants and refuse unknown tags before reading a payload.
* **A04** Specialize a fold with two pure policies. Verify the empty identity, short-circuit point and exactly which policy was linked.
* **A05** Split and rejoin without copying. Check zero-length ends, odd strides, overlap, stale views after mutation and dropped owners.
* **A06** Move overlapping slices both ways. Test size overflow before pointer formation, real alignment, read-before-init and untouched tails.
* **A07** Use a caller arena with a checkpoint. Force failure halfway, reverse only completed acquisitions, reject stale or duplicate releases.
* **A08** Check every input at small widths and the limits at large widths. Require separate checked, wrapping and saturating names.
* **A09** Record [full carry chains](numbers/LIMBS.md) across empty and aliased slices. Use exact rationals as a reference where possible. Pin rounding, signed zero, NaN and subnormal policy before accepting approximate math.
* **A10** Replay versioned state and draw counts. Check small finite distributions exactly and rejection boundaries, not only histograms. Keep entropy separate.
* **A11** Compose a window, filter and zip. Check zero step, unequal exhaustion and early stop without reading the next element. [Iterator, views and itertools porting index](algorithms/PORTING.md).
* **A12** Require a valid partition or check it explicitly. Return both ends of a duplicate run; an absent key identifies an insertion point.
* **A13** Record original positions. Distinguish permuting indices from permuting distinct values and verify wraparound, ties and empty input.
* **A14** Compare against a simple sorted model. Check stability, permutation, equal-heavy inputs, worst-case work and short scratch refusal.
* **A15** Compare exact sums and products before narrowing. Specify intermediate vs final overflow, empty identities and prefix mutation on failure.
* **A16** Test multiplicities, stable side effects and early mismatch on unequal inputs. Prove declared output and scratch bounds before writing.
* **A17** Compare [integer frequencies](algorithms/FREQUENCY.md) against literal repetition, including zeros, ties and unreduced denominators. Test invalid shape, zero variance and merge of partial aggregates.

## B · Collections and graph workloads

| Work item | Rust | C++ | Python |
|---|---|---|---|
| **B01** Sequences | `array` `collections` `vec`; `vec!` | `array` `deque` `forward_list` `list` `stack` `vector` | `collections` `collections.abc`; `list()` |
| **B02** Maps and sets | `hash` | `flat_map` `flat_set` `map` `set` `unordered_map` `unordered_set` | `dict()` `frozendict()` `frozenset()` `hash()` `set()` |
| **B03** Counting and priority | — | `queue` | `heapq` |
| **B04** Succinct indexes | — | `bitset` | — |
| **B05** Graphs | — | — | `graphlib` |
| **B06** Structured updates | — | — | `copy` |

### B · Acceptance probes

* **B01** Replay pushes, wrapped drains and erases against a plain list. Compare [self-splices](algorithms/SPLICE.md) with an immutable snapshot. Distinguish order-preserving and swap removal; test iterator invalidation.
* **B02** Specify key equality, collision policy, load ceiling, tie order and replacement. Include failed insertions and repeated delete/reuse cycles.
* **B03** Change priority both ways and cancel stale handles. Specify equal-priority tie rules, deterministic top-k and counter underflow.
* **B04** Compare every query against an unpacked model at word and page seams. Mask unused tail bits and refuse stale indexes.
* **B05** Test loops, parallel edges, disconnection, equal paths and overflow. Independently validate a returned path, cut, order or cycle witness.
* **B06** Invert a batch and compare the logical state. Reject a changed base before the first write; test conflicting edits and nested rollback.

## C · Bytes, text, data and local computation

| Work item | Rust | C++ | Python |
|---|---|---|---|
| **C01** Bytes and codecs | `ascii` | `cctype` | `base64` `binascii` `codecs` `encodings` `encodings.idna` `encodings.mbcs` `encodings.utf_8_sig` `quopri` `struct`; `bytearray()` `bytes()` |
| **C02** Unicode and strings | `char` `str` `string`; **types:** `char` `str` | `string` `string_view` `cuchar` `cwchar` `cwctype` | `string` `stringprep` `textwrap` `unicodedata`; `chr()` `ord()` `str()` |
| **C03** Parse and format | `fmt`; `concat!` `format!` `format_args!` `stringify!` | `charconv` `format` `iomanip` `print` | `pprint` `reprlib` `string.templatelib`; `ascii()` `bin()` `format()` `hex()` `oct()` `repr()` |
| **C04** Search and matching | — | `regex` | `difflib` `fnmatch` `re` |
| **C05** Structured records | — | — | `configparser` `csv` `json` `json.tool` `plistlib` `tomllib` |
| **C06** Markup and messages | — | — | `email` `email.charset` `email.contentmanager` `email.encoders` `email.errors` `email.generator` `email.header` `email.headerregistry` `email.iterators` `email.message` `email.mime` `email.mime.application` `email.mime.audio` `email.mime.base` `email.mime.image` `email.mime.message` `email.mime.multipart` `email.mime.nonmultipart` `email.mime.text` `email.parser` `email.policy` `email.utils` `html` `html.entities` `html.parser` `xml` `xml.dom` `xml.dom.minidom` `xml.dom.pulldom` `xml.etree.ElementInclude` `xml.etree.ElementTree` `xml.parsers.expat` `xml.parsers.expat.errors` `xml.parsers.expat.model` `xml.sax` `xml.sax.handler` `xml.sax.saxutils` `xml.sax.xmlreader` `mimetypes` `mailbox` |
| **C07** Compression and archives | — | — | `bz2` `compression` `compression.zstd` `gzip` `lzma` `tarfile` `zipfile` `zlib` |
| **C08** Persistence | — | — | `copyreg` `dbm` `dbm.dumb` `dbm.gnu` `dbm.ndbm` `dbm.sqlite3` `marshal` `pickle` `pickletools` `shelve` `sqlite3` |
| **C09** Paths | `path` | `filesystem` | `os.path` `pathlib` `pathlib.types` |
| **C10** Time and units | `time` | `chrono` `ctime` | `calendar` `datetime` `time` `zoneinfo` |
| **C11** Identifiers and addresses | — | — | `ipaddress` `urllib.parse` `uuid` |
| **C12** Locale and media | — | `locale` `clocale` | `colorsys` `gettext` `locale` `wave` |

### C · Acceptance probes

* **C01** Use exact reference vectors, all truncations and noncanonical tails. Short buffers return a size without writing; chunk boundaries must not alter results.
* **C02** Keep bytes, scalars and grapheme clusters distinct. Reject isolated surrogates and overlong forms. Pin optional table versions and normalization tests.
* **C03** Check exact-fit, width and truncation policies, signed minima and trailing input. A sizing pass must never invoke an IO provider. Check [fields](text/PRESENT.md) and reject a malformed [message](text/MESSAGE.md) before any output.
* **C04** Use a literal oracle on every short split and repeated prefix. Specify empty and overlapping matches and [ties between patterns](bytes/MULTIMATCH.md). Bind a work budget for a pattern language.
* **C05** Split input at every byte of a quoted field or escape. Specify duplicate handling after decoding, nesting and numeric limits, and error offsets.
* **C06** Separate text and attribute escaping. Refuse external resolution by default; bound nesting and expansion. Keep transports out of message parsing.
* **C07** Limit expanded bytes, depth and entry count. Test corrupt trailers and interrupted output. Inspect member names before granting any extraction.
* **C08** Verify row types, rollback, migrations and interruption at commit. Treat opaque serialized values as data; never execute constructors from a record.
* **C09** Keep path syntax selectable. Test drives, rooted components, [suffix edits](filesystem/NAMES.md), trailing separators and parent segments. Lexical normalization cannot authorize file access.
* **C10** Exercise leap centuries, ISO week rollover, [last versus fifth weekday](time/RECURRENCE.md), negative seconds and precision carry. Time zone data requires a pinned edition and a fold/gap rule.
* **C11** Round-trip strict address and identifier forms including zeros and boundary lengths. Reject malformed escapes. Keep generation and network access separate.
* **C12** Require an [explicit catalog](locale/README.md) or format profile. Test missing keys, absent forms, fallback order, numeric limits and deterministic transforms without a device.

## D · Explicit services, tooling and execution

| Work item | Rust | C++ | Python |
|---|---|---|---|
| **D01** Streams | `io`; `write!` `writeln!` | `fstream` `ios` `iosfwd` `iostream` `istream` `ostream` `spanstream` `sstream` `streambuf` `syncstream` `cstdio` | `fileinput` `io` `mmap` |
| **D02** Files and directories | `fs` | — | `fcntl` `filecmp` `glob` `shutil` `stat` `tempfile`; `open()` |
| **D03** Processes and terminal | `env` `process`; `eprint!` `eprintln!` `print!` `println!` | `csignal` `cstdlib` | `__main__` `argparse` `atexit` `cmd` `curses` `curses.ascii` `curses.panel` `curses.textpad` `getopt` `getpass` `os` `optparse` `pty` `readline` `resource` `rlcompleter` `shlex` `signal` `subprocess` `termios` `tty`; `input()` `print()` |
| **D04** Diagnostics | `backtrace`; `column!` `dbg!` `file!` `line!` `module_path!` | `source_location` `stacktrace` | `faulthandler` `linecache` `logging` `logging.config` `logging.handlers` `syslog` `traceback` |
| **D05** Synchronization | `sync` `thread`; `thread_local!` | `atomic` `barrier` `condition_variable` `latch` `mutex` `semaphore` `shared_mutex` `stop_token` `thread` | `_thread` `queue` `threading` |
| **D06** Async and parallel | `future` `task` | `coroutine` `execution` `future` | `multiprocessing` `multiprocessing.connection` `multiprocessing.dummy` `multiprocessing.managers` `multiprocessing.pool` `multiprocessing.shared_memory` `multiprocessing.sharedctypes` `asyncio` `concurrent.futures` `concurrent.interpreters` `contextvars` `sched`; `aiter()` `anext()` |
| **D07** Network and IPC | `net` | — | `select` `selectors` `socket` `socketserver` |
| **D08** Internet protocols | — | — | `http` `http.client` `http.cookiejar` `http.cookies` `http.server` `wsgiref` `wsgiref.handlers` `wsgiref.headers` `wsgiref.simple_server` `wsgiref.types` `wsgiref.util` `wsgiref.validate` `xmlrpc` `xmlrpc.client` `xmlrpc.server` `ftplib` `imaplib` `poplib` `smtplib` `urllib` `urllib.error` `urllib.request` `urllib.response` `urllib.robotparser` |
| **D09** Trust services | — | — | `hashlib` `hmac` `netrc` `secrets` `ssl` |
| **D10** Interop | `ffi` `os` | `cstddef` `csetjmp` `cstdarg` | `ctypes` `ctypes.wintypes` `grp` `msvcrt` `platform` `posix` `pwd` `winreg` |
| **D11** Hardware and accelerators | `arch` `hint`; `is_x86_feature_detected!` | — | — |
| **D12** Applications | — | — | `tkinter` `tkinter.colorchooser` `tkinter.commondialog` `tkinter.dialog` `tkinter.dnd` `tkinter.filedialog` `tkinter.font` `tkinter.messagebox` `tkinter.scrolledtext` `tkinter.simpledialog` `tkinter.ttk` `_tkinter` `turtle` `turtledemo` `webbrowser` `winsound` |
| **D13** Test and profile | `assert!` `assert_eq!` `assert_matches!` `assert_ne!` `debug_assert!` `debug_assert_eq!` `debug_assert_matches!` `debug_assert_ne!` | `cassert` | `profiling` `profiling.sampling` `profiling.tracing` `test` `test.regrtest` `test.support` `test.support.bytecode_helper` `test.support.import_helper` `test.support.os_helper` `test.support.script_helper` `test.support.socket_helper` `test.support.threading_helper` `test.support.warnings_helper` `unittest` `unittest.mock` `bdb` `doctest` `pdb` `pstats` `sys.monitoring` `timeit` `trace` `tracemalloc`; `breakpoint()` |
| **D14** Program services | `primitive` | — | `idlelib` `__future__` `ast` `builtins` `code` `codeop` `compileall` `dis` `inspect` `keyword` `modulefinder` `py_compile` `pyclbr` `pydoc` `runpy` `symtable` `sys` `tabnanny` `token` `tokenize`; `compile()` `delattr()` `dir()` `eval()` `exec()` `getattr()` `globals()` `hasattr()` `help()` `id()` `len()` `locals()` `setattr()` `vars()` |
| **D15** Packages and resources | `include!` `include_bytes!` `include_str!` | — | `importlib` `importlib.abc` `importlib.machinery` `importlib.metadata` `importlib.resources` `importlib.resources.abc` `importlib.util` `ensurepip` `pkgutil` `site` `sitecustomize` `sysconfig` `usercustomize` `venv` `zipapp` `zipimport`; `__import__()` |

### D · Acceptance probes

* **D01** Model short progress, pending, EOF, interruption and flush failure. Consume exactly the bytes reported and resume without duplication. Split a [line ending across chunks](io/FRAGMENTS.md) and stop between [write and flush](io/FLUSH.md).
* **D02** Require a supplied directory handle and rights. Test denial, aliases, concurrent rename, no-clobber publication and cleanup of owned handles.
* **D03** Pass explicit arguments and environment. Test invalid encodings, cancellation, blocked pipes, exit status, restoration and no console at startup.
* **D04** Stream structured events through an opt-in sink with byte limits. Test secret redaction, recursive reporting and a full or failed sink.
* **D05** Specify synchronization and publication before exposing atomics. Explore bounded schedules; test wakeups, closure, reclamation and cancellation races.
* **D06** Bound tasks, queueing and retained state. Run ready, blocked, cancelled and failed tasks to retirement. Preserve deterministic evaluation where promised.
* **D07** Use granted endpoints or an in-memory peer pair. Exercise deadlines, partial frames, half-close, backpressure and operation after close.
* **D08** Feed protocol parsers fragmented, oversized and contradictory messages. Keep transport, credentials, cookies and redirect policy out of pure decoders.
* **D09** Use vetted providers behind narrow grants; verify conformance and failure propagation. No home-grown cryptography or deterministic fallback for entropy.
* **D10** Check layout, calling convention, lifetime, ownership and errors per ABI. Refuse mismatched versions and callback after teardown.
* **D11** Require a pinned feature profile, verified portable fallback and explicit transfers. Test denied features and incomplete device loans without hardware claims.
* **D12** Check [event order, focus, geometry and retirement](application/README.md) without image assertions. Distinguish Tab stops from movement within a group. Keep visual review manual and platform-specific.
* **D13** Reproduce a failing input from a saved seed, minimize it, then replay the fixed program. Test and profiler support stay out of deployment by default.
* **D14** Expose only approved descriptors. Check malformed source, versions and stale metadata; do not turn inspection into evaluation or ambient imports.
* **D15** Resolve [mandatory feature edges](packages/FEATURES.md) on a locked graph offline. Reject a missing digest, ambiguous provider, undeclared feature, unavailable notice or mismatched generated table.

## Separate tracks

Do not count preview facilities as stable or withdrawn names as mandatory ports. When an older job is still useful, choose an explicit compatible adapter or a maintained replacement. These rows complete the inventories above.

* **Rust deprecated:** integer modules `i8` `i16` `i32` `i64` `i128` `isize` `u8` `u16` `u32` `u64` `u128` `usize` and `try!`. Keep the numeric operations on the A08 track, not duplicate legacy namespaces.
* **Rust experimental:** modules `async_iter` `autodiff` `byte_str` `f16` `f128` `field` `from` `intrinsics` `offload` `pat` `random` `simd` `unsafe_binder` `view`; types `f16` `f128`; macros `concat_bytes!` `const_format_args!` `gca!` `hash_map!` `log_syntax!` `trace_macros!`. Track the capability separately from unstable syntax. In particular, keep deterministic sampling (A10), SIMD and device offload (D11) distinct.
* **C++23 table only:** `codecvt` `strstream`. Prefer explicit text conversions (C02) and bounded streams (D01).
* **Newer draft table only:** `meta` `hazard_pointer` `hive` `inplace_vector` `text_encoding` `rcu` `contracts` `debugging` `linalg` `simd`. Track metaprogramming (D14), reclamation (D05), bounded sequences (B01), encodings (C02), diagnostics and checks (D04/D13), arrays (A17) and vector execution (D11).
* **C compatibility:** the C facility rows above use C++ spellings. Do not double-count the corresponding .h names. Track [other compatibility headers](https://en.cppreference.com/w/cpp/header.html), including stdatomic.h (D05), stdbit.h and stdckdint.h (A08), outside the two-table union.
* **Python deprecated index row:** `profile` (D13).
* **Python removed notices:** `aifc` `asynchat` `asyncore` `audioop` `cgi` `cgitb` `chunk` `crypt` `distutils` `imghdr` `imp` `mailcap` `msilib` `nis` `nntplib` `ossaudiodev` `pipes` `smtpd` `sndhdr` `spwd` `sunau` `telnetlib` `uu` `xdrlib`. These are historical references only, not a feature or dependency request.
