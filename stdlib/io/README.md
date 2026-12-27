# Caller-owned memory streams

A cursor is three ordinary u64 byte counts: capacity `cap`, initialized prefix length `n` and position `pos`. Pass them in, then retain the returned values. Position can lie beyond n, but neither position nor length may exceed capacity. No global stream, allocation, OS call, hidden seek, retry, buffering or flush.

Import `NAME procedure NAME_contract`. All results begin with a u16 status. Invalid metadata returns **3** before any access, including for zero-byte operations. All refusals preserve n and pos where returned and report zero progress. The caller supplies live storage and rights; faults during access are not ordinary refusals and need not roll back. Units are bytes. No read or write outside the specified ranges.

[Porting from another stream API](PORTING.md) · For a record split over multiple reads see [borrowed fragments](FRAGMENTS.md). For retry budgets and explicit completion see [short transfers](PROGRESS.md) and [flush](FLUSH.md).

## [Position and scan](cursor.trame)

No imports.

* `cursor_seek(cap,n,pos,origin:u8,delta:i64) → (s,next)`. Origin 0 is start, 1 current position, 2 live end. Other origins give 3. Compute in i128 to handle u64 lengths and the most negative displacement. Outside [0,cap] gives **1**, original position.
* `cursor_remaining(cap,n,pos) → (s,readable,writable)`. Return max(n−pos,0) and cap−pos, or two zeros on bad metadata.
* `cursor_until(p,cap,n,pos,delim:u8) → (s,next,seen:bool)`. At or beyond n return 1,pos,false. Otherwise borrow [pos,next) through the first delimiter (seen=true), or up to n if absent. Needs only the scanned bytes readable and initialized. Never reads past the delimiter. Metadata error returns 3,pos,false.

For noncontiguous ranges of one byte buffer see [scatter and gather](VECTORS.md).

## [Transfer](stream.trame)

Supply [memory operations](../memory/bytes.trame) first. A [selected](../SELECTION.md) read needs `copy_bytes`, resize only `fill_bytes`, and write uses both. Input and output must be disjoint; grant read and initialization for precisely the consumed bytes and write for the produced ones. No destination reads.

| Call | Return |
|---|---|
| `cursor_read(p,cap,n,pos,dst,request,exact:bool)` | s, next, count |
| `cursor_write(p,cap,n,pos,src,request,exact:bool)` | s, length, next, count |
| `cursor_resize(p,cap,n,size)` | s, length |

* Read takes at most the readable remainder into dst. Write takes at most the writable remainder from src. A successful transfer advances by exactly count. For a short transfer, **exact** refuses before touching either buffer; **partial** succeeds with the available bytes, unless none are available. Short-read refusal is **1** (including EOF); short-write refusal **2** (including full). Zero request succeeds without any access even beyond the live end.
* A nonempty write first fills a gap [n,pos) with zeros if pos > n. The new length is max(n,next); overwriting a prefix never truncates the tail. A zero-byte write neither fills nor extends. Resize requires n ≤ cap, refuses size > cap with 2, initializes growth to zero and never reads or clears a truncated suffix. It does not move a separately held position.
* Example: capacity 6, live length 0, position 2. Write the three bytes `A,B` → (0,5,5,3), with two initial zeros. Seek −3 relative to current → (0,2). Reading four bytes exactly now refuses (1,2,0); reading at most four returns (0,5,3). Resume from 5, not 6.

All metadata checks and sizing are constant work. Scans cost the examined length; transfers cost the bytes actually moved plus any initialized gap. See `library_cases library-cursor stdlib` for [independent checks](../../bootstrap/recovery/trame/library_control_main.trame) and the [native caller](../../bootstrap/verify/cases/cursor.trame).

For arguments, options and assignments without launching a process, see [argument bytes](ARGUMENTS.md).
