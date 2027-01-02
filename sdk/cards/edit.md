# Edit | work on one interface at a time

Find the file header, target, owning module, caller, declared contract and
the smallest reproducer. Preserve the exact objective. Prefer one small
file over several round trips. Don't paste build logs or the whole tree.

In a developer checkout with verified tools, start at 1024 **bytes**:

```text
graphify search SNAPSHOT "for" 1024
graphify links SNAPSHOT "lang#for" 1024
graphify show SNAPSHOT "bootstrap/kernel/examples/stream/loops.trame#reduce" 512
graphify query SNAPSHOT ceil_div 1024
```

Use a fresh checked private snapshot only within its authorization scope;
never give it to a restricted role. Check hits against live source.
For UM-S with verified focus tooling, choose ONE projection:

```text
focus stdlib/collections/bitset.trame
focus stdlib/collections/bitset.trame --local count
focus stdlib/paths/weighted_csr.trame --block dijkstra settle
```

These show, respectively, an outline, a body plus local interfaces, or a
block with surrounding transfers. Not build inputs. If tools are absent,
read the matching declaration and adjacent signatures directly. Expand
to callees and callers as required by effects, proofs or control flow.
Keep implementation and independent checking roles separate.

Between attempts retain only exact input references, objective, contract,
remaining budget, unresolved obligations, first failure and next check.
Refresh on changed bytes. Always rebuild and check the full affected
subjects. For setup see `DEVELOPMENT.md` (Local model context) and
`benchmarks/tokens/README.md`.
