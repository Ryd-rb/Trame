# Caller-owned trees written in Trame

Development library owned by `sol-trees`: three hand-maintained compact `!s1`
UM-S modules. Algorithms live only in these sources. The Rust `checks/` crate
loads their exact bytes and runs typed-02's bounded evaluator; it supplies no
host implementation of a tree operation. There are no imports or allocations.
This is development evidence, with independent review and admission outstanding.

All counts, indices, keys, values, links and priorities are u64. Status is u16:
0 success, 1 absent/outside operation domain, 2 full (treap insertion only),
3 malformed scalar metadata/unrepresentable capacity. Status 1/2/3 preserves
all buffer bytes. No error clears storage. Status 3 takes precedence over bounds.
A capacity refusal is explicit allocation failure: the library has no allocator.

## Storage and proof obligations

Pointers designate live eight-byte-aligned caller-owned ranges from their current
positions. Callers grant positive read shares for initialized bytes read and
exclusive write shares for every byte written, plus matching effect ranges.
Pointers and rights are returned without retention. All supplied logical extents
must fit the actual allocation. Empty buffers still use a legal live pointer.
Scalar metadata is checked before any buffer access or derived pointer.
Actual allocation, initialization and ownership cannot be inferred from n/c;
the evaluator rejects violated memory obligations. Such faults are outside the
function precondition and are not transactional status returns.

The structural invariants below are entry obligations; the library preserves
them. It does not scan arbitrary corrupt storage to validate invariants. Node
links must be in range and acyclic. Invalid links, ordering, parent relationships
or heap priorities invalidate the treap precondition. Do not treat the typed
registry as a complete immutable proof contract or release admission.

All sums and differences of sums are explicitly modulo 2^64 (`addw`/`subw`).
Indices and byte arithmetic remain checked. Zero and u64::MAX are ordinary
values, keys and priorities. Every operation uses constant auxiliary scalar
space and nonrecursive control flow. Helpers are internal and require their
callers to establish bounds; only the operations listed below are public.

## fenwick.trame

Storage is n words; require n <= 2305843009213693951. Word i contains the
modular sum of logical values from `i & (i+1)` through i inclusive.
`clear` establishes the zero tree without reading any bytes.

| Operation | Inputs | Outputs | Cost |
| --- | --- | --- | --- |
| clear | p,n | status,0 | O(n) |
| add | p,n,i,delta | status,0 | O(log n) |
| prefix | p,n,end | status,sum | O(log n) |
| range | p,n,start,end | status,sum | O(log n) |

Add requires i < n. Prefix sums [0,end), requiring end <= n. Range sums
[start,end), requiring start <= end <= n. Empty queries succeed, including n=0.
Clear needs writes only; queries need reads only. Add needs both. Logical
point assignment can use an externally retained old value and modular delta.

Example: clear 3, add(0,MAX), add(1,2) => prefix(2)=1, range(1,3)=2.

## segment_tree.trame

Storage is 2*n words, require n <= 1152921504606846975. Slot 0 is unused and
never read or written. Logical leaves occupy slots [n,2*n). For 1 <= j < n,
slot j equals the modular sum of slots 2*j and 2*j+1. Any n is allowed; it
need not be a power of two. `clear` initializes slots [1,2*n) to zero.

| Operation | Inputs | Outputs | Cost |
| --- | --- | --- | --- |
| clear | p,n | status,0 | O(n) |
| set | p,n,i,value | status,old_value | O(log n) |
| range | p,n,start,end | status,sum | O(log n) |

Set requires i < n and initialized leaves and ancestors. Range requires
start <= end <= n and initialized nodes. Empty range succeeds, including n=0.
Clear needs writes only, set reads/writes, range reads only.

Example: clear 3; set(0,9), set(2,7) => range(0,3)=16, range(1,3)=7.

## treap.trame

Storage is 6*c words, require n <= c <= 384307168202282325. Active nodes occupy
the first n records. Node IDs are 1..n; ID 0 is null. Record fields in order:
`key,value,left,right,parent,priority`. All six active fields are initialized.
The scalar root satisfies root <= n and `(root == 0) == (n == 0)`.
Empty initialization is n=root=0; unused words need no initialization.
The caller must retain each operation's returned n/root.

Keys are unique and obey strict binary search order. All n nodes are reachable
exactly once from root. Root.parent=0; each other parent and child link agrees.
Priority is a min heap, allowing equality. Insert rotates the new node upward
while its priority is strictly less than its parent's. Update changes only the
value and retains priority. Callers supply priorities: independent randomized
priorities yield expected logarithmic height, while equal/adversarial priorities
can yield linear height. No random source or balancing guarantee is hidden.

| Operation | Inputs | Outputs |
| --- | --- | --- |
| put | p,c,n,root,key,value,priority | status,new_n,new_root,old_value |
| get | p,c,n,root,key | status,key,value |
| lower_bound | p,c,n,root,key | status,found_key,value |
| remove | p,c,n,root,key | status,new_n,new_root,removed_value |

Put returns old_value=0 for a new key. Use length change to distinguish insertion
from an update of value 0. Existing keys update successfully even at capacity.
A new key at capacity returns 2, original n/root and value 0. Missing get and
lower_bound return (1,0,0). Lower bound finds the smallest key >= the query.
Missing remove returns (1,n,root,0). Malformed metadata returns status 3;
put/remove preserve n/root and return value 0, queries return (3,0,0).

Removal rotates the selected node downward, choosing the lower priority child
(left on a tie), disconnects the resulting leaf, then moves the last active
record into its vacated slot and repairs all incoming/outgoing links. Node IDs
are internal and may change after removal. Trailing retired words stay stale.
Removal restores reusable capacity; repeated insert/remove does not exhaust it.
All operations take O(height), with O(1) auxiliary space. Storage compaction is
O(1). Mutations require read/write rights; queries require reads only.

Example: put key 9 priority 7, put key 2 priority 1 => root key 2, right key 9.
Removing 2 returns its value, makes 9 root and reduces n to 1.

## Performance comparisons

[Measured comparisons](../../benchmarks/collections/results/avl/README.md) and [the measurement method](../../benchmarks/collections/README.md) document the actual workloads and results.
Suggested deterministic workloads use small and larger resident working sets:

| Structure | Operations | Independent Rust comparator |
| --- | --- | --- |
| Fenwick | mixed point additions and prefix/range sums | explicit Vec<u64> Fenwick with wrapping sums |
| Segment tree | point replacements and arbitrary half-open ranges | explicit 2*n Vec<u64> iterative tree with wrapping sums |
| Treap | insert/update/get/lower_bound/remove under sorted and mixed keys | BTreeMap, plus explicit arena treap for representation controls |

Match capacities, priority streams, inputs, modular semantics, operation counts
and consumed outputs. Separate setup, warmup and compilation from resident
operation times. Preallocate Rust storage where possible. Retain poor results;
BTreeMap balancing/allocation differs from the arena treap. No universal speed,
memory, energy, production backend or release claim follows from these checks.
