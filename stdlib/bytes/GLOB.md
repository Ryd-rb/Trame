# Budgeted byte glob

[Whole-string matcher](glob.trame) · [native caller](../../bootstrap/verify/cases/glob.trame) · [literal search](PATTERN.md) · [select only one operation](../SELECTION.md)

Use this when the caller already has a name or field. No file traversal, recursion, compiled-pattern cache, external imports, character decoding or hidden scratch. Inspiration: [Python fnmatch](https://docs.python.org/3.15/library/fnmatch.html) and [Go path.Match](https://pkg.go.dev/path#Match). This is a separate, strict **byte** grammar, not a compatible reimplementation of either.

## Grammar

Match the entire input, case sensitively. A period is ordinary even at the start. NUL, newline and bytes above 127 are data. All bytes are literal except:

* `?` takes one byte. `*` takes zero or more. Repeating `*` has no extra meaning.
* A backslash quotes exactly the next byte. It is not a path separator.
* A bracket class takes one byte. Use an optional initial `!` to negate the set. Follow with one or more items and a closing `]`. An item is a single byte or an inclusive range such as `a-z`. Range endpoints are unsigned and cannot descend. Inside brackets, escape `-`, `]` and backslash to use them as atoms. Otherwise `-` is a range operator, `]` ends the class and backslash quotes one byte. Other punctuation such as `[`, `?`, `^` and `*` is literal inside the class.

Set `path` to true to prevent **any** wildcard or bracket class from consuming a slash, even `[/]` and `[!a]`. A literal or quoted slash still matches. This is a matching rule, not a safe-path check. No interpretation of roots, parent components, case conventions or links.

| Pattern | Candidate | Plain | Path |
|---|---|---|---|
| `*[a-c]?d` | `f/aaabd` | yes | no |
| `src/?.[ch]` | `src/x.c` | yes | yes |
| `[!0-9]*` | `7zip` | no | no |
| `a\*b` | `a*b` | yes | yes |
| `**` | empty | yes | yes |

## Contracts

Lengths, capacities, offsets and budget are u64 bytes or counts. Status is u16. Input spans must be initialized and readable; neither length nor capacity confers rights. Empty ranges need no access. There are no terminators.

* `glob_cost(m,n) → (s,cost)` returns 0 and the conservative work charge (m+1) × (n+1), or (3,0) if it exceeds u64. Here m is **pattern** length and n input length. A literal pattern has the same charge as a wildcard pattern of equal size. The charge is not a CPU instruction count or a clock.
* `glob_validate(pattern,m) → (ok:bool,at)` returns true and m, or false and the start of the first invalid token. For a dangling escape report the backslash; for any malformed class, its opening bracket. For example, `x[a-]` fails at 1. Validation takes linear time.
* `glob_match(pattern,m,p,n,path:bool,budget) → (s,matched:bool)` first checks the cost. Overflow (3) and an insufficient budget (2) precede any reads. Invalid syntax (4) precedes any input read, even if an earlier literal would have mismatched. All refusals return false. A valid nonmatch is (0,false), not an error.
* `glob_quote(p,n,q,capacity) → (s,required)` makes a literal pattern by prefixing a backslash to each `*`, `?`, `[` and backslash. Reject n above 2^63−1 with (3,0) before access. If short return (2,required) without writes. Otherwise return (0,required) and write exactly that many bytes to a disjoint, write-only destination. Linear time.

## Progress

Each non-star token consumes exactly one input byte. First try a star with an empty span. If the suffix fails, grow the most recent star by one permitted byte and retry its suffix. An earlier placement of a fixed-width segment between stars leaves the following star at least as much input as a later placement. In path mode this holds within each component; a literal slash is required to cross a separator. Thus earlier alternatives need not be stacked. A retry strictly advances the saved input position; a forward pass consumes pattern bytes. At most n retries, linear work in m+1 per pass, constant auxiliary space.
