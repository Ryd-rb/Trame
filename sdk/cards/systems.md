# Systems | !s1

Use UM-S for explicit bit widths, typed control flow and direct library
calls. This complete module combines the native halve and choose examples.
Windows entry: no arguments, one u32 result. Expect exit code 42.

```text
!s1 (name Answer entry choose decls [
  [fn halve [u32] [u32] floor_half [
    [body [[arg u32]] [
      [cut [[answer u32]] [lsr] [arg [u8 '1']]]
    ] [give ret [answer]]]
  ]]
  [fn choose [] [u32] answer [
    [start [] [] [first if [bool +] [hit [[u32 '84']]] [hit [[u32 '0']]]]]
    [hit [[value u32]] [
      [again [[res u32]] [call halve] [value]]
    ] [end ret [res]]]
  ]]
])
```

Start the file with the exact bytes `!s1 ` (including a space). No BOM,
comments or commas. Parentheses enclose key/value pairs. Square brackets
are ordered lists, including empty `[]`. Separate items with whitespace.
Use identifiers like `foo_2`. Below, plurals stand for lists:

- `[fn name inputs outputs contract blocks]`. Input/output lists hold
  types, not variable names. A contract ID is a reference, not a proof.
- Block: `[label parameters steps terminator]`. First parameters bind
  exactly the function inputs. Bindings are `[name type]`.
- Step: `[site results [opcode qualifiers...] operands]`. One operation
  per step. Bind every result once; use `[]` for no results. A site is
  a unique identifier within the function, even on a terminator.
- End each block with `[site ret values]`, `[site go [label values]]`
  or `[site if flag [yes values] [no values]]` (true edge first).
  Check BOTH edges, even for constant flags. Only parameters and earlier
  results in this block exist. Pass all live values in exact order and
  types; edges bind simultaneously. Loop by jumping back with new values,
  not by assigning to locals. Changing `+` to `-` above should return 0.

Use `[bool +]` / `[bool -]` for true/false. Integers: u or i followed by
8, 16, 32, 64 or 128. Use typed quoted decimals like `[i32 '-7']`.
No implicit coercions. Equal-width, same-type `add sub mul` are checked;
`addw subw mulw` wrap. `eq lt le` compare; shifts take a u8 count below
width. `[cast u32]` requires representability, `[bits u32]` equal width.
Use `if` before a risky operation: `select` takes already computed values.

Next: memory (ptr), library (providers), effects (policy for Answer).
