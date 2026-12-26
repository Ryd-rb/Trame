# Rejection control: exact four-byte invariant coefficient

Replay the positive package first, then make an untracked scratch copy of
**derivation.trc only**, outside the frozen package. Leave problem.trc and
goals.trc unchanged. At zero-based derivation node **6**, replace exactly:

`[lin [2 1] ['1' '4' '0']`

with:

`[lin [2 1] ['1' '3' '0']`

Keep the remainder of the node and every other record value unchanged.
The node proves the base upper size relation from S(0)<=8 and 0<=C(0).
Coefficient 4 is required for the claimed atom coefficient in
8+4*C(0)-S(0). Coefficient 3 no longer matches that form. This is a
well-formed, same-length mutation with the original problem binding,
not a malformed transport, missing root, hash-only or unused-node control.

Run the same existing derivation checker, passing the scratch derivation
as its last argument. It must reject (nonzero exit, no checked status);
the expected diagnostic class is **proof.lin**, the weighted form mismatch.
A different earlier failure does not establish this control. Retain the
actual result in supervisor evidence; this worker did not run it. Do not
modify any positive package file for the negative replay.
