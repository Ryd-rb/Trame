# Cases and limits

Every case executes `weighted_csr.trame` through the typed-02 Machine. Tests
change only the decoded entry selector. Source bytes remain the implementation
under test. Every allocation has eight guard bytes before and after the caller
range. Tests compare output words and guard bytes without image artifacts.

| Case | Expected contract |
| --- | --- |
| Empty graph o=[0], e=[] | Validation succeeds, topo succeeds with count zero, Dijkstra start=0 returns 1 without writes |
| All self edges or duplicate edges | Valid input. Dijkstra settles each reachable vertex once. Topo counts every stored edge |
| Zero-weight cycle | Stable predecessor chains terminate at start and have exact cost zero |
| Equal alternatives | Lowest vertex wins distance selection, first strictly improving predecessor remains |
| Disconnected vertex | d=MAX, p=MAX, state=0 on success |
| Reachable exact MAX distance | state=2 distinguishes reachable MAX from unreachable MAX |
| Weights MAX then zero | Two-edge path with exact MAX succeeds |
| Weights MAX-1 then one | Exact MAX boundary succeeds |
| Weights MAX then one | Checked candidate overflow returns 4, settled=2, all scratch initialized, current state retained |
| Overflow candidate alongside a representable route | Conservative status 4 retains the existing tentative route and does not claim complete results |
| MAX-cost vertex with MAX self edge | Self edge targets a settled vertex and is skipped before arithmetic |
| Duplicate edges in DAG | Topo succeeds and checks ordering constraints for every edge |
| Cycle plus disconnected or downstream vertices | Topo returns 2, exact FIFO prefix and residual indegrees support a finite-cycle proof |
| Nonzero initial offset | Return 3 before mutation |
| Decreasing offsets | Return 3 before mutation |
| Offset larger than m | Return 3 before deriving an edge pointer |
| Final offset different from m | Return 3 before mutation |
| Destination >=n | Return 3 before mutation |
| Capacity smaller than n | Return 3 before any input load or output store |
| Capacity or n equal u64::MAX | Return 3 without memory effects |
| Invalid start | Return 1 after graph validation, preserving every output word |
| Capacity greater than n | Unused tail words keep their entry sentinels |

The shortest-path model uses repeated full-edge relaxation and u128 distance
arithmetic, with no minimum-frontier selection. It compares all reachable and
unreachable distances. It independently walks every returned predecessor chain,
bounds its length, finds a witness edge and checks exact total path cost.
Deterministic weighted graphs cover n=1,2,7,17, four seeds and every start.

The topological model materializes adjacency lists and uses Rust VecDeque.
It compares exact FIFO order, residual counts, first blocked vertex and untouched
output suffix. Successful results additionally satisfy rank[u]<rank[v] on every
edge. Cycle cases additionally establish that every residual vertex has an
incoming residual edge. Cases cover empty input and n=1,2,7,17 with forward-only
DAGs, unrestricted edges and explicit self/duplicate/cycle examples.

These are concrete development checks. They do not prove all memory grants,
logical paths, liveness obligations or target refinements. They are public
controls and supply no hidden-trial evidence.

The Machine test runner has an explicit five-million-step budget per invocation.
Exhaustion is unresolved. The source requires no recursion, allocation or I/O.
The source's representation bounds exceed practical test allocations. Large
bound refusals are exercised without attempting to allocate enormous buffers.
