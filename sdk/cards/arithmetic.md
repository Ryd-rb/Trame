# CPU | !k2 | Numeric behavior

Words are signed i32 (-2147483648 through 2147483647). Write decimal
constants from 0 to 2147483647. For negatives use `neg 7` in expressions,
or a 1-8 digit bit pattern: `hex '80000000'` is the minimum, `hex 'ffffffff'`
is -1. Arithmetic isn't implicitly widened.

| Prefix | Meaning |
|---|---|
| `add a b`, `sub a b`, `mul a b` | Checked, fault on overflow |
| `++ a b`, `-- a b`, `** a b` | Wrap modulo 2^32; not increment or exponentiation |
| `div a b`, `rem a b` | Checked division, remainder; zero divisor faults |
| `neg a`, `abs a` | Fault on the minimum i32 |
| `min a b`, `max a b` | Signed minimum, maximum |
| `<< a n`, `>> a n`, `>>> a n` | Left, sign-extending right, zero-filling right |
| `and a b`, `or a b`, `xor a b` | Bit operations on words |

Shift counts must be 0..31; bad literal counts fail expansion, bad
computed counts fault. `bits 0 2 7` at line end sets those bits (133).
Inside another expression use a counted form: `and x :4 bits 0 2 7`
counts the operation name plus its three arguments.

For a signed i64 intermediate product, use `*/ a b d`. It divides the
wide product by d, truncates toward zero and checks the final i32. A
zero divisor still faults. Example fragment for `decls :`:

```text
  fn scaled i x ::
    return */ x 65536 65536
```

With x = 65536 the result is 65536. In `div mul x 65536 65536` the
inner i32 multiply would overflow before division. Don't change checked
to wrapping, change an intended fault, or choose rounding silently.
Arguments evaluate once, left to right. Guard dangerous expressions
with `if`; `select` evaluates both choices. Test zero, sign boundaries,
the largest safe input and the first fault against the contract.

Sources: `bootstrap/kernel/README.md`, `bootstrap/source/README.md`.
