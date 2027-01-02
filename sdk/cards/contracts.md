# Contracts | UM16 results, observations and limits

Keep the human objective and formal contract separate. Preserve the exact
objective and history. Stop for a human answer on any ambiguity. Report
contradictions with a witness where possible. Failed proof search is
unresolved, not impossibility. Never loosen a requirement to make code pass.

See `examples/split.objective.trc` and `examples/split.contract.trc`:

```text
!1 (effects [] format um.contract/1 input u16 maxTicks 16 objective split-v1 outputs [[if [le k 2048] 0 1] [if [le k 2048] k 0] [if [le k 2048] [sub 2048 k] 0]] profile UM16 revision 1)
```

Standalone compact records use `.trc`: exact UTF-8 without BOM, header
`!1 ` then one value. Use `(key value ...)` for unique fields and
`[item ...]` for ordered lists. Separate items by whitespace; no commas
or comments. Bare identifiers are strings; quote text like `'two words'`.
Use unsigned decimal integers, `+` true, `-` false, `~` null. Do not
reformat bound bytes. Details: `progress/0001-compact.md`.

* `objective` is the latest objective ID, `revision` the history length.
  No effects. Use the exact deadline in 1..64 ticks; default 64 only if
  unspecified. See card `um16` for the *program* syntax.
* Exactly three outputs. Each expression E is k, a literal 0..65535,
  `[add E E]`, `[sub E E]`, `[mul E E]` or `[if P E E]`. Predicates P:
  `[le E E]`, `[lt E E]`, `[eq E E]`. At most 255 nodes total, 32 per
  root-to-leaf path, counting operators, variables and literals.
* Use mathematical integers and evaluate only the chosen arm. Every final
  result must fit u16. Unguarded `[sub 2048 k]` gives -1 at 2049, **not**
  65535 as in machine `subw`. Check the objective before changing a guard.

For verification, independently compare the exact stages and final bytes
for every k. Check ordered outputs and ticks; retain ordered PCs and
branch outcomes. Require witnesses for each clause, instruction and both
outcomes even with coincident targets. A few tests or a proof sketch
cannot approve anything. `tramec.exe` is a protected UM16 client: no
service is configured here (exit 5). Stop on refusal; no fallback.
See `bootstrap/verify/INSTALLED.md`. For UM-S effects see card `effects`.
