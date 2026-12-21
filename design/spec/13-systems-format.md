# 13. UM-S source records and static checks

[Chapter 03](03-systems.md) fixes the machine semantics. This chapter fixes their first interchange format, including the static parameters elided by the abstract grammar. Agents can generate a [complete source record](../examples/systems/put.trame), a [fixture contract](../examples/systems/contract.json) and [input and trace vectors](../examples/systems/traces.json) independently. This choice of transport remains subject to the representation experiment. Keep UM16 parsing and evidence separate.

## 1. Records

The source is one UTF-8 JSON object with exactly the following keys. All are required. Apply [strict transport](07-protocol.md) before constructing the object. Decode escaped names before detecting duplicates. Reject malformed Unicode, trailing values and invalid tags even inside unreachable code. The byte identity includes whitespace. The preferred writer uses the displayed key order. Preserve declaration, parameter, field, instruction, operand and edge order. Do not silently sort or normalize approved sources.

| Key | Required value |
|---|---|
| format | `"trame.systems/1"` |
| profile | `"UM-S"` |
| name | Module identifier |
| entry | Identifier of a defined function |
| decls | Nonempty ordered array of declarations |

In the following metalanguage, quoted strings are exact tags. Brackets describe a JSON tuple of the indicated length. `List(T)` means a JSON array with zero or more T elements, and `Plus(T)` requires at least one. Unquoted names in the grammar are metavariables. Identifiers N match `[A-Za-z_][A-Za-z_0-9]*` in their entirety. Decimal values in **this format** are strings of ASCII digits with no leading zero except `"0"`. A signed value may have one leading minus only for a strictly negative value. No plus, separators, floating point or exponents. Parse in mathematical integers, then check the declared range. This preserves even 128-bit operands on transports that parse JSON numbers as doubles. Legacy UM16 keeps its original numeric grammar.

```text
Decl     ::= ["fn",N,List(T),List(T),Contract,Plus(Block)]
           | ["static",N,Layout,Hex]
           | ["import",N,Kind,Contract]
Kind     ::= "pool" | "window" | "device" | "procedure"
Contract ::= N
I        ::= "u8" | "u16" | "u32" | "u64" | "u128"
           | "i8" | "i16" | "i32" | "i64" | "i128"
T        ::= I | "bool" | "ptr" | ["cell",I] | ["ticket",N]
           | ["task",List(T)] | ["tx",List(T)] | ["rx",List(T)]
Layout   ::= I | "bool" | ["pad",Count] | ["array",Count,Layout]
           | ["record",Plus([N,Layout])]
Block    ::= [N,List(Binding),List(Step),Term]
Binding  ::= [N,T]
Value    ::= N | [I,Decimal] | ["bool",Boolean]
Step     ::= [Site,List(Binding),Op,List(Value)]
Site     ::= N
Edge     ::= [N,List(Value)]
Term     ::= [Site,"go",Edge] | [Site,"if",Value,Edge,Edge]
           | [Site,"ret",List(Value)]
           | [Site,"try_alloc",N,[Value,Value],Edge,Edge]
```

A Boolean is a JSON true or false. Count is positive decimal text within u64. Hex is lowercase hexadecimal with exactly two digits per stored byte in increasing address order. No literal pointers, implicit edge values or handle constants exist. Compute layout using checked mathematical offsets. In a record, start at offset zero, align each field to its own alignment, advance by its size, then round the whole record up to its largest alignment. Reject repeated field names, overflow, uninitialized static bytes, invalid Boolean encodings and nonzero static padding. For example, a u8 followed by a u32 occupies eight bytes. The field offsets are zero and four. The static image of 1 and 2 is `0100000002000000`.

Each module is one closed naming scope. Top-level declarations have unique names across all three kinds. Collect signatures before resolving calls, including recursive groups. Procedure imports obtain an exact ordered input and output type list from an immutable contract. Imports cannot be rebound after verification. Bind every contract name in a separate run-local table to exactly one registered Artifact with length, digest and authority. The source name alone never locates a file or authorizes a service.

## 2. Validator order

1. Index declarations and all function block headers, then check declarations, layouts, type trees, contract signatures and entry. Require distinct block names within each function and distinct Site names across all its steps and terms. Identify a source occurrence by the sealed module identity, function and Site. Branch outcome labels remain distinct even when edge targets coincide.
2. For each block, start with **only** its parameter bindings. The first block takes exactly the function inputs. Resolve all operands before adding the step's result bindings. Reject a duplicate local in the same block, a forward local reference, an implicit narrowing or any missing or extra result. A local may be reused in another block only by declaring it there.
3. Check every terminator. A go edge takes the full destination signature. If takes a bool and two edges in true, false order. Both edges are checked in the predecessor's environment. Build the callee's or destination's fresh bindings simultaneously. Return the declared output tuple. For try_alloc check a pool name and two u64 operands for size and alignment. Prepend ptr to the successful edge's argument types and u16 to the failure edge's types. The implicit result is bound only at the destination.
4. Track linear availability while checking each block. Consume a task, tx, rx or ticket on transfer to a call, child, message, successor, designated consumer or return. For alternative edges clone the incoming availability before checking each arm separately. Require no duplication, use after move or remaining untransferred linear local on any transfer out of a block. Every successor starts with its own incoming bindings. Distinct paths may carry different resources into the same parameter, subject to a checked invariant covering every incoming transfer. Root results cannot export group handles, including cells. Copying a ptr or cell does not copy an access right.
5. Derive the reachable-state, effect, resource, timing, progress, target and [coverage](05-coverage.md) obligations independently. Type correctness permits collection of these obligations. An unchecked precondition cannot authorize execution outside the private evaluator. A conditional whose outcome is globally impossible must be removed and the affected obligations reconstructed. Failure to establish feasibility leaves the obligation open.

Reject malformed syntax and types regardless of reachability. A checker reaching a configured size, recursion, memory or proof bound reports an unsupported or unresolved run. It cannot infer that the objective is impossible.

## 3. Operations

Op is an array whose first item is the exact opcode string. The remaining items are static qualifiers, **outside** the list of runtime values. In this table, a bare opcode in the first column means a singleton array, e.g. `["lt"]`. All results are in tuple order. A dash denotes an empty tuple. T and U here denote integer types, B an integer or bool, X any copyable type, F a function name, A a positive u64 decimal power of two, and V an ordered list of types. Within a row the same letter always means the same type.

| Op | Inputs | Outputs and checks |
|---|---|---|
| add, sub, mul, addw, subw, mulw, div, rem | T, T | T with the exact partial or modular semantics of chapter 03 |
| and, or, xor | B, B | B |
| inv | B | B |
| shl, lsr, asr | T, u8 | T. Prove the count less than width. Require a signed T for asr |
| eq | B, B or ptr, ptr | bool. Compare pointer identities and offsets |
| lt, le | T, T | bool |
| `["cast",U]`, `["bits",U]` | T | U with checked mathematical range or equal width respectively |
| select | bool, X, X | X. Both candidates already exist |
| `["call",F]` | F inputs | F outputs. Check function or procedure binding and contract |
| `["global",G]` | — | ptr to declared static G |
| `["stack",A]` | u64 | ptr. Prove frame capacity and no escaping uses |
| `["alloc",P]` | u64, u64 | ptr from pool P. Require success proof |
| `["free",P]` | ptr | —. Require disposal right, full shares and quiescence |
| off, pos | ptr, i128 for off or ptr for pos | ptr or u64 respectively. Check liveness and bounds |
| `["map",S]`, `["addr",S]` | u64, u64 or ptr respectively | ptr or u64 within the authorized window S |
| `["load",B]`, `["store",B]` | ptr or ptr, B respectively | B or —. Check alignment, lifetime, bounds, permissions and initialization on reads |
| `["spawn",F]` | F inputs | `["task",V]` where V is F's output tuple. Require a defined function and capacity |
| join | `["task",V]` | V after completion |
| `["channel",V]` | — | `["tx",V]`, `["rx",V]`. Bind the transfer contract to this creation Site |
| post | `["tx",V]` followed by V | —. Move grants into the one-use channel |
| take | `["rx",V]` | V after matching publication |
| `["cell",T]` | T | `["cell",T]` |
| read, write, cas | cell of T followed by zero, one or two T values respectively | T, empty tuple or (T, bool) respectively |
| `["io_read",S,port]`, `["io_write",S,port]` | — or port value respectively | Port value or —. S is a device import and port a declared identifier of matching direction and integer width |
| `["submit",S,dir]` | ptr, u64 | `["ticket",S]`. Use `"out"` for device reads and `"in"` for device writes |
| `["finish",S]` | `["ticket",S]` | u16 status, u64 transferred count, with return of declared rights after visibility and completion |

Validate service and device qualifiers against their declared import kind. For calls and memory operations preserve all [memory obligations](../memory-proposal.md), including in generated code. For a channel pair, tuple type equality alone is insufficient to identify the matching publication. Track creation instance, transferred region and generation through all moves. For device completion check the original instance and ticket, bound the transferred count and update initialization only for the proved written bytes. Atomic order and visibility follow chapter 03.

## 4. Contracts and linkage

The checker resolves a function contract into the following typed components. A model version fixes their meaning before synthesis. A contract reference binds the complete component set, so a change of environment, ownership or termination promise invalidates dependent proofs.

- The exact signature, entry domain, environment and permitted schedule, including external nondeterminism, valid caller grants and any progress assumptions.
- A precondition on the entry snapshot and one postcondition for each admitted exit case. Show coverage and consistency of the cases. Include error statuses with their returned resources, precise invalid-input behavior, permitted observable event sequences and completion clauses.
- The allowed read, write, creation, retirement, transfer, synchronization and device effects, with ranges evaluated from entry values unless explicitly scoped otherwise. A byte share is a pair of decimal strings `[n,e]` for the exact fraction n divided by 2 raised to e. Require a reduced pair, with zero represented by `["0","0"]`. Conserve one full share per live ordinary byte across all holders. Return the framed state and verify call-site substitution.
- Capacity limits and exact resource protocols for each service, channel, atomic grant and device. Derive the caller's handoff and recovery conditions even when only a pointer crosses the ABI.

Compile each predicate to the typed logic in [chapter 12](12-proof-kernel.md). Bind inputs, snapshots, state, outputs and trace in a fixed ordered context per obligation. Interpret a signed word by its declared two's-complement value. Check the sort and binding of every field, including map indices. The checker constructs the goal. Proof producers never define the contract by supplying their own conclusions. A new service model needs checked transition and binding rules before admission.

Use a separate target descriptor for the physical calling convention. Bind each ordered input, output and implicit service grant to concrete locations or a checked erasure, with widths, extension, byte order, stack alignment, saved registers, clobbers, return transfer, cleanup and observable errors. For every admitted entry state prove the mapping injective on live logical values or prove indistinguishability where values are erased. Preserve provenance through the lifetime of each mapping. A raw numeric address cannot be decoded into ownership. Validate all required wrappers and linked helpers. Programs using no memory services must be able to run without importing an allocator, including on error paths.

## 5. The guarded write

The public record `trame.put-contract/1` applies only to the guarded write fixture. Its named buffer denotes the allocation pointed to by the first argument. Admit every live, initialized, exclusively granted 2048-byte buffer at offset zero, any u64 index i and any u8 value x. Share pairs are per byte. No pool, other actor or external event is present. For each case the five fields mean condition, u16 status, exact effect, store tick or null, and exit tick. Return the original grant and preserve all other state outside the specified output and logical execution.

| Predicate | Required trace |
|---|---|
| i less than 2048 | One u8 store at i of x at tick 5, exit 0 at tick 6 |
| i at least 2048 | No store, exit 1 at tick 3 |

Neither case performs a data load. The first two steps are the comparison and transfer. On true, zero-extend the nonnegative u64 mathematically into i128 and form the offset. Since i is at most 2047, i + 1 is at most 2048 and write alignment is one. On false no pointer is derived. Preserving an unchanged byte still counts as a store. The one-past pointer is valid to form, but dereferencing it fails. An inclusive comparison therefore fails at exactly 2048. That position remains legal for the separate [split fixture](../fixtures/split.json).

A trace vector contains decimal i, decimal x and the ordered effect and decision subsequence. Actor and allocation are shared fields. The success or invalid Site list gives the full sequence, with the first Site at tick one. Store fields after the tag are allocation, byte offset, width and lowercase byte hex. The exit carries the returned status. Vector initial bytes are all a5. Run `node design/tools/test-systems.mjs` from the project root. It tests both outcomes, each valid offset with one selected byte, all 256 byte values at four boundary indices and the listed wide inputs. It rejects malformed edges, lost precision, invalid access and unauthorized effects. These cases are regression evidence only. The production checker must close the universal claims for all initial bytes and inputs, prove safety and check each required stage separately.
