# Bounded directed adjacency lists

`adjacency.trame` is a closed compact UM-S module. The entry is `init`. The two Rust registration functions bind the exact module bytes and signatures, including helpers. Only the six calls below are public. This is provisional library code for the checked interpreter and native development backend.

| Operation | Return on success | Work on valid storage |
|---|---|---|
| `init(p,n,c)` | 0 | O(1+n+c) |
| `add(p,n,c,u,v)` | 0 and 1 for a new edge, 0 and 0 for an existing edge | O(1+outdegree(u)) |
| `remove(p,n,c,u,v)` | 0 and 1 | O(1+outdegree(u)) |
| `has(p,n,c,u,v)` | 0 and the membership bit | O(1+outdegree(u)) |
| `degree(p,n,c,u)` | 0 and the outdegree | O(1+outdegree(u)) |
| `bfs(p,n,c,start,dist,queue,scratch_capacity)` | 0 and number reached, including start | O(1+n+edge_count) |

All scalars and payloads are u64. Status is u16. Pass fixed n and c to every call. Vertex IDs are zero-based and strictly below n. Loops are legal, opposite directions are independent, and each ordered pair occurs at most once. Lists start with the most recent distinct insertion. Adding a duplicate keeps the original position, even at capacity. Removing then adding the same edge places it first.

## Storage

The live graph buffer has `2+n+2*c` eight-byte little-endian words. IDs 1 through c identify internal slots. Zero means null.

| Word index | Meaning |
|---|---|
| 0 | First free ID |
| 1 | Number of active edges |
| 2+u | First active ID of u |
| n+2*id | Destination in an active slot, unspecified in a free slot |
| n+2*id+1 | Next ID in the same list |

Initialization writes the header, vertex heads and free links. It never reads old storage or initializes free destinations. Immediately after initialization the free list runs from 1 to c in ascending order. Empty n and zero c are legal, including together. Provide at least the two header words. Deletion patches the incoming link, pushes the removed slot onto the free list and decreases the count. It leaves the old destination unused. Never retain slot IDs across updates. No allocator, retained pointer, recursion or global state is needed.

Active and free lists must be acyclic, mutually disjoint and collectively cover all c slots. Each destination is valid and unique within its source row. The count equals the sum of row lengths. Initialization establishes this partition. Successful insertion transfers one free slot after an unsuccessful duplicate search. Successful removal transfers exactly the located slot. The incoming link is the row head for the first item and the predecessor's successor word otherwise. Other relative orders survive both operations.

## Errors and bounds

1. Let W be `floor(u64::MAX / 8) = 2305843009213693951`. Require `2+n+2*c <= W`. For BFS also require `scratch_capacity <= W`. Invalid scalar metadata returns 3 before memory access. On existing graphs check header shape before vertex or short scratch errors. The count and free head must be at most c, a zero free head must coincide with a full pool, and count cannot exceed the number of ordered pairs.
2. BFS returns 2 if scratch_capacity is below n, then 1 for an invalid start. Other public calls validate every vertex before reading a row and return 1 for an invalid endpoint.
3. An absent pair gives (0,0) for has and (1,0) for remove. A new pair with no free record gives (2,0). Every nonzero status returns zero additional payload and preserves all bytes.
4. Traversed IDs and destinations are checked before use. A bounded search rejects overlong walks and out-of-range links. Insertion checks the popped successor before publishing any change. BFS checks all active rows against a shared count budget before touching scratch. Detected bad content returns 3. No full integrity audit is promised. A search can stop at the first match, and these checks cannot rule out every shared tail, duplicated neighbor or hidden free-list error. The partition and initialized active data remain entry requirements.

## Traversal and rights

Supply disjoint graph, distance and queue ranges, including unused capacity. Each scratch range has scratch_capacity words. The graph stays immutable throughout BFS. Each FIFO removal examines the outgoing list in stored order. A distance of MAX means undiscovered. Setting a finite distance before enqueue prevents a second enqueue even on a self loop or cycle. Thus the queue length is at most n, the largest shortest distance is at most n−1 for a nonempty graph, and its successor fits. FIFO levels give shortest unweighted distances. Preflight and traversal see the same rows, so the checked finite list lengths bound the second pass too.

On success only `dist[0..n]` and `queue[0..reached]` are written. Unreachable distances equal u64::MAX. No scratch byte needs initialization on entry. The rest of both buffers keeps its prior contents and initialization state. Extra storage is two caller-provided arrays plus constant scalar space.

For example, on five vertices add 0→1, 0→2, 1→3, 2→3 and 3→0. From 0 the queue prefix is [0,2,1,3] and the distances are [0,1,1,2,MAX]. Adding 0→1 again does not change this order. Deleting and reinserting it changes the prefix to [0,1,2,3].

Use live eight-byte-aligned pointers, valid extents at the supplied offsets, initialized bytes for every load, positive read shares and full exclusive write shares with explicit effects. Init needs writes only. Queries and BFS need only graph reads. BFS reads and writes scratch. Updates need graph reads and writes. The caller retains the grants. Scalar checks confer no allocation, lifetime or permission. Access, alignment, uninitialized data and fuel faults are evaluator failures. Discard a failed private invocation, including any partial writes. No concurrent mutation, arbitrary-corruption recovery, weighted edges or proof of admission is provided.

See [CHECKS.md](CHECKS.md) for reproduction and coverage.
