# Sending less source for a local edit

The development command `focus` takes one complete public UM-S module. It runs the Trame declaration index and checks the full structural grammar with the Rust bootstrap. It emits one compact `!1` record with format `trame.context/1`. Every view includes the module name, entry, number of omitted declarations and the length and SHA-256 of the **original bytes**. A receiver with the original module can rederive and compare the complete view.

- Supply declaration names to include their contents. Other functions and statics keep their interfaces with `~` for the omitted body or initializer. Names use decoded spelling. Order follows the source.
- Add `--local` for a narrowly scoped edit. This also omits unrelated functions. The entry and direct call and spawn signatures remain, along with imports and static descriptors. Ask for additional bodies whenever the edit depends on them.
- Omit names for an outline. Add `--check FILE` to any of these commands to rederive the view and compare exact bytes without printing a new record. Duplicate or missing selections, truncated reads, inconsistent indexes and budget exhaustion fail.

Selected bodies preserve the compact **values**. Whitespace, quoting and field order can differ. Use the view for navigation only. It carries no execution or approval authority. Run all type, effect, ownership, proof and release checks on the full, exact subjects. Only share data the recipient already has permission to see. Never send a trial key or score to a builder.

## Reproduce

From the repository root with PowerShell 7.4 or newer, which supports byte-preserving native redirection, run the following. Choose a new private output path for the view.

```powershell
cargo build --manifest-path bootstrap/native/Cargo.toml --target-dir .trame-build/native-bootstrap --offline --locked --release --example focus
$exe = '.trame-build/native-bootstrap/release/examples/focus.exe'
& $exe stdlib/collections/bitset.trame --local count
```

[Measured cases](context.tsv) cover seven fixed local edits. Each case compares a complete source file with one full output record. All views include the binding overhead. The same files are used for each row below. A smaller view supplies less context, so use it only if sufficient for the task.

| Input | Ordinary tokens | Reduction |
| --- | ---: | ---: |
| Full sources | 32,741 | — |
| One body and all signatures | 7,586 | 76.83% |
| One body with local interfaces | 6,794 | 79.25% |
| Outlines only | 2,016 | 93.84% |

The single-function layout case saved only 33 tokens. If an excerpt would require a second request, sending the small source once can cost less. These figures measure the source part of a request. They exclude instructions, other messages, tool traffic, completions, retries, provider framing and charges. They do not measure correctness or end-to-end reliability.

For the optional development comparison, use [tiktoken 0.12.0](https://github.com/openai/tiktoken/tree/0.12.0) and a local [o200k_base vocabulary](https://github.com/openai/tiktoken/blob/0.12.0/tiktoken_ext/openai_public.py). The script checks the pinned digest, supplies the vocabulary offline and uses `encode_ordinary`. It rechecks every view. Results are tab-separated on stdout. Per-case token changes go to stderr. A changed input is a new subject.

```powershell
python tools/context-cost.py $vocabulary --compare benchmarks/tokens/context.tsv
```

Keep these tools outside the live compiler and role protocols. [Decision 0007](../../progress/0007-token-efficiency.md) applies to each change.
