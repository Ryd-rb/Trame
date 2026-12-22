# Integer hash maps

[hash_map.trame](hash_map.trame) uses linear probing and tombstones. [chain_map.trame](chain_map.trame) keeps separate collision chains and reuses a bounded pool of nodes. Both modules store u64 keys and values, including zero and the maximum u64. The fixed, deterministic bucket function is for trusted inputs. It provides no protection against adversarial collision patterns.

## Interface

The caller supplies exclusive, eight-byte aligned, initialized or previously cleared storage. Call `clear` before first use, then preserve the returned buffer and capacity between calls. No pointer is retained. The status has type u16. All other scalar arguments and results have type u64.

| Function | Returns |
|---|---|
| `clear(p,c)` | Status. Reset bucket metadata and any free list |
| `put(p,c,key,value)` | Status, inserted flag, previous value. New keys return 1 and 0. Updates return 0 and the previous value |
| `get(p,c,key)` | Status and current value |
| `remove(p,c,key)` | Status and removed value |

Status 0 succeeds. Status 1 reports absence, 2 reports full capacity and 3 reports invalid capacity or detected metadata damage. Failures leave bytes unchanged and return zero data. Updating an existing key works at capacity. The capacity is the maximum live entry count. It may be zero.

## Storage and invariants

* Linear probing uses `3*c` words with a state, key and value in each slot. States 0, 1, 2 denote unused, present and deleted. Probing wraps and visits at most c slots. An insertion remembers the first deleted slot but searches past it for duplicates. Clear resets only the states.
* Chaining uses `4*c+1` words. There are c bucket heads, c nodes with a next link, key and value, and one free-list head. IDs start at 1 and 0 ends a list. A lookup follows at most c nodes. Each node belongs to exactly one bucket or the free list. Removing an entry immediately returns its node to the pool.

The caller supplies the corresponding live range, with positive read permissions and full shares for writes. Capacity zero still requires a valid pointer. A newly cleared map may have uninitialized unused payload fields. Only live payloads are read. Use the same capacity and algorithm throughout a map's lifetime. Keys must stay unique, links valid, bucket membership consistent and probes uninterrupted by unused slots. Establish these invariants using clear and the public operations. A partial runtime check cannot authenticate arbitrary memory as a map.

A simple example inserts key 7 with value 20, replaces it with 21 and removes it. In either module the calls return `(0,1,0)`, `(0,0,20)`, then `(0,21)`. A further lookup returns `(1,0)`.
