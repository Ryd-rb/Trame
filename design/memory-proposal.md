# Memory verification

## Selected architecture (SAFE-01 and SAFE-02)

The borrowing analysis generates evidence for ordinary accesses. Any proof producer can attempt the same obligations. The general checker determines whether each proof establishes its exact claim for the program under review. A failed search leaves an open obligation. A verified violation blocks certification. An invalid proof alone establishes no violation in the program.

The set of obligations must be independent of which producer runs. A producer cannot erase an outstanding obligation by skipping the operation that created it. This includes accesses introduced when generating target code. Changing the producer may change search cost or success. With the same valid proofs supplied, it cannot change the safety verdict.

### Example for implementers

Let N = 2048 and k be an integer with 0 <= k <= N. Worker A may write offsets 0 <= i < k. Worker B may write offsets k <= i < N. A common offset would satisfy both i < k and k <= i, a contradiction. This proves separation for every permitted k, including the empty ranges at k = 0 and k = N. It does not establish that the buffer is alive or that the workers have valid write access.

In A15 the test harness makes the borrowing analysis return an unresolved separation obligation. It supplies the preceding argument through a second proof producer. A16 through A18 challenge the checker with incorrect or missing evidence. These tests avoid depending on the sophistication of a particular version of the automated analysis.

## Compiler-generated guards (MEM-01)

A runtime guard is verified before execution. The proof covers all permitted inputs. The guard decides which of the proved behaviors to perform for the input at hand. An inability to prove the original program safe never authorizes an arbitrary trap, retry, clamp or silent change of result.

1. Establish the exact input range, the required response to an invalid value, and which effects must occur or be absent on each path. Stop for clarification if the human objective is ambiguous.
2. Show that every path to the guarded access has established its precondition. The values used must be the ones checked or proved equivalent, including after any conversions and address arithmetic. Account for interference between the check and use.
3. Check preservation of the specified logical observations. Report physical costs under MACH-03. Respect an explicit prohibition on extra instructions or a requirement for specific instruction bytes.
4. Include any new branch in the evidence inventory starting at the stage that introduces it. Exercise every feasible outcome. An unneeded guard with a proven unreachable arm cannot survive into a certified version under COV-03. Remove it only with evidence that the revised program still implements the contract. Recheck affected stages.

### Packet example

The [fixture](fixtures/split.json) uses an unsigned 16-bit offset in a stable snapshot. Zero and 2048 are valid split positions. The error path must leave the entire buffer unchanged without even a temporary store to it. Observing unchanged final bytes alone would miss a write followed by a rollback. A successful split returns two ranges and issues no writes itself. Separate worker tests cover writes using these grants.

## Early transfer and deallocation (MEM-02)

For an exclusive transfer of a region R from worker A to worker B, establish that every prior conflicting access to R happens before B's first conflicting access. Show that A and all other actors lack incompatible access during B's grant. Include error paths, delayed callbacks and outstanding device transfers. This proof may use static reasoning or an established synchronization protocol. Elapsed time in a test run gives no such ordering guarantee.

For example, A finishes writing the first half, publishes completion using release ordering and continues an unrelated calculation. B can acquire that publication and use the first half if the proof ties the signal to this handoff and rules out competing access. A stale completion from a previous use of the buffer is insufficient. Transfer of a subrange never authorizes freeing a larger allocation while another range is live.

## Optional memory services (MEM-03)

The core must support a program with no heap, collector, allocator, reference-count service or hidden allocation. A guard may compile to ordinary local instructions. It cannot silently introduce a dependency on an unavailable service. A program can request verified allocation or reclamation services where its target provides them. The verifier must account for each chosen service's ownership effects, failure behavior, dependencies and associated costs. If a necessary service is unavailable, the selected implementation cannot be certified for that target.

The test for this rule examines the final linked dependency closure and generated operations. Inspecting imports alone would miss an allocator inlined by a backend. Startup code required by a target is a separate concern.

## Adopted UM-S permission rules

The [systems specification](spec/03-systems.md) fixes the detailed rules. Ordinary RAM uses exact shares with a power of two as denominator.

Consider a live allocation identified by its creation event, with byte length N. A range [a,b) covers the offsets i for which a ≤ i < b. Use mathematical integers when specifying endpoints. Check target address arithmetic separately so wraparound cannot make a bad access appear valid.

For ordinary memory, require evidence that each operation accesses a live allocation within its bounds, follows the target's alignment rules, reads initialized data when reading, and holds sufficient permission. Assign permission shares to regions. Account for a total of exactly one share for each live ordinary byte, including shares in transit. Any positive share supports a read. An ordinary write needs the entire share for each byte it changes. Transferring a share consumes the sender's corresponding right. Copying an address conveys no permission. Reusing an address after free does not revive rights to an old allocation.

The proof rules must also describe synchronization and how an allocation can be reclaimed. A permission ledger alone cannot establish ordering across processors. Atomic instructions, externally controlled device memory and direct memory access require separate contracts and rules. Restrict this example to ordinary RAM.

## Examples for independent reviewers

Assume N = 2048, distinct workers, no third-party accesses, valid synchronization at handoff and a single allocation. The initial owner grants rights to workers and retains no incompatible access.

| Case | Expected result for the permission model |
|---|---|
| A writes [0,1024), B writes [1024,2048) | The grants are compatible. No byte belongs to both ranges. |
| A writes [0,1025), B writes [1024,2048) concurrently | Refuse simultaneous exclusive grants. Byte 1024 would have two writers. |
| A and B each read [0,1024) with half permission | Accept if the bytes are initialized. Either writer would need the other half first. |
| A and B have disjoint ranges but the allocation has already been freed | Refuse both accesses. A proof of disjointness says nothing about liveness. |
| A holds exclusive rights. The original owner writes through a retained address in A's range | Refuse the owner’s write until the appropriate rights are restored and ordering is established. |
| A writes [0,k), B writes [k,N) for a runtime k with proven 0 ≤ k ≤ N | The split is disjoint for all such k. A concrete value for k is unnecessary. At either endpoint one worker receives an empty range. |

These are checks of access authority only. Functional correctness, testing and other release conditions remain independent obligations.

## Background reading

- [Rust compiler guide on borrow checking](https://rustc-dev-guide.rust-lang.org/borrow-check.html)
- [ETH Zurich Viper tutorial on fractional permissions](https://viper.ethz.ch/tutorial/permissions-fractional.html)
