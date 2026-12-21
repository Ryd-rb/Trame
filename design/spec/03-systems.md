# 03 · UM-S systems semantics

UM-S is the M3 systems profile of Trame. It extends the project beyond the finite UM16 experiment. It has its own validator and execution semantics. A UM16 certificate covers only its original profile. To call a UM16 function from UM-S, validate a bridge that passes one u16, receives three u16s and accounts for the callee's original steps.

The rules below select the concrete permission model described in the [memory design](../memory-proposal.md). Implement them first on the reference machine. Add target bindings only with evidence for their layout, ordering, effects and failure behavior.

## 1. Abstract syntax and type checking

This is a grammar for the decoded module. Punctuation below only displays tree structure. Lists are ordered. Identifiers are module-local ASCII names matching `[A-Za-z_][A-Za-z_0-9]*`. Reject duplicates in one namespace, unknown fields, unresolved names and implicit conversions. Static metadata attaches by stable definition and instruction identifiers.

```ebnf
module = "module" name "entry" name { declaration } .
declaration = "static" name layout bytes | "import" name kind contract
            | "fn" name sig contract "{" block { block } "}" .
sig = "(" types ")" "->" "(" types ")" .
types = [ type { "," type } ] .
type = "bool" | integer | "ptr" | "cell<" integer ">"
     | "task<" types ">" | "tx<" types ">" | "rx<" types ">"
     | "ticket<" name ">" .
integer = ("u" | "i") ("8" | "16" | "32" | "64" | "128") .
layout = integer | "bool" | "array" count layout
       | "record" "{" { name layout } "}" | "pad" count .
block = name "(" [ binding { "," binding } ] ")" "{" { step } term "}" .
binding = name ":" type .
step = [ "(" binding { "," binding } ")" "=" ] opcode "(" args ")" .
args = [ value { "," value } ] .
value = name | type "(" literal ")" .
edge = name "(" args ")" .
term = "go" edge | "if" value edge edge | "ret" "(" args ")"
     | "try_alloc" name "(" args ")" edge edge .
```

Here `kind` is one of pool, window, device or procedure. `contract` references the versioned specification of allowed inputs, outputs, effects, resources and progress. Integer literals fit their type exactly, Boolean literals are true or false. No literal pointers or handles. A count is a positive u64 constant. Static initial bytes cover the exact layout. Opcodes may carry static qualifiers such as a function name, integer type, alignment or device port.

Each function's first block starts with its signature inputs. Within a block operands denote parameters or earlier results. Every binding has one definition per block. A transfer evaluates arguments in the old state and binds a fresh set of destination parameters simultaneously. Pass everything needed across an edge explicitly. Require exact arity and type equality at every edge, call and return. For try_alloc check the target after prepending the success pointer or failure status. Forward and backward edges are legal. Every cycle needs an inductive invariant and the progress evidence required by its contract.

The entry name resolves to one defined function. Every call binds one immutable definition or procedure import with one exact signature. The contract contains a precondition, postcondition per result case, resources in and out, a trace predicate and a progress clause. Its effect set lists allowed read and write ranges, allocations and releases by service, synchronization operations, calls to devices and any permitted errors. Interpret bounds in the entry state unless explicitly qualified. At a call prove preconditions, transfer required rights to the callee and check effect inclusion after substituting arguments. Frame out the remaining rights. Restore the callee's declared outgoing rights on return. A conforming write that restores the prior bytes still requires a write effect.

`if` consumes a Boolean and selects the first edge on true. `go` transfers unconditionally. `call.F` enters F, retaining the caller continuation. `ret` resumes it with the result tuple or terminates the task. Recursive calls require an inductive contract and a proved stack bound for a bounded target. Errors are explicit return values such as a u16 status with contract-defined payloads. There is no implicit unwind, fallthrough, catch-all default or host exception.

## 2. State, observations and time

The reference state contains the logical tick, fresh identity counters, task frames and continuations, live allocation records, initialized-byte masks, permissions, atomic cells, pending transfers, service states and device states. Each invocation supplies typed entry values, the initial resource grants, a schedule and ordered environment choices. A task identifier is its creation number. A choice identifies one enabled task or one enabled external transition and any external payload.

Execute the chosen instruction or external transition atomically in the reference model. Tick zero precedes execution. Increment by one on each completed source instruction, including terms, calls, returns and external events. Resuming a continuation costs no extra tick. Blocked requests are disabled until ready. Ghost derivations and target bookkeeping do not advance time. An invalid schedule is outside the input domain. A reachable nonterminal state with no enabled transition is a deadlock, including when every task waits for another. Do not mask it with idle ticks. External waits require a declared environment and explicit progress assumptions.

Emit an ordered event with tick, actor, source instruction or input identity, and observable effects. For a memory event include allocation identity, offset, width, operation and transferred bytes. Include allocation, synchronization, external I/O, fault, error and exit events. Private compiler spills must be proved disjoint and invisible to the logical program. Compare target traces after reconstructing the same ordered logical transitions from the same input choices. Physical cycles and cache events are reported separately. An optimization cannot silently combine two logical device writes.

For each instruction prove its preconditions on all permitted executions. A violation is a rejected program with a diagnostic trace. An unproved condition blocks certification. Neither gives the optimizer arbitrary behavior. An explicit error path is an ordinary observable execution with its own coverage obligations.

## 3. Arithmetic, storage and call boundary

Boolean data occupies one byte, encoded 0 or 1. Integers use two's complement for signed values. Portable bytes are little-endian. Integer size and alignment are width divided by eight. Arrays use element size as stride. Align each record field upward to its own alignment and round record size to the largest field alignment. A pad is a sequence of bytes aligned to one. Empty records are invalid. Initialize padding to zero before exporting aggregate bytes. Reject size or offset calculations exceeding u64. Profiles may emulate unaligned physical operations if the logical alignment and trace remain valid.

| Operation | Exact result or required proof |
|---|---|
| `add sub mul` | Same integer type in and out. Mathematical result must fit. |
| `addw subw mulw` | For width W reduce modulo `2^W` and reinterpret the bits at the original type. |
| `div rem` | Nonzero divisor and representable quotient. Truncate toward zero. Remainder equals dividend minus quotient times divisor. |
| `and or xor inv` | Equal-width bitwise operations on one integer type, or Boolean operations on bool. Only inv is unary. |
| `shl lsr asr` | Count is u8 below width. Left shift discards high bits. Right shifts fill with zero or the sign bit respectively. Require signed input for asr. |
| `eq lt le` | Equal types. Compare mathematical integer values. Equality also accepts bool or pointers with allocation identity and offset. Result is bool. |
| `cast.T bits.T` | Integer conversion requires representability. Bit reinterpretation requires equal integer widths. |
| `select` | Boolean and two already computed values of one copyable type. Return the first candidate on true. Both inputs must already be valid. |

The portable call convention passes tuple elements in declared order by value and moves linear handles exactly once. Target adapters specify registers, stack slots, clobbers, alignment, data conversion and errors. The portable layout excludes handles and pointers from raw bytes. Static references and heap links can use checked object indices and byte offsets. A foreign procedure requires an effect contract, an explicit representation adapter and checked refinement evidence. Unverified foreign code cannot inherit a caller's certificate.

## 4. Addresses, storage and permission rules

A pointer is a copyable pair of allocation identity and u64 offset. Each allocation records kind, byte length, alignment, storage, liveness and initialization. New identities never repeat, including when physical memory is reused. Copying an address copies no permission.

- `global.G()` obtains the base pointer of static G. The initial contract assigns its grants.
- `stack.A(n)` allocates n uninitialized bytes in the current frame at constant power-of-two alignment A. Require positive u64 n and proved capacity. Return a pointer at offset zero. On return reclaim every such allocation after proving exclusive recovery, no outstanding users and no exported frame references.
- `try_alloc P(n,a) ok(args) err(args)` consults the specified pool P with positive u64 length and power-of-two alignment. Success prepends a new base pointer to the first edge. Failure prepends a u16 error to the second. Preserve existing allocations on failure. Model pool choices explicitly. For guaranteed success use `alloc.P(n,a)` with a capacity proof instead of a dead failure edge.
- `free.P(p)` requires a live heap base owned by P, its unique disposal right, full shares for every byte, and quiescence of all users. Retire the identity. Account for all outstanding resources at exit through disposal or an explicit transfer in the result contract.
- `off(p,d)` adds a signed i128 byte displacement mathematically. Require the result in the closed interval from zero to length. The one-past pointer permits no positive-width access. `pos(p)` returns its offset. Require a live object.
- `map.S(addr,n)` requires an authorized u64 address interval in declared RAM window S. Map to the existing underlying identity and offset. Overlapping aliases must resolve to the same bytes. `addr.S(p)` is the inverse only within that mapping. A portable physical-address literal needs the same logical window contract on each target. Integer arithmetic cannot mint access rights.

Use an exact nonnegative dyadic share per byte and holder. For each live ordinary byte the shares across tasks, services, devices and in-flight grants sum to one. Splitting a region partitions its byte set. Splitting read shares partitions the fraction. Merging sums compatible shares. These are proof operations, changing no machine bits. Every inter-actor transfer requires an ordered event.

`load.T(p)` and `store.T(p,v)` use integer or Boolean T. Require a live aligned interval with `offset + sizeof(T) <= length` in mathematical arithmetic and a checked nonwrapping target address. A load needs initialized valid bytes and positive shares throughout. A store needs share one throughout and initializes the interval. Disallow overlapping ordinary and atomic representations. No hidden allocator is required. Any additional allocator or collector is an explicit verified service.

## 5. Concurrency and devices

Operations on distinct tasks interleave according to the schedule. Require a happens-before relation formed by program order, spawn to child entry, child completion to join, matching channel publication to receipt, release to the acquire that reads from it, and declared device completion edges, closed transitively. Every conflicting ordinary access pair must be ordered. The scheduler's choice alone supplies no rights.

| Operation | Transition |
|---|---|
| `spawn.F(args)` | Transfer F's required grants, create a task and return a linear task handle. Prove task capacity. |
| `join(h)` | Enabled on task completion. Consume h and receive the result tuple and postcondition resources. |
| `channel.Types()` | Produce a fresh linear transmitter and receiver for one tuple and its specified resource transfer. Prove capacity. |
| `post(tx,args)` | Consume tx, moving the payload and grants into the fresh channel. The sender loses these rights immediately. |
| `take(rx)` | Enabled after matching publication. Consume rx and acquire the tuple and rights exactly once. |
| `cell.T(v)` | Create an initialized task-group atomic integer cell with verified capacity. Handles are copyable inside the group. Reclaim at group exit after all tasks join. |
| `read(c) write(c,v) cas(c,old,new)` | Sequentially consistent atomic operations in global step order. Read observes the latest value. Compare-and-swap returns prior value and success Boolean, writing only on equality. |

Move task, channel and device ticket handles once per path. Each alternative of a conditional may consume the same incoming handle. Duplication on a single path or loss at exit fails validation. The task group is the root invocation and its transitive children. No group handle may escape the root. Task creation and channels require explicit support from the selected target. Atomic writes release and reads acquire the observed write. A successful compare-and-swap does both. A failed compare-and-swap is an acquire read. Cell contents alone transfer no ordinary permission. A separate verified protocol must associate the exact publication with the grant. Prove atomic transitions preserve their cell invariants.

Device S supplies a checked transition relation over port widths, allowed order, interrupts, faults, coherence and visibility. `io_read.S.port()` and `io_write.S.port(v)` perform distinct ordered events. A disabled device operation waits only as its contract permits. A fault or interrupt is an explicit external step between instructions. An interrupt may schedule a declared handler with its own rights. No modeled event silently forges a permission.

`submit.S.dir(p,n)` grants the device exclusive access to a live range and returns a fresh linear ticket. Outbound data must be initialized. A completion event identifies that transfer and its actual writes. `finish.S(ticket)` consumes the matching completed ticket only after the required visibility and cache synchronization, returning status, transferred count and rights. Mark only definitely written bytes initialized after inbound transfer. A timeout alone cannot release a pending device grant. Model cancellation as a device transition proving quiescence. Reject a target lacking a valid binding for the protocol.

## 6. Example and integration gates

The example uses a pointer to a live 2048-byte buffer with exclusive access. An invalid index must return status 1 before any write. The contract returns all rights on both exits.

```text
fn put (ptr,u64,u8) -> (u16) put_contract {
  start(p:ptr,i:u64,x:u8) {
    (inside:bool) = lt(i,u64(2048))
    if inside yes(p,i,x) no()
  }
  yes(p:ptr,i:u64,x:u8) {
    (d:i128) = cast.i128(i)
    (q:ptr) = off(p,d)
    store.u8(q,x)
    ret(u16(0))
  }
  no() {
    ret(u16(1))
  }
}
```

Run in isolation with no external events. Test 0 and 2047 for one store each at tick 5 and status 0 at tick 6. Test 2048 and the largest u64 for no stores and status 1 at tick 3. Position 2048 is legal for a split in the [packet fixture](../fixtures/split.json) but invalid for a one-byte write. Replacing lt with le must produce an out-of-range witness.

Also require these differential tests before enabling the profile.

1. Publish one half of a buffer by channel. The receiver writes that half before the sender exits. Reject a second write through a sender alias after publication.
2. Free and reallocate at the same target address. A stale pointer fails even if contents and size match.
3. Two tasks each wait for a transfer the other has yet to send. Reject the reachable deadlock even with fair scheduling.
4. Force a partial device transfer and delay its completion. Reject premature CPU access and any later read of an uninitialized suffix.
5. Link a bare-metal error path with a hidden allocator. Reject the dependency. Revalidate after replacing it with a local status return.
