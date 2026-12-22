# Deterministic AVL ordered map in compact Trame

`avl.trame` is hand-maintained compact `!s1` UM-S source, module `avl`.
The Rust crate only registers typed signatures and executes these bytes through
`typed-02`; its differential oracle is Rust's independent `BTreeMap`.
There is no host AVL implementation, allocator, random source or language change.
Development evidence only: independent review, formal proof and admission remain
outstanding. Owner: `sol-avl`; ownership is confined to `stdlib/avl/`.

Every scalar is u64 except the u16 status. Storage is caller owned: `7*c` words,
with capacity `c <= 329406144173384850`. Dense active IDs are `1..=n` and 0 is
null. Record fields are `key,value,left,right,parent,height,size` in that order.
Initial metadata is `n=root=0`; unused storage need not be initialized. Retain the
returned length and root after every successful mutation. IDs are internal and
may change during deletion. Retired trailing words remain stale.

| Operation | Inputs | Outputs |
| --- | --- | --- |
| put | p,c,n,root,key,value | status,new_n,new_root,old_value |
| get | p,c,n,root,key | status,key,value |
| lower_bound | p,c,n,root,key | status,found_key,value |
| remove | p,c,n,root,key | status,new_n,new_root,removed_value |
| rank | p,c,n,root,key | status,count_less |
| select | p,c,n,root,index | status,key,value |

Status 0 succeeds; 1 means missing key/bound or out of range select; 2 means
inserting a new key at full capacity; 3 means invalid scalar metadata. Rank always
succeeds on valid metadata, including absent keys, returning the number of keys
strictly less than its argument. Select is indexed from zero. Lower bound is the
smallest key greater than or equal to its argument. Zero and MAX are ordinary
keys and values. Replacement succeeds at capacity, changes only the value and
returns the old value. New insertion returns old_value=0; distinguish it by the
length change. Query errors return zeros after status. Mutation errors return
original n/root and value 0. Status 1/2/3 preserves all storage bytes. Status 3
precedes other errors and performs no memory access.

All active records must be initialized and reachable exactly once, with strict
BST ordering and unique keys. Parent links agree with child links; root.parent=0.
Height is `1+max(left.height,right.height)`, size is `1+left.size+right.size`, and
null has height and size zero. Each node's child heights differ by at most one.
These structural invariants are entry obligations, preserved by operations;
there is no arbitrary corrupt-storage validator. Scalar checks enforce n<=c,
root<=n, and `(root==0)==(n==0)` before touching storage.

Insertion repairs ancestors with deterministic single/double rotations. Deletion
copies an in-order successor's key/value when necessary, splices its at most one
child, repairs ancestors, and moves the final dense record into the retired slot,
repairing incoming links and children's parent links. Freed capacity is reusable.
Height and subtree sizes are updated from children after rotations. Equal child
heights choose a single rotation on deletion. Operations take O(log(n+1)) time
and O(1) auxiliary scalar space, with nonrecursive control flow and no scratch
allocation. The test oracle uses recursion only to check bounded trees.

The pointer must designate a live eight-byte-aligned allocation with sufficient
space from its current offset, positive read shares for initialized bytes read,
exclusive write shares for bytes changed, and matching effects. Queries require
only reads; mutations require reads and writes except first insertion, which
requires only writes. Unused records need no read permission or initialization.
The library retains no pointer or permission. Scalars cannot prove allocation,
alignment, initialization or rights. Violations cause evaluator faults outside
the function preconditions; faulting mutations are not transactional. Internal
helper functions require their caller to establish all associated bounds.

See [CHECKS.md](CHECKS.md) for reproduction and limits. [Measured comparisons](../../benchmarks/collections/results/avl/README.md) and [the measurement method](../../benchmarks/collections/README.md) document the actual workloads and results. BTreeMap uses a
different representation and allocator; these checks make no performance claim,
physical energy claim, trial claim, proof claim or release claim.
