# Explicit argument bytes

[One selectable module](arguments.trame), no imports. This is a byte-vector format and a small option grammar, **not** a command-line interpreter. No quoting, locale, Unicode normalization, wildcard expansion, environment lookup, shell, process or console. Pass the original argument bytes. Quotes, spaces, equals signs and non-ASCII bytes remain data except where the grammar below says otherwise. Import `NAME procedure NAME_contract`.

All positions and byte lengths are u64. Readable input [0,n) must be initialized. A write destination must be disjoint; no destination reads. Invalid grants are faults. Results begin with a u16 status.

## Vector cursor

* `arg_next(p,n,i) → (s,end,next)`. Each argument is followed by one NUL byte. Success borrows [i,end) and advances to end+1 without inspecting the next argument. An empty argument is valid. At i=n return (1,n,n); past n return (3,0,0), both without a read. No terminator gives (4,n,n). A vector with no bytes contains **zero** arguments.
* `arg_append(p,n,dst,c,at) → (s,next,needed)`. Append exactly one NUL-free argument plus a zero at offset at. Check at ≤ c and that at+n+1 fits u64 before any access (status 3). Embedded zero gives 4. In either case return at,0 after status. Short space returns (2,at,n+1). All refusals leave output unchanged. Success returns (0,at+n+1,n+1), writing only [at,next). Validate first, then copy.

## One argument, without the terminator

`arg_option(p,n,options:bool) → (s,kind:u8,start,end,value)`. The input must be NUL-free, even when options are disabled. Nonzero error **4** has zero payloads. On success, [start,end) is the argument or name. Kind, not a nonempty value, distinguishes an explicit empty assignment.

| Kind | Grammar | Payload |
|---|---|---|
| 0 | Options disabled, no leading dash, empty, or lone dash | 0,n,n |
| 1 | Exactly `--` | 2,2,2; caller can disable options for later arguments |
| 2 | Single dash and one or more ASCII letters/digits | 1,n,n; caller determines cluster semantics |
| 3 | Two dashes and long name | 2,n,n |
| 4 | Long name with `=` and arbitrary value | 2,index of first equals,index after equals |

Long names start with an ASCII letter or digit, then allow ASCII letters, digits, underscore and dash. Other option spellings fail. For example `--max=42` gives (0,4,2,5,6). With options disabled it gives (0,0,0,8,8). No guessing whether a following argument is a value.

`arg_assignment(p,n) → (s,end,value)` splits the first equals sign of a NUL-free `NAME=value`. Require an ASCII letter or underscore first, then ASCII letters, digits or underscore. Return (0,index,index+1). The value can be empty or contain additional equals signs. Invalid spelling gives (4,0,0). Neither procedure copies input or assigns meaning to the value.

Constant scratch and linear work. Run `library_cases library-arguments stdlib` for [independent checks](../../bootstrap/recovery/trame/library_control_main.trame). The [native caller](../../bootstrap/verify/cases/arguments.trame) distinguishes empty, attached and positional arguments.
