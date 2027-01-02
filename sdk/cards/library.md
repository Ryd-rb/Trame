# Library | !s1

No automatic imports. Look up the job in `stdlib/README.md`, or a Rust,
C++ or Python spelling in `stdlib/CROSSWALK.md`. A planned feature is
not an API. Try `trame-ai api ceil_div` (or MCP query `api ceil_div`) to
see just the signature and source path. Check the actual declaration,
contract and module README. A header can also name an internal helper.
Some starting points (paths under `stdlib/`, add `.trame`):

- ceil division or checked multiplication: `numbers/scalar` -> `ceil_div`,
  `checked_mul`. Both take two u64 and return u64, bool (success).
- memcpy / memmove: `memory/bytes` -> `copy_bytes` (disjoint) /
  `move_bytes` (same buffer, overlap OK). Check the u16 status.
- bisect_left on sorted u64: `algorithms/bounds` -> `lower_bound_u64`.
- sort in place: `algorithms/sort` -> `sort_u64`.
- UTF-8 validation: `text/utf8` -> `validate_utf8`.

Example caller, `main.trame`. Expect 22 (514 items, 24 per box).
On a zero divisor the library reports false; this caller returns 0.

```text
!s1 (name Boxes entry main decls [
  [import ceil_div procedure ceil_div_contract]
  [fn main [] [u32] boxes_contract [
    [start [] [
      [size [[n u64] [ok bool]] [call ceil_div] [[u64 '514'] [u64 '24']]]
    ] [test if ok [good [n]] [bad []]]]
    [good [[n u64]] [
      [convert [[code u32]] [cast u32] [n]]
    ] [done ret [code]]]
    [bad [] [] [invalid ret [[u32 '0']]]]
  ]]
])
```

The cast fits these constants; prove or guard it for larger counts.
Place the unchanged provider `numbers/scalar.trame` as `scalar.trame`
next to the caller. Use this ordered source list beside them as the
Windows source, replacing each placeholder with the 64 lowercase hex
digits of SHA-256 over that exact file, including line endings:

```text
!1 (format trame.sources/1 modules [[scalar.trame 'PROVIDER_SHA256'] [main.trame 'CALLER_SHA256']])
```

Put providers before consumers, application last. Include transitive
imports (see `stdlib/PROVIDERS.md`). Match names, contract IDs and
argument/result tuples exactly. A whole module includes unused helpers.
For a narrow lookup with verified checkout tools, try
`focus stdlib/numbers/scalar.trame --local ceil_div`. This is a view,
NOT buildable source. For projection use `stdlib/SELECTION.md`, review
the dependency plan, pin the actual output and recheck the complete
program. See systems for syntax, memory for grants, effects for policy.
