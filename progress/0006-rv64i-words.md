# Decision 0006. Signed fields in RV64I selection records

A field whose declared mathematical type in an RV64I instruction tuple is i32 carries its exact unsigned 32-bit pattern on the compact wire. The receiver first checks for an unsigned integer at most 4294967295. It interprets that pattern as an i32 in two's complement, then requires the original range and alignment for the particular instruction. The pattern 4294967295 decodes as −1. A branch still requires its specified aligned and admissible displacement.

Quoted decimals, negative spelling, larger patterns and implicit truncation fail decoding. Other tuple fields retain their original types. The instruction bytes, load address, program semantics, UM16 identity, immediate constraints, cut histories and admission requirements do not change. Both parties must check all of these independently. This is a successor compact transport convention for the provisional RV64I stream. It grants no acceptance or release authority.
