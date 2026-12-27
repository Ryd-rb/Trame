# Porting a stream operation

Decide who owns the bytes, whether a short transfer is legal, and which actions consume a retry budget. Then [choose only the providers you need](../PROVIDERS.md). A memory cursor, a call to a provider and a live system stream have different contracts.

## Three traps

* **No bytes yet is not EOF.** With a nonempty destination, a nonblocking Python raw read can report `None`. C++ `readsome` can extract zero immediately for lack of available data. A Trame progress loop distinguishes a boundary (event 1), would-block (3), interruption (2) and unexplained zero progress (0 with no transfer). Do not spin on the last case.
* **A delimiter can straddle two reads.** With chunks `x\r` and `\ny`, preserve the pending CR when reading lines. A raw delimiter scan for LF instead makes CR part of the payload.
* **Writing and flushing can fail separately.** If the provider accepted all seven bytes before the budget expired, retry the flush with a zero-length write, not the seven bytes. This is safe only when the status allows resumption.

## Find a starting point

| Job | Rust methods | C++ members | Python members | Go types and functions | Trame decision |
|---|---|---|---|---|---|
| Read into known space | `read` `read_buf` | `read` `gcount` | `read` `readinto` | `Reader` | Choose [direct memory](README.md) or one [provider](PROGRESS.md). Keep a count **and** an event; initialized bytes are not the same as capacity. |
| One attempt | — | `readsome` | `read1` `readinto1` | — | Use budget one. A provider call is not a promise of one system call. Distinguish readiness from EOF. |
| Require a minimum | `read_exact` `read_buf_exact` `read_array` | — | — | `ReadAtLeast` `ReadFull` | Use an exact memory read only for already available bytes. A [progress loop](PROGRESS.md) can return a prefix. A minimum below capacity needs a separate stop condition. |
| Write a prefix or the whole field | `write` `write_all` | `write` | `write` | `Writer` | Use the count to advance both pointers or positions, even on a short return. A failed transfer need not roll back. |
| Multiple buffers | `read_vectored` `is_read_vectored` `write_vectored` `write_all_vectored` `is_write_vectored` | — | — | — | [Gather and scatter](VECTORS.md) against flat memory. No kernel-vector capability query or implicit fallback. |
| Drain output | `flush` | `flush` | `flush` | — | [Explicit flush](FLUSH.md) or write plus flush. No silent retries after cancellation; no persistence claim. |
| Position and length | `seek` `seek_relative` `rewind` `stream_position` `stream_len` | `tellg` `seekg` `tellp` `seekp` | `seek` `seekable` `tell` | `Seeker` | Use [byte seeks](README.md) and retain length separately. A text stream position need not be a byte offset. Keep read and write positions separate when necessary. |
| Resize | — | — | `truncate` | — | Use cursor_resize on caller-owned memory. No file effect. |
| At an offset | — | — | — | `ReaderAt` `WriterAt` `OffsetWriter` `NewOffsetWriter` | Pass a position explicitly, guarding addition first. Shared positional I/O and atomic offsets need a provider. |
| Limit visible bytes | `take` | — | — | `LimitedReader` `LimitReader` `SectionReader` `NewSectionReader` | Pass a shortened extent and checked start. A section needs both bounds, not just a limit. |
| Look before consuming | `fill_buf` `consume` `has_data_left` | `peek` | — | — | Borrow a stable buffer and advance explicitly. Refilling and lifetime enforcement across provider calls remain separate. |
| Unread or synchronize input | — | `putback` `unget` `sync` | — | — | A retained memory span can rewind. Arbitrary putback on a forward-only provider needs replay storage; input synchronization is not output flush. |
| Byte or scalar | `bytes` | `get` `put` | — | `ByteReader` `ByteScanner` `ByteWriter` `RuneReader` `RuneScanner` | Use a bounded byte operation or [strict scalar decode](../text/README.md). Retain incomplete sequences; no automatic replacement or arbitrary unread. |
| Numbers from bytes | `read_be` `read_le` | — | — | — | Choose [endian fields](../binary/README.md) only after confirming the whole width is available. |
| Consume a delimiter | `read_until` `skip_until` `split` | `ignore` | — | — | [until_part](FRAGMENTS.md) returns a piece excluding the delimiter. Drop it to skip. Add a trailing empty field only for split grammars that require it. |
| Lines | `lines` `read_line` | `getline` | `readline` `readlines` `writelines` | — | [line_part](FRAGMENTS.md) handles CR, LF and split CRLF. To keep raw CR, split on LF instead. On output, specify separators; do not infer them from the host. |
| Read everything | `read_to_end` `read_to_string` | — | `readall` | `ReadAll` | Require a cap and explicit chunk policy. Validate the entire text when a string result is promised. No growing reader by default. |
| Format or write text | `write_fmt` | — | — | `StringWriter` `WriteString` | Use [explicit digit formatting](../text/README.md) and pass a byte span. Delayed formatting and general templates are different contracts. |
| Character layer | — | — | `encoding` `errors` `newlines` | — | Choose [encoding and validation](../text/README.md) and [line policy](FRAGMENTS.md) independently. No ambient locale or text wrapper. |
| Layering and borrowing | `by_ref` | — | `raw` `buffer` `detach` | `NopCloser` | Pass only the needed provider and span. No implicit ownership transfer on wrapping or detachment. |
| Compose multiple sources or sinks | `chain` | — | — | `MultiReader` `TeeReader` `MultiWriter` | [Chain indices](../algorithms/ITERATE.md) for known ranges. A live concatenation must switch only on EOF. A tee needs independent progress per destination. |
| Copy between providers | — | — | — | `Copy` `CopyBuffer` `CopyN` `ReaderFrom` `WriterTo` | Direct [memory copy](../memory/README.md) is not an event loop. A general relay must drain a pending suffix before pulling again. |
| Rendezvous | — | — | — | `Pipe` `PipeReader` `PipeWriter` | [Peer transfer](../protocol/FRAMES.md) models some boundaries, not a blocking pipe or a runtime channel. |
| Capabilities | — | — | `fileno` `isatty` `readable` `writable` | `ReadWriter` `ReadSeeker` `WriteSeeker` `ReadWriteSeeker` | [File-rights planning](../filesystem/FILES.md) grants no I/O. Pass only needed interfaces. No implicit descriptor, stream or terminal. |
| Retirement | — | — | `close` `closed` `__del__` | `Closer` `ReadCloser` `WriteCloser` `ReadSeekCloser` `ReadWriteCloser` | Model cancellation, flush, failure and ownership before close. No automatic finalizer, implicit close or reopen. |

## Scope and sources

A dash means no name assigned from the specific lists below, not that the language cannot do the job. Names appear once per column; overloads, repeated spellings and inherited behavior are not counted as features. In particular, different `read` methods need not share one short-read policy. Trame references are concrete starting points or work still required, not API compatibility claims.

* Rust 1.101.0: 35 distinct method names in [Read](https://doc.rust-lang.org/stable/std/io/trait.Read.html), [BufRead](https://doc.rust-lang.org/stable/std/io/trait.BufRead.html), [Write](https://doc.rust-lang.org/stable/std/io/trait.Write.html) and [Seek](https://doc.rust-lang.org/stable/std/io/trait.Seek.html). Includes experimental entries listed there, not a promise of availability on stable.
* C++ working draft: 17 distinct named members in [unformatted input](https://eel.is/c++draft/istream.unformatted), [unformatted output](https://eel.is/c++draft/ostream.unformatted) and [output positioning](https://eel.is/c++draft/ostream.seeks). Not stream buffers, manipulators, formatted operators or vendor support.
* Python 3.15: 27 method and attribute names with their own entries under the four [I/O bases](https://docs.python.org/3.15/library/io.html#class-hierarchy): IOBase, RawIOBase, BufferedIOBase and TextIOBase. Not every concrete stream or special protocol.
* Go: 42 top-level type and function names from the [io index](https://pkg.go.dev/io#pkg-index). No receiver methods, constants, variables or separate packages.
