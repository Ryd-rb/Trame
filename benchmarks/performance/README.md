# Windows x64 performance development snapshot

This branch holds benchmark definitions, reference controls, pilot
harnesses, test vectors and local coordination tools. It does **not**
demonstrate a compiler speedup or a passing parity run. The [published
baseline](../collections/results/immediate-z2/README.md) remains separate.

Start with the [protocol](P02/README.md) and [workload matrix](B01/README.md).
The [Rust](B02/README.md) and [LLVM](B03/README.md) records bind experiments
that also used private inputs. They cannot be reconstructed in full from
this branch. [Timing harness](B04/README.md) and [statistical controls](B05/README.md)
include instructions for synthetic checks, not production measurements.

These files are a snapshot of integrated work, not the private development
history. Some original base commits are therefore unavailable in this
repository. Historical identifiers and digests are preserved as recorded,
not rebound to this snapshot. Unfinished audits, worker checkouts and
controller state are not included.

The [queue](../../PERFORMANCE.md) describes the originating local workflow.
Its references to local main, grants and task launches are specific to
that setup. Do not use this snapshot to resume an existing queue or infer
authorization to run jobs, merge or publish.
