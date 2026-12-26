# Read a procedure signature

Given one descriptor from the `decls` array of a [selection plan](../SELECTION.md#plan-inspect-compose), inspect a definition’s signature or compare a procedure import to the offered name and contract. [signature.trame](signature.trame) has no providers. It requires no scratch, allocation, interpreter, registry, plugin loader or execution of the inspected code.

For a whole canonical `!1` plan use [compact inspection](../records/COMPACT_SCAN.md) separately: validate the document, look up the field with the encoded key `decls`, and use `trc_at` on its array. Pass the resulting child’s **end** as n and **start** as i. The functions here parse just that slice. Validate the plan identity, schema, role and original source independently. Do not feed a complete `!s1` program to a signature reader.

## Examples

```text
[fn mix [ptr i128] [u8 bool] service ~]
[import mix procedure service]
```

With the first row alone, n = 39 and i = 0. The view returns status 0, true, [4,7) for `mix`, [29,36) for `service`, two parameters and two results. Input 1 is signed, 128 bits. Output 1 is Boolean. The second row **as import** matches the first by name and contract. An import does **not** encode the function’s types. Even a match does not establish calling compatibility, author, behavior, privileges, a valid body or approval to link or run.

## Operations

All byte offsets, lengths, counts and indices are u64. Status, kind and bits are u16. p and q are initialized readable spans; they may alias. i and j are absolute byte offsets, not relative to the plan field. An invalid read or missing grant can fault. The input must remain stable.

| Call | Returns after status |
|---|---|
| `scalar_token(p,n,i)` | kind, bits for the entire type token in [i,n) |
| `signature_view(p,n,i)` | is_definition:bool, name start, name end, contract start, contract end, input count, output count |
| `signature_type(p,n,i,result,index)` | kind, bits for zero-based input (result false) or output (true) |
| `signature_pair(p,n,i,q,m,j)` | bool: exact case-sensitive equality of name **and** contract, import [i,n) first and definition [j,m) second |

**0** succeeds, including a well-formed nominal mismatch. **1** means absent ordinal (including all queries on an import). **3** means n or m exceeds 4 MiB, i > n or j > m, before either read. **4** means empty, malformed, unsupported or wrong role. All refusals clear other results. Apart from range checks the pair checks the left role first, then validates the complete right descriptor before comparing. The type lookup also validates the **whole** descriptor even on a hit or miss. An import view returns false and two zero counts, not a declaration of a nullary function.

Use exactly the two forms above, one ASCII space at each separator, no other whitespace, and no bytes after the closing bracket. Identifiers use [UM-S](../../design/spec/03-systems.md) spelling `[A-Za-z_][A-Za-z_0-9]*`. Lists may be empty (`[]`). Scalar tokens are:

| Token | Kind | Bits |
|---|---:|---:|
| `bool` | 1 | 0 |
| `ptr` | 2 | 0 |
| `uN` | 3 | N |
| `iN` | 4 | N |

N is 8, 16, 32, 64 or 128. Neither pointer size nor Boolean representation is inferred. No handles, quoted aliases, static declarations or bodies are accepted. Each call is linear in bytes, with constant auxiliary space.

[Native caller](../../bootstrap/verify/cases/signature.trame) · [independent controls](../../bootstrap/recovery/trame/library_signature_controls.trame) (`library-signature stdlib`).
