# In-memory peers and length-prefixed messages

Model one direction at a time with [peer.trame](../io/peer.trame). Add [frames.trame](frames.trame) only for the four-byte framing convention below. Choose [byte copy](../memory/README.md) for transfers or [endian fields](../binary/README.md) for framing. The deadline calculation needs neither. There is no socket, clock, scheduler, allocation, hidden queue or access grant.

Except for pointers, `eof:bool` and status `s:u16`, all quantities are u64. Byte transfers require disjoint initialized readable source and writable destination **only for the transferred extent**. Rights, extent and initialization violations are faults.

## One attempt, including half-close

`peer_pump(src,pending,dst,room,closed,limit,now,until) → s,done`

Call with two ends of the same direction. Bit 0 of closed means the producer has finished: drain already queued bytes but never enqueue more. Bit 1 means the consumer has stopped: do not deliver anything. Maintain those facts outside the call. A reverse stream has its own flags, outstanding bytes, deadline and buffer space. Apply this table in order:

| First matching condition | s | Action |
|---|---:|---|
| closed > 3 | 3 | Correct the flags |
| Consumer shut | 4 | Stop; no more deliveries |
| Producer finished and pending = 0 | 1 | Clean end of stream |
| now ≥ until | 7 | Deadline reached |
| limit = 0 | 5 | No byte budget |
| pending = 0 or room = 0 | 2 | Wait for input or free space |
| Otherwise | 0 | Copy min(pending,room,limit) bytes |

On success done is the exact positive byte count. Advance both cursors by done, update the remaining counts and charge the budget before resuming. In all other cases done is zero and neither pointer is accessed. A deadline checks permission to **start** the attempt, not when it will finish.

`deadline_ms(now,until,cap) → s,count` accepts unsigned nanoseconds in **one non-wrapping monotone clock domain** and a positive finite cap in milliseconds. Cap zero gives (3,0); now ≥ until gives (1,0). Otherwise take the smaller of cap and 1 + floor((until−now−1)/1000000). One nanosecond still requests a millisecond. Account for rounding, cap to the provider's finite range and check the clock again after waking.

## Separate message boundaries from transfers

* `frame_prefix(q,c,n,limit) → s,end` writes only an unsigned big-endian payload length. Reject n ≥ 2³² with 4, then n > limit with 5, then c < 4 with 2. On refusal return end = 0 without access. Success writes four bytes (end = 4) and needs no read permission on q.
* `frame_peek(p,n,limit,eof) → s,end,missing` examines a buffered prefix. With fewer than four bytes it reads nothing; otherwise it reads exactly the header. Check its length L against limit before considering payload availability. It **does not** read, grant, decode or validate payload bytes.

| Result | Meaning |
|---|---|
| (0,4+L,0) | Complete, including L = 0. Consume [0,end); preserve all following bytes. |
| (1,0,0) | Empty buffer at EOF |
| (2,0,k) | Need k more bytes for the header, or for the whole frame if the header is complete |
| (4,0,0) | EOF inside a header or payload |
| (5,0,0) | Declared payload larger than limit |

For example, queue a five-byte payload with its header, then finish the producer. With room for three bytes the first pump copies three, and the parser needs **one** more header byte. A full buffer stalls, not EOF. Make six more bytes available and drain the producer. Now the parser can consume all nine. A further pump reports EOF; a reverse reply is still possible. Keep a bound on total buffered bytes and retry count as well as payload size.

Compare [Rust shutdown](https://doc.rust-lang.org/stable/std/net/struct.TcpStream.html#method.shutdown), [Python stream receives](https://docs.python.org/3/library/socket.html#socket.socket.recv) and [Go deadlines](https://pkg.go.dev/net#Conn). This portable memory model neither inherits platform-specific shutdown behavior nor cancels outstanding system operations.

[Native caller](../../bootstrap/verify/cases/peer.trame) · [independent controls](../../bootstrap/recovery/trame/library_peer_controls.trame) (`library-peer stdlib`).
